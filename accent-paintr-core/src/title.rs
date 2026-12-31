//! Titles: a text that gets a space instead of a font size.

use crate::{Align, Canvas, Font, Joined, P2, Paint, Rect, Result, Text, Translate, V2, World};
use lyon_path::PathEvent;

/// Titles are measured in this size, and then scaled.
const UNIT: f32 = 100.;

/// How much smaller a title can get, so that no line has only one short word.
const LEAST_SHARE: f32 = 0.6;

/// Where a title is in a space that is higher than the title.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum VerticalAlign {
    Top,
    Middle,
    Bottom,
}

/// How a title uses its space.
#[derive(Debug, Clone)]
pub struct TitleStyle {
    pub align: Align,
    pub vertical: VerticalAlign,
    /// The smallest font size. A title that needs a smaller one is an error.
    pub smallest: f32,
    /// The largest font size.
    pub largest: f32,
    /// The most lines.
    pub lines: usize,
    /// The distance between two lines, as a part of the font size.
    pub line_height: f32,
    /// A second text in one line, such as the name of the author.
    pub note: Option<String>,
    /// The font of the note, if it is not the one of the title.
    pub note_font: Option<Font>,
    /// The font size of the note. If the note is too wide, it gets smaller, down to half of this.
    pub note_size: f32,
    /// Whether the note is above the title, and not below.
    pub note_above: bool,
}

impl TitleStyle {
    /// Returns a style whose sizes fit a picture of this size. Its smallest title can still be read if
    /// the picture is as wide as a phone.
    pub fn new(world: &World) -> Self {
        let smallest = world.width * 0.04;
        Self {
            align: Align::Left,
            vertical: VerticalAlign::Bottom,
            smallest,
            // A banner can be so low that the smallest size is the larger one.
            largest: (world.width.min(world.height) * 0.2).max(smallest),
            lines: 5,
            line_height: 1.1,
            note: None,
            note_font: None,
            note_size: world.width * 0.03,
            note_above: false,
        }
    }
}

/// A text in one or more lines that fits its space. `Font::title` makes it.
#[derive(Debug, Clone)]
pub struct Title {
    lines: Vec<Text>,
    note: Option<Text>,
    size: f32,
    bounds: Rect,
}

impl Title {
    /// Returns the lines from top to bottom, without the note.
    pub fn lines(&self) -> &[Text] {
        &self.lines
    }

    pub fn note(&self) -> Option<&Text> {
        self.note.as_ref()
    }

    /// Returns the font size that the title got.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// Returns the space that the title and its note use.
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// Returns the lines and curves around all letters, for art that goes around them.
    ///
    /// Use `Joined` to fill them, because parts can lie on top of each other.
    pub fn outline(&self) -> impl Iterator<Item = PathEvent> + Clone + '_ {
        let texts = self.lines.iter().chain(&self.note);
        texts.flat_map(|text| text.letters().iter().flat_map(|letter| letter.outline()))
    }
}

impl Paint for Title {
    fn paint(&self, canvas: &mut Canvas) {
        // Without letters, a path that was there before would be painted.
        canvas.clear_path();
        Joined(self.outline()).paint(canvas);
    }
}

impl Translate for Title {
    fn translate(self, translation: V2) -> Self {
        let translate = |text: Text| text.translate(translation);
        Self {
            lines: self.lines.into_iter().map(translate).collect(),
            note: self.note.map(translate),
            size: self.size,
            bounds: self.bounds.translate(translation),
        }
    }
}

/// The edges of a line or of several, from the point where the first one starts.
#[derive(Debug, Copy, Clone)]
struct Edges {
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
}

