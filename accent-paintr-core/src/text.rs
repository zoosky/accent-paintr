//! Text from font files.

use crate::{Angle, Canvas, Joined, P2, Paint, Result, Rotate, Scale, Translate, V2};
use harfrust::{Buffer, ShapeOptions, ShaperFont, shape};
use lyon_path::{Path, PathEvent, builder::WithSvg, math::Transform, path::BuilderImpl};
use skrifa::{DrawMemory, GlyphId, PathSink, ScalerFont};

/// A font from a TTF or OTF file.
///
/// Fonts of the system cannot be used, because they differ between computers.
#[derive(Clone)]
pub struct Font {
    font: skrifa::Font,
    units_per_em: f32,
}

impl Font {
    /// Reads a font file.
    pub fn load(file: impl AsRef<std::path::Path>) -> Result<Self> {
        let file = file.as_ref();
        std::fs::read(file)
            .map_err(anyhow::Error::from)
            .and_then(Self::from_bytes)
            .map_err(|e| anyhow::anyhow!("could not load the font {}: {}", file.display(), e))
    }

    /// Uses the content of a font file, for example from `include_bytes!`.
    pub fn from_bytes(content: impl Into<Vec<u8>>) -> Result<Self> {
        let font = skrifa::Font::new(content.into(), 0)
            .ok_or_else(|| anyhow::anyhow!("this is not a TTF or OTF font"))?;
        let units_per_em = f32::from(font.units_per_em());
        Ok(Self { font, units_per_em })
    }

    /// Returns a line of text that starts at the origin.
    ///
    /// The size is the one that other programs call font size. Capital letters are lower, see
    /// `capital_height`. If the font does not have one of the characters, there is an error.
    pub fn text(&self, text: &str, size: f32) -> Result<Text> {
        if !(size.is_finite() && size > 0.) {
            anyhow::bail!("the font size must be above 0, but it is {}", size);
        }
        if text.contains(char::is_control) {
            anyhow::bail!(
                "{:?} has a line break or tab, but a text is a single line",
                text
            );
        }
        let mut buffer = Buffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        let font = ShaperFont::new(&self.font).with_scale(i32::from(self.font.units_per_em()));
        shape(&font, &mut buffer, ShapeOptions::new())
            .map_err(|e| anyhow::anyhow!("could not set the text {:?}: {:?}", text, e))?;

        let scale = size / self.units_per_em;
        let scaler = self.scaler();
        let mut letters = vec![];
        let mut start = P2::origin();
        let glyphs: Vec<_> = buffer
            .glyph_infos()
            .iter()
            .zip(buffer.glyph_positions())
            .collect();
        // An accent can be a glyph of its own, but it belongs to its letter.
        for glyphs in glyphs.chunk_by(|a, b| a.0.cluster == b.0.cluster) {
            let from = glyphs[0].0.cluster;
            // Some scripts go from right to left, so the next letter can be the one before.
            let clusters = buffer.glyph_infos().iter().map(|info| info.cluster);
            let to = clusters.filter(|c| *c > from).min();
            let to = to.map_or(text.len(), |to| to as usize);
            let character = &text[from as usize..to];
            let mut pen = Pen {
                path: Path::svg_builder(),
                origin: start,
                scale,
            };
            let mut end = start;
            for (info, position) in glyphs {
                if info.glyph_id == 0 {
                    anyhow::bail!("the font does not have all of {:?}", character);
                }
                let vector = |x: i32, y: i32| V2::new(x as f32, y as f32) * scale;
                pen.origin = end + vector(position.x_offset, position.y_offset);
                if let Some(outline) = scaler.outline(GlyphId::new(info.glyph_id)) {
                    outline
                        .draw(DrawMemory::Scratch, &mut pen)
                        .map_err(|e| anyhow::anyhow!("could not read {:?}: {}", character, e))?;
                }
                end += vector(position.x_advance, position.y_advance);
            }
            let path = pen.path.build();
            if has_area(&path) {
                letters.push(Letter { path, start, end });
            } else if end != start && !character.chars().all(is_blank) {
                anyhow::bail!(
                    "the font has {:?} only as an image, which has no outline",
                    character
                );
            }
            start = end;
        }
        Ok(Text {
            letters,
            start: P2::origin(),
            end: start,
        })
    }

    /// Draws in the units of the font. A few old fonts have wrong shapes if there is no size.
    fn scaler(&self) -> ScalerFont {
        ScalerFont::unhinted(self.font.clone(), Some(self.units_per_em))
    }

