//! Image files.

use crate::{
    Center, P2, Rect, Result, V2,
    encode::{encode_pixel, shrink},
    look::{Look, main_colors},
};
use half::f16;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, metadata::Orientation};
use palette::{
    LinSrgb, LinSrgba,
    encoding::{IntoLinear, Srgb},
};
use rayon::prelude::*;
use std::{any::Any, cell::RefCell, io::Cursor, path::Path, rc::Rc};

/// A pixel in linear light, multiplied with its opacity.
pub(crate) type Pixel = [f16; 4];

/// An image from a PNG or JPEG file. Clones share their memory.
///
/// The colors are read as sRGB, which most files use.
#[derive(Clone)]
pub struct Image {
    content: Rc<Content>,
    /// The address of the image for web pages.
    link: Option<Rc<str>>,
}

struct Content {
    size: (u32, u32),
    /// From the top left. Empty for images that are only a link.
    pixels: Vec<Pixel>,
    /// What the last painter has prepared, and its number.
    prepared: RefCell<Option<(u64, Rc<dyn Any>)>>,
    /// The JPEG file without its metadata, if it shows the same as the pixels.
    jpeg: Option<Rc<Vec<u8>>>,
    /// What the image was before it got a look.
    original: Option<(Rc<Content>, Look)>,
}

impl Image {
    /// Reads an image file.
    pub fn load(file: impl AsRef<Path>) -> Result<Self> {
        let file = file.as_ref();
        std::fs::read(file)
            .map_err(anyhow::Error::from)
            .and_then(Self::from_bytes)
            .map_err(|e| anyhow::anyhow!("could not load the image {}: {}", file.display(), e))
    }

