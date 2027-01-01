//! A painting surface.

use crate::{
    Angle, Gradient, P2, PlacedImage, Result, V2,
    element::{Brush, Clip, CustomShader, Element, FillRule, Line, Method},
    paint::Paint,
    transforms::Rotate,
};
use euclid::approxeq::ApproxEq;
use lyon_path::{Path, builder::WithSvg, path::BuilderImpl};
use palette::{Alpha, LinSrgb, LinSrgba, convert::IntoColorUnclamped};
use std::{collections::HashMap, rc::Rc};

/// How the ends of lines look.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum LineEnds {
    /// The line stops exactly at its end.
    #[default]
    Flat,
    /// A half circle around the end.
    Round,
    /// Like `Flat`, but longer by half the width of the line.
    Square,
}

/// How the corners of lines look.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum LineCorners {
    /// Corners have a point. The points of very sharp corners are cut off.
    #[default]
    Pointed,
    Round,
    /// All corners are cut off.
    Cut,
}

/// How new paint is mixed with the paint below. Colors are mixed as light, with values from 0 to 1.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum BlendMode {
    /// The new paint covers what is below.
    #[default]
    Normal,
    /// Darker, like colored glass. White changes nothing.
    Multiply,
    /// Lighter, like the light of two projectors. Black changes nothing, and nothing gets lighter
    /// than white.
    Screen,
    /// The sum of both. Bright colors become white quickly.
    Add,
}

/// A painting surface.
pub struct Canvas {
    path: WithSvg<BuilderImpl>,
    /// Whether the current path has a first point.
    started: bool,
    shader: Option<CustomShader>,
    color: LinSrgba,
    brush: Brush,
    stroke_width: f32,
    line_ends: LineEnds,
    line_corners: LineCorners,
    blend: BlendMode,
    /// The shape that paint is limited to.
    clip: Option<Rc<Clip>>,
    /// Whether parts of the current path that lie on top of each other are filled, instead of being
    /// holes.
    joins_overlaps: bool,
    scale: f32,
    elements: Vec<Element>,
    /// The first number of the current path that is NaN or infinite, and what it belongs to.
    path_problem: Option<String>,
    /// The first problem of a path that was painted.
    problem: Option<String>,
    description: Option<String>,
    limits: Option<Limits>,
    paths: usize,
    points: usize,
    /// Whether a limit was reached. Then nothing more is painted.
    is_over: bool,
}

/// What a painting can use. If it needs more, there is an error instead of a picture, so a picture is
/// never cut.
///
/// These numbers also limit the memory. The code of a painting still runs to its end, but nothing more
/// is painted.
#[derive(Clone)]
pub struct Limits {
    /// The pixels of the picture: its width, multiplied with its height and twice with its scale.
    pub pixels: u64,
    /// The paths of a frame, with those of clips.
    pub paths: usize,
    /// The points of all paths of a frame, with those between that bend curves.
    pub points: usize,
    /// Returns whether painting took too long. It runs often, once for each path.
    pub stop: Option<Rc<dyn Fn() -> bool>>,
    /// Returns whether there is too little memory left to go on. Only scripts need it, because they can
    /// have any number of lists. It runs often.
    pub full: Option<Rc<dyn Fn() -> bool>>,
}

impl Default for Limits {
    /// Returns limits that are enough for most pictures on web pages.
    fn default() -> Self {
        Self {
            pixels: 16_000_000,
            paths: 100_000,
            points: 2_000_000,
            stop: None,
            full: None,
        }
    }
}

impl Canvas {
    /// Returns an empty canvas. It multiplies all numbers with the scale.
    pub fn new(scale: f32) -> Self {
        Self {
            path: Path::svg_builder(),
            started: false,
            shader: None,
            brush: Brush::Color,
            color: Alpha::<LinSrgb, _>::new(1., 1., 1., 1.),
            scale,
            stroke_width: scale,
            line_ends: LineEnds::default(),
            line_corners: LineCorners::default(),
            blend: BlendMode::default(),
            clip: None,
            joins_overlaps: false,
            elements: vec![],
            path_problem: None,
            problem: None,
            description: None,
            limits: None,
            paths: 0,
            points: 0,
            is_over: false,
        }
    }

    pub(crate) fn with_limits(self, limits: Option<Limits>) -> Self {
        Self { limits, ..self }
    }

    /// Counts what is painted. Returns whether there can be more.
    fn count(&mut self, paths: usize, points: usize) -> bool {
        self.paths += paths;
        self.points += points;
        let Some(limits) = &self.limits else {
            return true;
        };
        if self.is_over {
            return false;
        }
        let problem = if self.paths > limits.paths {
            format!("the painting has more than {} paths", limits.paths)
        } else if self.points > limits.points {
            format!("the painting has more than {} points", limits.points)
        } else if paths > 0 && limits.stop.as_ref().is_some_and(|stop| stop()) {
            "painting took too long".to_string()
        } else {
            return true;
        };
        self.is_over = true;
        self.problem = Some(problem);
        self.clear_path();
        self.elements.clear();
        false
    }

