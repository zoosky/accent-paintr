//! Paints image files without a graphics card. CI also runs this in WebAssembly, where it checks how
//! much memory is needed.
//!
//! `tests/render.rs` of the desktop tool compares the examples and the gallery with the pictures of
//! the graphics card.

#![cfg(feature = "pixels")]

extern crate accent_paintr_core as accent_paintr;

#[path = "shared/harbor.rs"]
mod harbor;

use accent_paintr::{encode::encode_pixel, look, pixels, prelude::*};
use harbor::{LOOK, harbor};
use image::{DynamicImage, GenericImageView};
use std::collections::BTreeSet;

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

/// Programs that show the SVG calculate the colors of a look themselves.
#[test]
fn looks_are_the_same_in_svg_files() {
    let mut png = std::io::Cursor::new(vec![]);
    let ramps = image::RgbImage::from_fn(128, 64, |x, y| {
        let x = x as u8 * 2;
        image::Rgb([[x, x, x], [x, 40, 200], [200, x, 40], [40, 200, x]][y as usize / 16])
    });
    ramps.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let mut jpeg = vec![];
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95);
    ramps.write_with_encoder(encoder).unwrap();

    let (night, sand) = (hex(0x101848), hex(0xffd696));
    let looks = [
        look::Look::duotone(night, sand, 1.),
        look::Look::duotone(night, sand, 0.5),
        look::Look::tint(sand, 0.8),
        look::Look::gray(1.),
        look::Look::shade(night, 0.6),
        look::Look::gray(0.7).then(look::Look::shade(sand, 0.3)),
    ];
    for file in [png.into_inner(), jpeg] {
        let photo = Image::from_bytes(file).unwrap();
        for look in looks {
            let photo = photo.with_look(look);
            let expected: Vec<_> = photo
                .pixels()
                .iter()
                .map(|pixel| encode_pixel::<u8>(pixel.map(f32::from)))
                .collect();
            let picture = Picture::paint(World::new(128., 64., 0), 1, |world, _| {
                Ok(move |_: Context, canvas: &mut Canvas| {
                    canvas.set_image(&photo.stretched(world.rect()));
                    canvas.paint(Filled(world));
                })
            });
            let picture = picture.unwrap();
            let svg = picture.svg(&SvgOptions::new("a")).unwrap();
            assert!(svg.contains("filter=\"url(#a-look-1)\""));
            let page = pixels::draw(&svg, 128, 64).unwrap();
            let painted = open(&picture.image_file(&ImageOptions::png()).unwrap());
            for (i, expected) in expected.iter().enumerate() {
                let (x, y) = (i as u32 % 128, i as u32 / 64 / 2);
                let shown = page.pixel(x, y).unwrap();
                let shown = [shown.red(), shown.green(), shown.blue(), shown.alpha()];
                for other in [shown, painted.get_pixel(x, y).0] {
                    let differences = expected.iter().zip(other).map(|(a, b)| a.abs_diff(b));
                    let largest = differences.max().unwrap();
                    assert!(
                        largest <= 2,
                        "{:?} at {} {}: {:?} {:?}",
                        look,
                        x,
                        y,
                        expected,
                        other
                    );
                }
            }
        }
    }
}

/// A photo that is made smaller has its look in its pixels.
#[test]
fn looks_work_on_small_photos() {
    let mut file = std::io::Cursor::new(vec![]);
    image::RgbImage::from_pixel(400, 400, image::Rgb([200, 100, 50]))
        .write_to(&mut file, image::ImageFormat::Png)
        .unwrap();
    let photo = Image::from_bytes(file.into_inner()).unwrap();
    let photo = photo.with_look(look::Look::shade(hex(0), 0.5));
    let image = paint(1., |ctx, canvas| {
        canvas.set_image(&photo.within(ctx.world.rect()));
        canvas.paint(Filled(ctx.world));
    });
    let color = image.get_pixel(20, 20).0;
    assert!(is_close(&color[..3], &[100, 50, 25]), "{:?}", color);
}