impl Edges {
    /// Returns the edges of a line that starts at the origin. It is at least as high as capital
    /// letters, so that titles stand at the same height with and without them.
    fn of(text: &Text, capital_height: f32) -> Self {
        let start = Self {
            left: 0.,
            right: text.width(),
            bottom: 0.,
            top: capital_height,
        };
        let events = text.letters().iter().flat_map(|letter| letter.outline());
        let points = events.flat_map(|event| match event {
            PathEvent::Begin { at } => vec![at],
            PathEvent::Line { to, .. } => vec![to],
            PathEvent::Quadratic { ctrl, to, .. } => vec![ctrl, to],
            PathEvent::Cubic {
                ctrl1, ctrl2, to, ..
            } => vec![ctrl1, ctrl2, to],
            PathEvent::End { .. } => vec![],
        });
        points.fold(start, |edges, point| Self {
            left: edges.left.min(point.x),
            right: edges.right.max(point.x),
            bottom: edges.bottom.min(point.y),
            top: edges.top.max(point.y),
        })
    }

    fn width(&self) -> f32 {
        self.right - self.left
    }

    fn height(&self) -> f32 {
        self.top - self.bottom
    }
}

/// A part of a title that stays in one line.
struct Word<'a> {
    text: &'a str,
    /// Whether there is a space before it, if it is not the first in its line.
    has_space: bool,
    /// Where it starts and ends if the whole title is one line.
    start: f32,
    end: f32,
    top: f32,
    bottom: f32,
}

struct Words<'a>(Vec<Word<'a>>);

impl Words<'_> {
    /// Returns the width of a line with the words from the first number up to the second one.
    fn width(&self, from: usize, to: usize) -> f32 {
        self.0[to - 1].end - self.0[from].start
    }

    fn line(&self, from: usize, to: usize) -> String {
        let mut line = String::new();
        for word in &self.0[from..to] {
            if word.has_space && !line.is_empty() {
                line.push(' ');
            }
            line += word.text;
        }
        line
    }

    /// Returns limits for the lines: how many words the first one can have at most, and where the last
    /// one can start at the earliest.
    ///
    /// Accents in the first line and letters below the last one need height. So it can be better to
    /// have them in another line. There is one pair for each height that is possible.
    fn limits(&self, count: usize) -> Vec<(usize, usize)> {
        let words = &self.0[..count];
        let mut firsts = vec![count];
        let mut top = 0_f32;
        for (i, word) in words.iter().enumerate() {
            if i > 0 && word.top > top {
                firsts.push(i);
            }
            top = top.max(word.top);
        }
        let mut lasts = vec![0];
        let mut bottom = 0_f32;
        for (i, word) in words.iter().enumerate().rev() {
            if i + 1 < count && word.bottom < bottom {
                lasts.push(i + 1);
            }
            bottom = bottom.min(word.bottom);
        }
        let pairs = firsts
            .iter()
            .flat_map(|first| lasts.iter().map(|last| (*first, *last)));
        pairs.collect()
    }

    /// Returns the places where the lines end, or nothing if there is no way.
    ///
    /// It takes the way with the lowest cost, and keeps only the best way for each number of words.
    /// The cost of a line gets the one of all lines before it and its width.
    fn split(
        &self,
        count: usize,
        lines: usize,
        avoid_short: bool,
        (first, last): (usize, usize),
        cost: impl Fn(f32, f32) -> Option<f32>,
    ) -> Option<Vec<usize>> {
        let short = self.width(0, count) / lines as f32 / 2.;
        let mut best = vec![None; count + 1];
        best[0] = Some(0.);
        let mut starts = vec![];
        for line in 1..=lines {
            let mut next = vec![None; count + 1];
            let mut from = vec![0; count + 1];
            for to in line..=count {
                for (start, before) in best.iter().enumerate().take(to).skip(line - 1) {
                    if (line == 1 && to > first) || (line == lines && start < last) {
                        continue;
                    }
                    let width = self.width(start, to);
                    if avoid_short && lines > 1 && to - start == 1 && width < short {
                        continue;
                    }
                    let Some(new) = before.and_then(|before| cost(before, width)) else {
                        continue;
                    };
                    if next[to].is_none_or(|old| new < old) {
                        next[to] = Some(new);
                        from[to] = start;
                    }
                }
            }
            best = next;
            starts.push(from);
        }
        best[count]?;
        let mut ends = vec![count];
        for from in starts.iter().skip(1).rev() {
            ends.push(from[ends[ends.len() - 1]]);
        }
        ends.reverse();
        Some(ends)
    }
}

