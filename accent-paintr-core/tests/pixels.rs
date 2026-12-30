//! Paints image files without a graphics card. CI also runs this in WebAssembly, where it checks how
//! much memory is needed.
//!
//! `tests/render.rs` of the desktop tool compares the examples and the gallery with the pictures of
//! the graphics card.

#![cfg(feature = "pixels")]

extern crate accent_paintr_core as accent_paintr;

#[path = "shared/harbor.rs"]
mod harbor;

use accent_paintr::prelude::*;
use harbor::{LOOK, harbor};
use image::{DynamicImage, GenericImageView};

fn open(file: &[u8]) -> DynamicImage {
    image::load_from_memory(file).unwrap()
}

/// Paints a world of 40 by 40 as a PNG file.
fn paint(scale: f32, paint: impl FnMut(Context, &mut Canvas)) -> DynamicImage {
    let world = World {
        scale,
        ..World::new(40., 40., 0)
    };
    let picture = Picture::paint(world, 0, |_, _| Ok(paint)).unwrap();
    open(&picture.image_file(&ImageOptions::png()).unwrap())
}

fn square(x: f32, y: f32, side: f32) -> Rect {
    Rect {
        bottom_left: P2::new(x, y),
        width: side,
        height: side,
    }
}

fn is_close(a: &[u8], b: &[u8]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 1)
}

/// The size of a cover for an article. A plugin has 64 MiB, and WebAssembly never gives memory back, so
/// the pictures of the other tests are small.
#[test]
fn covers_need_little_memory_and_are_the_same_everywhere() {
    let world = World::new(1200., 630., 3);
    let picture = Picture::paint(world, 1, |world, rng| harbor(world, LOOK, rng)).unwrap();
    let file = picture.image_file(&ImageOptions::jpeg()).unwrap();
    assert_eq!(open(&file).dimensions(), (1200, 630));
    #[cfg(target_arch = "wasm32")]
    {
        let bytes = std::arch::wasm32::memory_size(0) * 65536;
        assert!(bytes < 32 << 20, "{} bytes", bytes);
    }
    // The FNV hash of the pixels in the file. If the picture has changed on purpose, look at it, and
    // write the new number here.
    let hash = open(&file)
        .into_rgb8()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });
    assert_eq!(hash, 5951857667723739632);
}

#[test]
fn colors_are_mixed_like_in_a_browser() {
    let below = [200_u8, 100, 50];
    let above = [100_u8, 180, 20];
    let light = |color: [u8; 3]| -> LinSrgb {
        let [red, green, blue] = color;
        Srgb::new(red, green, blue)
            .into_format::<f32>()
            .into_linear()
    };
    let mix = |mode: BlendMode, a: u8, b: u8| {
        let (a, b) = (f32::from(a) / 255., f32::from(b) / 255.);
        let mixed = match mode {
            BlendMode::Normal => b,
            BlendMode::Multiply => a * b,
            BlendMode::Screen => a + b - a * b,
            BlendMode::Add => (a + b).min(1.),
        };
        (mixed * 255.).round() as u8
    };
    let modes = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Add,
    ];
    let image = paint(1., |ctx, canvas| {
        canvas.set_color(light(below));
        canvas.paint(Filled(ctx.world));
        for (i, mode) in modes.into_iter().enumerate() {
            canvas.set_blend_mode(mode);
            canvas.set_color(light(above));
            canvas.paint(Filled(square(10. * i as f32, 0., 10.)));
        }
    });
    for (i, mode) in modes.into_iter().enumerate() {
        let pixel = image.get_pixel(10 * i as u32 + 5, 35).0;
        let expected: Vec<_> = (0..3).map(|c| mix(mode, below[c], above[c])).collect();
        assert!(
            is_close(&pixel[..3], &expected),
            "{:?}: {:?}, not {:?}",
            mode,
            pixel,
            expected
        );
    }
    assert!(is_close(&image.get_pixel(5, 5).0[..3], &below));
}

#[test]
fn the_scale_sets_the_number_of_pixels() {
    let white = LinSrgb::new(1., 1., 1.);
    let image = paint(2.5, |_, canvas| {
        canvas.set_color(white);
        canvas.paint(Filled(square(0., 0., 20.)));
    });
    assert_eq!(image.dimensions(), (100, 100));
    // The origin is at the bottom left, and there is nothing in the other corners.
    assert_eq!(image.get_pixel(10, 90).0, [255; 4]);
    assert_eq!(image.get_pixel(90, 90).0[3], 0);
    assert_eq!(image.get_pixel(10, 10).0[3], 0);
}

