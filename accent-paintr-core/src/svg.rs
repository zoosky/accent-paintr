//! Paintings as SVG, for files and for web pages.

use crate::{
    Gradient, Image, P2, Picture, PlacedImage, Result, World,
    canvas::{BlendMode, LineCorners, LineEnds},
    element::{Brush, Clip, Element, FillRule, GradientShape, Line, Method, count_same},
    encode::encode_pixel,
    look::Look,
};
use lyon_path::{Path, PathEvent};
use palette::LinSrgba;
use std::{fmt::Write, rc::Rc};

/// Corners that are longer than this many line widths are cut off. SVG counts the whole corner, and
/// the rasterizer half of it, so this is twice its limit.
const MITER_LIMIT: f32 = 2. * Line::MITER_LIMIT;

/// The most paths that show a photo together. Each counts as two nodes, and resvg reads at most a million.
const MAX_JOINED: usize = 10_000;

/// How a picture fits into a web page, for `Picture::svg`.
#[derive(Debug, Clone)]
pub struct SvgOptions {
    /// All ids in the picture start with this. Each picture in a page needs another one, or else it
    /// uses the gradients of the first.
    pub prefix: String,
    /// The width on the screen in CSS pixels. It sets the size of the picture and how precise its
    /// numbers are. If it is not set, it is the width of the world.
    pub width: Option<f32>,
    /// The most bytes that the picture can have.
    pub limit: usize,
    /// What screen readers say. Without this and the next text, it is `Picture::description`.
    pub title: Option<String>,
    /// More about the picture, for screen readers.
    pub description: Option<String>,
}

impl SvgOptions {
    /// Returns options with a limit of 200 kB. The prefix can have letters from a to z, digits, `-`
    /// and `_`.
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            width: None,
            limit: 200_000,
            title: None,
            description: None,
        }
    }

    fn check(&self) -> Result<()> {
        let is_allowed = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
        if self.prefix.is_empty() || !self.prefix.chars().all(is_allowed) {
            anyhow::bail!(
                "the prefix for ids needs letters from a to z, digits, - or _, but it is {:?}",
                self.prefix
            );
        }
        if let Some(width) = self.width
            && !(width.is_finite() && width > 0.)
        {
            anyhow::bail!(
                "the width of the picture must be above 0, but it is {}",
                width
            );
        }
        Ok(())
    }
}

