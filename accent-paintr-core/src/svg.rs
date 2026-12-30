//! Paintings as SVG files.

use crate::{
    Gradient, Image, P2, PlacedImage, Result, World,
    canvas::{BlendMode, LineCorners, LineEnds},
    element::{Brush, Clip, Element, FillRule, GradientShape, Line, Method, count_same},
    encode::encode_pixel,
};
use lyon_path::{Path, PathEvent};
use palette::LinSrgba;
use std::{fmt::Write, rc::Rc};

/// Corners that are longer than this many line widths are cut off. SVG counts the whole corner, and
/// the rasterizer half of it, so this is twice its limit.
const MITER_LIMIT: f32 = 2. * Line::MITER_LIMIT;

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
    /// The last gradient, and how many there are.
    gradient: Option<Rc<Gradient>>,
    gradients: usize,
    /// The images that the file has already, and how often they were placed.
    images: Vec<Image>,
    places: usize,
    /// The last image and its place.
    place: Option<PlacedImage>,
    /// The clips around the last path, with the attributes that use them, and how many there are.
    clips: Vec<(Rc<Clip>, String)>,
    clip_count: usize,
    /// Whether a group with the last clip is open.
    in_group: bool,
    /// The most bytes of paths. With `--keep-paint`, a preview could collect them for hours.
    limit: usize,
    /// Whether there were more paths than that.
    is_full: bool,
    lost_shader: bool,
}

