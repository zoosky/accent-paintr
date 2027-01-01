#![cfg_attr(feature = "ci", deny(warnings))]

//! The part of accent-paintr that describes pictures. It needs no window and no graphics card, so it
//! also works in other programs, such as plugins in WebAssembly.
//!
//! [`Picture`] paints a frame. Paintings for a person who looks at them belong to the crate
//! `accent-paintr`, which has a preview, a command line and shaders, and exports everything in here.
//!
//! A painting without custom shaders works with both crates. Give this one the name of the other, so
//! that the derives and `use accent_paintr::prelude::*` work without a change:
//!
//! ```toml
//! [dependencies]
//! accent-paintr = { package = "accent-paintr-core", git = "https://github.com/zoosky/accent-paintr" }
//! ```

// The derive macros name the crate like this.
extern crate self as accent_paintr;

mod frame;
mod noise_traits;
mod world;

pub mod attributes;
pub mod canvas;
pub mod element;
pub mod encode;
pub mod forms;
pub mod gradient;
pub mod look;
pub mod paint;
pub mod parameters;
pub mod path;
pub mod picture;
#[cfg(feature = "pixels")]
pub mod pixels;
pub mod place;
pub mod recipe;
#[cfg(feature = "scripts")]
pub mod script;
pub mod strokes;
pub mod styles;
pub mod svg;
pub mod text;
pub mod title;
pub mod transforms;

/// Colors with hue, saturation and value, in linear light like everything that is painted.
///
/// The types of palette use sRGB if nothing else is given, and cannot be painted directly.
mod colors {
    use palette::encoding::{Linear, Srgb};

    pub type Hsv<S = Linear<Srgb>, T = f32> = palette::Hsv<S, T>;
    pub type Hsva<S = Linear<Srgb>, T = f32> = palette::Hsva<S, T>;
    pub type Hsl<S = Linear<Srgb>, T = f32> = palette::Hsl<S, T>;
    pub type Hsla<S = Linear<Srgb>, T = f32> = palette::Hsla<S, T>;
    pub type Hwb<S = Linear<Srgb>, T = f32> = palette::Hwb<S, T>;
    pub type Hwba<S = Linear<Srgb>, T = f32> = palette::Hwba<S, T>;
}

/// Everything needed for painting.
pub mod prelude {
    #[cfg(feature = "pixels")]
    pub use super::pixels::{ImageKind, ImageOptions};
    pub use super::{
        Angle, Context, P2, P3, Picture, Result, S2, SvgOptions, V2, V3, World,
        attributes::*,
        canvas::*,
        forms::*,
        gradient::*,
        look::Look,
        paint::*,
        parameters::{Choice, Parameters, Photo, hex},
        path::*,
        picture::*,
        place::*,
        recipe::{Paintings, RecipeError, RecipeOptions},
        strokes::*,
        styles,
        text::*,
        title::*,
        transforms::*,
    };
    // palette has these names as well.
    pub use super::colors::{Hsl, Hsla, Hsv, Hsva, Hwb, Hwba};
    pub use super::noise_traits::*;
    pub use ::euclid;
    // palette has these two names as well.
    pub use noise::{self, Clamp, math, *};
    pub use rand_chacha::ChaCha20Rng;
    pub use rayon::{self, prelude::*};

    pub use palette::{self, *};
    pub use rand::{self, Rng, RngExt, SeedableRng};

    pub use std::f32::consts::PI;
}

pub use self::{
    frame::Picture,
    svg::SvgOptions,
    world::{Context, World},
};

use self::prelude::*;
use ::euclid::{Point3D, Size2D, UnknownUnit, Vector2D, Vector3D};

/// A two dimensional point.
pub type P2 = lyon_path::math::Point;

/// A three dimensional point.
pub type P3 = Point3D<f32, UnknownUnit>;

/// A two dimensional vector.
pub type V2 = Vector2D<f32, UnknownUnit>;

/// A three dimensional vector.
pub type V3 = Vector3D<f32, UnknownUnit>;

/// A two dimensional size.
pub type S2 = Size2D<f32, UnknownUnit>;

/// An angle.
pub type Angle = ::euclid::Angle<f32>;

/// A value or an error.
pub type Result<T> = std::result::Result<T, anyhow::Error>;

#[cfg(test)]
mod test {
    use super::prelude::*;

    /// If this fails after an update, seeds give other pictures than before.
    #[test]
    fn seeds_stay_valid() {
        let mut rng = ChaCha20Rng::seed_from_u64(7);
        assert_eq!(rng.random::<u32>(), 659178777);
        assert_eq!(rng.random_range(0.0..1_f32), 0.023335576);
        assert_eq!(rng.random_range(0..1000_usize), 836);
        assert_eq!(rng.random_range(0..1000_i32), 534);
        let coins: Vec<_> = (0..8).map(|_| rng.random_bool(0.5)).collect();
        assert_eq!(coins, [false, true, true, true, true, false, false, false]);
        let noise = Fbm::<Perlin>::new(7).noise(P2::new(0.31, 1.7));
        assert!((noise + 0.14372535).abs() < 1e-5, "{}", noise);
    }
}