    /// Returns the height of capital letters for a font size.
    pub fn capital_height(&self, size: f32) -> f32 {
        let height = self.scaler().metrics().cap_height();
        // Old fonts do not say it. This is close for most.
        height
            .filter(|h| *h > 0.)
            .unwrap_or(0.7 * self.units_per_em)
            * size
            / self.units_per_em
    }
}

/// Whether there is anything to fill. Some fonts with images have a line instead of an outline.
fn has_area(path: &Path) -> bool {
    let mut start = P2::origin();
    let mut side = V2::zero();
    path.iter().any(|event| {
        let points = match event {
            PathEvent::Begin { at } => {
                start = at;
                side = V2::zero();
                return false;
            }
            PathEvent::Line { to, .. } => vec![to],
            PathEvent::Quadratic { ctrl, to, .. } => vec![ctrl, to],
            PathEvent::Cubic {
                ctrl1, ctrl2, to, ..
            } => vec![ctrl1, ctrl2, to],
            PathEvent::End { .. } => return false,
        };
        points.into_iter().any(|point| {
            let next = point - start;
            if side == V2::zero() {
                side = next;
            }
            side.cross(next) != 0.
        })
    })
}

/// Whether a character has a width, but nothing to paint.
fn is_blank(character: char) -> bool {
    // An empty Braille pattern.
    character.is_whitespace() || character == '\u{2800}'
}

/// Draws the outline of a letter.
struct Pen {
    path: WithSvg<BuilderImpl>,
    origin: P2,
    scale: f32,
}

impl Pen {
    fn point(&self, x: f32, y: f32) -> P2 {
        self.origin + V2::new(x, y) * self.scale
    }
}

impl PathSink for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.point(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.point(x, y));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let (ctrl, to) = (self.point(cx0, cy0), self.point(x, y));
        self.path.quadratic_bezier_to(ctrl, to);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let (ctrl1, ctrl2) = (self.point(cx0, cy0), self.point(cx1, cy1));
        self.path.cubic_bezier_to(ctrl1, ctrl2, self.point(x, y));
    }

    fn close(&mut self) {
        self.path.close();
    }
}

/// Which part of a text is at a point.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// A line of text. Its letters are one path.
#[derive(Debug, Clone)]
pub struct Text {
    letters: Vec<Letter>,
    start: P2,
    end: P2,
}

impl Text {
    /// Moves the left end, the center or the right end of the text to a point. The point is on the
    /// line that the letters stand on.
    pub fn at(self, point: P2, align: Align) -> Self {
        let part = match align {
            Align::Left => 0.,
            Align::Center => 0.5,
            Align::Right => 1.,
        };
        let now = self.start.lerp(self.end, part);
        self.translate(point - now)
    }

    /// Returns the width of the text.
    pub fn width(&self) -> f32 {
        (self.end - self.start).length()
    }

    /// Returns the letters, from left to right. Spaces are left out, and some fonts join letters.
    pub fn letters(&self) -> &[Letter] {
        &self.letters
    }

    fn change(mut self, transform: &Transform) -> Self {
        for letter in &mut self.letters {
            *letter = letter.clone().change(transform);
        }
        self.start = transform.transform_point(self.start);
        self.end = transform.transform_point(self.end);
        self
    }
}

/// A letter of a text.
#[derive(Debug, Clone)]
pub struct Letter {
    path: Path,
    start: P2,
    end: P2,
}

impl Letter {
    /// Returns the point halfway between the letter before and after, on the line that the letters
    /// stand on.
    pub fn center(&self) -> P2 {
        self.start.lerp(self.end, 0.5)
    }

    /// Returns the lines and curves around the letter. Letters with holes have more than one part.
    ///
    /// Use `Joined` to fill them, because parts can lie on top of each other.
    pub fn outline(&self) -> impl Iterator<Item = PathEvent> + Clone + '_ {
        self.path.iter()
    }

    fn change(self, transform: &Transform) -> Self {
        Self {
            path: self.path.transformed(transform),
            start: transform.transform_point(self.start),
            end: transform.transform_point(self.end),
        }
    }
}

impl Paint for Text {
    fn paint(&self, canvas: &mut Canvas) {
        // Without letters, a path that was there before would be painted.
        canvas.clear_path();
        Joined(self.letters.iter().flat_map(|l| l.path.iter())).paint(canvas);
    }
}

impl Paint for Letter {
    fn paint(&self, canvas: &mut Canvas) {
        Joined(self.outline()).paint(canvas);
    }
}

fn rotation(pivot: P2, theta: Angle) -> Transform {
    Transform::translation(-pivot.x, -pivot.y)
        .then_rotate(theta)
        .then_translate(pivot.to_vector())
}