struct Fit {
    lines: Vec<String>,
    size: f32,
}

/// A place where a line can end without a space, for scripts that have none.
const BREAK: char = '\u{200b}';

/// Whether a line can end at this character.
fn is_break(character: char) -> bool {
    character == BREAK || is_space(character)
}

fn is_space(character: char) -> bool {
    character.is_whitespace() && !['\u{a0}', '\u{202f}', '\u{2007}'].contains(&character)
}

impl Font {
    /// Returns a title that fits into the space, with letters as large as possible.
    ///
    /// The lines end between words, or at a zero width space (`\u{200b}`). They have a similar length, and no line has only one short word if
    /// that can be avoided without a much smaller size.
    pub fn title(&self, text: &str, space: Rect, style: &TitleStyle) -> Result<Title> {
        let numbers = [
            ("width of its space", space.width),
            ("height of its space", space.height),
            ("smallest size", style.smallest),
            ("largest size", style.largest),
            ("line height", style.line_height),
            ("size of its note", style.note_size),
        ];
        for (name, number) in numbers {
            if !(number.is_finite() && number > 0.) {
                anyhow::bail!("a title needs a {} above 0, but it is {}", name, number);
            }
        }
        if style.smallest > style.largest || style.lines == 0 {
            anyhow::bail!(
                "a title needs a line, and a largest size that is not below the smallest"
            );
        }
        let words = self.measure(text)?;
        let count = words.0.len();
        let note = style.note.as_deref().unwrap_or_default().trim();
        let note = match note {
            "" => None,
            note => Some(self.note(note, space, style)?),
        };
        // The note takes a part of the space.
        let gap = if count > 0 { style.note_size * 0.8 } else { 0. };
        let taken = note.as_ref().map_or(0., |(_, edges)| edges.height() + gap);
        let title_space = Rect {
            bottom_left: match style.note_above {
                true => space.bottom_left,
                false => space.bottom_left + V2::new(0., taken),
            },
            height: space.height - taken,
            ..space
        };
        if count > 0 && title_space.height <= 0. {
            anyhow::bail!(
                "the note {:?} leaves no space for the title",
                note_text(style)
            );
        }

        let fit = match self.fit(&words, count, title_space, style)? {
            Some(fit) if fit.size >= style.smallest => fit,
            _ => return Err(self.too_long(&words, title_space, style)?),
        };
        self.place(fit, note, gap, space, style)
    }

    fn note(&self, note: &str, space: Rect, style: &TitleStyle) -> Result<(Text, Edges)> {
        let font = style.note_font.as_ref().unwrap_or(self);
        let unit = font.text(note, UNIT)?;
        let width = Edges::of(&unit, 0.).width();
        let size = (space.width / width * UNIT * 0.9999).min(style.note_size);
        if size < style.note_size / 2. {
            anyhow::bail!("the note {:?} is too long", note);
        }
        let text = font.text(note, size)?;
        let edges = Edges::of(&text, font.capital_height(size));
        Ok((text, edges))
    }

