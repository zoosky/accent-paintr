//! Gradients.

use crate::{
    P2,
    uniforms::{IntoUniformValue, UniformValue},
};
use palette::{
    Alpha, LinSrgb, LinSrgba,
    convert::IntoColorUnclamped,
    encoding::{FromLinear, Srgb},
};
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

    /// Returns the colors with others between them, for programs that mix them in sRGB and without
    /// their opacity. The places are from 0 to 1.
    pub(crate) fn fine_colors(&self) -> Vec<(f32, LinSrgba)> {
        let mut fine: Vec<_> = self.colors.first().copied().into_iter().collect();
        for pair in self.colors.windows(2) {
            let ((from, mut a), (to, mut b)) = (pair[0], pair[1]);
            // An invisible color would tint the visible one.
            if a.alpha <= 0. {
                a.color = b.color;
            } else if b.alpha <= 0. {
                b.color = a.color;
            }
            if fine.last() != Some(&(from, a)) {
                fine.push((from, a));
            }
            if from < to {
                add_between(&mut fine, (from, a), (to, b), 8);
            }
            fine.push((to, b));
        }
        fine
    }
}

/// Adds colors until mixing them in sRGB makes no visible difference.
fn add_between(
    fine: &mut Vec<(f32, LinSrgba)>,
    from: (f32, LinSrgba),
    to: (f32, LinSrgba),
    depth: usize,
) {
    let encode = |color: LinSrgba| {
        let encode = |value: f32| -> f32 { Srgb::from_linear(value.clamp(0., 1.)) };
        let color = color.color;
        [encode(color.red), encode(color.green), encode(color.blue)]
    };
    let middle = ((from.0 + to.0) / 2., mix(from.1, to.1, 0.5));
    let (a, b, exact) = (encode(from.1), encode(to.1), encode(middle.1));
    let is_off = (0..3).any(|i| ((a[i] + b[i]) / 2. - exact[i]).abs() > 0.5 / 255.);
    if depth > 0 && is_off {
        add_between(fine, from, middle, depth - 1);
        fine.push(middle);
        add_between(fine, middle, to, depth - 1);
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

/// Mixes like the shader.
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
    fn mixing_in_srgb_looks_the_same() {
        let encode = |value: f32| -> f32 { Srgb::from_linear(value) };
        for (dark, light) in [(0., 1.), (0.02, 0.3), (1., 0.)] {
            let (a, b) = (LinSrgb::new(dark, 0., 0.), LinSrgb::new(light, 0., 0.));
            let fine = gradient().color(0., a).color(1., b).fine_colors();
            assert!(fine.len() < 100, "{} colors", fine.len());
            for i in 0..=1000 {
                let place = i as f32 / 1000.;
                let next = fine.partition_point(|(p, _)| *p < place).max(1);
                let ((from, a), (to, b)) = (fine[next - 1], fine[next]);
                let part = (place - from) / (to - from);
                let mixed = encode(a.red) + (encode(b.red) - encode(a.red)) * part;
                let exact = encode(dark + (light - dark) * place);
                // Exactly at black, sRGB is too steep for a few colors.
                let limit = if dark.min(light) == 0. { 2. } else { 1. };
                let off = (mixed - exact).abs() * 255.;
                assert!(off < limit, "{} at {}", off, place);
            }
        }
    }

    #[test]
    fn invisible_colors_have_no_tint() {
        let fine = gradient()
            .color_alpha(0., BLUE, 0.)
            .color(0.5, RED)
            .color_alpha(1., BLUE, 0.)
            .fine_colors();
        let visible: Vec<_> = fine.iter().filter(|(_, c)| c.color != RED).collect();
        // The first one is at the same place as a red one, so nothing is mixed with it.
        assert_eq!(visible.len(), 1);
        assert_eq!((fine[0].0, fine[1].0), (0., 0.));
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