/// Scales around a point on the line that the letters stand on.
fn scaling(center: P2, factor: f32) -> Transform {
    Transform::translation(-center.x, -center.y)
        .then_scale(factor, factor)
        .then_translate(center.to_vector())
}

impl Translate for Text {
    fn translate(self, translation: V2) -> Self {
        self.change(&Transform::translation(translation.x, translation.y))
    }
}

impl Rotate for Text {
    fn rotate(self, pivot: P2, theta: Angle) -> Self {
        self.change(&rotation(pivot, theta))
    }
}

impl Scale for Text {
    /// Scales around the center of the line that the letters stand on.
    fn scale(self, factor: f32) -> Self {
        let center = self.start.lerp(self.end, 0.5);
        self.change(&scaling(center, factor))
    }
}

impl Translate for Letter {
    fn translate(self, translation: V2) -> Self {
        self.change(&Transform::translation(translation.x, translation.y))
    }
}

impl Rotate for Letter {
    fn rotate(self, pivot: P2, theta: Angle) -> Self {
        self.change(&rotation(pivot, theta))
    }
}

impl Scale for Letter {
    /// Scales around `center`.
    fn scale(self, factor: f32) -> Self {
        let center = self.center();
        self.change(&scaling(center, factor))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn font() -> Font {
        Font::from_bytes(include_bytes!(
            "../../examples/docs_text/InstrumentSans.ttf"
        ))
        .unwrap()
    }

    fn is_close(a: P2, b: P2) -> bool {
        (a - b).length() < 0.001
    }

    #[test]
    fn letters_are_side_by_side() {
        let text = font().text("Go on", 100.).unwrap();
        assert_eq!(text.letters().len(), 4);
        for pair in text.letters().windows(2) {
            assert!(pair[0].end.x <= pair[1].start.x + 0.001);
        }
        // The outside and the inside of the o.
        let parts = text.letters()[1].outline();
        let parts = parts.filter(|e| matches!(e, PathEvent::Begin { .. }));
        assert_eq!(parts.count(), 2);
    }

    #[test]
    fn some_pairs_are_closer() {
        let width = |text| font().text(text, 100.).unwrap().width();
        assert!(width("AV") < width("A") + width("V") - 1.);
    }

    #[test]
    fn texts_can_be_aligned_when_they_are_turned() {
        let point = P2::new(30., 40.);
        let text = font().text("abc", 20.).unwrap();
        let width = text.width();
        let turned = text.rotate(P2::new(5., 5.), Angle::degrees(90.));
        let right = turned.at(point, Align::Right);
        assert!(is_close(right.end, point));
        assert!(is_close(right.start, P2::new(30., 40. - width)));
        let double = right.at(point, Align::Center).scale(2.);
        assert!(is_close(double.start, P2::new(30., 40. - width)));
    }

    #[test]
    fn accents_belong_to_their_letter() {
        // There is no single character for an x with an accent.
        let text = font().text("ax\u{301}b", 100.).unwrap();
        assert_eq!(text.letters().len(), 3);
        let plain = font().text("axb", 100.).unwrap();
        let events = |text: &Text| text.letters()[1].outline().count();
        assert!(events(&text) > events(&plain));
        assert!(is_close(
            text.letters()[1].center(),
            plain.letters()[1].center()
        ));
    }

    #[test]
    fn lines_have_no_area() {
        let path = |points: &[(f32, f32)]| {
            let mut path = Path::svg_builder();
            path.move_to(P2::new(1., 1.));
            for point in points {
                path.line_to((*point).into());
            }
            path.close();
            path.build()
        };
        assert!(!has_area(&path(&[])));
        assert!(!has_area(&path(&[(1., 1.), (3., 2.), (1., 1.)])));
        assert!(has_area(&path(&[(1., 1.), (3., 2.), (1., 2.)])));
    }

    #[test]
    fn blanks_are_no_letters() {
        let text = font().text("a \u{a0}\u{200b}b", 100.).unwrap();
        assert_eq!(text.letters().len(), 2);
        assert!((60. ..80.).contains(&font().capital_height(100.)));
    }

    #[test]
    fn missing_characters_give_an_error() {
        let error = |text: &str| font().text(text, 10.).err().unwrap().to_string();
        assert_eq!(error("aé漢"), "the font does not have all of \"漢\"");
        assert!(error("two\nlines").contains("single line"));
        assert!(font().text("", 10.).unwrap().letters().is_empty());
        assert!(font().text("a", 0.).is_err());
        assert!(Font::from_bytes(*b"nothing").is_err());
        let missing = Font::load("missing.ttf").err().unwrap().to_string();
        assert!(missing.contains("missing.ttf"), "{}", missing);
    }
}