#[test]
fn clips_can_be_inside_of_each_other() {
    fn nest(canvas: &mut Canvas, level: u32) {
        if level == 0 {
            canvas.paint(Filled(square(0., 0., 40.)));
        } else {
            canvas.clip(square(10., 10., 20.), |canvas| nest(canvas, level - 1));
        }
    }
    let image = paint(1., |_, canvas| nest(canvas, 60));
    assert_eq!(image.get_pixel(20, 20).0, [255; 4]);
    assert_eq!(image.get_pixel(5, 20).0[3], 0);
}

#[test]
fn small_images_have_the_mean_color() {
    let mut file = std::io::Cursor::new(vec![]);
    // Half of the pixels are white. Without smoothing, there would be a pattern.
    image::RgbImage::from_fn(500, 500, |x, y| image::Rgb([(x + y) as u8 % 2 * 255; 3]))
        .write_to(&mut file, image::ImageFormat::Png)
        .unwrap();
    let photo = Image::from_bytes(file.into_inner()).unwrap();
    let image = paint(1., |ctx, canvas| {
        canvas.set_image(&photo.within(ctx.world.rect()));
        canvas.paint(Filled(ctx.world));
    });
    let inner = image.crop_imm(2, 2, 36, 36);
    assert!(inner.pixels().all(|(_, _, p)| p.0[0].abs_diff(188) <= 3));
}

#[test]
fn images_can_shrink_in_one_direction() {
    let mut file = std::io::Cursor::new(vec![]);
    // One of ten columns is white.
    image::RgbImage::from_fn(400, 40, |x, _| {
        image::Rgb([if x % 10 == 0 { 255 } else { 0 }; 3])
    })
    .write_to(&mut file, image::ImageFormat::Png)
    .unwrap();
    let photo = Image::from_bytes(file.into_inner()).unwrap();
    let image = paint(1., |ctx, canvas| {
        canvas.set_image(&photo.stretched(ctx.world.rect()));
        canvas.paint(Filled(ctx.world));
    });
    let inner = image.crop_imm(2, 2, 36, 36);
    let grays: Vec<_> = inner.pixels().map(|(_, _, p)| p.0[0]).collect();
    let (least, most) = (grays.iter().min().unwrap(), grays.iter().max().unwrap());
    assert!(*least > 60 && *most < 125, "from {} to {}", least, most);
}

#[test]
fn files_say_how_they_were_painted() {
    let world = World::new(8., 6., 42);
    let picture = Picture::paint(world, 1, |_, _| Ok(|_: Context, _: &mut Canvas| {})).unwrap();
    let texts = vec![(
        "Recipe".to_string(),
        "style: rings, title: Ωmega".to_string(),
    )];
    let file = |options: ImageOptions| {
        let texts = texts.clone();
        picture.image_file(&ImageOptions { texts, ..options })
    };
    let has = |file: &[u8], text: &str| {
        let text = text.as_bytes();
        file.windows(text.len()).any(|part| part == text)
    };
    let (jpeg, png) = (
        file(ImageOptions::jpeg()).unwrap(),
        file(ImageOptions::png()).unwrap(),
    );
    for text in [
        "Seed: 42",
        "Width: 8",
        "Frame: 1",
        "Recipe: style: rings, title: Ωmega",
    ] {
        assert!(has(&jpeg, text), "{}", text);
        assert!(
            has(&png, &text.replacen(": ", "\0", 1).replace("Recipe\0", "")),
            "{}",
            text
        );
    }
    // Nothing is painted. JPEG files have no opacity.
    assert_eq!(open(&jpeg).get_pixel(3, 3).0, [255; 4]);
    assert_eq!(open(&png).get_pixel(3, 3).0[3], 0);
    assert_eq!(open(&jpeg).dimensions(), (8, 6));

    let long = ImageOptions {
        texts: vec![("Recipe".to_string(), "a".repeat(70_000))],
        ..ImageOptions::jpeg()
    };
    assert!(
        picture
            .image_file(&long)
            .unwrap_err()
            .to_string()
            .contains("too long")
    );
}

#[test]
fn wrong_options_give_an_error() {
    let error = |width: f32, options: ImageOptions| {
        let world = World::new(width, 10., 0);
        let picture = Picture::paint(world, 0, |_, _| Ok(|_: Context, _: &mut Canvas| {}));
        let result = picture.unwrap().image_file(&options);
        result.unwrap_err().to_string()
    };
    assert!(error(0.5, ImageOptions::png()).contains("0 by 10 pixels"));
    assert!(error(1e9, ImageOptions::png()).contains("1000000000 by 10 pixels"));
    let quality = ImageOptions {
        kind: ImageKind::Jpeg { quality: 0 },
        ..ImageOptions::jpeg()
    };
    assert!(error(10., quality).contains("from 1 to 100"));
}
