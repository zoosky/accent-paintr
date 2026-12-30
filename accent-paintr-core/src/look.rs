//! Looks, which change the colors of a photo.

use crate::Result;
use half::f16;
use palette::{
    LinSrgb,
    encoding::{FromLinear, IntoLinear, Srgb},
};
use std::fmt::Write;

/// How bright red, green and blue are for the eye.
const BRIGHTNESS: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// Changes the colors of an image, for example to those between two colors. Use it with
/// `Image::with_look`.
///
/// Each look has a strength from 0, which changes nothing, to 1.
///
/// It calculates with sRGB values, as programs for photos do. SVG files store it as a filter, so it
/// also works for an image that is only a link.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Look {
    /// For each new channel, how much it has of red, green, blue and 1. The new values are always
    /// between 0 and 1, so many looks can become one without a loss.
    rows: [[f32; 4]; 3],
}

impl Look {
    /// Shows dark parts in one color and bright parts in another one.
    pub fn duotone(dark: LinSrgb, bright: LinSrgb, strength: f32) -> Self {
        let (dark, bright) = (encode(dark), encode(bright));
        Self::mix(strength, |channel| {
            let range = bright[channel] - dark[channel];
            let [red, green, blue] = BRIGHTNESS.map(|part| part * range);
            [red, green, blue, dark[channel]]
        })
    }

    /// Takes the colors away.
    pub fn gray(strength: f32) -> Self {
        Self::duotone(LinSrgb::new(0., 0., 0.), LinSrgb::new(1., 1., 1.), strength)
    }

    /// Shows the image as if it was behind colored glass. White becomes the color, and black stays.
    pub fn tint(color: LinSrgb, strength: f32) -> Self {
        let color = encode(color);
        Self::mix(strength, |channel| {
            let mut row = [0.; 4];
            row[channel] = color[channel];
            row
        })
    }

    /// Covers the image with a color, for example to make it darker behind a title. With a strength of
    /// 1, only the color is left.
    pub fn shade(color: LinSrgb, strength: f32) -> Self {
        let color = encode(color);
        Self::mix(strength, |channel| [0., 0., 0., color[channel]])
    }

    /// Returns one look that does the same as both, first this one.
    pub fn then(self, next: Self) -> Self {
        let rows = next.rows.map(|row| {
            let mut new = [0., 0., 0., row[3]];
            for (part, old) in row.iter().zip(self.rows) {
                for (new, old) in new.iter_mut().zip(old) {
                    *new += part * old;
                }
            }
            new
        });
        Self { rows }
    }

    /// Mixes the rows with the original colors.
    fn mix(strength: f32, row: impl Fn(usize) -> [f32; 4]) -> Self {
        let strength = limit(strength);
        let rows = [0, 1, 2].map(|channel| {
            let mut row = row(channel).map(|part| part * strength);
            row[channel] += 1. - strength;
            row
        });
        Self { rows }
    }

    /// Returns the new color of a pixel in linear light, multiplied with its opacity.
    pub(crate) fn apply(&self, pixel: [f16; 4]) -> [f16; 4] {
        let [red, green, blue, alpha] = pixel.map(f16::to_f32);
        if alpha <= 0. {
            return pixel;
        }
        let old = encode(LinSrgb::new(red, green, blue) / alpha);
        let [red, green, blue] = self.rows.map(|row| {
            let new = row[0] * old[0] + row[1] * old[1] + row[2] * old[2] + row[3];
            let linear: f32 = Srgb::into_linear(new.clamp(0., 1.));
            f16::from_f32(linear * alpha)
        });
        [red, green, blue, pixel[3]]
    }

    /// Returns the least and the largest value that each channel can have, whatever the photo is.
    pub(crate) fn limits(&self) -> [LinSrgb; 2] {
        [f32::min, f32::max].map(|choose| {
            let [red, green, blue] = self.rows.map(|row| {
                let parts = row[..3].iter().map(|part| choose(*part, 0.));
                Srgb::into_linear(limit(parts.sum::<f32>() + row[3]))
            });
            LinSrgb::new(red, green, blue)
        })
    }

