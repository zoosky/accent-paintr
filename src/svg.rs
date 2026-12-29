//! Paintings as SVG files.

use crate::{
    Gpu, P2, PaperSize, Result, World,
    canvas::{LineCorners, LineEnds},
    gpu::Element,
    raster::Method,
    render::encode_pixel,
};
use lyon_path::{Path, PathEvent};
use lyon_tessellation::FillRule;
use palette::LinSrgba;
use std::fmt::Write;

/// Corners that are longer than this many line widths are cut off. SVG counts the whole corner, and
/// the rasterizer half of it, so this is twice its limit.
const MITER_LIMIT: f32 = 2. * crate::raster::MITER_LIMIT;

/// Collects paths and writes them as an SVG file.
pub struct Svg {
    /// The width and height that the file asks for.
    size: (String, String),
    /// The part of the world that the file shows.
    view: (f64, f64),
    /// The canvas multiplies all numbers with this.
    scale: f64,
    /// How many digits after the point the numbers have.
    digits: usize,
    paths: String,
    /// The most bytes of paths. With `--keep-paint`, a preview could collect them for hours.
    limit: usize,
    /// Whether there were more paths than that.
    is_full: bool,
    warned: bool,
}

impl Svg {
    pub fn new(world: &World, paper: Option<PaperSize>) -> Self {
        let (width, height) = (f64::from(world.width), f64::from(world.height));
        let (size, view) = match paper {
            Some(paper) => {
                let paper = paper.turned(world);
                // As in PNG files, a part of a millimeter can be cut off.
                let mm = (paper.width / width).max(paper.height / height);
                (
                    (format!("{}mm", paper.width), format!("{}mm", paper.height)),
                    (paper.width / mm, paper.height / mm),
                )
            }
            None => ((width.to_string(), height.to_string()), (width, height)),
        };
        Self {
            size,
            view,
            scale: f64::from(world.scale),
            // As many as the numbers of the canvas have, which are precise to about 7 digits.
            digits: (6. - width.max(height).log10().floor()).clamp(0., 40.) as usize,
            paths: String::new(),
            limit: 1_000_000_000,
            is_full: false,
            warned: false,
        }
    }

    pub fn clear(&mut self) {
        self.paths.clear();
        self.is_full = false;
    }

    /// Adds what was painted on a canvas. Warns once if a custom shader gets lost.
    pub fn add(&mut self, elements: &[Element], gpu: &Gpu) {
        for element in elements {
            if !self.warned && !gpu.is_default(&element.shader) {
                eprintln!(
                    "SVG files cannot have custom shaders. The paths get their plain color instead."
                );
                self.warned = true;
            }
            self.add_path(&element.path, element.color, element.raster_method);
        }
    }

    fn add_path(&mut self, path: &Path, color: LinSrgba, method: Method) {
        if self.is_full {
            return;
        }
        let [red, green, blue, _] = encode_pixel::<u8>([color.red, color.green, color.blue, 1.]);
        let paint = format!("#{:02x}{:02x}{:02x}", red, green, blue);
        let [.., alpha] = encode_pixel::<f32>([0., 0., 0., color.alpha]);
        let opacity = |name: &str| match alpha {
            1. => String::new(),
            _ => format!(" {}-opacity=\"{}\"", name, round(alpha.into(), 5)),
        };
        let look = match method {
            Method::Fill(rule) => format!(
                "fill=\"{}\"{}{}",
                paint,
                match rule {
                    FillRule::EvenOdd => "",
                    FillRule::NonZero => " fill-rule=\"nonzero\"",
                },
                opacity("fill")
            ),
            Method::Stroke(line) => format!(
                "fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"{}{}{}",
                paint,
                round(f64::from(line.width.abs()) / self.scale, self.digits + 3),
                match line.ends {
                    LineEnds::Flat => "",
                    LineEnds::Round => " stroke-linecap=\"round\"",
                    LineEnds::Square => " stroke-linecap=\"square\"",
                },
                match line.corners {
                    LineCorners::Pointed => "",
                    LineCorners::Round => " stroke-linejoin=\"round\"",
                    LineCorners::Cut => " stroke-linejoin=\"bevel\"",
                },
                opacity("stroke")
            ),
        };
        let _ = writeln!(self.paths, "<path {} d=\"{}\"/>", look, self.outline(path));
        if self.paths.len() > self.limit {
            self.is_full = true;
            self.paths = String::new();
        }
    }

