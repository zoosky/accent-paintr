//! Keeps the title readable, whatever a script paints behind it.
//!
//! The space of the title is divided into small squares. Each one knows the darkest and the brightest
//! color that can be in it: a shape that covers all of a square changes both, and a shape that covers a part
//! of it can only make the range larger. So nothing is missed, not even a thin line.

use super::{Shape, shapes::flat};
use crate::{
    BlendMode, Canvas, Filled, Joined, Limits, P2, PlacedImage, Rect, Title, V2, hex,
    place::contrast,
};
use half::f16;
use lyon_path::{Path, PathEvent};
use palette::LinSrgb;

/// What WCAG, the rules for accessible web pages, asks for. A little more, because programs round colors.
const CONTRAST: f32 = 4.5 * 1.08;

/// The contrast between the letters and the color of the shade. More than needed, so that the shade does
/// not have to hide everything.
const SHADE_CONTRAST: f32 = 9.;

/// How many squares fit into the size of the letters.
const SQUARES: f32 = 16.;

/// The steps from the soft edge of the shade to its full strength.
const STEPS: usize = 18;

/// The letters of a title, and what makes them readable.
pub struct Letters {
    pub ink: LinSrgb,
    shade: Option<Shade>,
}

struct Shade {
    color: LinSrgb,
    strength: f32,
    lines: Vec<Rect>,
    /// How far its full strength goes around the lines, and where it ends.
    full: f32,
    end: f32,
}

impl Letters {
    /// Paints the shade. The title comes after it.
    pub fn paint_shade(&self, canvas: &mut Canvas) {
        let Some(shade) = &self.shade else { return };
        canvas.set_blend_mode(BlendMode::Normal);
        // How much of the picture is still visible after the steps so far.
        let mut visible = 1.;
        for step in 1..=STEPS {
            let part = step as f32 / STEPS as f32;
            let soft = part * part * (3. - 2. * part);
            let next = 1. - shade.strength * soft;
            let pad = shade.end + (shade.full - shade.end) * part;
            canvas.set_color_alpha(shade.color, 1. - next / visible);
            canvas.paint(Filled(Joined(around(&shade.lines, pad).iter())));
            visible = next;
        }
    }
}

/// Returns rectangles with round corners around the lines.
fn around(lines: &[Rect], pad: f32) -> Path {
    const BEND: f32 = 0.447_715_2;
    let mut path = Path::builder();
    for line in lines {
        let radius = pad.min((line.height / 2. + pad) * 0.9);
        let (left, bottom) = (line.bottom_left.x - pad, line.bottom_left.y - pad);
        let (right, top) = (
            left + line.width + 2. * pad,
            bottom + line.height + 2. * pad,
        );
        let corners = [
            (P2::new(right, bottom), V2::new(-1., 0.), V2::new(0., 1.)),
            (P2::new(right, top), V2::new(0., -1.), V2::new(-1., 0.)),
            (P2::new(left, top), V2::new(1., 0.), V2::new(0., -1.)),
            (P2::new(left, bottom), V2::new(0., 1.), V2::new(1., 0.)),
        ];
        path.begin(P2::new(left + radius, bottom));
        for (corner, back, on) in corners {
            path.line_to(corner + back * radius);
            path.cubic_bezier_to(
                corner + back * (radius * BEND),
                corner + on * (radius * BEND),
                corner + on * radius,
            );
        }
        path.close();
    }
    path.build()
}

/// Returns the space of each line of a title, without empty ones.
pub fn line_boxes(title: &Title) -> Vec<Rect> {
    let lines = title.lines().iter().chain(title.note());
    let lines = lines.filter(|line| !line.letters().is_empty());
    let boxes = lines.map(|line| {
        let events = line.letters().iter().flat_map(|letter| letter.outline());
        Rect::extent(events.flat_map(|event| match event {
            PathEvent::Begin { at } => [at; 3],
            PathEvent::Line { from, to } => [from, to, to],
            PathEvent::Quadratic { from, ctrl, to } => [from, ctrl, to],
            PathEvent::Cubic {
                ctrl1, ctrl2, to, ..
            } => [ctrl1, ctrl2, to],
            PathEvent::End { last, .. } => [last; 3],
        }))
    });
    boxes.collect()
}

