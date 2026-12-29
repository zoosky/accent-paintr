//! Image files.

use crate::{
    Center, Gpu, P2, Rect, Result, V2,
    gpu::Shader,
    render::encode_pixel,
    uniforms::{IntoUniformValue, UniformValue},
};
use half::f16;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, metadata::Orientation};
use palette::{
    LinSrgba,
    encoding::{IntoLinear, Srgb},
};
use rayon::prelude::*;
use std::{collections::HashMap, io::Cursor, path::Path, rc::Rc};

/// A pixel in linear light, multiplied with its opacity.
type Pixel = [f16; 4];

/// An image from a PNG or JPEG file. Clones share their memory.
///
/// The colors are read as sRGB, which most files use.
#[derive(Clone)]
pub struct Image(Rc<Content>);

struct Content {
    size: (u32, u32),
    /// From the top left.
    pixels: Vec<Pixel>,
    shader: Shader,
    /// The JPEG file without its metadata, if it shows the same as the pixels.
    jpeg: Option<Vec<u8>>,
}

impl Image {
    /// Reads an image file.
    pub fn load(gpu: &Gpu, file: impl AsRef<Path>) -> Result<Self> {
        let file = file.as_ref();
        std::fs::read(file)
            .map_err(anyhow::Error::from)
            .and_then(|content| Self::from_bytes(gpu, content))
            .map_err(|e| anyhow::anyhow!("could not load the image {}: {}", file.display(), e))
    }

    /// Uses the content of an image file, for example from `include_bytes!`.
    pub fn from_bytes(gpu: &Gpu, content: impl Into<Vec<u8>>) -> Result<Self> {
        let content = content.into();
        let reader = ImageReader::new(Cursor::new(&content)).with_guessed_format()?;
        let format = reader.format();
        let mut decoder = reader.into_decoder()?;
        // Cameras save how they were held.
        let orientation = decoder.orientation()?;
        let has_profile = decoder.icc_profile()?.is_some();
        let size = decoder.dimensions();
        let limit = gpu.largest_side();
        if size.0.max(size.1) > limit {
            anyhow::bail!(
                "it has {} by {} pixels, but this graphics card can only use {} by {}",
                size.0,
                size.1,
                limit,
                limit
            );
        }
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);
        let size = (image.width(), image.height());
        let pixels = decode(image);
        let shader = gpu.build_image(size, &smaller_versions(size, &pixels))?;
        let is_same = orientation == Orientation::NoTransforms && !has_profile;
        let jpeg = match format {
            Some(ImageFormat::Jpeg) if is_same => without_metadata(&content),
            _ => None,
        };
        Ok(Self(Rc::new(Content {
            size,
            pixels,
            shader,
            jpeg,
        })))
    }

    /// Returns the width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.0.size
    }

    /// Places the image in the middle of the rectangle, as large as possible, so that all of it can
    /// be seen.
    pub fn within(&self, rect: Rect) -> PlacedImage {
        self.place(rect, f32::min)
    }

    /// Places the image so that it covers the whole rectangle. A part of it can be outside.
    pub fn covering(&self, rect: Rect) -> PlacedImage {
        self.place(rect, f32::max)
    }

    /// Stretches the image to the size of the rectangle.
    pub fn stretched(&self, rect: Rect) -> PlacedImage {
        PlacedImage {
            image: self.clone(),
            rect,
        }
    }

    fn place(&self, rect: Rect, choose: fn(f32, f32) -> f32) -> PlacedImage {
        let (width, height) = (self.0.size.0 as f32, self.0.size.1 as f32);
        let scale = choose(rect.width / width, rect.height / height);
        let (width, height) = (width * scale, height * scale);
        self.stretched(Rect {
            bottom_left: rect.center() - V2::new(width, height) / 2.,
            width,
            height,
        })
    }

    pub(crate) fn is_same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Returns the image as a file for SVG, with its type. It has no metadata, because people publish
    /// these files, and photos can tell where they were taken.
    pub(crate) fn file(&self) -> Result<(&'static str, Vec<u8>)> {
        if let Some(jpeg) = &self.0.jpeg {
            return Ok(("image/jpeg", jpeg.clone()));
        }
        let pixels = self.0.pixels.par_iter();
        let bytes: Vec<u8> = pixels
            .flat_map_iter(|pixel| encode_pixel::<u8>(pixel.map(f16::to_f32)))
            .collect();
        let mut file = vec![];
        let mut encoder = png::Encoder::new(&mut file, self.0.size.0, self.0.size.1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&bytes)?;
        writer.finish()?;
        Ok(("image/png", file))
    }
}

