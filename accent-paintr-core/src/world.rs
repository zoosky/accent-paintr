//! What a painting knows about its surroundings.

use crate::{Canvas, P2, Paint, Rect, Result};
use rand_chacha::ChaCha20Rng;
use std::time::Duration;

/// The world in which the painting takes place.
#[derive(Debug, Copy, Clone)]
pub struct World {
    /// The RNG seed for this painting.
    pub seed: u64,

    /// The width in coordinate space of the painting.
    ///
    /// Coordinate space may differ from output space. If width is 500 but scale is 10, the painting
    /// will have a coordinate space width of 500, but the final output will have a width of 5000 pixels.
    pub width: f32,
    /// The height in coordinate space of the painting.
    pub height: f32,

    /// The scale of the output.
    ///
    /// The final output space is (width*scale)x(height*scale).
    pub scale: f32,

    /// The total number of frames in this painting, if it is set.
    pub frames: Option<usize>,

    /// The number of frames per second.
    pub framerate: usize,
}

impl World {
    /// Returns a world for a single picture.
    pub fn new(width: f32, height: f32, seed: u64) -> Self {
        Self {
            seed,
            width,
            height,
            scale: 1.,
            frames: None,
            framerate: 24,
        }
    }

    /// Returns an error if a number makes no sense.
    pub(crate) fn check(&self) -> Result<()> {
        let numbers = [
            ("width", self.width),
            ("height", self.height),
            ("scale", self.scale),
            ("framerate", self.framerate as f32),
        ];
        for (name, number) in numbers {
            if !(number.is_finite() && number > 0.) {
                anyhow::bail!("the {} must be above 0, but it is {}", name, number);
            }
        }
        Ok(())
    }

    /// Normalizes coordinates into the range [0, 1] by dividing them by the coordinate space dimensions.
    pub fn normalize(&self, p: P2) -> P2 {
        P2::new(p.x / self.width, p.y / self.height)
    }

    /// Returns the center of the coordinate space.
    pub fn center(&self) -> P2 {
        P2::new(self.width / 2.0, self.height / 2.0)
    }

    /// Returns a `Rect` representing the entire frame.
    pub fn rect(&self) -> Rect {
        Rect {
            bottom_left: P2::new(0., 0.),
            width: self.width,
            height: self.height,
        }
    }
}

/// Draws a rectangle path covering the entire canvas.
impl Paint for World {
    fn paint(&self, comp: &mut Canvas) {
        comp.line_to(P2::new(0.0, 0.0));
        comp.line_to(P2::new(self.width, 0.0));
        comp.line_to(P2::new(self.width, self.height));
        comp.line_to(P2::new(0.0, self.height));
        comp.line_to(P2::new(0.0, 0.0));
    }
}

/// The context of the current render frame.
#[derive(Debug)]
pub struct Context<'a> {
    /// A random number generator. This is shared between frames.
    ///
    /// To branch the rng, keep a clone.
    pub rng: &'a mut ChaCha20Rng,
    /// The world in which painting takes place.
    pub world: World,
    /// The current frame in the composition.
    pub frame: usize,
    /// The elapsed time in the composition.
    pub time: Duration,
}

impl<'a> Context<'a> {
    /// Returns the context of a frame.
    pub fn new(world: World, frame: usize, rng: &'a mut ChaCha20Rng) -> Self {
        Self {
            rng,
            world,
            frame,
            time: Duration::from_secs_f32(frame as f32 / world.framerate as f32),
        }
    }
}
