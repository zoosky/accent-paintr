//! Values for the shaders that paint gradients and images. The shaders work in pixels.

use crate::uniforms::{IntoUniformValue, UniformValue};
use accent_paintr_core::{P2, element::GradientShape, gradient::Gradient, picture::PlacedImage};
use half::f16;
use rayon::prelude::*;
use std::collections::HashMap;

/// A pixel in linear light, multiplied with its opacity.
pub type Pixel = [f16; 4];

/// The values of a shader, by name.
pub type Values = HashMap<String, UniformValue>;

/// Returns the values for `gradient.frag`.
pub fn gradient_values(gradient: &Gradient, scale: f32) -> Values {
    let (start, end, radius) = match gradient.shape() {
        GradientShape::Linear { from, to } => (from, to, 0.),
        GradientShape::Radial { center, radius } => (center, center, radius),
    };
    let mut places = [[0_f32; 4]; 4];
    let mut colors = [[[0_f32; 4]; 4]; 4];
    let mut count = 0_i32;
    for (i, (place, color)) in (0..Gradient::MAX_COLORS).zip(gradient.premultiplied_colors()) {
        places[i / 4][i % 4] = place;
        colors[i / 4][i % 4] = color;
        count += 1;
    }
    let point = |p: P2| (p * scale).to_array().into_uniform_value();
    let mut values = HashMap::from([
        ("start".to_string(), point(start)),
        ("end".to_string(), point(end)),
        ("radius".to_string(), (radius * scale).into_uniform_value()),
        ("count".to_string(), count.into_uniform_value()),
        ("places".to_string(), places.into_uniform_value()),
    ]);
    for (i, colors) in colors.iter().enumerate() {
        values.insert(format!("colors_{}", i), colors.into_uniform_value());
    }
    values
}

/// Returns the values for `image.wgsl`.
pub fn image_values(image: &PlacedImage, scale: f32) -> Values {
    let rect = image.rect;
    let pair = |x: f32, y: f32| -> UniformValue { [x * scale, y * scale].into_uniform_value() };
    HashMap::from([
        (
            "corner".to_string(),
            pair(rect.bottom_left.x, rect.bottom_left.y),
        ),
        ("size".to_string(), pair(rect.width, rect.height)),
    ])
}

/// Returns the image and versions of it with half the size each, down to one pixel. Without them, an
/// image that is painted much smaller would show only some of its pixels.
pub fn smaller_versions(size: (u32, u32), pixels: &[Pixel]) -> Vec<Vec<Pixel>> {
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