/// A photo that starts between two pixels has the same edges with a look.
#[test]
fn looks_keep_the_edges_and_links() {
    let mut jpeg = vec![];
    let encoder = image::codecs::jpeg::JpegEncoder::new(&mut jpeg);
    image::RgbImage::from_pixel(80, 80, image::Rgb([120; 3]))
        .write_with_encoder(encoder)
        .unwrap();
    let photo = Image::from_bytes(jpeg).unwrap().with_link("/a.jpg");
    for start in [2.1, 2.5, 2.9] {
        let [plain, gray] = [photo.clone(), photo.with_look(look::Look::gray(1.))].map(|photo| {
            paint(2., |_, canvas| {
                canvas.set_image(&photo.stretched(square(start, start, 30.)));
                canvas.paint(Filled(square(0., 0., 40.)));
            })
        });
        for ((x, y, a), (.., b)) in plain.pixels().zip(gray.pixels()) {
            assert!(is_close(&a.0, &b.0), "{} {}: {:?} {:?}", x, y, a, b);
        }
    }
}

/// Measures the contrast in the painted picture, and not only in the calculation.
#[test]
fn titles_on_pictures_have_contrast() {
    let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
    let font = Font::from_bytes(&font[..]).unwrap();
    let world = World::new(1200., 630., 0);
    let pictures: [&[u8]; 4] = [
        include_bytes!("../../examples/photos/vegetables.jpg"),
        include_bytes!("../../examples/photos/night.jpg"),
        include_bytes!("../../examples/photos/door.jpg"),
        include_bytes!("../../examples/photos/fog.jpg"),
    ];
    for (i, file) in pictures.into_iter().enumerate() {
        let photo = Image::from_bytes(file).unwrap().covering(world.rect());
        for place in [None, Some((Align::Center, VerticalAlign::Middle))] {
            let options = PlaceOptions {
                place,
                ..PlaceOptions::new(&world)
            };
            let placed = photo.title(&world, &font, "The quiet hours", &options);
            let PlacedTitle {
                title,
                color,
                shade,
            } = placed.unwrap();
            let photo = photo.clone();
            let picture = Picture::paint(world, 1, |_, _| {
                Ok(move |ctx: Context, canvas: &mut Canvas| {
                    canvas.set_image(&photo);
                    canvas.paint(Filled(ctx.world));
                    canvas.paint(shade.clone());
                })
            });
            let picture = open(&picture.unwrap().image_file(&ImageOptions::png()).unwrap());
            let bounds = title.bounds();
            let top = world.height - bounds.bottom_left.y - bounds.height;
            let (x, y) = (bounds.bottom_left.x as u32, top as u32);
            let behind = picture.crop_imm(x, y, bounds.width as u32, bounds.height as u32);
            let colors: BTreeSet<_> = behind.to_rgb8().pixels().map(|pixel| pixel.0).collect();
            let contrasts = colors.into_iter().map(|color_behind| {
                let [red, green, blue] = color_behind.map(u32::from);
                contrast(color, hex(red << 16 | green << 8 | blue))
            });
            let least = contrasts.fold(f32::MAX, f32::min);
            assert!(least >= 4.5, "picture {} at {:?}: {}", i, place, least);
        }
    }
}

/// Returns an image file with a color for each pixel.
fn image_file(paint: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut file = std::io::Cursor::new(vec![]);
    image::RgbaImage::from_fn(600, 300, |x, y| image::Rgba(paint(x, y)))
        .write_to(&mut file, image::ImageFormat::Png)
        .unwrap();
    file.into_inner()
}

/// The photo is brighter just outside of the title. No stroke brings that color behind the letters.
#[test]
fn titles_on_strokes_have_contrast() {
    let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
    let font = Font::from_bytes(&font[..]).unwrap();
    let world = World::new(600., 300., 0);
    let options = PlaceOptions {
        place: Some((Align::Center, VerticalAlign::Middle)),
        dark: hex(0xffffff),
        light: hex(0xffffff),
        ..PlaceOptions::new(&world)
    };
    let gray = |gray: u8| [gray, gray, gray, 255];
    let load = |file| Image::from_bytes(file).unwrap().covering(world.rect());
    let title = |photo: &PlacedImage| photo.title(&world, &font, "Quiet", &options).unwrap();
    let bounds = title(&load(image_file(|_, _| gray(110)))).title.bounds();
    let top = world.height - bounds.bottom_left.y - bounds.height;
    let (left, right) = (bounds.bottom_left.x, bounds.bottom_left.x + bounds.width);
    let photo = load(image_file(|x, y| {
        let is_inside = (left - 1. ..right + 1.).contains(&(x as f32))
            && (top - 1. ..top + bounds.height + 1.).contains(&(y as f32));
        gray(if is_inside { 110 } else { 126 })
    }));
    let placed = title(&photo);
    for mark in [Mark::Strokes, Mark::Dots, Mark::Lines] {
        let picture = Picture::paint(world, 1, |world, rng| {
            let options = StrokeOptions {
                mark,
                calm: Some(placed.title.bounds()),
                ..StrokeOptions::new(&world)
            };
            let strokes = photo.strokes(&world, &options, rng)?;
            let shade = placed.shade.clone();
            Ok(move |_: Context, canvas: &mut Canvas| {
                canvas.paint(strokes.clone());
                canvas.paint(shade.clone());
            })
        });
        let picture = open(&picture.unwrap().image_file(&ImageOptions::png()).unwrap());
        let size = (bounds.width as u32, bounds.height as u32);
        let behind = picture.crop_imm(left as u32 + 1, top as u32 + 1, size.0 - 1, size.1 - 1);
        let brightest = behind
            .to_rgb8()
            .pixels()
            .map(|pixel| pixel.0[1])
            .max()
            .unwrap();
        let brightest = u32::from(brightest);
        let least = contrast(placed.color, hex(brightest * 0x010101));
        assert!(least >= 4.5, "{:?}: {} on {}", mark, least, brightest);
    }
}