    fn measure<'a>(&self, text: &'a str) -> Result<Words<'a>> {
        let mut words: Vec<Word> = vec![];
        let mut space = None;
        let mut has_space = false;
        for part in text.split_inclusive(is_break) {
            let word = part.trim_end_matches(is_break);
            if !word.is_empty() {
                let mut start = words.last().map_or(0., |word| word.end);
                has_space &= !words.is_empty();
                if has_space {
                    // Some fonts have no space, and a title with one word does not need it.
                    let width = match space {
                        Some(width) => width,
                        None => self.text(" ", UNIT)?.width(),
                    };
                    space = Some(width);
                    start += width;
                }
                let letters = self.text(word, UNIT)?;
                let edges = Edges::of(&letters, self.capital_height(UNIT));
                words.push(Word {
                    text: word,
                    has_space,
                    start,
                    end: start + letters.width(),
                    top: edges.top,
                    bottom: edges.bottom,
                });
                has_space = false;
            }
            has_space |= part.ends_with(is_space);
        }
        Ok(Words(words))
    }

    /// Returns the best way to set the first words, or nothing if there are none. The size can be too
    /// small.
    fn fit(
        &self,
        words: &Words,
        count: usize,
        space: Rect,
        style: &TitleStyle,
    ) -> Result<Option<Fit>> {
        if count == 0 {
            return Ok(Some(Fit {
                lines: vec![],
                size: style.largest,
            }));
        }
        let best = [
            self.largest(words, count, true, space, style)?,
            self.largest(words, count, false, space, style)?,
        ];
        Ok(match best {
            [Some(good), Some(any)] => {
                let least = style.smallest.max(any.size * LEAST_SHARE);
                Some(if good.size >= least { good } else { any })
            }
            [_, any] => any,
        })
    }

    /// Returns the lines with the largest size. Of lines with this size, it takes those that are most
    /// alike.
    fn largest(
        &self,
        words: &Words,
        count: usize,
        avoid_short: bool,
        space: Rect,
        style: &TitleStyle,
    ) -> Result<Option<Fit>> {
        let mut best: Option<Fit> = None;
        let limits = words.limits(count);
        for lines in 1..=style.lines.min(count) {
            for limit in &limits {
                // The widest line decides the size, if the height does not.
                let widest = |before: f32, width: f32| Some(before.max(width));
                let Some(ends) = words.split(count, lines, avoid_short, *limit, widest) else {
                    continue;
                };
                let first = self.set(words, &ends, space, style)?;
                // Fewer lines are better if the size is the same.
                if best.as_ref().is_some_and(|b| first.size <= b.size * 1.001) {
                    continue;
                }
                // With this size, other ways can have lines that are more alike.
                let most = space.width / first.size * UNIT;
                let alike = |before: f32, width: f32| {
                    let rest = most - width;
                    (rest >= 0.).then_some(before + rest * rest)
                };
                best = Some(
                    match words.split(count, lines, avoid_short, *limit, alike) {
                        Some(other) if other != ends => {
                            let other = self.set(words, &other, space, style)?;
                            if other.size >= first.size * 0.999 {
                                other
                            } else {
                                first
                            }
                        }
                        _ => first,
                    },
                );
            }
        }
        Ok(best)
    }

    /// Returns the largest size of these lines.
    fn set(&self, words: &Words, ends: &[usize], space: Rect, style: &TitleStyle) -> Result<Fit> {
        let mut start = 0;
        let mut lines = vec![];
        for end in ends {
            lines.push(words.line(start, *end));
            start = *end;
        }
        let texts: Vec<_> = lines
            .iter()
            .map(|line| self.text(line, UNIT))
            .collect::<Result<_>>()?;
        let edges = self.edges(&texts, UNIT, style);
        let size = (space.width / edges.width()).min(space.height / edges.height());
        Ok(Fit {
            lines,
            // The numbers are rounded, and the title must not be wider than its space.
            size: (size * UNIT * 0.9999).min(style.largest),
        })
    }

    /// Returns the edges of all lines, if each one starts at the left.
    fn edges(&self, lines: &[Text], size: f32, style: &TitleStyle) -> Edges {
        let capital_height = self.capital_height(size);
        let mut all = Edges {
            left: 0.,
            right: 0.,
            bottom: 0.,
            top: capital_height,
        };
        for (i, line) in lines.iter().enumerate() {
            let edges = Edges::of(line, capital_height);
            let y = -(i as f32) * size * style.line_height;
            // The space of a line depends on where it is aligned, so its left edge is not that of all.
            all.right = all.right.max(edges.width());
            all.bottom = all.bottom.min(y + edges.bottom);
            all.top = all.top.max(y + edges.top);
        }
        all
    }

    fn place(
        &self,
        fit: Fit,
        note: Option<(Text, Edges)>,
        gap: f32,
        space: Rect,
        style: &TitleStyle,
    ) -> Result<Title> {
        let size = fit.size;
        let lines: Vec<_> = fit
            .lines
            .iter()
            .map(|line| self.text(line, size))
            .collect::<Result<_>>()?;
        let edges = self.edges(&lines, size, style);
        let title_height = if lines.is_empty() { 0. } else { edges.height() };
        let note_height = note.as_ref().map_or(0., |(_, edges)| edges.height());
        let gap = if title_height > 0. && note_height > 0. {
            gap
        } else {
            0.
        };
        let height = title_height + gap + note_height;
        let bottom = space.bottom_left.y
            + match style.vertical {
                VerticalAlign::Top => space.height - height,
                VerticalAlign::Middle => (space.height - height) / 2.,
                VerticalAlign::Bottom => 0.,
            };
        let (title_bottom, note_bottom) = match style.note_above {
            true => (bottom, bottom + title_height + gap),
            false => (bottom + note_height + gap, bottom),
        };

        let share = match style.align {
            Align::Left => 0.,
            Align::Center => 0.5,
            Align::Right => 1.,
        };
        let x = |width: f32| space.bottom_left.x + (space.width - width) * share;
        let capital_height = self.capital_height(size);
        let first = title_bottom - edges.bottom;
        let lines: Vec<_> = lines
            .into_iter()
            .enumerate()
            .map(|(i, line)| {
                let own = Edges::of(&line, capital_height);
                let y = first - i as f32 * size * style.line_height;
                line.translate(V2::new(x(own.width()) - own.left, y))
            })
            .collect();
        let note_width = note.as_ref().map_or(0., |(_, edges)| edges.width());
        let note = note.map(|(note, edges)| {
            let left = x(edges.width()) - edges.left;
            note.translate(V2::new(left, note_bottom - edges.bottom))
        });
        let width = edges.width().max(note_width);
        Ok(Title {
            lines,
            note,
            size,
            bounds: Rect {
                bottom_left: P2::new(x(width), bottom),
                width,
                height,
            },
        })
    }

    /// Returns an error that says how long the title could be.
    fn too_long(&self, words: &Words, space: Rect, style: &TitleStyle) -> Result<anyhow::Error> {
        let fits = |words: &Words, count: usize| -> Result<bool> {
            let fit = self.fit(words, count, space, style)?;
            Ok(fit.is_some_and(|fit| fit.size >= style.smallest))
        };
        let length = |count: usize| words.line(0, count).chars().count();
        // The first number fits, the second one does not.
        let (mut most, mut too_many) = (0, words.0.len());
        while most + 1 < too_many {
            let middle = (most + too_many) / 2;
            match fits(words, middle)? {
                true => most = middle,
                false => too_many = middle,
            }
        }
        let mut longest = length(most);
        if most == 0 {
            // The first word is too long.
            let word: Vec<_> = words.0[0].text.chars().collect();
            let mut too_long = word.len();
            while longest + 1 < too_long {
                let middle = (longest + too_long) / 2;
                let part: String = word[..middle].iter().collect();
                match fits(&self.measure(&part)?, 1)? {
                    true => longest = middle,
                    false => too_long = middle,
                }
            }
        }
        Ok(anyhow::anyhow!(
            "the title is too long: it has {} characters, but only the first {} have space here with \
             letters that can be read",
            length(words.0.len()),
            longest
        ))
    }
}