    /// Returns an error if a path with invalid numbers was painted.
    pub fn check(&self) -> Result<()> {
        match &self.problem {
            Some(problem) => Err(anyhow::anyhow!("{}", problem)),
            None => Ok(()),
        }
    }

    /// What was painted so far.
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    #[cfg(all(test, feature = "scripts"))]
    pub(crate) fn elements_mut(&mut self) -> &mut Vec<Element> {
        &mut self.elements
    }

    /// What the numbers of the elements are multiplied with.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Whether all numbers are finite. If not, remembers the problem for `check`.
    fn accept(&mut self, what: &str, numbers: &[f32]) -> bool {
        if !self.count(0, 1) {
            return false;
        }
        let valid = numbers.iter().all(|n| n.is_finite());
        if !valid && self.path_problem.is_none() {
            self.path_problem = Some(format!("the {} {:?}", what, numbers));
        }
        valid
    }

    /// Says what the picture shows, for people who cannot see it. `Picture::svg` tells it to screen
    /// readers, and `Picture::description` returns it.
    pub fn set_description(&mut self, text: impl Into<String>) {
        self.description = Some(text.into());
    }

    pub(crate) fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Paints an element.
    pub fn paint(&mut self, element: impl Paint) {
        element.paint(self);
    }

    /// Adds what another canvas with the same scale has.
    pub(crate) fn add_all(&mut self, other: &Canvas) {
        if self.scale != other.scale {
            let problem = "a picture can only be painted again with the same scale";
            self.problem.get_or_insert(problem.to_string());
            return;
        }
        if self.count(other.paths, other.points) {
            // Elements with the same clip still share it.
            let mut clips = HashMap::new();
            for element in &other.elements {
                let mut clip = self.clip.clone();
                for inner in Clip::chain(element.clip.as_ref()) {
                    let level = clip.as_ref().map_or(0, |clip| clip.level) + 1;
                    if level > Clip::MAX_LEVEL {
                        let problem = "there are too many clips inside of each other";
                        self.problem.get_or_insert(problem.to_string());
                        return;
                    }
                    let outer = clip.take();
                    clip = Some(match outer {
                        None => inner,
                        Some(outer) => clips
                            .entry((Rc::as_ptr(&outer), Rc::as_ptr(&inner)))
                            .or_insert_with(|| {
                                Rc::new(Clip {
                                    outer: Some(outer.clone()),
                                    level,
                                    shapes: inner.shapes.clone(),
                                })
                            })
                            .clone(),
                    });
                }
                self.elements.push(Element {
                    clip,
                    ..element.clone()
                });
            }
            if other.description.is_some() {
                self.description = other.description.clone();
            }
        }
    }

    /// Sets the current color. Shaders also get values outside of 0 to 1.
    pub fn set_color(&mut self, color: impl IntoColorUnclamped<LinSrgb>) {
        self.set_color_alpha(color, 1.);
    }

    /// Sets the current color and its opacity, from 0 (invisible) to 1.
    pub fn set_color_alpha(&mut self, color: impl IntoColorUnclamped<LinSrgb>, alpha: f32) {
        self.color = Alpha {
            color: color.into_color_unclamped(),
            alpha,
        };
        self.brush = Brush::Color;
    }

    /// Paints with a gradient instead of a color, until the next color or shader is set.
    ///
    /// The points of the gradient are those of the painting, so several paths can share one.
    pub fn set_gradient(&mut self, gradient: &Gradient) {
        if let Some(problem) = gradient.problem() {
            self.problem.get_or_insert(problem);
            return;
        }
        self.brush = Brush::Gradient(Rc::new(gradient.clone()));
    }

    /// Paints with an image instead of a color, until the next color or shader is set. A path shows
    /// the part of the image that is behind it, and nothing outside of the image.
    pub fn set_image(&mut self, image: &PlacedImage) {
        if let Some(problem) = image.problem() {
            self.problem.get_or_insert(problem);
            return;
        }
        self.brush = Brush::Image(Rc::new(image.clone()));
    }

    pub(crate) fn blend_mode(&self) -> BlendMode {
        self.blend
    }

    /// Sets how the next paths are mixed with the paint below.
    pub fn set_blend_mode(&mut self, blend: BlendMode) {
        self.blend = blend;
    }