/// Finds a color for the letters, if the script has none, and the weakest shade that makes them readable.
/// Returns nothing if that takes longer than the limits permit.
pub fn protect(
    title: &Title,
    wish: Option<LinSrgb>,
    shapes: &[Shape],
    limits: &Limits,
) -> Option<Letters> {
    let lines = line_boxes(title);
    let (light, dark) = (hex(0xfffdf8), hex(0x14151a));
    if lines.is_empty() {
        return Some(Letters {
            ink: wish.unwrap_or(light),
            shade: None,
        });
    }
    let mut behind = Behind::new(&lines, title.size());
    let is_late = || limits.stop.as_ref().is_some_and(|stop| stop());
    for shape in shapes {
        behind.add(shape, &is_late)?;
    }
    let inks = match wish {
        Some(ink) => vec![ink],
        None => vec![light, dark],
    };
    let shades = inks
        .iter()
        .flat_map(|ink| [true, false].map(|is_darker| (*ink, behind.shade(*ink, is_darker))))
        .filter_map(|(ink, shade)| shade.map(|(color, strength)| (ink, color, strength)));
    // One of them always works: no color is too close to black and to white.
    let (ink, color, strength) =
        shades
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .unwrap_or((light, LinSrgb::new(0., 0., 0.), 1.));
    let shade = (strength > 0.).then(|| Shade {
        color,
        strength,
        lines,
        full: title.size() * 0.16,
        end: title.size() * 1.1,
    });
    Some(Letters { ink, shade })
}

/// The least and the largest value of each channel.
type Range = [[f32; 3]; 2];

const ANY: Range = [[0.; 3], [1.; 3]];

/// Which colors can be behind a title.
struct Behind {
    corner: P2,
    side: f32,
    size: (usize, usize),
    /// Whether a square is behind letters or next to them.
    is_near: Vec<bool>,
    /// The ranges if a program mixes sRGB values, as browsers do, and if it mixes light, as the desktop tool.
    squares: [Vec<Range>; 2],
    /// How much of a square the current shape covers.
    cover: Vec<Cover>,
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
enum Cover {
    None,
    Part,
    Full,
}

impl Behind {
    fn new(lines: &[Rect], letters: f32) -> Self {
        let side = letters / SQUARES;
        let pad = letters * 0.08;
        let grown: Vec<Rect> = lines
            .iter()
            .map(|line| Rect {
                bottom_left: line.bottom_left - V2::new(pad, pad),
                width: line.width + 2. * pad,
                height: line.height + 2. * pad,
            })
            .collect();
        let corners = grown.iter().flat_map(|line| {
            let size = V2::new(line.width, line.height);
            [line.bottom_left, line.bottom_left + size]
        });
        let all = Rect::extent(corners);
        let count = |length: f32| (length / side).ceil() as usize + 2;
        let size = (count(all.width), count(all.height));
        let corner = all.bottom_left - V2::new(side, side);
        let is_near = (0..size.0 * size.1).map(|i| {
            let square = corner + V2::new((i % size.0) as f32, (i / size.0) as f32) * side;
            grown.iter().any(|line| {
                let from = square - line.bottom_left;
                (-side..=line.width).contains(&from.x) && (-side..=line.height).contains(&from.y)
            })
        });
        Self {
            corner,
            side,
            size,
            is_near: is_near.collect(),
            // Without a background, the page is behind the picture, which can have any color.
            squares: [0, 1].map(|_| vec![ANY; size.0 * size.1]),
            cover: vec![Cover::None; size.0 * size.1],
        }
    }

    /// Returns a place in squares.
    fn place(&self, point: P2) -> P2 {
        ((point - self.corner) / self.side).to_point()
    }

    fn mark(&mut self, x: usize, y: usize, cover: Cover) {
        let old = &mut self.cover[y * self.size.0 + x];
        if cover > *old {
            *old = cover;
        }
    }

