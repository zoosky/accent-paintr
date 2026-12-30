//! Pictures made of pixels, painted with the processor.
//!
//! They look like the SVG for a web page in a browser. Browsers mix half transparent colors in sRGB,
//! and the graphics card mixes them as light, so those are a little different in the desktop tool.

use crate::{Picture, Result, World, element::Element, encode::add_text, svg::Svg};
use image::{ExtendedColorType, codecs::jpeg::JpegEncoder};
use png::{BitDepth, ColorType, Encoder, SrgbRenderingIntent};
use resvg::{
    tiny_skia::{Pixmap, PremultipliedColorU8, Transform},
    usvg::Tree,
};

/// `resvg` reads at most a million nodes at once, and needs a lot of memory for many paths. Each node
/// has more than ten bytes, so this is far from the limit.
const PART_SIZE: usize = 2_000_000;

/// The kind of file for `Picture::image_file`.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ImageKind {
    /// Small files, best for photos. There is white where nothing is painted.
    Jpeg {
        /// From 1 to 100.
        quality: u8,
    },
    /// Keeps each pixel, and is transparent where nothing is painted.
    Png,
}

/// How a picture becomes an image file, for `Picture::image_file`.
#[derive(Debug, Clone)]
pub struct ImageOptions {
    pub kind: ImageKind,
    /// Names and values to store in the file, next to the seed and the size of the world. The names
    /// need letters that are also in Latin-1.
    pub texts: Vec<(String, String)>,
    /// The most pixels that the picture can have. Each needs about 8 bytes of memory while painting,
    /// and more with clips and blend modes.
    pub limit: u32,
}

impl ImageOptions {
    /// A JPEG file with a quality of 85.
    pub fn jpeg() -> Self {
        Self::new(ImageKind::Jpeg { quality: 85 })
    }

    pub fn png() -> Self {
        Self::new(ImageKind::Png)
    }

    fn new(kind: ImageKind) -> Self {
        Self {
            kind,
            texts: vec![],
            limit: 4096 * 4096,
        }
    }
}

/// Returns the content of an image file.
pub(crate) fn file(picture: &Picture, options: &ImageOptions) -> Result<Vec<u8>> {
    let world = picture.world();
    let size = [world.width, world.height].map(|side| (side * world.scale) as u32);
    let count = u64::from(size[0]) * u64::from(size[1]);
    if count == 0 || count > options.limit.into() {
        anyhow::bail!(
            "the picture would have {} by {} pixels, but it needs at least one and at most {} in all",
            size[0],
            size[1],
            options.limit
        );
    }
    let pixels = paint(world, picture.canvas().elements(), size[0], size[1])?;

    let mut texts = picture.describe();
    texts.extend(options.texts.iter().cloned());
    match options.kind {
        ImageKind::Jpeg { quality } => encode_jpeg(&pixels, quality, &texts),
        ImageKind::Png => encode_png(&pixels, &texts),
    }
}

/// Paints what is on a canvas with this many pixels, whatever the scale of the world is. The canvas
/// needs the scale of the world. The colors are sRGB, multiplied with their opacity.
pub fn paint(world: &World, elements: &[Element], width: u32, height: u32) -> Result<Pixmap> {
    paint_parts(world, elements, (width, height), PART_SIZE)
}

/// Paints the elements in parts of about this many bytes of SVG, one above the other.
fn paint_parts(
    world: &World,
    mut elements: &[Element],
    (width, height): (u32, u32),
    part_size: usize,
) -> Result<Pixmap> {
    let mut pixels = new_pixels(width, height)?;
    let mut svg = Svg::for_pixels(world, f64::from(width) / f64::from(world.width));
    while !elements.is_empty() {
        let added = svg.add_part(elements, part_size)?;
        elements = &elements[added..];
        draw_on(&svg.file(&[])?, &mut pixels)?;
        svg.clear();
    }
    Ok(pixels)
}

fn new_pixels(width: u32, height: u32) -> Result<Pixmap> {
    Pixmap::new(width, height)
        .ok_or_else(|| anyhow::anyhow!("cannot paint {} by {} pixels", width, height))
}

/// Draws an SVG file of this crate. Its height and width are stretched to those of the pixels.
pub fn draw(svg: &str, width: u32, height: u32) -> Result<Pixmap> {
    let mut pixels = new_pixels(width, height)?;
    draw_on(svg, &mut pixels)?;
    Ok(pixels)
}

fn draw_on(svg: &str, pixels: &mut Pixmap) -> Result<()> {
    let (options, resolvers) = Default::default();
    let tree = Tree::from_str(svg, &options, &resolvers)?;
    let size = tree.size();
    let scale = Transform::from_scale(
        pixels.width() as f32 / size.width(),
        pixels.height() as f32 / size.height(),
    );
    resvg::render(&tree, scale, &mut pixels.as_mut());
    Ok(())
}

/// Returns the color of a pixel on white paper.
pub fn on_white(pixel: PremultipliedColorU8) -> [u8; 3] {
    // The colors are multiplied with their opacity.
    let rest = u8::MAX - pixel.alpha();
    [pixel.red(), pixel.green(), pixel.blue()].map(|color| color + rest)
}