/// An image at its place in the painting. Use it with `Canvas::set_image`.
#[derive(Clone)]
pub struct PlacedImage {
    pub image: Image,
    /// Where the whole image is.
    pub rect: Rect,
}

impl PlacedImage {
    /// Returns the color of the image at a point of the painting, or nothing outside of the image.
    pub fn color_at(&self, point: P2) -> Option<LinSrgba> {
        let (width, height) = self.image.size();
        let x = (point.x - self.rect.bottom_left.x) / self.rect.width;
        let y = 1. - (point.y - self.rect.bottom_left.y) / self.rect.height;
        if !((0. ..=1.).contains(&x) && (0. ..=1.).contains(&y)) {
            return None;
        }
        let index = |part: f32, count: u32| ((part * count as f32) as u32).min(count - 1) as usize;
        let place = index(y, height) * width as usize + index(x, width);
        let [red, green, blue, alpha] = self.image.0.pixels[place].map(f16::to_f32);
        let color = |value: f32| if alpha > 0. { value / alpha } else { 0. };
        Some(LinSrgba::new(color(red), color(green), color(blue), alpha))
    }

    pub(crate) fn problem(&self) -> Option<String> {
        let Rect {
            bottom_left,
            width,
            height,
        } = self.rect;
        let is_valid = [bottom_left.x, bottom_left.y, width, height]
            .into_iter()
            .all(f32::is_finite)
            && width > 0.
            && height > 0.;
        (!is_valid).then(|| format!("an image needs a width and height, but has {:?}", self.rect))
    }

    /// Returns the shader that paints the image. It works in pixels.
    pub(crate) fn shader(&self, scale: f32) -> Shader {
        let Rect {
            bottom_left,
            width,
            height,
        } = self.rect;
        let pair = |x: f32, y: f32| -> UniformValue { [x * scale, y * scale].into_uniform_value() };
        self.image.0.shader.with_values(HashMap::from([
            ("corner".to_string(), pair(bottom_left.x, bottom_left.y)),
            ("size".to_string(), pair(width, height)),
        ]))
    }
}

/// Returns a JPEG file with only what is needed to show it. Returns nothing if the file is unusual.
fn without_metadata(jpeg: &[u8]) -> Option<Vec<u8>> {
    let mut clean = jpeg
        .get(..2)
        .filter(|start| *start == [0xff, 0xd8])?
        .to_vec();
    let mut place = 2;
    loop {
        let marker = *jpeg.get(place + 1)?;
        if jpeg[place] != 0xff {
            return None;
        }
        // The end. Some cameras add more images behind it.
        if marker == 0xd9 {
            clean.extend([0xff, 0xd9]);
            return Some(clean);
        }
        // Bytes to fill space.
        if marker == 0xff {
            place += 1;
            continue;
        }
        let length = u16::from_be_bytes([*jpeg.get(place + 2)?, *jpeg.get(place + 3)?]);
        let mut end = place + 2 + usize::from(length);
        // The pixels follow after this part, up to the next marker.
        if marker == 0xda {
            while !matches!(jpeg.get(end..end + 2)?, [0xff, next] if !matches!(next, 0 | 0xd0..=0xd7))
            {
                end += 1;
            }
        }
        let part = jpeg.get(place..end)?;
        // Programs and cameras have the markers from e0 to ef, and comments fe. The one of Adobe
        // says how the colors are stored.
        let is_color = marker == 0xee && part.get(4..9) == Some(b"Adobe");
        if is_color || !matches!(marker, 0xe0..=0xef | 0xfe) {
            clean.extend(part);
        }
        place = end;
    }
}

