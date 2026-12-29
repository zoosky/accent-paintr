//! Gradients.

use crate::{
    P2,
    uniforms::{IntoUniformValue, UniformValue},
};
use palette::{Alpha, LinSrgb, LinSrgba, convert::IntoColorUnclamped};
use std::collections::HashMap;

/// How many colors `gradient.frag` has space for.
const MAX_COLORS: usize = 16;

/// Colors that change along a line or from a center to the outside. Use it with
/// `Canvas::set_gradient`.
///
/// The colors are mixed in linear light. Before the first and after the last place, the color stays
/// the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Gradient {
    pub(crate) shape: Shape,
    /// Sorted by their place.
    colors: Vec<(f32, LinSrgba)>,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(crate) enum Shape {
    Linear { from: P2, to: P2 },
    Radial { center: P2, radius: f32 },
}

impl Gradient {
    /// The colors change from one point to the other.
    pub fn linear(from: P2, to: P2) -> Self {
        Self {
            shape: Shape::Linear { from, to },
            colors: vec![],
        }
    }

    /// The colors change from the center to a circle with the radius.
    pub fn radial(center: P2, radius: f32) -> Self {
        Self {
            shape: Shape::Radial { center, radius },
            colors: vec![],
        }
    }

    /// Adds a color at a place from 0, where the gradient starts, to 1, where it ends. A gradient has
    /// up to 16 colors.
    pub fn color(self, place: f32, color: impl IntoColorUnclamped<LinSrgb>) -> Self {
        self.color_alpha(place, color, 1.)
    }

    /// Adds a color with its opacity, from 0 (invisible) to 1.
    pub fn color_alpha(
        mut self,
        place: f32,
        color: impl IntoColorUnclamped<LinSrgb>,
        alpha: f32,
    ) -> Self {
        let color = Alpha {
            color: color.into_color_unclamped(),
            alpha,
        };
        // After those at the same place, which makes a sharp edge.
        let index = self.colors.partition_point(|(other, _)| *other <= place);
        self.colors.insert(index, (place, color));
        self
    }

    /// Returns what is wrong with the gradient.
    pub(crate) fn problem(&self) -> Option<String> {
        let shape = match self.shape {
            Shape::Linear { from, to } => vec![from.x, from.y, to.x, to.y],
            Shape::Radial { center, radius } => vec![center.x, center.y, radius],
        };
        let colors = self.colors.iter().flat_map(|(_, color)| {
            let LinSrgb {
                red, green, blue, ..
            } = color.color;
            [red, green, blue, color.alpha]
        });
        if self.colors.is_empty() || self.colors.len() > MAX_COLORS {
            let count = self.colors.len();
            return Some(format!(
                "a gradient needs 1 to {} colors, but it has {}",
                MAX_COLORS, count
            ));
        }
        if let Some((place, _)) = self.colors.iter().find(|(p, _)| !(0. ..=1.).contains(p)) {
            return Some(format!(
                "a color of a gradient is at {}, but it has to be between 0 and 1",
                place
            ));
        }
        if !shape.into_iter().chain(colors).all(f32::is_finite) {
            return Some(format!(
                "a gradient has a number that is not finite: {:?}",
                self
            ));
        }
        None
    }

    /// Returns the values for `gradient.frag`. The shader works in pixels.
    pub(crate) fn uniforms(&self, scale: f32) -> HashMap<String, UniformValue> {
        let (start, end, radius) = match self.shape {
            Shape::Linear { from, to } => (from, to, 0.),
            Shape::Radial { center, radius } => (center, center, radius),
        };
        let mut places = [[0_f32; 4]; 4];
        let mut colors = [[[0_f32; 4]; 4]; 4];
        for (i, (place, color)) in self.colors.iter().take(MAX_COLORS).enumerate() {
            places[i / 4][i % 4] = *place;
            colors[i / 4][i % 4] = premultiply(*color);
        }
        let point = |p: P2| (p * scale).to_array().into_uniform_value();
        let mut values = HashMap::from([
            ("start".to_string(), point(start)),
            ("end".to_string(), point(end)),
            ("radius".to_string(), (radius * scale).into_uniform_value()),
            (
                "count".to_string(),
                (self.colors.len() as i32).into_uniform_value(),
            ),
            ("places".to_string(), places.into_uniform_value()),
        ]);
        for (i, colors) in colors.iter().enumerate() {
            values.insert(format!("colors_{}", i), colors.into_uniform_value());
        }
        values
    }