fn encode_jpeg(pixels: &Pixmap, quality: u8, texts: &[(String, String)]) -> Result<Vec<u8>> {
    if !(1..=100).contains(&quality) {
        anyhow::bail!(
            "the quality of a JPEG file is from 1 to 100, but it is {}",
            quality
        );
    }
    let colors: Vec<u8> = pixels.pixels().iter().copied().flat_map(on_white).collect();
    let mut file = vec![];
    JpegEncoder::new_with_quality(&mut file, quality).encode(
        &colors,
        pixels.width(),
        pixels.height(),
        ExtendedColorType::Rgb8,
    )?;

    // Comments come after the first part, which has to be at the start.
    let start = 4 + usize::from(u16::from_be_bytes([file[4], file[5]]));
    let mut comments = vec![];
    for (name, text) in texts {
        let comment = format!("{}: {}", name, text);
        // The length counts itself.
        let length = u16::try_from(comment.len() + 2)
            .map_err(|_| anyhow::anyhow!("the text {} is too long for a JPEG file", name))?;
        comments.extend([0xff, 0xfe]);
        comments.extend(length.to_be_bytes());
        comments.extend(comment.into_bytes());
    }
    file.splice(start..start, comments);
    Ok(file)
}

fn encode_png(pixels: &Pixmap, texts: &[(String, String)]) -> Result<Vec<u8>> {
    let colors: Vec<u8> = pixels
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    let mut file = vec![];
    let mut encoder = Encoder::new(&mut file, pixels.width(), pixels.height());
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);
    for (name, text) in texts {
        add_text(&mut encoder, name, text)?;
    }
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&colors)?;
    writer.finish()?;
    Ok(file)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::prelude::*;

    /// A photo with a pattern, as a PNG file of 40 by 40 pixels.
    fn photo() -> Image {
        let mut file = std::io::Cursor::new(vec![]);
        image::RgbImage::from_fn(40, 40, |x, y| image::Rgb([x as u8 * 6, y as u8 * 6, 90]))
            .write_to(&mut file, image::ImageFormat::Png)
            .unwrap();
        Image::from_bytes(file.into_inner()).unwrap()
    }

    /// Circles above each other, with all brushes, blend modes and clips.
    fn circles() -> Picture {
        let photo = photo();
        Picture::paint(World::new(40., 40., 0), 0, |_, _| {
            Ok(move |ctx: Context, canvas: &mut Canvas| {
                let circle = |i: u32| {
                    let center = P2::new((i * 7 % 40) as f32, (i * 11 % 40) as f32);
                    Filled(Ellipse::circle(center, 6.))
                };
                canvas.set_image(&photo.within(ctx.world.rect()));
                (0..12).for_each(|i| canvas.paint(circle(i)));
                canvas.clip(Ellipse::circle(P2::new(20., 20.), 15.), |canvas| {
                    (12..24).for_each(|i| canvas.paint(circle(i)));
                });
                canvas.set_color(LinSrgb::new(0.1, 0.5, 0.2));
                canvas.set_blend_mode(BlendMode::Screen);
                (24..30).for_each(|i| canvas.paint(circle(i)));
                canvas.set_image(&photo.within(ctx.world.rect()));
                canvas.set_blend_mode(BlendMode::Multiply);
                (30..36).for_each(|i| canvas.paint(circle(i)));
            })
        })
        .unwrap()
    }

    fn paint_all(picture: &Picture, part_size: usize) -> Result<Pixmap> {
        let elements = picture.canvas().elements();
        paint_parts(picture.world(), elements, (80, 80), part_size)
    }

    fn largest_difference(a: &Pixmap, b: &Pixmap) -> u8 {
        let pairs = a.data().iter().zip(b.data());
        pairs.map(|(a, b)| a.abs_diff(*b)).max().unwrap()
    }

    #[test]
    fn parts_look_like_the_whole() {
        let picture = circles();
        let whole = paint_all(&picture, usize::MAX).unwrap();
        for size in [1, 1000] {
            let parts = paint_all(&picture, size).unwrap();
            assert!(largest_difference(&whole, &parts) <= 2, "{} bytes", size);
        }
    }

    /// The preview has the size of its window.
    #[test]
    fn any_size_shows_the_whole_picture() {
        let paint_circle = |scale: f32| {
            let world = World {
                scale,
                ..World::new(40., 40., 0)
            };
            let picture = Picture::paint(world, 0, |_, _| {
                Ok(|_: Context, canvas: &mut Canvas| {
                    canvas.set_color_alpha(LinSrgb::new(1., 1., 1.), 0.5);
                    canvas.paint(Filled(Ellipse::circle(P2::new(10., 30.), 8.)));
                })
            });
            let picture = picture.unwrap();
            paint(&world, picture.canvas().elements(), 60, 60).unwrap()
        };
        let pixels = paint_circle(1.);
        assert!(largest_difference(&pixels, &paint_circle(5.)) <= 2);
        // Half transparent white on black and on white paper, mixed as in a browser.
        let pixel = pixels.pixel(15, 15).unwrap();
        assert!(pixel.red().abs_diff(128) <= 1, "{:?}", pixel);
        assert_eq!(on_white(pixel), [255; 3]);
        assert_eq!(on_white(pixels.pixel(50, 50).unwrap()), [255; 3]);
    }

    /// The desktop tool saves such a file, and `tests/render.rs` compares it with the graphics card.
    #[test]
    fn joined_paths_look_like_those_of_a_file() {
        let picture = circles();
        let mut file = Svg::new(picture.world(), None);
        file.add(picture.canvas().elements()).unwrap();
        let file = draw(&file.file(&[]).unwrap(), 40, 40).unwrap();
        let mut joined = Svg::for_pixels(picture.world(), 1.);
        joined.add(picture.canvas().elements()).unwrap();
        let joined = joined.file(&[]).unwrap();
        assert_eq!(joined.matches("<rect ").count(), 2);
        let joined = draw(&joined, 40, 40).unwrap();
        assert!(largest_difference(&file, &joined) <= 3);
    }
}
