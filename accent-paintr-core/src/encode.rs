//! Painted pixels as they are stored in files.

use crate::Result;
use half::f16;
use palette::{
    encoding::{FromLinear, Srgb},
    stimulus::IntoStimulus,
};
use rayon::prelude::*;
use std::io::Write;

/// Converts a painted pixel to sRGB, with the bits per channel of the type `T`.
///
/// Blending leaves colors multiplied by their opacity, while PNG stores them without it. Opacity is
/// not a color, so it stays linear. Shaders can produce NaN, which becomes 0.
pub fn encode_pixel<T>([red, green, blue, alpha]: [f32; 4]) -> [T; 4]
where
    f32: IntoStimulus<T>,
{
    let limit = |v: f32| if v.is_nan() { 0. } else { v.clamp(0., 1.) };
    let alpha = limit(alpha);
    let encode = |channel: f32| -> T {
        let color = if alpha == 0. { 0. } else { channel / alpha };
        let encoded: f32 = Srgb::from_linear(limit(color));
        encoded.into_stimulus()
    };
    [
        encode(red),
        encode(green),
        encode(blue),
        alpha.into_stimulus(),
    ]
}

/// Returns an image with half the width and height, with the mean color of the pixels. Sides of one
/// pixel stay as they are.
pub fn half_size(size: (u32, u32), large: &[[f16; 4]]) -> ((u32, u32), Vec<[f16; 4]>) {
    let small = ((size.0 / 2).max(1), (size.1 / 2).max(1));
    (small, shrink(size, large, small))
}

/// Returns a smaller version of an image, with the mean color of the pixels.
pub fn shrink(size: (u32, u32), large: &[[f16; 4]], small: (u32, u32)) -> Vec<[f16; 4]> {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let small = (small.0 as usize, small.1 as usize);
    // The pixels of the large version that belong to one of the small version. If the sizes do not
    // match, neighbors share some.
    let range =
        |i: usize, small: usize, large: usize| i * large / small..((i + 1) * large).div_ceil(small);
    (0..small.0 * small.1)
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
        .collect()
}

/// Adds a text to a PNG file. The simple kind of text cannot have all letters.
pub fn add_text<W: Write>(encoder: &mut png::Encoder<W>, name: &str, text: &str) -> Result<()> {
    if text.chars().all(|letter| letter <= '\u{ff}') {
        encoder.add_text_chunk(name.to_string(), text.to_string())?;
    } else {
        encoder.add_itxt_chunk(name.to_string(), text.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn colors_are_saved_without_their_opacity() {
        assert_eq!(
            encode_pixel::<u8>([0.5, 0.5, 0.5, 0.5]),
            [255, 255, 255, 128]
        );
        assert_eq!(encode_pixel::<u8>([1., 0., 0., 1.]), [255, 0, 0, 255]);
        assert_eq!(encode_pixel::<u8>([0., 0., 0., 0.]), [0, 0, 0, 0]);
    }

    #[test]
    fn invalid_colors_from_shaders_are_saved() {
        let (nan, inf) = (f32::NAN, f32::INFINITY);
        assert_eq!(encode_pixel::<u8>([nan, 1., inf, 1.]), [0, 255, 255, 255]);
        assert_eq!(encode_pixel::<u8>([1., 1., 1., nan]), [0, 0, 0, 0]);
        assert_eq!(encode_pixel::<u8>([nan, nan, nan, nan]), [0, 0, 0, 0]);
    }
}