fn note_text(style: &TitleStyle) -> &str {
    style.note.as_deref().unwrap_or_default()
}

#[cfg(test)]
mod test {
    use super::*;

    const WORDS: &str = "The quiet hours before a storm are when I like to walk along the harbor and \
                         count the boats again";

    fn font() -> Font {
        let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
        Font::from_bytes(&font[..]).unwrap()
    }

    fn style() -> TitleStyle {
        TitleStyle::new(&World::new(1200., 630., 0))
    }

    fn space(width: f32, height: f32) -> Rect {
        Rect {
            bottom_left: P2::new(50., 40.),
            width,
            height,
        }
    }

    /// Returns the lines as they were chosen.
    fn lines(text: &str, space: Rect, style: &TitleStyle) -> Vec<String> {
        let words = font().measure(text).unwrap();
        let count = words.0.len();
        let fit = font().fit(&words, count, space, style).unwrap();
        fit.unwrap().lines
    }

    /// The edges of what is painted.
    fn ink(title: &Title) -> Rect {
        Rect::extent(title.outline().flat_map(|event| match event {
            PathEvent::Begin { at } => vec![at],
            PathEvent::Line { to, .. } => vec![to],
            PathEvent::Quadratic { ctrl, to, .. } => vec![ctrl, to],
            PathEvent::Cubic {
                ctrl1, ctrl2, to, ..
            } => vec![ctrl1, ctrl2, to],
            PathEvent::End { .. } => vec![],
        }))
    }

