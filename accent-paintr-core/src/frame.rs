//! Painting a frame without a window.

use crate::element::Element;
use crate::{
    Canvas, Context, Limits, Paint, Result, World,
    svg::{self, SvgOptions},
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;

/// A painted frame.
pub struct Picture {
    world: World,
    frame: usize,
    canvas: Canvas,
}

/// Paints everything in the picture again, on a canvas with the same scale.
impl Paint for Picture {
    fn paint(&self, canvas: &mut Canvas) {
        canvas.add_all(&self.canvas);
    }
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
        Self::paint_all(None, world, frame, setup)
    }

    fn paint_all<F>(
        limits: Option<&Limits>,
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
            let mut canvas = Canvas::new(world.scale).with_limits(limits.cloned());
            paint(Context::new(world, number, &mut rng), &mut canvas);
            canvas.check()?;
            if number == frame {
                return Ok(Self {
                    world,
                    frame,
                    canvas,
                });
            }
            number += 1;
        }
    }

    /// Paints a frame, or returns an error if it needs more than the limits.
    pub fn paint_within<F>(
        limits: &Limits,
        world: World,
        frame: usize,
        setup: impl FnOnce(World, &mut ChaCha20Rng) -> Result<F>,
    ) -> Result<Self>
    where
        F: FnMut(Context, &mut Canvas),
    {
        world.check()?;
        let scale = f64::from(world.scale);
        let pixels = f64::from(world.width) * scale * f64::from(world.height) * scale;
        if pixels > limits.pixels as f64 {
            anyhow::bail!(
                "the picture has {:.0} pixels, but the limit is {}",
                pixels,
                limits.pixels
            );
        }
        Self::paint_all(Some(limits), world, frame, setup)
    }

    /// Returns the picture as SVG that can be placed inside of a web page.
    ///
    /// Images with a link, see `Image::with_link`, are loaded by the browser. All others are inside of
    /// the SVG. If the picture is larger than the limit, the error says how large it is.
    pub fn svg(&self, options: &SvgOptions) -> Result<String> {
        svg::page(self, options)
    }

    /// Returns the picture as a JPEG or PNG file, painted without a graphics card. The file has as many
    /// pixels as the world, multiplied with its scale. It also stores the seed and the size.
    ///
    /// Colors have 8 bits while painting. Paint with an opacity below about 0.002 changes nothing, so
    /// tones from thousands of very faint layers are lost.
    #[cfg(feature = "pixels")]
    pub fn image_file(&self, options: &crate::pixels::ImageOptions) -> Result<Vec<u8>> {
        crate::pixels::file(self, options)
    }

    /// Returns names and values that say how the picture was painted, like in the files of the
    /// desktop tool.
    pub fn describe(&self) -> Vec<(String, String)> {
        let texts = [
            (
                "Software",
                format!("accent-paintr {}", env!("CARGO_PKG_VERSION")),
            ),
            ("Seed", self.world.seed.to_string()),
            ("Frame", self.frame.to_string()),
            ("Width", self.world.width.to_string()),
            ("Height", self.world.height.to_string()),
            ("Scale", self.world.scale.to_string()),
        ];
        texts.map(|(name, text)| (name.to_string(), text)).to_vec()
    }

    /// Returns what the picture shows, for people who cannot see it, if the painting says it with
    /// `Canvas::set_description`. On a web page, it is the `alt` text of a JPEG or PNG file.
    pub fn description(&self) -> Option<&str> {
        self.canvas.description()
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

    #[cfg(all(test, feature = "scripts"))]
    pub(crate) fn canvas_mut(&mut self) -> &mut Canvas {
        &mut self.canvas
    }

    /// Returns what was painted.
    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }
}