    /// Returns the content of an SVG filter that does the same.
    pub(crate) fn filter(&self) -> String {
        let mut values = String::new();
        for [red, green, blue, one] in self.rows {
            // The fourth one is for the opacity.
            let _ = write!(values, "{:.5} {:.5} {:.5} 0 {:.5} ", red, green, blue, one);
        }
        format!("<feColorMatrix values=\"{}0 0 0 1 0\"/>", values)
    }
}

/// Returns a number from 0 to 1. NaN becomes 0.
fn limit(value: f32) -> f32 {
    if value.is_nan() {
        0.
    } else {
        value.clamp(0., 1.)
    }
}

/// Returns the sRGB values of a color.
fn encode(color: LinSrgb) -> [f32; 3] {
    [color.red, color.green, color.blue].map(|value| Srgb::from_linear(limit(value)))
}

/// The most pixels to look at for the colors of an image.
const SAMPLES: usize = 1 << 16;

/// The square of the distance between two sRGB colors that look different enough.
const LEAST_DISTANCE: u64 = 24 * 24;

/// Returns up to this many colors that are frequent and different, the most frequent one first.
///
/// It counts with whole numbers, so that it finds the same colors on each computer.
pub(crate) fn main_colors(pixels: &[[f16; 4]], count: usize) -> Result<Vec<LinSrgb>> {
    #[derive(Copy, Clone, Default)]
    struct Group {
        count: u64,
        sum: [u64; 3],
    }

    // Colors with the same first 4 bits of each channel are in a group.
    let mut groups = vec![Group::default(); 1 << 12];
    let mut total = 0;
    // An odd step does not stay in the same columns of most images.
    let step = pixels.len().div_ceil(SAMPLES) | 1;
    for pixel in pixels.iter().step_by(step) {
        let [red, green, blue, alpha] = pixel.map(f16::to_f32);
        if alpha < 0.5 {
            continue;
        }
        let color = encode(LinSrgb::new(red, green, blue) / alpha);
        let color = color.map(|value| (value * 255.).round() as u64);
        let index = color.iter().fold(0, |index, value| index << 4 | value >> 4);
        let group = &mut groups[index as usize];
        group.count += 1;
        (0..3).for_each(|i| group.sum[i] += color[i]);
        total += 1;
    }
    if total == 0 {
        anyhow::bail!("the image is transparent, so it has no colors");
    }
    // Single pixels are often noise.
    let is_frequent = |group: &&Group| group.count * 500 >= total;
    let least = if groups.iter().any(|group| is_frequent(&group)) {
        total.div_ceil(500)
    } else {
        1
    };
    let groups: Vec<_> = groups
        .iter()
        .filter(|group| group.count >= least)
        .map(|group| (group.count, group.sum.map(|sum| sum / group.count)))
        .collect();

    let mut chosen: Vec<[u64; 3]> = vec![];
    while chosen.len() < count {
        let score = |(count, color): &(u64, [u64; 3])| {
            let distance = |other: &[u64; 3]| -> u64 {
                let parts = color.iter().zip(other);
                parts.map(|(a, b)| a.abs_diff(*b).pow(2)).sum()
            };
            match chosen.iter().map(distance).min() {
                Some(nearest) if nearest < LEAST_DISTANCE => 0,
                Some(nearest) => nearest * count.isqrt(),
                None => *count,
            }
        };
        // Of equal ones, it takes the last, so that is always the same one.
        match groups.iter().max_by_key(|group| score(group)) {
            Some(best) if score(best) > 0 => chosen.push(best.1),
            _ => break,
        }
    }
    let decode = |value: u64| -> f32 { Srgb::into_linear(value as f32 / 255.) };
    let colors = chosen.iter().map(|color| {
        let [red, green, blue] = color.map(decode);
        LinSrgb::new(red, green, blue)
    });
    Ok(colors.collect())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::hex;

    fn pixel(color: u32, alpha: f32) -> [f16; 4] {
        let color = hex(color) * alpha;
        [color.red, color.green, color.blue, alpha].map(f16::from_f32)
    }

    /// Returns the sRGB values of a color after the look.
    fn see(look: Look, color: u32) -> [u8; 3] {
        let [red, green, blue, _] = look.apply(pixel(color, 1.)).map(f16::to_f32);
        encode(LinSrgb::new(red, green, blue)).map(|value| (value * 255.).round() as u8)
    }

    #[test]
    fn looks_change_the_colors() {
        let (night, sand) = (hex(0x101848), hex(0xffd696));
        let duotone = Look::duotone(night, sand, 1.);
        assert_eq!(see(duotone, 0x000000), [0x10, 0x18, 0x48]);
        assert_eq!(see(duotone, 0xffffff), [0xff, 0xd6, 0x96]);
        assert_eq!(see(Look::gray(1.), 0xff0000), [54; 3]);
        assert_eq!(see(Look::gray(0.5), 0xff0000), [155, 27, 27]);
        assert_eq!(see(Look::tint(sand, 1.), 0xffffff), [0xff, 0xd6, 0x96]);
        assert_eq!(see(Look::tint(sand, 1.), 0x000000), [0; 3]);
        assert_eq!(see(Look::shade(night, 1.), 0x55aa11), [0x10, 0x18, 0x48]);
        assert_eq!(see(Look::shade(hex(0), 0.5), 0xc86432), [100, 50, 25]);
        for look in [duotone, Look::gray(1.), Look::tint(sand, 1.)] {
            assert_eq!(look.apply(pixel(0x55aa11, 0.))[3], f16::ZERO);
        }
        for strength in [0., -3., f32::NAN] {
            assert_eq!(
                see(Look::shade(sand, strength), 0x55aa11),
                [0x55, 0xaa, 0x11]
            );
        }
        assert_eq!(Look::gray(7.), Look::gray(1.));
    }

    #[test]
    fn looks_can_be_joined() {
        let first = Look::duotone(hex(0x101848), hex(0xffd696), 0.8);
        let second = Look::shade(hex(0x203010), 0.4).then(Look::tint(hex(0xeeffaa), 0.5));
        for color in [0x000000, 0xffffff, 0x3377cc, 0xee1100] {
            let steps = second.apply(first.apply(pixel(color, 0.6)));
            let joined = first.then(second).apply(pixel(color, 0.6));
            for (a, b) in steps.iter().zip(joined) {
                assert!((a.to_f32() - b.to_f32()).abs() < 0.002);
            }
        }
    }

    #[test]
    fn images_have_main_colors() {
        // Mostly blue, some orange, and one green pixel.
        let mut pixels = vec![pixel(0x204080, 1.); 6000];
        pixels.extend(vec![pixel(0xff7a3d, 1.); 3000]);
        pixels.extend([pixel(0x00ff00, 1.), pixel(0xffffff, 0.)]);
        let colors = main_colors(&pixels, 5).unwrap();
        let colors: Vec<_> = colors
            .iter()
            .map(|color| encode(*color).map(|value| (value * 255.).round() as u8))
            .collect();
        assert_eq!(colors, [[0x20, 0x40, 0x80], [0xff, 0x7a, 0x3d]]);
        // A soft gradient is one color, wherever its values are.
        let grays: Vec<_> = (0x7c..=0x83)
            .map(|gray| pixel(gray * 0x010101, 1.))
            .collect();
        assert_eq!(main_colors(&grays, 5).unwrap().len(), 1);
        assert_eq!(main_colors(&pixels, 1).unwrap().len(), 1);
        assert_eq!(main_colors(&pixels, 0).unwrap().len(), 0);
        assert!(main_colors(&[pixel(0xffffff, 0.)], 3).is_err());
    }
}