    /// Shows only what is inside of the shape, for everything that the function paints.
    ///
    /// The shape can be a path, which is filled, or anything that can be painted, such as `Stroked`
    /// lines. Its colors do not matter. Inside of another `clip`, only the part in both shapes is
    /// shown.
    pub fn clip(&mut self, shape: impl Paint, paint: impl FnOnce(&mut Self)) {
        let outer = self.clip.take();
        let start = self.elements.len();
        self.clear_path();
        // The shape can set these too.
        let (color, brush, shader) = (self.color, self.brush.clone(), self.shader.clone());
        let line = self.line_look();
        let blend = self.blend;
        shape.paint(self);
        if self.started || self.path_problem.is_some() {
            self.fill();
        }
        // Nothing is left after a limit.
        let shapes = self.elements.split_off(start.min(self.elements.len()));
        self.clip = outer.clone();
        (self.color, self.brush, self.shader) = (color, brush, shader);
        self.set_line_look(line);
        self.blend = blend;

        let level = outer.as_ref().map_or(0, |clip| clip.level) + 1;
        let problem = if shapes.iter().any(|shape| shape.clip.is_some()) {
            "the shape of a clip cannot use clip itself"
        } else if level > Clip::MAX_LEVEL {
            "there are too many clips inside of each other"
        } else {
            self.clip = Some(Rc::new(Clip {
                outer: outer.clone(),
                level,
                shapes,
            }));
            paint(self);
            self.clip = outer;
            return;
        };
        self.problem.get_or_insert(problem.to_string());
    }

    /// Starts a new path at the given point. An unfinished path is dropped. A path without `move_to`
    /// starts at the origin.
    pub fn move_to(&mut self, dest: P2) {
        self.clear_path();
        if !self.accept("point", &[dest.x, dest.y]) {
            return;
        }
        self.path.move_to(dest * self.scale);
        self.started = true;
    }

    /// Drops an unfinished path.
    pub(crate) fn clear_path(&mut self) {
        self.path = Path::svg_builder();
        self.started = false;
        self.path_problem = None;
        self.joins_overlaps = false;
    }

    /// Goes on with the current path at another place, for example to add a hole.
    pub(crate) fn start_part(&mut self, dest: P2) {
        if self.accept("point", &[dest.x, dest.y]) {
            self.path.move_to(dest * self.scale);
            self.started = true;
        }
    }

    /// Fills parts of the current path that lie on top of each other.
    pub(crate) fn join_overlaps(&mut self) {
        self.joins_overlaps = true;
    }

    /// Starts the path at the origin if there was no `move_to`. The path builder would start it at
    /// the end of the first line or curve instead, and leave that out.
    fn start_if_needed(&mut self) {
        if !self.started {
            self.path.move_to(P2::origin());
            self.started = true;
        }
    }

    /// Adds a line to the current path which ends at the given point.
    pub fn line_to(&mut self, dest: P2) {
        if !self.accept("point", &[dest.x, dest.y]) {
            return;
        }
        self.start_if_needed();
        self.path.line_to(dest * self.scale);
    }

    /// Adds a quadratic bezier curve to the current path with the given control and end points.
    pub fn quadratic_to(&mut self, ctrl: P2, end: P2) {
        if !self.accept("control point", &[ctrl.x, ctrl.y]) {
            return;
        }
        if !self.accept("point", &[end.x, end.y]) {
            return;
        }
        self.start_if_needed();
        self.path
            .quadratic_bezier_to(ctrl * self.scale, end * self.scale);
    }

    /// Adds a cubic bezier curve to the current path with the given control and end points.
    pub fn cubic_to(&mut self, ctrl0: P2, ctrl1: P2, end: P2) {
        if !self.accept("control point", &[ctrl0.x, ctrl0.y]) {
            return;
        }
        if !self.accept("control point", &[ctrl1.x, ctrl1.y]) {
            return;
        }
        if !self.accept("point", &[end.x, end.y]) {
            return;
        }
        self.start_if_needed();
        self.path
            .cubic_bezier_to(ctrl0 * self.scale, ctrl1 * self.scale, end * self.scale);
    }

    /// Adds an arc segment to the path.
    pub fn arc(&mut self, center: P2, radii: V2, sweep: Angle, phase: Angle) {
        if !self.accept("arc center", &[center.x, center.y]) {
            return;
        }
        if !self.accept("arc radii", &[radii.x, radii.y]) {
            return;
        }
        if !self.accept("arc angles", &[sweep.radians, phase.radians]) {
            return;
        }
        self.start_if_needed();
        let (center, radii) = (center * self.scale, radii * self.scale);
        // The arc starts in the direction of the current point. The center has no direction, and the
        // path builder would leave out the arc, so start at the end of the turned radius.
        if self.path.current_position().approx_eq(&center) {
            let start = P2::new(center.x + radii.x, center.y);
            self.path.line_to(start.rotate(center, phase));
        }
        self.path.arc(center, radii, sweep, phase);
    }