impl Svg {
    /// Without a paper, the file has the size of the world. The paper has a width and height in mm.
    pub fn new(world: &World, paper: Option<(f64, f64)>) -> Self {
        let (width, height) = (f64::from(world.width), f64::from(world.height));
        let (size, view) = match paper {
            Some(paper) => {
                // As in PNG files, a part of a millimeter can be cut off.
                let mm = (paper.0 / width).max(paper.1 / height);
                (
                    (format!("{}mm", paper.0), format!("{}mm", paper.1)),
                    (paper.0 / mm, paper.1 / mm),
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
            gradient: None,
            gradients: 0,
            images: vec![],
            places: 0,
            place: None,
            clips: vec![],
            clip_count: 0,
            in_group: false,
            limit: 1_000_000_000,
            is_full: false,
            lost_shader: false,
        }
    }

    /// Whether an element had a custom shader. SVG files cannot have them, so it has its plain color.
    pub fn has_lost_shader(&self) -> bool {
        self.lost_shader
    }

    /// Removes everything, for another frame.
    pub fn clear(&mut self) {
        self.paths.clear();
        self.gradient = None;
        self.gradients = 0;
        self.images.clear();
        self.places = 0;
        self.place = None;
        self.clips.clear();
        self.clip_count = 0;
        self.in_group = false;
        self.is_full = false;
    }

    /// Adds what was painted on a canvas.
    pub fn add(&mut self, elements: &[Element]) -> Result<()> {
        for element in elements {
            self.lost_shader |= element.has_shader();
            if self.is_full {
                return Ok(());
            }
            self.enter_clip(element.clip.as_ref());
            match &element.brush {
                Brush::Gradient(gradient) => {
                    self.add_gradient(gradient);
                    let paint = format!("url(#gradient-{})", self.gradients);
                    self.add_element(element, &paint, 1.);
                }
                Brush::Image(image) => {
                    self.add_image(image)?;
                    let paint = format!("url(#place-{})", self.places);
                    self.add_element(element, &paint, 1.);
                }
                Brush::Color => {
                    let (paint, alpha) = encode(element.color);
                    self.add_element(element, &paint, alpha);
                }
            }
        }
        self.enter_clip(None);
        Ok(())
    }

    /// Adds the clips around the next path, if they are not the same as before.
    fn enter_clip(&mut self, clip: Option<&Rc<Clip>>) {
        let clips = Clip::chain(clip);
        let same = count_same(self.clips.iter().map(|(clip, _)| clip), &clips);
        if same == self.clips.len() && same == clips.len() {
            return;
        }
        self.leave_group();
        self.clips.truncate(same);
        for clip in &clips[same..] {
            self.clip_count += 1;
            let outer = self.clips.last().map(|(_, look)| look.clone());
            let outer = outer.unwrap_or_default();
            // Programs that cut or print paths can use a `clipPath`, but it cannot have lines.
            let is_filled = |e: &Element| matches!(e.raster_method, Method::Fill(_));
            let look = if clip.shapes.iter().all(is_filled) && !outer.contains("mask") {
                let _ = writeln!(
                    self.paths,
                    "<clipPath id=\"clip-{}\"{}>",
                    self.clip_count, outer
                );
                for shape in &clip.shapes {
                    let rule = match shape.raster_method {
                        Method::Fill(FillRule::EvenOdd) => "evenodd",
                        _ => "nonzero",
                    };
                    let look = format!("clip-rule=\"{}\"", rule);
                    self.write_path(&look, &shape.path);
                }
                self.paths += "</clipPath>\n";
                format!(" clip-path=\"url(#clip-{})\"", self.clip_count)
            } else {
                let _ = writeln!(
                    self.paths,
                    "<mask id=\"clip-{}\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" \
                     width=\"{}\" height=\"{}\"><g{}>",
                    self.clip_count,
                    round(self.view.0, self.digits),
                    round(self.view.1, self.digits),
                    outer
                );
                for shape in &clip.shapes {
                    self.add_path(&shape.path, "#fff", 1., shape.raster_method, "");
                }
                self.paths += "</g></mask>\n";
                format!(" mask=\"url(#clip-{})\"", self.clip_count)
            };
            self.clips.push((clip.clone(), look));
        }
    }

    fn leave_group(&mut self) {
        if std::mem::take(&mut self.in_group) {
            self.paths += "</g>\n";
        }
    }

    fn add_element(&mut self, element: &Element, paint: &str, alpha: f32) {
        let clip = self.clips.last().map(|(_, look)| look.clone());
        let mut look = String::new();
        let mode = match element.blend {
            BlendMode::Normal => None,
            BlendMode::Multiply => Some("multiply"),
            BlendMode::Screen => Some("screen"),
            BlendMode::Add => Some("plus-lighter"),
        };
        match (mode, clip) {
            // In a group, a path would not be mixed with the paint below the group.
            (Some(mode), clip) => {
                self.leave_group();
                look = clip.unwrap_or_default();
                let _ = write!(look, " style=\"mix-blend-mode:{}\"", mode);
            }
            (None, Some(clip)) if !self.in_group => {
                let _ = writeln!(self.paths, "<g{}>", clip);
                self.in_group = true;
            }
            _ => {}
        }
        self.add_path(&element.path, paint, alpha, element.raster_method, &look);
    }

    /// Adds an image at its place. Each image is stored once.
    fn add_image(&mut self, placed: &PlacedImage) -> Result<()> {
        let is_same =
            |last: &PlacedImage| last.image.is_same(&placed.image) && last.rect == placed.rect;
        if self.is_full || self.place.as_ref().is_some_and(is_same) {
            return Ok(());
        }
        self.place = Some(placed.clone());
        let known = self.images.iter().position(|i| i.is_same(&placed.image));
        let (width, height) = placed.image.size();
        let index = match known {
            Some(index) => index,
            None => {
                let (kind, file) = placed.image.file()?;
                let _ = writeln!(
                    self.paths,
                    "<defs><image id=\"image-{}\" width=\"{}\" height=\"{}\" \
                     preserveAspectRatio=\"none\" href=\"data:{};base64,{}\"/></defs>",
                    self.images.len() + 1,
                    width,
                    height,
                    kind,
                    base64(&file)
                );
                self.images.push(placed.image.clone());
                self.images.len() - 1
            }
        };
        self.places += 1;
        let rect = placed.rect;
        let top = f64::from(rect.bottom_left.y) + f64::from(rect.height);
        // A pattern repeats, so it is as large as the whole file.
        let _ = writeln!(
            self.paths,
            "<pattern id=\"place-{}\" patternUnits=\"userSpaceOnUse\" width=\"{}\" height=\"{}\">\
             <use href=\"#image-{}\" transform=\"translate({} {}) scale({} {})\"/></pattern>",
            self.places,
            round(self.view.0, self.digits),
            round(self.view.1, self.digits),
            index + 1,
            round(rect.bottom_left.x.into(), self.digits),
            round(self.view.1 - top, self.digits),
            f64::from(rect.width) / f64::from(width),
            f64::from(rect.height) / f64::from(height)
        );
        Ok(())
    }

    /// Adds a gradient for the next paths, if it is not the same as before.
    fn add_gradient(&mut self, gradient: &Rc<Gradient>) {
        if self.is_full || self.gradient.as_ref() == Some(gradient) {
            return;
        }
        self.gradient = Some(gradient.clone());
        self.gradients += 1;
        let number = |number: f32| round(number.into(), self.digits);
        let height = |y: f32| round(self.view.1 - f64::from(y), self.digits);
        let (name, shape) = match gradient.shape() {
            GradientShape::Linear { from, to } => (
                "linearGradient",
                format!(
                    "x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
                    number(from.x),
                    height(from.y),
                    number(to.x),
                    height(to.y)
                ),
            ),
            GradientShape::Radial { center, radius } => (
                "radialGradient",
                format!(
                    "cx=\"{}\" cy=\"{}\" r=\"{}\"",
                    number(center.x),
                    height(center.y),
                    number(radius.max(0.))
                ),
            ),
        };
        let mut stops = String::new();
        for (place, color) in gradient.fine_colors() {
            let (paint, alpha) = encode(color);
            let _ = write!(
                stops,
                "<stop offset=\"{}\" stop-color=\"{}\"",
                round(place.into(), 5),
                paint
            );
            if alpha < 1. {
                let _ = write!(stops, " stop-opacity=\"{}\"", round(alpha.into(), 5));
            }
            stops += "/>";
        }
        let _ = writeln!(
            self.paths,
            "<{} id=\"gradient-{}\" gradientUnits=\"userSpaceOnUse\" {}>{}</{}>",
            name, self.gradients, shape, stops, name
        );
    }

    /// The look has more attributes, with a space before each.
    fn add_path(&mut self, path: &Path, paint: &str, alpha: f32, method: Method, more: &str) {
        let opacity = |name: &str| match alpha {
            1. => String::new(),
            _ => format!(" {}-opacity=\"{}\"", name, round(alpha.into(), 5)),
        };
        let mut look = match method {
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
        look += more;
        self.write_path(&look, path);
    }

    fn write_path(&mut self, look: &str, path: &Path) {
        if self.is_full {
            return;
        }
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
            let _ = writeln!(info, "{}: {}", escape(name), escape(text));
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

/// Makes any text safe inside of an element or an attribute. Leaves out characters that XML cannot have.
fn escape(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => safe += "&amp;",
            '<' => safe += "&lt;",
            '>' => safe += "&gt;",
            '"' => safe += "&quot;",
            '\'' => safe += "&#39;",
            '\t' | '\n' | '\r' => safe.push(letter),
            '\u{fffe}' | '\u{ffff}' => {}
            _ if letter.is_control() => {}
            _ => safe.push(letter),
        }
    }
    safe
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let byte = |i: usize| u32::from(part.get(i).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * i) & 63) as usize];
            text.push(if i <= part.len() { letter.into() } else { '=' });
        }
    }
    text
}

