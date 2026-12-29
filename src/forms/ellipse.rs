//! Ellipses

use crate::{Angle, Canvas, P2, PI, Paint, Rotate, Translate, V2, transforms::Scale};
use rand::{Rng, RngExt, distr::Distribution};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    pub center: P2,
    pub radii: V2,
    pub phase: Angle,
}

impl Ellipse {
    pub fn circle(center: P2, radius: f32) -> Self {
        Ellipse {
            center,
            radii: V2::new(radius, radius),
            phase: Angle::radians(0.),
        }
    }

    pub fn new(center: P2, radii: V2) -> Self {
        Self {
            center,
            radii,
            phase: Angle::radians(0.),
        }
    }

    pub fn with_phase(self, phase: Angle) -> Self {
        Self { phase, ..self }
    }

    /// Returns the phase of `p` on the circle relative to its center. (E.g.
    /// to the right is 0, to the left is PI.)
    pub fn circumphase(&self, p: &P2) -> Angle {
        Angle::radians((p.y - self.center.y).atan2(p.x - self.center.x))
    }

    /// Returns a point on the circumference at `angle`, for an ellipse without a phase.
    ///
    /// To get the point on an ellipse with a phase, rotate the result around the center by the phase.
    pub fn circumpoint(&self, angle: Angle) -> P2 {
        P2::new(
            self.center.x + angle.radians.cos() * self.radii.x,
            self.center.y + angle.radians.sin() * self.radii.y,
        )
    }

    /// Returns a sampler for points that are spread evenly over the area.
    pub fn uniform_circle_sampler(&self) -> UniformCircleSampler {
        UniformCircleSampler(*self)
    }
}

impl Scale for Ellipse {
    fn scale(self, factor: f32) -> Self {
        Self {
            radii: self.radii * factor,
            ..self
        }
    }
}

impl Paint for Ellipse {
    fn paint(&self, canvas: &mut Canvas) {
        // The phase turns the whole ellipse, so its outline starts at the end of the turned radius.
        let start = P2::new(self.center.x + self.radii.x, self.center.y);
        canvas.move_to(start.rotate(self.center, self.phase));
        canvas.arc(self.center, self.radii, Angle::radians(PI * 2.), self.phase);
        canvas.close_path();
    }
}

impl Translate for Ellipse {
    fn translate(self, translation: V2) -> Self {
        Self {
            center: self.center + translation,
            ..self
        }
    }
}

impl Rotate for Ellipse {
    fn rotate(self, pivot: P2, theta: Angle) -> Self {
        Self {
            center: self.center.rotate(pivot, theta),
            phase: self.phase + theta,
            ..self
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct UniformCircleSampler(Ellipse);

impl Distribution<P2> for UniformCircleSampler {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> P2 {
        // The area grows with the square of the distance from the center.
        let s = rng.random_range(0_f32..1.).sqrt();
        let theta = rng.random_range(0.0..PI * 2.);
        self.0.scale(s).circumpoint(Angle::radians(theta))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha20Rng;

    #[test]
    fn samples_cover_the_area_evenly() {
        let circle = Ellipse::circle(P2::new(0., 0.), 1.);
        let sampler = circle.uniform_circle_sampler();
        let mut rng = ChaCha20Rng::seed_from_u64(1);
        let inside = (0..10_000)
            .filter(|_| sampler.sample(&mut rng).to_vector().length() < 0.5)
            .count();
        // Half the radius is a quarter of the area.
        assert!((2_300..2_700).contains(&inside), "{} of 10000", inside);
    }
}