    /// Closes the current path.
    pub fn close_path(&mut self) {
        self.path.close()
    }

    /// Returns how lines look, to set it again later.
    pub(crate) fn line_look(&self) -> (f32, LineEnds, LineCorners) {
        (self.stroke_width, self.line_ends, self.line_corners)
    }

    pub(crate) fn set_line_look(&mut self, look: (f32, LineEnds, LineCorners)) {
        (self.stroke_width, self.line_ends, self.line_corners) = look;
    }

    /// Sets the width of lines drawn with the `stroke()`.
    pub fn set_stroke_width(&mut self, stroke_width: f32) {
        self.stroke_width = stroke_width * self.scale;
    }

    /// Sets how the ends of lines look that are drawn with `stroke()`. With round or square ends, a
    /// line without a length is a dot.
    pub fn set_line_ends(&mut self, ends: LineEnds) {
        self.line_ends = ends;
    }

    /// Sets how the corners of lines look that are drawn with `stroke()`.
    pub fn set_line_corners(&mut self, corners: LineCorners) {
        self.line_corners = corners;
    }

    /// Paints the current path by filling the region inside the path.
    pub fn fill(&mut self) {
        self.push_element(Method::Fill(match self.joins_overlaps {
            true => FillRule::NonZero,
            false => FillRule::EvenOdd,
        }));
    }

    /// Paints the current path by stroking the path.
    pub fn stroke(&mut self) {
        self.accept("stroke width", &[self.stroke_width]);
        self.push_element(Method::Stroke(Line {
            width: self.stroke_width,
            ends: self.line_ends,
            corners: self.line_corners,
        }));
    }

    /// Sets the current shader used to shade rastered paths.
    ///
    /// Changing shaders requires making a new draw call to the GPU and tearing down some state.
    /// Changing shaders 0-10 times per frame is likely to be fast enough. Changing shaders 500
    /// times per frame will be slow.
    pub fn set_shader(&mut self, shader: impl Into<CustomShader>) {
        self.shader = Some(shader.into());
        self.brush = Brush::Color;
    }

    fn push_element(&mut self, raster_method: Method) {
        let mut path = Path::svg_builder();
        std::mem::swap(&mut self.path, &mut path);
        self.started = false;
        self.joins_overlaps = false;
        if !self.count(1, 0) {
            return;
        }
        if let Some(problem) = self.path_problem.take() {
            self.problem.get_or_insert(format!(
                "cannot paint a path with {}, because the number is not finite",
                problem
            ));
            return;
        }

        self.elements.push(Element {
            path: path.build(),
            color: self.color,
            shader: self.shader.clone(),
            brush: self.brush.clone(),
            blend: self.blend,
            clip: self.clip.clone(),
            raster_method,
        });
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::prelude::{Hsl, Hsv};

    fn convert(color: impl IntoColorUnclamped<LinSrgb>) -> LinSrgb {
        color.into_color_unclamped()
    }

    #[test]
    fn colors_keep_their_values() {
        assert_eq!(
            convert(LinSrgb::new(4., 2., -1.)),
            LinSrgb::new(4., 2., -1.)
        );
        // Written as a type, like in a field of a struct.
        let hsv: Hsv = Hsv::new(0., 1., 0.5);
        let hsl: Hsl = Hsl::new(0., 1., 0.25);
        assert_eq!(convert(hsv), LinSrgb::new(0.5, 0., 0.));
        assert_eq!(convert(hsl), LinSrgb::new(0.5, 0., 0.));
    }

    #[test]
    fn pictures_stay_inside_of_clips() {
        use crate::{Context, Ellipse, Filled, Picture, World};
        let world = World::new(100., 100., 0);
        let circle = |radius| Filled(Ellipse::circle(P2::new(50., 50.), radius));
        let picture = Picture::paint(world, 0, |_, _| {
            Ok(move |_: Context, canvas: &mut Canvas| {
                canvas.paint(Filled(world));
                canvas.clip(circle(20.), |canvas| {
                    canvas.paint(Filled(world));
                    canvas.paint(Filled(world));
                });
            })
        })
        .unwrap();
        let mut canvas = Canvas::new(1.);
        canvas.set_description("Two circles");
        canvas.clip(circle(40.), |canvas| picture.paint(canvas));
        let levels: Vec<_> = canvas
            .elements()
            .iter()
            .map(|element| element.clip.as_ref().unwrap().level)
            .collect();
        assert_eq!(levels, [1, 2, 2]);
        let clip = |i: usize| canvas.elements()[i].clip.as_ref().unwrap();
        assert!(Rc::ptr_eq(clip(1), clip(2)));
        assert!(Rc::ptr_eq(clip(0), clip(1).outer.as_ref().unwrap()));
        assert_eq!(canvas.description(), Some("Two circles"));
    }
}