#[test]
fn strokes_have_no_holes() {
    let file = image_file(|x, y| [200, 180, 90, if (x, y) == (0, 0) { 254 } else { 255 }]);
    let world = World::new(600., 300., 0);
    let photo = Image::from_bytes(file).unwrap().covering(world.rect());
    for mark in [Mark::Strokes, Mark::Dots, Mark::Lines] {
        let picture = Picture::paint(world, 1, |world, rng| {
            let options = StrokeOptions {
                mark,
                ..StrokeOptions::new(&world)
            };
            let strokes = photo.strokes(&world, &options, rng)?;
            Ok(move |_: Context, canvas: &mut Canvas| canvas.paint(strokes.clone()))
        });
        let picture = open(&picture.unwrap().image_file(&ImageOptions::png()).unwrap());
        let picture = picture.to_rgba8();
        let holes = picture.pixels().filter(|pixel| pixel.0[3] < 255).count();
        assert_eq!(holes, 0, "{:?}", mark);
    }
}

/// Paints each style with and without its letters, which are the last path, and compares them with
/// everything behind them.
#[test]
fn titles_of_styles_have_contrast() {
    let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
    let font = Font::from_bytes(&font[..]).unwrap();
    let photos = |name: &str| match name {
        "night" => Image::from_bytes(&include_bytes!("../../examples/photos/night.jpg")[..]),
        _ => Image::from_bytes(&include_bytes!("../../examples/photos/door.jpg")[..]),
    };
    let options = RecipeOptions {
        size: (600., 315.),
        photos: &photos,
        ..RecipeOptions::default()
    };
    for style in [
        "rings", "field", "strokes", "blocks", "layers", "print", "network",
    ] {
        for lines in [
            "colors: color\ncolor: \"#808080\"",
            "photo: night",
            "photo: door\ncolors: soft\ntitle: Why every harbor counts its boats after a storm",
        ] {
            let recipe = format!("style: {}\n{}\nnote: By Jo", style, lines);
            let picture = styles::all(&font).paint(&recipe, &options).unwrap();
            let elements = picture.canvas().elements();
            let (letters, art) = elements.split_last().unwrap();
            let [all, art] = [elements, art]
                .map(|elements| pixels::paint(picture.world(), elements, 600, 315).unwrap());
            let mut colors = BTreeSet::new();
            for y in 0..315 {
                for x in 0..600 {
                    if all.pixel(x, y) != art.pixel(x, y) {
                        let near = |x: u32, y: u32| {
                            let pixel = art.pixel(x.min(599), y.min(314)).unwrap();
                            [pixel.red(), pixel.green(), pixel.blue()].map(u32::from)
                        };
                        colors.extend([near(x, y), near(x + 2, y), near(x, y + 2)]);
                        colors.extend([near(x.saturating_sub(2), y), near(x, y.saturating_sub(2))]);
                    }
                }
            }
            let least = colors
                .into_iter()
                .fold(f32::MAX, |least, [red, green, blue]| {
                    let behind = hex(red << 16 | green << 8 | blue);
                    least.min(contrast(letters.color.color, behind))
                });
            assert!((4.5..=21.).contains(&least), "{}: {}", recipe, least);
        }
    }
}