    /// Returns nothing if it is late.
    fn add(&mut self, shape: &Shape, is_late: &dyn Fn() -> bool) -> Option<()> {
        if is_late() {
            return None;
        }
        let color = match shape {
            Shape::Ground(color) => {
                self.cover.fill(Cover::Full);
                color
            }
            Shape::Photo(photo) => {
                self.add_photo(photo);
                return Some(());
            }
            Shape::Fill(points, color) => {
                self.cover_area(points, is_late)?;
                color
            }
            Shape::Line(points, width, color) => {
                self.cover_line(points, *width, 0., is_late)?;
                color
            }
            Shape::Curve(points, width, color) => {
                let (points, distance) = flat(points);
                self.cover_line(&points, *width, distance, is_late)?;
                color
            }
            Shape::Circle(center, radius, color) => {
                self.cover_circle(*center, *radius);
                color
            }
        };
        let light = color.light();
        let values = [
            color.srgb.map(|value| f32::from(value) / 255.),
            [light.red, light.green, light.blue],
        ];
        for (squares, value) in self.squares.iter_mut().zip(values) {
            for (range, cover) in squares.iter_mut().zip(&self.cover) {
                if *cover == Cover::None {
                    continue;
                }
                for i in 0..3 {
                    let mix = |old: f32| old + (value[i] - old) * color.alpha;
                    let (least, most) = (mix(range[0][i]), mix(range[1][i]));
                    (range[0][i], range[1][i]) = match cover {
                        Cover::Full => (least, most),
                        _ => (range[0][i].min(least), range[1][i].max(most)),
                    };
                }
            }
        }
        self.cover.fill(Cover::None);
        Some(())
    }

    /// A polygon. Parts that lie on top of each other are filled.
    fn cover_area(&mut self, points: &[P2], is_late: &dyn Fn() -> bool) -> Option<()> {
        let (columns, rows) = self.size;
        let points: Vec<P2> = points.iter().map(|point| self.place(*point)).collect();
        // How the number of outlines around a place changes, from left to right.
        let mut turns = vec![0_i32; (columns + 1) * rows];
        for i in 0..points.len() {
            if i % 256 == 255 && is_late() {
                return None;
            }
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            self.cover_edge(a, b, 0., Cover::Part);
            let (low, high, turn) = if a.y < b.y { (a, b, 1) } else { (b, a, -1) };
            let first = (low.y - 0.5).ceil().clamp(0., rows as f32) as usize;
            let last = (high.y - 0.5).ceil().clamp(0., rows as f32) as usize;
            for row in first..last {
                let part = (row as f32 + 0.5 - low.y) / (high.y - low.y);
                let x = low.x + (high.x - low.x) * part;
                let column = (x - 0.5).ceil().clamp(0., columns as f32) as usize;
                turns[row * (columns + 1) + column] += turn;
            }
        }
        for row in 0..rows {
            let mut around = 0;
            for column in 0..columns {
                around += turns[row * (columns + 1) + column];
                let i = row * columns + column;
                if around != 0 && self.cover[i] == Cover::None {
                    self.cover[i] = Cover::Full;
                }
            }
        }
        Some(())
    }

    /// Marks all squares that are nearer to a straight line than the distance.
    fn cover_edge(&mut self, a: P2, b: P2, distance: f32, cover: Cover) {
        let (columns, rows) = self.size;
        let (low, high) = if a.y < b.y { (a, b) } else { (b, a) };
        let limit = |value: f32, most: usize| value.clamp(0., most as f32) as usize;
        let first = limit((low.y - distance).floor(), rows);
        let last = limit((high.y + distance).floor() + 1., rows);
        for row in first..last {
            // The part of the line that is near enough to this row.
            let at = |y: f32| match high.y - low.y {
                height if height > 1e-6 => {
                    let part = ((y - low.y) / height).clamp(0., 1.);
                    low.x + (high.x - low.x) * part
                }
                _ => low.x,
            };
            let ends = match high.y - low.y > 1e-6 {
                true => [at(row as f32 - distance), at(row as f32 + 1. + distance)],
                false => [low.x, high.x],
            };
            let left = ends[0].min(ends[1]) - distance;
            let right = ends[0].max(ends[1]) + distance;
            for column in limit(left.floor(), columns)..limit(right.floor() + 1., columns) {
                self.mark(column, row, cover);
            }
        }
    }

    /// The real line can be a little away from the points.
    fn cover_line(
        &mut self,
        points: &[P2],
        width: f32,
        distance: f32,
        is_late: &dyn Fn() -> bool,
    ) -> Option<()> {
        let (radius, distance) = (width / 2. / self.side, distance / self.side);
        let points: Vec<P2> = points.iter().map(|point| self.place(*point)).collect();
        for (i, pair) in points.windows(2).enumerate() {
            // A thick part can touch all squares.
            if i % 32 == 31 && is_late() {
                return None;
            }
            self.cover_edge(pair[0], pair[1], radius + distance, Cover::Part);
            // Thick lines also hide what is behind them.
            if radius - distance > 1. {
                self.cover_inside(pair[0], pair[1], radius - distance);
            }
        }
        Some(())
    }