fn decode(image: DynamicImage) -> Vec<Pixel> {
    let encoded = image.into_rgba16().into_raw();
    encoded
        .par_chunks_exact(4)
        .map(|pixel| {
            let part = |i: usize| f32::from(pixel[i]) / f32::from(u16::MAX);
            let alpha = part(3);
            let color = |i: usize| -> f32 {
                let linear: f32 = Srgb::into_linear(part(i));
                linear * alpha
            };
            [color(0), color(1), color(2), alpha].map(f16::from_f32)
        })
        .collect()
}

/// Returns the image and versions of it with half the size each, down to one pixel. Without them, an
/// image that is painted much smaller would show only some of its pixels.
fn smaller_versions(size: (u32, u32), pixels: &[Pixel]) -> Vec<Vec<Pixel>> {
    let mut versions = vec![pixels.to_vec()];
    let (mut width, mut height) = (size.0 as usize, size.1 as usize);
    while width > 1 || height > 1 {
        let large = &versions[versions.len() - 1];
        let small = ((width / 2).max(1), (height / 2).max(1));
        // The pixels of the large version that belong to one of the small version. With an odd
        // size, these are up to three.
        let range = |i: usize, small: usize, large: usize| {
            i * large / small..((i + 1) * large).div_ceil(small)
        };
        let next = (0..small.0 * small.1)
            .into_par_iter()
            .map(|i| {
                let rows = range(i / small.0, small.1, height);
                let columns = range(i % small.0, small.0, width);
                let count = (rows.len() * columns.len()) as f32;
                let mut sum = [0.; 4];
                for y in rows {
                    for pixel in &large[y * width + columns.start..y * width + columns.end] {
                        for (sum, value) in sum.iter_mut().zip(pixel) {
                            *sum += value.to_f32();
                        }
                    }
                }
                sum.map(|sum: f32| f16::from_f32(sum / count))
            })
            .collect();
        versions.push(next);
        (width, height) = small;
    }
    versions
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn jpeg_files_lose_their_metadata() {
        let image = image::RgbImage::from_fn(40, 30, |x, y| image::Rgb([x as u8 * 6, y as u8, 90]));
        let mut file = vec![];
        let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut file);
        let secret = b"Exif: 47.37 N, 8.54 E";
        image::ImageEncoder::set_exif_metadata(&mut encoder, secret.to_vec()).unwrap();
        encoder.encode_image(&image).unwrap();
        file.extend(b"another image");
        let has = |file: &[u8], text: &[u8]| file.windows(text.len()).any(|part| part == text);
        assert!(has(&file, secret));

        let clean = without_metadata(&file).unwrap();
        assert!(!has(&clean, secret) && !has(&clean, b"another"));
        let open = |file: &[u8]| image::load_from_memory(file).unwrap();
        assert_eq!(open(&clean), open(&file));
        // A file that was cut off.
        assert_eq!(without_metadata(&file[..file.len() / 2]), None);
        assert_eq!(without_metadata(b""), None);
    }

    #[test]
    fn smaller_versions_have_the_mean_color() {
        let pixel = |value: f32| [f16::from_f32(value); 4];
        let pixels: Vec<_> = (0..15).map(|i| pixel(i as f32)).collect();
        let versions = smaller_versions((5, 3), &pixels);
        let sizes: Vec<_> = versions.iter().map(Vec::len).collect();
        assert_eq!(sizes, [15, 2, 1]);
        assert_eq!(versions[1], [pixel(6.), pixel(8.)]);
        assert_eq!(versions[2], [pixel(7.)]);
    }
}