/// Returns a color for SVG and its opacity.
fn encode(color: LinSrgba) -> (String, f32) {
    let [red, green, blue, _] = encode_pixel::<u8>([color.red, color.green, color.blue, 1.]);
    let [.., alpha] = encode_pixel::<f32>([0., 0., 0., color.alpha]);
    (format!("#{:02x}{:02x}{:02x}", red, green, blue), alpha)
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
    use palette::LinSrgb;

    fn svg(width: f32, height: f32, scale: f32) -> Svg {
        let world = World {
            scale,
            ..World::new(width, height, 0)
        };
        Svg::new(&world, None)
    }

    #[test]
    fn files_are_encoded() {
        let texts = ["", "f", "fo", "foo", "foob"].map(|t| base64(t.as_bytes()));
        assert_eq!(texts, ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }

    #[test]
    fn texts_cannot_add_elements() {
        let texts = [("Title", "</metadata><script>\0a & 'b'\"é".to_string())];
        let file = svg(10., 10., 1.).file(&texts).unwrap();
        let safe = "Title: &lt;/metadata&gt;&lt;script&gt;a &amp; &#39;b&#39;&quot;é\n";
        assert!(file.contains(safe), "{}", file);
        assert_eq!(file.matches("</metadata>").count(), 1);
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
        let mut svg = svg(100., 50., 2.);
        assert_eq!(
            svg.outline(&path),
            "M0 50Q10 50 10 30C0.5 49 1.5 48 2.5 47Z"
        );

        let (paint, alpha) = encode(LinSrgba::new(1., 0., 0.5, 0.25));
        svg.add_path(
            &path,
            &paint,
            alpha,
            Method::Stroke(Line {
                width: 3.,
                ends: LineEnds::Flat,
                corners: LineCorners::Pointed,
            }),
            "",
        );
        let look = "fill=\"none\" stroke=\"#ff00bc\" stroke-width=\"1.5\" stroke-opacity=\"0.25\"";
        assert!(svg.paths.contains(look), "{}", svg.paths);
        svg.clear();
        let (paint, alpha) = encode(LinSrgba::new(f32::NAN, 9., -1., 2.));
        svg.add_path(&path, &paint, alpha, Method::Fill(FillRule::EvenOdd), "");
        assert!(
            svg.paths.starts_with("<path fill=\"#00ff00\" d="),
            "{}",
            svg.paths
        );
    }

    #[test]
    fn paths_share_a_gradient() {
        let mut svg = svg(100., 50., 1.);
        let white = LinSrgb::new(1., 1., 1.);
        let gradient = |x| {
            let gradient = Gradient::linear(P2::new(x, 0.), P2::new(20., 50.));
            Rc::new(gradient.color_alpha(0., white, 0.5).color(1., white))
        };
        for x in [10., 10., 30.] {
            svg.add_gradient(&gradient(x));
        }
        assert_eq!(svg.gradients, 2);
        let start = "<linearGradient id=\"gradient-1\" gradientUnits=\"userSpaceOnUse\" \
                     x1=\"10\" y1=\"50\" x2=\"20\" y2=\"0\">\
                     <stop offset=\"0\" stop-color=\"#ffffff\" stop-opacity=\"0.5\"/>";
        assert!(svg.paths.starts_with(start), "{}", svg.paths);
    }

    #[test]
    fn too_many_paths_give_an_error() {
        let mut path = Path::svg_builder();
        path.move_to(P2::new(0., 0.));
        path.line_to(P2::new(1., 1.));
        let path = path.build();
        let mut svg = svg(10., 650., 1.);
        svg.limit = 100;
        svg.add_path(&path, "#ffffff", 1., Method::Fill(FillRule::EvenOdd), "");
        assert!(svg.file(&[]).is_ok());
        for _ in 0..5 {
            svg.add_path(&path, "#ffffff", 1., Method::Fill(FillRule::EvenOdd), "");
        }
        assert!(svg.file(&[]).is_err());
        assert!(svg.paths.is_empty());
        svg.clear();
        assert!(svg.file(&[]).is_ok());
    }

    #[test]
    fn the_size_is_the_one_of_the_world_or_the_paper() {
        let start = |svg: Svg| svg.file(&[]).unwrap().lines().next().unwrap().to_string();
        let world = start(svg(30., 40.5, 7.));
        assert!(world.contains("width=\"30\" height=\"40.5\" viewBox=\"0 0 30 40.5\""));
        let paper = Svg::new(&World::new(42., 29.7, 0), Some((420., 297.)));
        let paper = start(paper);
        assert!(paper.contains("width=\"420mm\" height=\"297mm\" viewBox=\"0 0 42 29.7\""));
    }
}
