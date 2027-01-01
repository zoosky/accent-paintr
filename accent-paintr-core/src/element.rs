//! What a canvas collects. Programs that turn a canvas into a picture need this, paintings do not.

use crate::{
    P2,
    canvas::{BlendMode, LineCorners, LineEnds},
    gradient::Gradient,
    picture::PlacedImage,
};
pub use lyon_path::FillRule;
use lyon_path::Path;
use palette::LinSrgba;
use std::{any::Any, rc::Rc};

/// A path and how it is painted. Its numbers are those of the painting, multiplied with the scale of
/// the canvas.
#[derive(Clone)]
pub struct Element {
    pub path: Path,
    pub color: LinSrgba,
    pub raster_method: Method,
    /// Used instead of the color, if the program knows it and the brush is `Brush::Color`.
    pub shader: Option<CustomShader>,
    pub brush: Brush,
    pub blend: BlendMode,
    pub clip: Option<Rc<Clip>>,
}

impl Element {
    /// Whether it looks different without its shader.
    pub fn has_shader(&self) -> bool {
        self.shader.is_some() && matches!(self.brush, Brush::Color)
    }
}

/// A shader that belongs to another program, such as the desktop tool. Only that program knows what
/// is in it. Everywhere else, the paths get their plain color.
#[derive(Clone)]
pub struct CustomShader(Rc<dyn Any>);

impl CustomShader {
    pub fn new(shader: impl Any) -> Self {
        Self(Rc::new(shader))
    }

    /// Returns the shader if it has this type.
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

/// What an element is painted with. Each call of `Canvas::set_gradient` and `Canvas::set_image` makes
/// a new one, which its elements share.
#[derive(Clone)]
pub enum Brush {
    /// The color, or a custom shader.
    Color,
    Gradient(Rc<Gradient>),
    Image(Rc<PlacedImage>),
}

/// The method by which the rasterizer will rasterize the vector path.
#[derive(Debug, Clone, Copy)]
pub enum Method {
    /// In fill method, the rasterizer will treat all the area inside the path as part of the
    /// raster area. In this method, paths are automatically closed by assuming an edge from the
    /// last to the first vertex.
    Fill(FillRule),
    /// In stroke method, the rasterizer will treat the area immediately adjacent the path within
    /// the given width as part of the rastered area. In this method, paths are left open
    /// and no edge between the last and first vertex is assumed.
    Stroke(Line),
}

/// How a path is stroked.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub width: f32,
    pub ends: LineEnds,
    pub corners: LineCorners,
}

impl Line {
    /// The longest pointed corner of a line, in line widths. Corners under about 29 degrees would be
    /// longer. They are cut off one line width from the corner, as in lyon_tessellation 0.15.
    pub const MITER_LIMIT: f32 = 2.;
}

/// The shape of a gradient.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum GradientShape {
    Linear { from: P2, to: P2 },
    Radial { center: P2, radius: f32 },
}

/// A shape that paint is limited to.
pub struct Clip {
    pub outer: Option<Rc<Clip>>,
    /// How many clips there are, with this one and the outer ones.
    pub level: u32,
    pub shapes: Vec<Element>,
}

impl Clip {
    /// The desktop tool counts clips with 8 bits, and blend modes need one more than there are clips.
    pub const MAX_LEVEL: u32 = 254;

    /// Returns the outer clips and this one, from the outermost.
    pub fn chain(clip: Option<&Rc<Self>>) -> Vec<Rc<Self>> {
        let mut chain: Vec<_> =
            std::iter::successors(clip.cloned(), |clip| clip.outer.clone()).collect();
        chain.reverse();
        chain
    }
}

/// Returns how many clips at the start are the same.
pub fn count_same<'a>(
    a: impl IntoIterator<Item = &'a Rc<Clip>>,
    b: impl IntoIterator<Item = &'a Rc<Clip>>,
) -> usize {
    a.into_iter()
        .zip(b)
        .take_while(|(a, b)| Rc::ptr_eq(a, b))
        .count()
}
