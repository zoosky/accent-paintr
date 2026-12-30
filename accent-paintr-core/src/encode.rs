//! Painted pixels as they are stored in files.

use palette::{
    encoding::{FromLinear, Srgb},
    stimulus::IntoStimulus,
};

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