/// Collects paths and writes them as an SVG file.
pub struct Svg {
    /// All ids start with it.
    prefix: String,
    /// Whether images with a link are not stored in the file.
    uses_links: bool,
    /// The pixels per unit of the world, if the program that draws the file does not smooth images that
    /// it makes smaller. Such images are stored smaller then.
    pixels: Option<f64>,
    /// Whether to go on after the limit, to know how large the picture would be.
    is_counting: bool,
    /// The bytes of paths that were left out.
    dropped: usize,
    /// The width and height that the file asks for.
    size: (String, String),
    /// The part of the world that the file shows.
    view: (f64, f64),
    /// The canvas multiplies all numbers with this.
    scale: f64,
    /// How many digits after the point the numbers have.
    digits: usize,
    /// The same for the size of the whole picture, and for values that others are multiplied with.
    fine_digits: usize,
    paths: String,
    /// The last gradient, and how many there are.
    gradient: Option<Rc<Gradient>>,
    gradients: usize,
    /// The images that the file has already, the size they are stored with, and how often they were placed.
    images: Vec<(Image, (u32, u32))>,
    /// The looks of images that the file has already.
    looks: Vec<Look>,
    /// How many bytes of the paths are images.
    image_bytes: usize,
    /// How many groups of paths show a photo together.
    joined: usize,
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
        // As many as the numbers of the canvas have, which are precise to about 7 digits.
        let digits = (6. - width.max(height).log10().floor()).clamp(0., 40.) as usize;
        Self {
            prefix: String::new(),
            uses_links: false,
            pixels: None,
            is_counting: false,
            dropped: 0,
            size,
            view,
            scale: f64::from(world.scale),
            digits,
            fine_digits: digits,
            paths: String::new(),
            gradient: None,
            gradients: 0,
            images: vec![],
            looks: vec![],
            image_bytes: 0,
            joined: 0,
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

    /// For drawing the picture with this many pixels per unit of the world.
    #[cfg(feature = "pixels")]
    pub(crate) fn for_pixels(world: &World, pixels: f64) -> Self {
        Self {
            pixels: Some(pixels),
            ..Self::new(world, None)
        }
    }

    /// For a picture in a web page.
    fn for_page(world: &World, options: &SvgOptions) -> Self {
        let file = Self::new(world, None);
        let width = options.width.unwrap_or(world.width);
        let pixels = f64::from(width) / f64::from(world.width);
        let height = f64::from(world.height) * pixels;
        // Points are off by at most a twentieth of a pixel.
        let digits = (10. * pixels).log10().ceil().max(0.) as usize;
        Self {
            prefix: format!("{}-", options.prefix),
            uses_links: true,
            is_counting: true,
            size: (width.to_string(), round(height, 2)),
            digits: digits.min(file.digits),
            limit: options.limit,
            ..file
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
        self.looks.clear();
        self.image_bytes = 0;
        self.joined = 0;
        self.places = 0;
        self.place = None;
        self.clips.clear();
        self.clip_count = 0;
        self.in_group = false;
        self.is_full = false;
        self.dropped = 0;
    }

    /// Whether more paths would be of no use.
    fn is_closed(&self) -> bool {
        self.is_full && !self.is_counting
    }

    /// Adds what was painted on a canvas.
    pub fn add(&mut self, elements: &[Element]) -> Result<()> {
        self.add_part(elements, usize::MAX).map(|_| ())
    }

    /// Adds elements until the paths have this many bytes, without the images. Returns how many it
    /// added, which is at least one.
    pub(crate) fn add_part(&mut self, elements: &[Element], size: usize) -> Result<usize> {
        let mut added = 0;
        while added < elements.len() && self.paths.len().saturating_sub(self.image_bytes) < size {
            let rest = &elements[added..];
            let element = &rest[0];
            self.lost_shader |= element.has_shader();
            if self.is_closed() {
                return Ok(elements.len());
            }
            self.enter_clip(element.clip.as_ref());
            added += 1;
            match &element.brush {
                Brush::Gradient(gradient) => {
                    self.add_gradient(gradient);
                    let paint = format!("url(#{}gradient-{})", self.prefix, self.gradients);
                    self.add_element(element, &paint, 1.);
                }
                Brush::Image(image) => {
                    self.add_image(image)?;
                    let paint = format!("url(#{}place-{})", self.prefix, self.places);
                    match self.count_joined(rest) {
                        0 | 1 => self.add_element(element, &paint, 1.),
                        count => {
                            self.add_joined(&rest[..count], &paint);
                            added += count - 1;
                        }
                    }
                }
                Brush::Color => {
                    let (paint, alpha) = encode(element.color);
                    self.add_element(element, &paint, alpha);
                }
            }
        }
        self.enter_clip(None);
        Ok(added)
    }

    /// Returns how many elements at the start can be painted at once, because they show the same photo.
    /// Programs that draw the file would paint the whole photo again for each. With transparent
    /// pixels, it matters how often a place is painted.
    fn count_joined(&self, elements: &[Element]) -> usize {
        let Brush::Image(first) = &elements[0].brush else {
            return 0;
        };
        if self.pixels.is_none() {
            return 0;
        }
        let clip = elements[0].clip.as_ref().map(Rc::as_ptr);
        let count = elements
            .iter()
            .take(MAX_JOINED)
            .take_while(|element| {
                let is_same = match &element.brush {
                    Brush::Image(image) => {
                        image.image.is_same(&first.image) && image.rect == first.rect
                    }
                    _ => false,
                };
                is_same
                    && element.blend == BlendMode::Normal
                    && element.clip.as_ref().map(Rc::as_ptr) == clip
            })
            .count();
        // This looks at all pixels, so it comes last.
        if count > 1 && first.image.is_opaque() {
            count
        } else {
            0
        }
    }

    /// Paints the photo once, where the elements are.
    fn add_joined(&mut self, elements: &[Element], paint: &str) {
        self.enter_group();
        self.joined += 1;
        let size = format!(
            "width=\"{}\" height=\"{}\"",
            round(self.view.0, self.fine_digits),
            round(self.view.1, self.fine_digits)
        );
        let _ = writeln!(
            self.paths,
            "<mask id=\"joined-{}\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" {}>",
            self.joined, size
        );
        for element in elements {
            self.add_path(&element.path, "#fff", 1., element.raster_method, "");
        }
        let _ = writeln!(
            self.paths,
            "</mask><rect {} fill=\"{}\" mask=\"url(#joined-{})\"/>",
            size, paint, self.joined
        );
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
            let look = if clip.shapes.iter().all(is_filled) && !outer.starts_with(" mask") {
                let _ = writeln!(
                    self.paths,
                    "<clipPath id=\"{}clip-{}\"{}>",
                    self.prefix, self.clip_count, outer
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
                format!(
                    " clip-path=\"url(#{}clip-{})\"",
                    self.prefix, self.clip_count
                )
            } else {
                let _ = writeln!(
                    self.paths,
                    "<mask id=\"{}clip-{}\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" \
                     width=\"{}\" height=\"{}\"><g{}>",
                    self.prefix,
                    self.clip_count,
                    round(self.view.0, self.fine_digits),
                    round(self.view.1, self.fine_digits),
                    outer
                );
                for shape in &clip.shapes {
                    self.add_path(&shape.path, "#fff", 1., shape.raster_method, "");
                }
                self.paths += "</g></mask>\n";
                format!(" mask=\"url(#{}clip-{})\"", self.prefix, self.clip_count)
            };
            self.clips.push((clip.clone(), look));
        }
    }

    /// Opens a group with the last clip, if there is one.
    fn enter_group(&mut self) {
        if let Some((_, clip)) = self.clips.last()
            && !self.in_group
        {
            let _ = writeln!(self.paths, "<g{}>", clip);
            self.in_group = true;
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
            (None, _) => self.enter_group(),
        }
        self.add_path(&element.path, paint, alpha, element.raster_method, &look);
    }

    /// Adds an image at its place. Each image is stored once.
    fn add_image(&mut self, placed: &PlacedImage) -> Result<()> {
        let has_link = |image: &Image| !self.uses_links || image.link() == placed.image.link();
        let is_same = |last: &PlacedImage| {
            last.image.is_same(&placed.image) && has_link(&last.image) && last.rect == placed.rect
        };
        if self.is_closed() || self.place.as_ref().is_some_and(is_same) {
            return Ok(());
        }
        let size = self.stored_size(placed);
        // A smaller version has its look in its pixels. Others are stored as they were before it.
        let (source, look) = match size == placed.image.size() {
            true => placed.image.original(),
            false => (placed.image.clone(), None),
        };
        let is_stored = |(image, stored): &(Image, (u32, u32))| {
            image.is_same_file(&source) && has_link(image) && *stored == size
        };
        let known = self.images.iter().position(is_stored);
        self.place = Some(placed.clone());
        let (width, height) = placed.image.size();
        let index = match known {
            Some(index) => index,
            None => {
                let address = match source.link() {
                    Some(link) if self.uses_links => escape(link),
                    _ => {
                        let (kind, file) = source.shrunken(size).file()?;
                        format!("data:{};base64,{}", kind, base64(&file))
                    }
                };
                self.image_bytes += address.len();
                // Nobody knows if a file that is only a link really has this size, so cut it instead of
                // pressing it.
                let fit = match source.is_only_link() {
                    true => "xMidYMid slice",
                    false => "none",
                };
                let _ = writeln!(
                    self.paths,
                    "<defs><image id=\"{}image-{}\" width=\"{}\" height=\"{}\" \
                     preserveAspectRatio=\"{}\" href=\"{}\"/></defs>",
                    self.prefix,
                    self.images.len() + 1,
                    width,
                    height,
                    fit,
                    address
                );
                self.images.push((source, size));
                self.images.len() - 1
            }
        };
        let filter = look.map_or(String::new(), |look| self.add_look(look));
        self.places += 1;
        let rect = placed.rect;
        let top = f64::from(rect.bottom_left.y) + f64::from(rect.height);
        // A pattern repeats, so it is as large as the whole file.
        let _ = writeln!(
            self.paths,
            "<pattern id=\"{0}place-{1}\" patternUnits=\"userSpaceOnUse\" width=\"{2}\" height=\"{3}\">\
             <use href=\"#{0}image-{4}\" transform=\"translate({5} {6}) scale({7} {8})\"{9}/></pattern>",
            self.prefix,
            self.places,
            round(self.view.0, self.fine_digits),
            round(self.view.1, self.fine_digits),
            index + 1,
            round(rect.bottom_left.x.into(), self.digits),
            round(self.view.1 - top, self.digits),
            f64::from(rect.width) / f64::from(width),
            f64::from(rect.height) / f64::from(height),
            filter
        );
        Ok(())
    }

    /// Adds a filter for a look, if it is not there already. Returns the attribute that uses it.
    fn add_look(&mut self, look: Look) -> String {
        let index = match self.looks.iter().position(|known| *known == look) {
            Some(index) => index,
            None => {
                self.looks.push(look);
                // Without the last attribute, programs calculate in linear light. The filter is larger
                // than the image, because some programs cut it to whole pixels.
                let _ = writeln!(
                    self.paths,
                    "<filter id=\"{}look-{}\" x=\"-.1\" y=\"-.1\" width=\"1.2\" height=\"1.2\" \
                     color-interpolation-filters=\"sRGB\">{}</filter>",
                    self.prefix,
                    self.looks.len(),
                    look.filter()
                );
                self.looks.len() - 1
            }
        };
        format!(" filter=\"url(#{}look-{})\"", self.prefix, index + 1)
    }

    /// Returns the width and height to store an image with. If it is shown with less than half of its
    /// pixels in a direction, these are the pixels on the screen.
    fn stored_size(&self, placed: &PlacedImage) -> (u32, u32) {
        let (width, height) = placed.image.size();
        let Some(pixels) = self.pixels else {
            return (width, height);
        };
        let fit = |side: u32, place: f32| {
            let shown = (f64::from(place.abs()) * pixels).ceil().max(1.);
            match shown * 2. <= f64::from(side) {
                true => shown as u32,
                false => side,
            }
        };
        (
            fit(width, placed.rect.width),
            fit(height, placed.rect.height),
        )
    }

    /// Adds a gradient for the next paths, if it is not the same as before.
    fn add_gradient(&mut self, gradient: &Rc<Gradient>) {
        if self.is_closed() || self.gradient.as_ref() == Some(gradient) {
            return;
        }
        self.gradient = Some(gradient.clone());
        self.gradients += 1;
        // A small error at the ends of a short gradient is a large one at the edge of the shape.
        let number = |number: f32| round(number.into(), self.fine_digits);
        let height = |y: f32| round(self.view.1 - f64::from(y), self.fine_digits);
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
            "<{} id=\"{}gradient-{}\" gradientUnits=\"userSpaceOnUse\" {}>{}</{}>",
            name, self.prefix, self.gradients, shape, stops, name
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
                round(
                    f64::from(line.width.abs()) / self.scale,
                    self.fine_digits + 3
                ),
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
        if self.is_closed() {
            return;
        }
        let _ = writeln!(self.paths, "<path {} d=\"{}\"/>", look, self.outline(path));
        if self.is_full || self.paths.len() > self.limit {
            self.is_full = true;
            self.dropped += self.paths.len();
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

/// Returns a painted picture for a web page.
pub(crate) fn page(picture: &Picture, options: &SvgOptions) -> Result<String> {
    options.check()?;
    let mut svg = Svg::for_page(picture.world(), options);
    svg.add(picture.canvas().elements())?;

    let title = match (&options.title, &options.description) {
        (None, None) => picture.description(),
        (title, _) => title.as_deref(),
    };
    let mut texts = String::new();
    let mut look = String::new();
    for (element, attribute, text) in [
        ("title", "aria-labelledby", title),
        ("desc", "aria-describedby", options.description.as_deref()),
    ] {
        if let Some(text) = text {
            let id = format!("{}-{}", options.prefix, element);
            let _ = write!(look, " {}=\"{}\"", attribute, id);
            let _ = write!(
                texts,
                "<{0} id=\"{1}\">{2}</{0}>",
                element,
                id,
                escape(text)
            );
        }
    }
    if !look.is_empty() {
        look.insert_str(0, " role=\"img\"");
    }
    let page = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" \
         viewBox=\"0 0 {} {}\" fill-rule=\"evenodd\" stroke-miterlimit=\"{}\"{}>{}\n{}</svg>",
        svg.size.0,
        svg.size.1,
        round(svg.view.0, svg.fine_digits),
        round(svg.view.1, svg.fine_digits),
        MITER_LIMIT,
        look,
        texts,
        svg.paths
    );
    let size = page.len() + svg.dropped;
    if size > options.limit {
        anyhow::bail!(
            "the picture would have {} bytes as SVG, but the limit is {}",
            size,
            options.limit
        );
    }
    Ok(page)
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