    /// Returns the colors with others between them, for programs that mix colors in another way. The
    /// places are from 0 to 1.
    pub(crate) fn fine_colors(&self) -> Vec<(f32, LinSrgba)> {
        const STEPS: usize = 16;
        let mut fine: Vec<_> = self.colors.first().copied().into_iter().collect();
        for pair in self.colors.windows(2) {
            let ((from, a), (to, b)) = (pair[0], pair[1]);
            let steps = if a == b || from == to { 1 } else { STEPS };
            for step in 1..=steps {
                let part = step as f32 / steps as f32;
                fine.push((from + (to - from) * part, mix(a, b, part)));
            }
        }
        fine
    }
}

fn premultiply(color: LinSrgba) -> [f32; 4] {
    let limit = |value: f32| value.clamp(0., 1.);
    let alpha = limit(color.alpha);
    let LinSrgb {
        red, green, blue, ..
    } = color.color;
    [
        limit(red) * alpha,
        limit(green) * alpha,
        limit(blue) * alpha,
        alpha,
    ]
}

/// Mixes like the shader. An invisible color does not change the other one.
fn mix(a: LinSrgba, b: LinSrgba, part: f32) -> LinSrgba {
    let (a, b) = (premultiply(a), premultiply(b));
    let [red, green, blue, alpha] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part);
    let color = |value: f32| if alpha > 0. { value / alpha } else { 0. };
    LinSrgba::new(color(red), color(green), color(blue), alpha)
}

#[cfg(test)]
mod test {
    use super::*;

    const RED: LinSrgb = LinSrgb::new(1., 0., 0.);
    const BLUE: LinSrgb = LinSrgb::new(0., 0., 1.);

    fn gradient() -> Gradient {
        Gradient::linear(P2::new(0., 0.), P2::new(10., 0.))
    }

    #[test]
    fn colors_are_sorted() {
        let sorted = gradient().color(0., RED).color(0.5, RED).color(0.5, BLUE);
        let mixed = gradient().color(0.5, RED).color(0.5, BLUE).color(0., RED);
        assert_eq!(sorted, mixed);
    }

    #[test]
    fn colors_between_are_mixed_in_linear_light() {
        let fine = gradient().color(0., RED).color(1., BLUE).fine_colors();
        assert_eq!(fine[8], (0.5, LinSrgba::new(0.5, 0., 0.5, 1.)));
        // Something invisible has no color.
        let fine = gradient().color(0., RED).color_alpha(1., BLUE, 0.);
        assert_eq!(fine.fine_colors()[8], (0.5, LinSrgba::new(1., 0., 0., 0.5)));
    }

    #[test]
    fn wrong_gradients_have_a_problem() {
        assert!(gradient().problem().unwrap().contains("has 0"));
        let mut many = gradient();
        for i in 0..16 {
            many = many.color(i as f32 / 16., RED);
        }
        assert_eq!(many.problem(), None);
        assert!(many.color(1., RED).problem().unwrap().contains("has 17"));
        assert!(gradient().color(1.5, RED).problem().is_some());
        assert!(gradient().color(f32::NAN, RED).problem().is_some());
        let radial = Gradient::radial(P2::new(0., f32::INFINITY), 1.);
        assert!(radial.color(0., RED).problem().is_some());
    }
}
