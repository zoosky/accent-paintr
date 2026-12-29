//! A painting surface.

use crate::{Angle, Element, Method, P2, Result, V2, gpu::Shader, paint::Paint};
use lyon_path::Builder;
use palette::{Alpha, IntoColor, LinSrgb, LinSrgba};

/// A painting surface.
pub struct Canvas {
    path: Builder,
    shader: Shader,
    color: LinSrgba,
    stroke_width: f32,
    scale: f32,
    elements: Vec<Element>,
    /// The first number of the current path that is NaN or infinite, and what it belongs to.
    path_problem: Option<String>,
    /// The first problem of a path that was painted.
    problem: Option<String>,
}

impl Canvas {
    pub(crate) fn new(default_shader: Shader, scale: f32) -> Self {
        Self {
            path: Builder::new(),
            shader: default_shader,
            color: Alpha::<LinSrgb, _>::new(1., 1., 1., 1.),
            scale,
            stroke_width: scale,
            elements: vec![],
            path_problem: None,
            problem: None,
        }
    }

    /// Returns an error if a path with invalid numbers was painted.
    pub(crate) fn check(&self) -> Result<()> {
        match &self.problem {
            Some(problem) => Err(failure::format_err!(
                "cannot paint a path with {}, because the number is not finite",
                problem
            )),
            None => Ok(()),
        }
    }

    /// Whether all numbers are finite. If not, remembers the problem for `check`.
    fn accept(&mut self, what: &str, numbers: &[f32]) -> bool {
        let valid = numbers.iter().all(|n| n.is_finite());
        if !valid && self.path_problem.is_none() {
            self.path_problem = Some(format!("the {} {:?}", what, numbers));
        }
        valid
    }

    /// Paints an element.
    pub fn paint(&mut self, element: impl Paint) {
        element.paint(self);
    }

    /// Sets the current color.
    pub fn set_color(&mut self, color: impl IntoColor) {
        self.color = Alpha::from(color.into_rgb());
    }

    /// Sets the current color and its opacity, from 0 (invisible) to 1.
    pub fn set_color_alpha(&mut self, color: impl IntoColor, alpha: f32) {
        self.color = Alpha {
            color: color.into_rgb(),
            alpha,
        };
    }

    /// Starts a new path at the given point. An unfinished path is dropped.
    pub fn move_to(&mut self, dest: P2) {
        self.path = Builder::new();
        self.path_problem = None;
        if !self.accept("point", &[dest.x, dest.y]) {
            return;
        }
        self.path.move_to(dest * self.scale);
    }

    /// Adds a line to the current path which ends at the given point.
    pub fn line_to(&mut self, dest: P2) {
        if !self.accept("point", &[dest.x, dest.y]) {
            return;
        }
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
        self.path
            .arc(center * self.scale, radii * self.scale, sweep, phase);
    }

    /// Closes the current path.
    pub fn close_path(&mut self) {
        self.path.close()
    }

    /// Sets the width of lines drawn with the `stroke()`.
    pub fn set_stroke_width(&mut self, stroke_width: f32) {
        self.stroke_width = stroke_width * self.scale;
    }

    /// Paints the current path by filling the region inside the path.
    pub fn fill(&mut self) {
        self.push_element(Method::Fill);
    }

    /// Paints the current path by stroking the path.
    pub fn stroke(&mut self) {
        self.accept("stroke width", &[self.stroke_width]);
        self.push_element(Method::Stroke(self.stroke_width));
    }

    /// Sets the current shader used to shade rastered paths.
    ///
    /// Changing shaders requires making a new draw call to the GPU and tearing down some state.
    /// Changing shaders 0-10 times per frame is likely to be fast enough. Changing shaders 500
    /// times per frame will be slow.
    pub fn set_shader(&mut self, shader: Shader) {
        self.shader = shader;
    }

    fn push_element(&mut self, raster_method: Method) {
        let mut path = Builder::new();
        std::mem::swap(&mut self.path, &mut path);
        if let Some(problem) = self.path_problem.take() {
            self.problem.get_or_insert(problem);
            return;
        }

        self.elements.push(Element {
            path,
            color: self.color,
            shader: self.shader.clone(),
            raster_method,
        });
    }
}

impl IntoIterator for Canvas {
    type Item = Element;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.elements.into_iter()
    }
}