    fn outline(&self, path: &Path) -> String {
        // SVG has its origin at the top left.
        let point = |p: P2| {
            let x = f64::from(p.x) / self.scale;
            let y = self.view.1 - f64::from(p.y) / self.scale;
            format!("{} {}", round(x, self.digits), round(y, self.digits))
        };
        let mut text = String::new();
        for event in path {
            let _ = match event {
                PathEvent::Begin { at } => write!(text, "M{}", point(at)),
                PathEvent::Line { to, .. } => write!(text, "L{}", point(to)),
                PathEvent::Quadratic { ctrl, to, .. } => {
                    write!(text, "Q{} {}", point(ctrl), point(to))
                }
                PathEvent::Cubic {
                    ctrl1, ctrl2, to, ..
                } => write!(text, "C{} {} {}", point(ctrl1), point(ctrl2), point(to)),
                PathEvent::End { close: true, .. } => write!(text, "Z"),
                PathEvent::End { close: false, .. } => Ok(()),
            };
        }
        text
    }

    /// Returns the file. The names and values say how it was painted.
    pub fn file(&self, texts: &[(&str, String)]) -> Result<String> {
        if self.is_full {
            anyhow::bail!(
                "the SVG file would be larger than {} MB, because it has too many paths",
                self.limit / 1_000_000
            );
        }
        let mut info = String::new();
        for (name, text) in texts {
            let _ = writeln!(info, "{}: {}", name, text);
        }
        Ok(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" \
             viewBox=\"0 0 {} {}\" fill-rule=\"evenodd\" stroke-miterlimit=\"{}\">\n\
             <metadata>\n{}</metadata>\n{}</svg>\n",
            self.size.0,
            self.size.1,
            round(self.view.0, self.digits),
            round(self.view.1, self.digits),
            MITER_LIMIT,
            info,
            self.paths
        ))
    }
}

/// Writes a number with up to this many digits after the point.
fn round(number: f64, digits: usize) -> String {
    let text = format!("{:.*}", digits, number);
    let text = match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.'),
        false => &text,
    };
    if text == "-0" { "0" } else { text }.to_string()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{Options, raster::Line};
    use clap::Parser;

    fn svg(args: &str) -> Svg {
        let options = Options::parse_from(format!("test {}", args).split(' '));
        Svg::new(&options.world, options.size)
    }

    #[test]
    fn numbers_are_short() {
        assert_eq!(round(100., 0), "100");
        assert_eq!(round(100., 4), "100");
        assert_eq!(round(0.70000005, 4), "0.7");
        assert_eq!(round(-0.00001, 4), "0");
    }

    #[test]
    fn curves_stay_curves_in_world_units() {
        let mut path = Path::svg_builder();
        path.move_to(P2::new(0., 0.));
        path.quadratic_bezier_to(P2::new(20., 0.), P2::new(20., 40.));
        path.cubic_bezier_to(P2::new(1., 2.), P2::new(3., 4.), P2::new(5., 6.));
        path.close();
        let path = path.build();
        let mut svg = svg("--width 100 --height 50 --scale 2");
        assert_eq!(
            svg.outline(&path),
            "M0 50Q10 50 10 30C0.5 49 1.5 48 2.5 47Z"
        );

        svg.add_path(
            &path,
            LinSrgba::new(1., 0., 0.5, 0.25),
            Method::Stroke(Line {
                width: 3.,
                ends: LineEnds::Flat,
                corners: LineCorners::Pointed,
            }),
        );
        let look = "fill=\"none\" stroke=\"#ff00bc\" stroke-width=\"1.5\" stroke-opacity=\"0.25\"";
        assert!(svg.paths.contains(look), "{}", svg.paths);
        svg.clear();
        svg.add_path(
            &path,
            LinSrgba::new(f32::NAN, 9., -1., 2.),
            Method::Fill(FillRule::EvenOdd),
        );
        assert!(
            svg.paths.starts_with("<path fill=\"#00ff00\" d="),
            "{}",
            svg.paths
        );
    }

    #[test]
    fn too_many_paths_give_an_error() {
        let mut path = Path::svg_builder();
        path.move_to(P2::new(0., 0.));
        path.line_to(P2::new(1., 1.));
        let path = path.build();
        let mut svg = svg("--width 10");
        svg.limit = 100;
        let white = LinSrgba::new(1., 1., 1., 1.);
        svg.add_path(&path, white, Method::Fill(FillRule::EvenOdd));
        assert!(svg.file(&[]).is_ok());
        for _ in 0..5 {
            svg.add_path(&path, white, Method::Fill(FillRule::EvenOdd));
        }
        assert!(svg.file(&[]).is_err());
        assert!(svg.paths.is_empty());
        svg.clear();
        assert!(svg.file(&[]).is_ok());
    }

    #[test]
    fn the_size_is_the_one_of_the_world_or_the_paper() {
        let start = |args: &str| {
            svg(args)
                .file(&[])
                .unwrap()
                .lines()
                .next()
                .unwrap()
                .to_string()
        };
        let world = start("--width 30 --height 40.5 --scale 7");
        assert!(world.contains("width=\"30\" height=\"40.5\" viewBox=\"0 0 30 40.5\""));
        // Turned to match the world.
        let paper = start("--width 420 --height 297 --size A3");
        assert!(paper.contains("width=\"420mm\" height=\"297mm\" viewBox=\"0 0 420 297\""));
    }
}