    fn is_within(inner: Rect, outer: Rect) -> bool {
        let (a, b) = (inner.bottom_left, outer.bottom_left);
        let e = 0.01;
        a.x >= b.x - e
            && a.y >= b.y - e
            && a.x + inner.width <= b.x + outer.width + e
            && a.y + inner.height <= b.y + outer.height + e
    }

    #[test]
    fn titles_of_all_lengths_fit() {
        let words: Vec<_> = WORDS.split(' ').collect();
        assert_eq!(words.len(), 20);
        let spaces = [(1100., 530.), (620., 540.), (1100., 260.)].map(|(w, h)| space(w, h));
        for count in 1..=20 {
            let text = words[..count].join(" ");
            for space in spaces {
                for (align, vertical) in [
                    (Align::Left, VerticalAlign::Top),
                    (Align::Center, VerticalAlign::Middle),
                    (Align::Right, VerticalAlign::Bottom),
                ] {
                    let style = TitleStyle {
                        align,
                        vertical,
                        note: (count % 2 == 0).then(|| "By Ágnes Jäger".to_string()),
                        note_above: count % 4 == 0,
                        ..style()
                    };
                    let title = font().title(&text, space, &style).unwrap();
                    assert!((48. ..=126.).contains(&title.size()));
                    assert!(is_within(ink(&title), title.bounds()), "{}", text);
                    assert!(is_within(title.bounds(), space), "{}", text);
                    let gap = title.bounds().bottom_left.y - space.bottom_left.y;
                    assert!(vertical != VerticalAlign::Bottom || gap.abs() < 0.01);
                }
            }
        }
    }

    #[test]
    fn lines_have_a_similar_length() {
        let words: Vec<_> = WORDS.split(' ').collect();
        for count in 4..=20 {
            let lines = lines(&words[..count].join(" "), space(620., 540.), &style());
            let lengths: Vec<_> = lines.iter().map(|line| line.len()).collect();
            let longest = *lengths.iter().max().unwrap();
            for line in &lines {
                assert!(line.len() * 2 >= longest, "{:?}", lines);
                assert!(line.contains(' ') || line.len() > 3, "{:?}", lines);
            }
        }
        let wide = lines("Go now", space(1100., 530.), &style());
        assert_eq!(wide, ["Go now"]);
    }