    /// Uses the content of an image file, for example from `include_bytes!`.
    pub fn from_bytes(content: impl Into<Vec<u8>>) -> Result<Self> {
        let content = content.into();
        let reader = ImageReader::new(Cursor::new(&content)).with_guessed_format()?;
        let format = reader.format();
        let mut decoder = reader.into_decoder()?;
        // Cameras save how they were held.
        let orientation = decoder.orientation()?;
        let has_profile = decoder.icc_profile()?.is_some();
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);
        let size = (image.width(), image.height());
        let pixels = decode(image);
        let is_same = orientation == Orientation::NoTransforms && !has_profile;
        let jpeg = match format {
            Some(ImageFormat::Jpeg) if is_same => without_metadata(&content),
            _ => None,
        };
        Ok(Self::new(Content {
            size,
            pixels,
            prepared: RefCell::default(),
            jpeg: jpeg.map(Rc::new),
            original: None,
        }))
    }

    /// Returns an image that only a web page can show, with its address there and its size in pixels.
    /// Nothing reads the file, so it has no colors, and only `Picture::svg` can use it.
    pub fn linked(address: impl Into<String>, size: (u32, u32)) -> Result<Self> {
        if size.0 == 0 || size.1 == 0 {
            anyhow::bail!("a linked image has {} by {} pixels", size.0, size.1);
        }
        let content = Content {
            size,
            pixels: vec![],
            prepared: RefCell::default(),
            jpeg: None,
            original: None,
        };
        Ok(Self::new(content).with_link(address))
    }

    fn new(content: Content) -> Self {
        Self {
            content: Rc::new(content),
            link: None,
        }
    }

    /// Sets the address of the image for web pages. `Picture::svg` writes it instead of the image,
    /// which makes the SVG much smaller.
    pub fn with_link(self, address: impl Into<String>) -> Self {
        Self {
            link: Some(address.into().into()),
            ..self
        }
    }

    /// Returns an image with a color for each pixel, from the bottom left.
    pub(crate) fn painted(size: (u32, u32), color: impl Fn(u32, u32) -> LinSrgb) -> Self {
        let (width, height) = size;
        let rows = (0..height).rev();
        let pixels = rows.flat_map(|y| (0..width).map(move |x| (x, y)));
        Self::new(Content {
            size,
            pixels: pixels
                .map(|(x, y)| {
                    let color = color(x, y);
                    [color.red, color.green, color.blue, 1.].map(f16::from_f32)
                })
                .collect(),
            prepared: RefCell::default(),
            jpeg: None,
            original: None,
        })
    }

    /// Returns the image with other colors. A look on an image that has one already comes on top of it.
    pub fn with_look(&self, look: Look) -> Self {
        let content = &self.content;
        let pixels = content.pixels.par_iter();
        let original = match &content.original {
            Some((original, first)) => (original.clone(), first.then(look)),
            // The JPEG file is enough, and much smaller than the pixels.
            None if content.jpeg.is_some() => {
                let file = Content {
                    size: content.size,
                    pixels: vec![],
                    prepared: RefCell::default(),
                    jpeg: content.jpeg.clone(),
                    original: None,
                };
                (Rc::new(file), look)
            }
            None => (content.clone(), look),
        };
        let new = Self::new(Content {
            size: content.size,
            pixels: pixels.map(|pixel| look.apply(*pixel)).collect(),
            prepared: RefCell::default(),
            jpeg: None,
            original: Some(original),
        });
        Self {
            link: self.link.clone(),
            ..new
        }
    }

    /// Returns the least and the largest value of each channel, if nobody knows the pixels.
    pub(crate) fn limits(&self) -> [LinSrgb; 2] {
        match &self.content.original {
            Some((_, look)) => look.limits(),
            None => [LinSrgb::new(0., 0., 0.), LinSrgb::new(1., 1., 1.)],
        }
    }

    /// Whether there is no file. An original can also be without pixels, but it has its JPEG file.
    pub(crate) fn is_only_link(&self) -> bool {
        self.content.pixels.is_empty() && self.content.jpeg.is_none()
    }

    /// Returns the image without its look, and the look. That image can be without pixels.
    pub(crate) fn original(&self) -> (Self, Option<Look>) {
        match &self.content.original {
            Some((content, look)) => {
                let image = Self {
                    content: content.clone(),
                    link: self.link.clone(),
                };
                (image, Some(*look))
            }
            None => (self.clone(), None),
        }
    }

    /// Returns up to this many colors that are frequent in the image and different from each other.
    /// The most frequent one is the first. An image with few colors returns fewer.
    pub fn colors(&self, count: usize) -> Result<Vec<LinSrgb>> {
        self.check_pixels()?;
        main_colors(&self.content.pixels, count)
    }

    /// Returns the image with this size, which is not larger than its own.
    pub(crate) fn shrunken(&self, size: (u32, u32)) -> Self {
        if size == self.size() || self.content.pixels.is_empty() {
            return self.clone();
        }
        Self::new(Content {
            size,
            pixels: shrink(self.size(), self.pixels(), size),
            prepared: RefCell::default(),
            jpeg: None,
            original: None,
        })
    }

    /// Whether no pixel is transparent.
    pub(crate) fn is_opaque(&self) -> bool {
        let pixels = &self.content.pixels;
        !pixels.is_empty() && pixels.iter().all(|[.., alpha]| alpha.to_f32() >= 1.)
    }

    pub(crate) fn link(&self) -> Option<&str> {
        self.link.as_deref()
    }

    /// Returns an error if the image is only a link.
    pub fn check_pixels(&self) -> Result<()> {
        match (self.content.pixels.is_empty(), &self.link) {
            (true, Some(link)) => anyhow::bail!(
                "the image {} is only a link, which works in the SVG for a web page",
                link
            ),
            _ => Ok(()),
        }
    }

    /// Returns the width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.content.size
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
        let (width, height) = (self.content.size.0 as f32, self.content.size.1 as f32);
        let scale = choose(rect.width / width, rect.height / height);
        let (width, height) = (width * scale, height * scale);
        self.stretched(Rect {
            bottom_left: rect.center() - V2::new(width, height) / 2.,
            width,
            height,
        })
    }

    /// Returns the pixels in linear light, multiplied with their opacity, from the top left.
    pub fn pixels(&self) -> &[[f16; 4]] {
        &self.content.pixels
    }

    /// Returns what a painter needs to paint the image, such as a texture on the graphics card. The
    /// function runs only if the last call had another painter. The result is kept with the image.
    pub fn prepare<T: Any>(
        &self,
        painter: u64,
        f: impl FnOnce(&Self) -> Result<T>,
    ) -> Result<Rc<T>> {
        let known = match &*self.content.prepared.borrow() {
            Some((last, prepared)) if *last == painter => prepared.clone().downcast().ok(),
            _ => None,
        };
        if let Some(prepared) = known {
            return Ok(prepared);
        }
        let new = Rc::new(f(self)?);
        *self.content.prepared.borrow_mut() = Some((painter, new.clone()));
        Ok(new)
    }

    /// Whether both have the same pixels. Their links can differ.
    pub(crate) fn is_same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.content, &other.content)
    }

    /// Whether both are stored as the same file.
    pub(crate) fn is_same_file(&self, other: &Self) -> bool {
        let is_same_jpeg = match (&self.content.jpeg, &other.content.jpeg) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        self.is_same(other) || is_same_jpeg
    }

    /// Returns the image as a file for SVG, with its type. It has no metadata, because people publish
    /// these files, and photos can tell where they were taken.
    pub(crate) fn file(&self) -> Result<(&'static str, Vec<u8>)> {
        // The original of a photo with a look can have only this file, and no pixels.
        if let Some(jpeg) = &self.content.jpeg {
            return Ok(("image/jpeg", jpeg.to_vec()));
        }
        self.check_pixels()?;
        let pixels = self.content.pixels.par_iter();
        let bytes: Vec<u8> = pixels
            .flat_map_iter(|pixel| encode_pixel::<u8>(pixel.map(f16::to_f32)))
            .collect();
        let mut file = vec![];
        let mut encoder = png::Encoder::new(&mut file, self.content.size.0, self.content.size.1);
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
    /// Returns the color of the image at a point of the painting, or nothing outside of the image. An
    /// image that is only a link has no colors.
    pub fn color_at(&self, point: P2) -> Option<LinSrgba> {
        let (width, height) = self.image.size();
        let x = (point.x - self.rect.bottom_left.x) / self.rect.width;
        let y = 1. - (point.y - self.rect.bottom_left.y) / self.rect.height;
        if self.image.pixels().is_empty() || !((0. ..=1.).contains(&x) && (0. ..=1.).contains(&y)) {
            return None;
        }
        let index = |part: f32, count: u32| ((part * count as f32) as u32).min(count - 1) as usize;
        let place = index(y, height) * width as usize + index(x, width);
        let [red, green, blue, alpha] = self.image.content.pixels[place].map(f16::to_f32);
        let color = |value: f32| if alpha > 0. { value / alpha } else { 0. };
        Some(LinSrgba::new(color(red), color(green), color(blue), alpha))
    }

    /// Returns the image with at most about this many pixels per unit of the world.
    pub(crate) fn shrunken(&self, scale: f32) -> Self {
        let (width, height) = self.image.size();
        let shrink = |side: u32, shown: f32| ((shown * scale).ceil().max(1.) as u32).min(side);
        Self {
            image: self.image.shrunken((
                shrink(width, self.rect.width),
                shrink(height, self.rect.height),
            )),
            rect: self.rect,
        }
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
}