    /// Marks the squares that are completely nearer to a straight line than the distance.
    fn cover_inside(&mut self, a: P2, b: P2, distance: f32) {
        let (columns, rows) = self.size;
        let limit = |value: f32, most: usize| value.clamp(0., most as f32) as usize;
        let inner = distance - std::f32::consts::FRAC_1_SQRT_2;
        let along = b - a;
        let length = along.square_length();
        for row in limit((a.y.min(b.y) - distance).floor(), rows)
            ..limit((a.y.max(b.y) + distance).ceil(), rows)
        {
            for column in limit((a.x.min(b.x) - distance).floor(), columns)
                ..limit((a.x.max(b.x) + distance).ceil(), columns)
            {
                let center = P2::new(column as f32 + 0.5, row as f32 + 0.5);
                let part = match length > 0. {
                    true => ((center - a).dot(along) / length).clamp(0., 1.),
                    false => 0.,
                };
                if (center - (a + along * part)).square_length() < inner * inner {
                    self.mark(column, row, Cover::Full);
                }
            }
        }
    }

    fn cover_circle(&mut self, center: P2, radius: f32) {
        let (center, radius) = (self.place(center), radius / self.side);
        let (columns, rows) = self.size;
        let limit = |value: f32, most: usize| value.clamp(0., most as f32) as usize;
        let reach = std::f32::consts::FRAC_1_SQRT_2;
        for row in
            limit((center.y - radius).floor(), rows)..limit((center.y + radius).floor() + 1., rows)
        {
            for column in limit((center.x - radius).floor(), columns)
                ..limit((center.x + radius).floor() + 1., columns)
            {
                let middle = P2::new(column as f32 + 0.5, row as f32 + 0.5);
                let distance = (middle - center).length();
                if distance < radius - reach {
                    self.mark(column, row, Cover::Full);
                } else if distance < radius + reach {
                    self.mark(column, row, Cover::Part);
                }
            }
        }
    }

    fn add_photo(&mut self, photo: &PlacedImage) {
        let pixels = photo.image.pixels();
        let (width, height) = photo.image.size();
        let (columns, rows) = self.size;
        let limits = photo.image.limits();
        let numbers = |color: LinSrgb| [color.red, color.green, color.blue];
        let known = [numbers(limits[0]), numbers(limits[1])];
        for row in 0..rows {
            for column in 0..columns {
                // Also those that are not near, because `worst` looks at neighbors.
                let i = row * columns + column;
                let corner = self.corner + V2::new(column as f32, row as f32) * self.side;
                // The pixels in the square, and those next to it, because programs mix neighbors.
                let range = |from: f32, length: f32, side: f32, count: u32| {
                    let place = |at: f32| (at / length).clamp(0., 1.) * count as f32;
                    let first = (place(from).floor() as usize).saturating_sub(1);
                    first..(place(from + side).ceil() as usize + 1).min(count as usize)
                };
                let from = corner - photo.rect.bottom_left;
                let mut found = known;
                let mut is_open = false;
                if !pixels.is_empty() {
                    found = [[1.; 3], [0.; 3]];
                    let xs = range(from.x, photo.rect.width, self.side, width);
                    let top = photo.rect.height - from.y - self.side;
                    for y in range(top, photo.rect.height, self.side, height) {
                        for pixel in &pixels[y * width as usize..][xs.clone()] {
                            let [red, green, blue, alpha] = pixel.map(f16::to_f32);
                            is_open |= alpha < 0.999;
                            for (k, value) in [red, green, blue].into_iter().enumerate() {
                                found[0][k] = found[0][k].min(value);
                                found[1][k] = found[1][k].max(value);
                            }
                        }
                    }
                }
                let light = if is_open { ANY } else { found };
                self.squares[1][i] = light;
                self.squares[0][i] = light.map(|color| color.map(encode));
            }
        }
    }