    /// The search has to find a size as large as trying all breaks does.
    #[test]
    fn the_search_finds_the_largest_size() {
        let font = font();
        let texts = [
            "I like to walk along the harbor",
            "Go by Ágnes to a gray quay near Ö",
            WORDS.split_at(50).0,
        ];
        let spaces = [(500., 92.), (688., 150.), (300., 400.), (1100., 200.)];
        for text in texts {
            let words = font.measure(text).unwrap();
            let count = words.0.len();
            for (width, height) in spaces {
                let space = space(width, height);
                let mut best = 0_f32;
                // Each bit is a break after a word.
                for bits in 0..1_u32 << (count - 1) {
                    if bits.count_ones() < 5 {
                        let breaks = (1..count).filter(|i| bits >> (i - 1) & 1 == 1);
                        let ends: Vec<_> = breaks.chain([count]).collect();
                        best = best.max(font.set(&words, &ends, space, &style()).unwrap().size);
                    }
                }
                let found = font.largest(&words, count, false, space, &style());
                let found = found.unwrap().unwrap().size;
                assert!(
                    found >= best * 0.998,
                    "{} {:?}: {} {}",
                    text,
                    space,
                    found,
                    best
                );
            }
        }
        let title = font.title(texts[0], space(500., 92.), &style());
        assert!(title.unwrap().size() > 49.);
    }

    #[test]
    fn low_banners_have_titles() {
        for (width, height) in [(1200., 200.), (728., 90.)] {
            let world = World::new(width, height, 0);
            let title = font().title("Hello", world.rect(), &TitleStyle::new(&world));
            assert!(title.is_ok());
        }
    }

    #[test]
    fn long_titles_say_what_works() {
        let text = [WORDS; 3].join(" ");
        let small = space(620., 300.);
        let error = font().title(&text, small, &style()).err().unwrap();
        let error = error.to_string();
        let numbers: Vec<usize> = error
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|number| number.parse().ok())
            .collect();
        assert_eq!(numbers[0], text.len(), "{}", error);
        assert!(font().title(&text[..numbers[1]], small, &style()).is_ok());
        let next = text[numbers[1] + 1..].find(' ').unwrap();
        let longer = &text[..numbers[1] + 1 + next];
        assert!(font().title(longer, small, &style()).is_err());

        let word = "Donaudampfschifffahrtsgesellschaftskapitän";
        let error = font().title(word, small, &style()).err().unwrap();
        assert!(error.to_string().contains("only the first 2"), "{}", error);
        let error = font().title("The 漢 sign", small, &style()).err().unwrap();
        assert_eq!(error.to_string(), "the font does not have all of \"漢\"");
    }

    #[test]
    fn unusual_titles_work() {
        let space = space(600., 300.);
        for text in ["", "  ", "ÅÉg", "a\u{a0}b c", "j", "- !"] {
            let title = font().title(text, space, &style()).unwrap();
            assert!(is_within(ink(&title), title.bounds()) || title.lines().is_empty());
        }
        let hour = lines("at\u{a0}10 o'clock", self::space(200., 300.), &style());
        assert_eq!(hour, ["at\u{a0}10", "o'clock"]);
        let marked = lines("quiet\u{200b}hours", self::space(200., 300.), &style());
        assert_eq!(marked, ["quiet", "hours"]);
        let marked = lines("quiet\u{200b}hours", self::space(900., 300.), &style());
        assert_eq!(marked, ["quiethours"]);
        // Only a note.
        let note = TitleStyle {
            note: Some("By me".to_string()),
            ..style()
        };
        let title = font().title("", self::space(1100., 40.), &note).unwrap();
        assert!(title.lines().is_empty() && title.note().is_some());
        let zero = Rect { width: 0., ..space };
        assert!(font().title("a", zero, &style()).is_err());
        let long = TitleStyle {
            note: Some(WORDS.to_string()),
            ..style()
        };
        assert!(font().title("a", space, &long).is_err());
    }

    /// The same on each system.
    #[test]
    fn titles_are_the_same_everywhere() {
        let title = font().title(WORDS, space(1100., 530.), &style()).unwrap();
        let Rect {
            bottom_left,
            width,
            height,
        } = title.bounds();
        let numbers = [title.size(), bottom_left.x, bottom_left.y, width, height];
        let expected = [99.33402, 50.0, 40.0, 980.8241, 529.947];
        assert_eq!(numbers, expected);
    }
}
