//! Sizes for printing.

use crate::{Error, Result, World};
use std::{fmt, str::FromStr};

const MM_PER_INCH: f64 = 25.4;

/// The resolution that is used for a paper size if there is no other.
pub(crate) const DEFAULT_DPI: f64 = 300.;

/// How far the proportions of the painting and the paper may differ. The part that does not fit is
/// cut off, which is less than a millimeter on A3.
const TOLERANCE: f64 = 0.002;

/// The names of paper sizes, with their width and height in mm.
const NAMES: [(&str, f64, f64); 10] = [
    ("A0", 841., 1189.),
    ("A1", 594., 841.),
    ("A2", 420., 594.),
    ("A3", 297., 420.),
    ("A4", 210., 297.),
    ("A5", 148., 210.),
    ("A6", 105., 148.),
    ("letter", 8.5 * MM_PER_INCH, 11. * MM_PER_INCH),
    ("legal", 8.5 * MM_PER_INCH, 14. * MM_PER_INCH),
    ("tabloid", 11. * MM_PER_INCH, 17. * MM_PER_INCH),
];

/// The size of a printed picture in mm. Parses names such as `A3`, and sizes such as `30x40cm`.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct PaperSize {
    pub width: f64,
    pub height: f64,
}

impl FromStr for PaperSize {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let text = text.trim().to_lowercase();
        if let Some((_, width, height)) = NAMES.iter().find(|n| n.0.to_lowercase() == text) {
            return Ok(Self {
                width: *width,
                height: *height,
            });
        }

        let units = [("mm", 1.), ("cm", 10.), ("in", MM_PER_INCH)];
        let size = units.iter().find_map(|(unit, mm)| {
            let (width, height) = text.strip_suffix(unit)?.split_once('x')?;
            let side = |side: &str| side.trim().parse::<f64>().ok().map(|side| side * mm);
            Some(Self {
                width: side(width)?,
                height: side(height)?,
            })
        });
        size.filter(Self::is_valid).ok_or_else(|| {
            let names: Vec<_> = NAMES.iter().map(|(name, ..)| *name).collect();
            anyhow::anyhow!(
                "use {}, or a size such as 300x400mm, 30x40cm or 12x16in",
                names.join(", ")
            )
        })
    }
}

impl fmt::Display for PaperSize {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let round = |side: f64| (side * 10.).round() / 10.;
        write!(f, "{} by {} mm", round(self.width), round(self.height))
    }
}

impl PaperSize {
    fn is_valid(&self) -> bool {
        let valid = |side: f64| side.is_finite() && side > 0.;
        valid(self.width) && valid(self.height)
    }

    /// Turns the paper if the world is wider than high, or the other way around.
    pub(crate) fn turned(self, world: &World) -> Self {
        if (world.width > world.height) == (self.width > self.height) {
            self
        } else {
            Self {
                width: self.height,
                height: self.width,
            }
        }
    }

    /// Returns the size of the output in pixels, and the scale that makes the world fill it. Turns
    /// the paper if the world is wider than high, or the other way around.
    pub(crate) fn output(self, world: &World, dpi: f64) -> Result<((u32, u32), f32)> {
        let (width, height) = (f64::from(world.width), f64::from(world.height));
        if !(self.is_valid() && Self { width, height }.is_valid()) {
            anyhow::bail!("the width and height of the painting and the paper must be above 0");
        }
        let paper = self.turned(world);

        let right_height = width * paper.height / paper.width;
        let fits = |height: f64| (height / right_height - 1.).abs() <= TOLERANCE;
        if !fits(height) {
            // The shortest number that is close enough.
            let suggestion = (0..6)
                .map(|digits| format!("{:.*}", digits, right_height))
                .find(|height| height.parse().is_ok_and(fits))
                .unwrap_or_else(|| right_height.to_string());
            anyhow::bail!(
                "the painting of {} by {} does not have the proportions of the paper, {}. \
                 With --height {} it does",
                width,
                height,
                paper,
                suggestion
            );
        }

        let pixels = |mm: f64| (mm / MM_PER_INCH * dpi).round();
        let output = (pixels(paper.width), pixels(paper.height));
        if output.0 < 1. || output.1 < 1. {
            anyhow::bail!("{} at {} dpi is less than a pixel", paper, dpi);
        }
        // The larger scale leaves no gap at the edge.
        let scale = (output.0 / width).max(output.1 / height);
        Ok(((output.0 as u32, output.1 as u32), scale as f32))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::Options;
    use clap::Parser;

    fn world(width: f32, height: f32) -> World {
        World {
            width,
            height,
            ..Options::parse_from(["test"]).world
        }
    }

    fn output(size: &str, width: f32, height: f32, dpi: f64) -> Result<((u32, u32), f32)> {
        size.parse::<PaperSize>()?
            .output(&world(width, height), dpi)
    }

    #[test]
    fn paper_sizes_give_pixels() {
        let (size, scale) = output("A3", 297., 420., 300.).unwrap();
        assert_eq!(size, (3508, 4961));
        assert!((scale - 300. / 25.4).abs() < 0.001, "{}", scale);
        // Rounded proportions are close enough.
        assert_eq!(output("a3", 512., 724., 300.).unwrap().0, (3508, 4961));
        // The paper turns with the painting.
        assert_eq!(output("A3", 420., 297., 300.).unwrap().0, (4961, 3508));
        assert_eq!(output("40x30cm", 3., 4., 254.).unwrap().0, (3000, 4000));
        assert_eq!(
            output("300 x 400 mm", 3., 4., 254.).unwrap().0,
            (3000, 4000)
        );
        assert_eq!(
            output("8.5x11in", 850., 1100., 100.).unwrap().0,
            (850, 1100)
        );
        assert_eq!(output("Letter", 850., 1100., 100.).unwrap().0, (850, 1100));
        assert_eq!(output("20x20cm", 5., 5., 254.).unwrap().0, (2000, 2000));
    }

    #[test]
    fn other_proportions_are_named() {
        let message = output("A3", 512., 650., 300.).unwrap_err().to_string();
        for part in ["512 by 650", "297 by 420 mm", "--height 724 "] {
            assert!(message.contains(part), "{}", message);
        }
        // The suggestion works, even for a small world.
        let message = output("A3", 1., 1., 300.).unwrap_err().to_string();
        let height = message.split("--height ").nth(1).unwrap();
        let height = height.split(' ').next().unwrap().parse().unwrap();
        output("A3", 1., height, 300.).unwrap();
        // A square is no paper size, and not turned.
        assert!(output("A4", 500., 500., 300.).is_err());
    }

    #[test]
    fn invalid_sizes_are_errors() {
        for size in [
            "",
            "A33",
            "30x40",
            "30cm",
            "0x10cm",
            "-1x5cm",
            "NaNxNaNmm",
            "infxinfmm",
        ] {
            let message = size.parse::<PaperSize>().unwrap_err().to_string();
            assert!(message.contains("30x40cm"), "{}", message);
        }
        assert!(output("A3", 0., 0., 300.).is_err());
        assert!(output("0.1x0.1mm", 1., 1., 10.).is_err());
    }
}