    /// Returns the color and the least strength of a shade for letters of this color, if the shade has to be
    /// darker than they are, or brighter. Returns nothing if that is not possible.
    fn shade(&self, ink: LinSrgb, is_darker: bool) -> Option<(LinSrgb, f32)> {
        let end = if is_darker { 0. } else { 1. };
        let most = contrast(ink, LinSrgb::new(end, end, end));
        if most < 4.5 {
            return None;
        }
        // A few colors have hardly more than that even on black or white.
        let needed = CONTRAST.min(most * 0.999);
        let color = self.shade_color(ink, end, SHADE_CONTRAST.min(most * 0.97).max(needed));
        let values = [color.map(encode), color];
        let worst = self.worst(is_darker);
        let works = |strength: f32| {
            worst.iter().enumerate().all(|(mode, squares)| {
                squares.iter().all(|square| {
                    let mixed: [f32; 3] = std::array::from_fn(|i| {
                        let value = square[i] + (values[mode][i] - square[i]) * strength;
                        if mode == 0 { decode(value) } else { value }
                    });
                    let mixed = LinSrgb::new(mixed[0], mixed[1], mixed[2]);
                    let is_on_this_side = match is_darker {
                        true => luminance(mixed) < luminance(ink),
                        false => luminance(mixed) > luminance(ink),
                    };
                    is_on_this_side && contrast(ink, mixed) >= needed
                })
            })
        };
        let color = LinSrgb::new(color[0], color[1], color[2]);
        if works(0.) {
            return Some((color, 0.));
        }
        if !works(1.) {
            return None;
        }
        let (mut weak, mut strong) = (0., 1.);
        for _ in 0..8 {
            let middle = (weak + strong) / 2.;
            match works(middle) {
                true => strong = middle,
                false => weak = middle,
            }
        }
        Some((color, strong))
    }

    /// Returns about the color that is behind the title, but so dark or bright that letters are readable.
    fn shade_color(&self, ink: LinSrgb, end: f32, needed: f32) -> [f32; 3] {
        let near = self.squares[0].iter().zip(&self.is_near);
        let (mut sum, mut count) = ([0.; 3], 0.);
        for (range, _) in near.filter(|(_, is_near)| **is_near) {
            for (i, sum) in sum.iter_mut().enumerate() {
                *sum += (range[0][i] + range[1][i]) / 2.;
            }
            count += 1.;
        }
        let mean = sum.map(|sum| sum / count);
        let steps = (0..=50).map(|step| {
            let part = step as f32 / 50.;
            mean.map(|value| decode(value + (end - value) * part))
        });
        let is_right_side = |color: &[f32; 3]| {
            let color = LinSrgb::new(color[0], color[1], color[2]);
            (luminance(color) < luminance(ink)) == (end == 0.) && contrast(ink, color) >= needed
        };
        steps.clone().find(is_right_side).unwrap_or([end; 3])
    }

    /// Returns the worst color of each square near the letters: the brightest one behind light letters, and
    /// the darkest one behind dark letters. Equal ones are there only once.
    fn worst(&self, is_darker: bool) -> [Vec<[f32; 3]>; 2] {
        let (columns, rows) = self.size;
        [0, 1].map(|mode| {
            let squares = &self.squares[mode];
            let mut worst: Vec<[f32; 3]> = vec![];
            for row in 0..rows {
                for column in 0..columns {
                    if !self.is_near[row * columns + column] {
                        continue;
                    }
                    if is_darker {
                        worst.push(squares[row * columns + column][1]);
                        continue;
                    }
                    // Between two colors, such as red and green, a program can show one that is darker than
                    // both. So this looks at the neighbors too.
                    let mut least = [1_f32; 3];
                    for y in row.saturating_sub(1)..(row + 2).min(rows) {
                        for x in column.saturating_sub(1)..(column + 2).min(columns) {
                            for (i, least) in least.iter_mut().enumerate() {
                                *least = least.min(squares[y * columns + x][0][i]);
                            }
                        }
                    }
                    worst.push(least);
                }
            }
            worst.sort_by(|a, b| {
                let parts = a.iter().zip(b).map(|(a, b)| a.total_cmp(b));
                parts.fold(std::cmp::Ordering::Equal, std::cmp::Ordering::then)
            });
            worst.dedup();
            worst
        })
    }
}

fn luminance(color: LinSrgb) -> f32 {
    0.2126 * color.red + 0.7152 * color.green + 0.0722 * color.blue
}

/// The same as in `place`, but with the same numbers on all systems.
fn encode(value: f32) -> f32 {
    let value = value.clamp(0., 1.);
    match value <= 0.003_130_8 {
        true => value * 12.92,
        false => 1.055 * libm::powf(value, 1. / 2.4) - 0.055,
    }
}

fn decode(value: f32) -> f32 {
    match value <= 0.040_45 {
        true => value / 12.92,
        false => libm::powf((value + 0.055) / 1.055, 2.4),
    }
}
