//! Painting a frame without a window.

use crate::element::Element;
use crate::{
    Canvas, Context, Result, World,
    svg::{self, SvgOptions},
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;

/// A painted frame.
pub struct Picture {
    world: World,
    canvas: Canvas,
}

impl Picture {
    /// Paints a frame. The function prepares the painting, like the one for `run_fn` in the desktop
    /// tool, and returns the function that paints each frame.
    ///
    /// The random numbers go on from frame to frame. So all frames before this one are painted too,
    /// starting with 0. The desktop tool does the same, and saves frame 1 if nothing else is set.
    pub fn paint<F>(
        world: World,
        frame: usize,
        setup: impl FnOnce(World, &mut ChaCha20Rng) -> Result<F>,
    ) -> Result<Self>
    where
        F: FnMut(Context, &mut Canvas),
    {
        world.check()?;
        let mut rng = ChaCha20Rng::seed_from_u64(world.seed);
        let mut paint = setup(world, &mut rng)?;
        let mut number = 0;
        loop {
            let mut canvas = Canvas::new(world.scale);
            paint(Context::new(world, number, &mut rng), &mut canvas);
            canvas.check()?;
            if number == frame {
                return Ok(Self { world, canvas });
            }
            number += 1;
        }
    }

    /// Returns the picture as SVG that can be placed inside of a web page.
    ///
    /// Images with a link, see `Image::with_link`, are loaded by the browser. All others are inside of
    /// the SVG. If the picture is larger than the limit, the error says how large it is.
    pub fn svg(&self, options: &SvgOptions) -> Result<String> {
        svg::page(self, options)
    }

    /// Whether a path has a custom shader. Only the desktop tool can paint them. Everywhere else, such
    /// a path has its plain color.
    pub fn has_shader(&self) -> bool {
        self.canvas.elements().iter().any(Element::has_shader)
    }

    /// Returns the world of the painting.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Returns what was painted.
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }
}
