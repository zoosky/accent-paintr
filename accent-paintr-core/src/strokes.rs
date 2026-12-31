//! Paints a photo again, with strokes of a brush.

use crate::{
    Canvas, Choice, Ellipse, P2, Paint, PlacedImage, Rect, Result, V2, World,
    canvas::{LineCorners, LineEnds},
};
use lyon_path::PathEvent;
use palette::{
    LinSrgb,
    encoding::{FromLinear, IntoLinear, Srgb},
};
use rand::RngExt;
use rand_chacha::ChaCha20Rng;

/// At how many points along the longer side of the picture the photo is read.
const POINTS: f32 = 1200.;

/// How a photo is painted again.
#[derive(Choice, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Mark {
    /// Wide strokes of a brush.
    Strokes,
    /// Round dots.
    Dots,
    /// Thin and long lines.
    Lines,
}

/// The options for `PlacedImage::strokes`.
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeOptions {
    pub mark: Mark,
    /// The width of the largest strokes. They come first, and cover everything.
    pub size: f32,
    /// How much of the photo is left: 0 for only the largest strokes, up to 1 for nearly a photo.
    pub detail: f32,
    /// The most strokes. If there are more, those that change the least are left out.
    pub limit: usize,
    /// A place that stays calm, such as the space of a title. It has only the largest strokes.
    pub calm: Option<Rect>,
}

impl StrokeOptions {
    /// Returns options with strokes that fit a picture of this size.
    pub fn new(world: &World) -> Self {
        Self {
            mark: Mark::Strokes,
            size: world.width.max(world.height) * 0.025,
            detail: 0.6,
            limit: 60_000,
            calm: None,
        }
    }

    /// Returns the widths of the strokes, from large to small, and how much a stroke of this width has
    /// to change the picture.
    fn layers(&self) -> Vec<(f32, f32)> {
        let change = 0.11 - 0.09 * self.detail;
        let mut layers = vec![(self.size, 0.)];
        // Each layer starts with the most important strokes, so that a bit more detail is only a small
        // difference.
        let mut rest = self.detail * 3.;
        while rest > 0. {
            let size = self.size / 2_f32.powi(layers.len() as i32);
            layers.push((size, change / rest.min(1.)));
            rest -= 1.;
        }
        layers
    }
}

/// A photo as strokes. `PlacedImage::strokes` makes it.
#[derive(Debug, Clone)]
pub struct Strokes {
    ground: Option<(Rect, LinSrgb)>,
    strokes: Vec<Stroke>,
}

#[derive(Debug, Clone)]
struct Stroke {
    color: LinSrgb,
    width: f32,
    /// One point for a dot.
    points: Vec<P2>,
}

impl Strokes {
    /// Returns how many strokes there are.
    pub fn len(&self) -> usize {
        self.strokes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty()
    }
}

impl Paint for Strokes {
    fn paint(&self, canvas: &mut Canvas) {
        if let Some((rect, color)) = self.ground {
            canvas.set_color(color);
            canvas.paint(rect);
            canvas.fill();
        }
        let look = canvas.line_look();
        canvas.set_line_ends(LineEnds::Round);
        canvas.set_line_corners(LineCorners::Round);
        for stroke in &self.strokes {
            canvas.set_color(stroke.color);
            match stroke.points[..] {
                [center] => {
                    canvas.paint(Ellipse::circle(center, stroke.width / 2.));
                    canvas.fill();
                }
                _ => {
                    canvas.paint(curve(&stroke.points));
                    canvas.set_stroke_width(stroke.width);
                    canvas.stroke();
                }
            }
        }
        canvas.set_line_look(look);
    }
}

/// Returns a soft curve near the points, which starts and ends at the first and last one.
fn curve(points: &[P2]) -> impl Iterator<Item = PathEvent> + Clone + use<> {
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut events = vec![PathEvent::Begin { at: first }];
    let mut from = first;
    for (i, point) in points.iter().enumerate().skip(1) {
        let Some(next) = points.get(i + 1) else {
            events.push(PathEvent::Line { from, to: last });
            break;
        };
        let to = point.lerp(*next, 0.5);
        events.push(PathEvent::Quadratic {
            from,
            ctrl: *point,
            to,
        });
        from = to;
    }
    events.push(PathEvent::End {
        last,
        first,
        close: false,
    });
    events.into_iter()
}

impl PlacedImage {
    /// Paints the photo again with strokes in its colors, which follow its edges. Large ones come first,
    /// and smaller ones where the photo has details. Another seed gives other strokes.
    ///
    /// The strokes can be outside of the photo by a part of their width. They are always opaque: where the
    /// photo has an opacity below one half, nothing is painted, and elsewhere its full color.
    pub fn strokes(
        &self,
        world: &World,
        options: &StrokeOptions,
        rng: &mut ChaCha20Rng,
    ) -> Result<Strokes> {
        self.image.check_pixels()?;
        if let Some(problem) = self.problem() {
            anyhow::bail!(problem);
        }
        // Smaller strokes than this have no visible shape.
        let least = world.width.max(world.height) / 500.;
        if !(options.size.is_finite() && options.size >= least) {
            anyhow::bail!(
                "the largest strokes have a size of {}, but need at least {}",
                options.size,
                least
            );
        }
        if !(0. ..=1.).contains(&options.detail) {
            anyhow::bail!(
                "the detail of strokes is from 0 to 1, but it is {}",
                options.detail
            );
        }
        if let Some(calm) = options.calm {
            let Rect {
                bottom_left: P2 { x, y, .. },
                width,
                height,
            } = calm;
            let is_finite = [x, y, width, height].iter().all(|value| value.is_finite());
            if !is_finite || width < 0. || height < 0. {
                anyhow::bail!("the calm place of strokes has a wrong size: {:?}", calm);
            }
        }
        let photo = Points::new(self, world);
        let mut strokes: Vec<Stroke> = vec![];
        let mut last: Option<Level> = None;
        // Strokes at random places leave gaps, so there are large dots below them that leave none.
        let level = Level::new(&photo, options.size / 2.);
        let count = |side: f32| (side / options.size).ceil() as usize + 1;
        for row in 0..count(world.height) {
            for column in 0..count(world.width) {
                let center = P2::new(column as f32, row as f32) * options.size;
                if let Some(color) = level.color(center) {
                    let width = options.size * 1.5;
                    let points = vec![center];
                    let calm = options
                        .calm
                        .and_then(|calm| photo.calm(&points, width, calm, &level));
                    strokes.push(Stroke {
                        color: decode(calm.unwrap_or(color)),
                        width,
                        points,
                    });
                }
            }
        }
        // Dots and lines do not hide those, so there are strokes between them.
        let below = (options.mark != Mark::Strokes).then_some(((options.size, 0.), Mark::Strokes));
        let layers = options
            .layers()
            .into_iter()
            .map(|layer| (layer, options.mark));
        for ((size, least_change), mark) in below.into_iter().chain(layers) {
            if size < least {
                break;
            }
            let is_first = size == options.size;
            let level = Level::new(&photo, size / 2.);
            let mut layer = vec![];
            for center in places(world, mark, size, rng) {
                // Each place takes the same random numbers, whether it gets a stroke or not. So a change
                // of the options changes only a part of the strokes.
                let random: [f32; 3] = rng.random();
                let Some(color) = level.color(center) else {
                    continue;
                };
                let change = match &last {
                    Some(last) if !is_first => match last.color(center) {
                        Some(before) => distance(color, before),
                        None => 1.,
                    },
                    _ => 1.,
                };
                if change < least_change {
                    continue;
                }
                let mut stroke = level.stroke(center, color, size, mark, random);
                if let Some(calm) = options.calm {
                    if !is_first {
                        if comes_near(&stroke.points, calm, options.size / 2.) {
                            continue;
                        }
                    } else if let Some(color) =
                        photo.calm(&stroke.points, stroke.width, calm, &level)
                    {
                        stroke.color = decode(color);
                    }
                }
                layer.push((change, stroke));
            }
            let rest = options.limit.saturating_sub(strokes.len());
            if layer.len() > rest {
                if is_first {
                    anyhow::bail!(
                        "strokes with a size of {} need {} for the whole picture, but the limit is {}",
                        size,
                        strokes.len() + layer.len(),
                        options.limit
                    );
                }
                // The most important ones, in their order.
                let mut order: Vec<usize> = (0..layer.len()).collect();
                order.sort_by(|a, b| layer[*b].0.total_cmp(&layer[*a].0));
                let mut is_kept = vec![false; layer.len()];
                order[..rest].iter().for_each(|i| is_kept[*i] = true);
                let mut is_kept = is_kept.into_iter();
                layer.retain(|_| is_kept.next() == Some(true));
            }
            strokes.extend(layer.into_iter().map(|(_, stroke)| stroke));
            last = Some(level);
        }
        let ground = photo.mean.map(|mean| (self.rect, decode(mean)));
        Ok(Strokes {
            ground: ground.filter(|_| self.image.is_opaque()),
            strokes,
        })
    }
}

/// Returns the places for the strokes of a layer, in a random order.
fn places(world: &World, mark: Mark, size: f32, rng: &mut ChaCha20Rng) -> Vec<P2> {
    let step = match mark {
        Mark::Strokes => size * 0.9,
        Mark::Dots => size * 0.85,
        Mark::Lines => size * 0.55,
    };
    let count = |side: f32| (side / step).ceil() as usize + 1;
    let mut places = vec![];
    for row in 0..count(world.height) {
        for column in 0..count(world.width) {
            // Every second row is moved by half a step, so that no columns are visible.
            let shift = (row % 2) as f32 * 0.5;
            let mut jitter = || (rng.random::<f32>() - 0.5) * 0.6;
            places.push(P2::new(
                (column as f32 + shift + jitter()) * step,
                (row as f32 + jitter()) * step,
            ));
        }
    }
    // Strokes on top of each other must not all lie in the same way.
    for i in (1..places.len()).rev() {
        places.swap(i, rng.random_range(0..=i));
    }
    places
}

/// Whether a line comes near a rectangle, also between two of its points.
fn comes_near(points: &[P2], rect: Rect, distance: f32) -> bool {
    let between = points.windows(2).any(|ends| {
        let steps = 16;
        (1..steps).any(|i| {
            let point = ends[0].lerp(ends[1], i as f32 / steps as f32);
            is_near(point, rect, distance)
        })
    });
    between || points.iter().any(|point| is_near(*point, rect, distance))
}

fn is_near(point: P2, rect: Rect, distance: f32) -> bool {
    let from = rect.bottom_left - V2::new(distance, distance);
    let place = point - from;
    (0. ..=rect.width + 2. * distance).contains(&place.x)
        && (0. ..=rect.height + 2. * distance).contains(&place.y)
}

/// Red, green and blue as sRGB values, whose differences are about those that people see.
type Color = [f32; 3];

fn distance(a: Color, b: Color) -> f32 {
    let parts = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b));
    parts.sum::<f32>().sqrt()
}

fn decode(color: Color) -> LinSrgb {
    let [red, green, blue] = color.map(|value| Srgb::into_linear(value.clamp(0., 1.)));
    LinSrgb::new(red, green, blue)
}

/// The colors of the photo at points of the picture, from the lower left.
struct Points {
    /// How many points there are per unit of the world.
    scale: f32,
    size: (usize, usize),
    colors: Vec<Option<Color>>,
    mean: Option<Color>,
}

impl Points {
    fn new(photo: &PlacedImage, world: &World) -> Self {
        let scale = POINTS / world.width.max(world.height);
        let count = |side: f32| ((side * scale).round() as usize).max(1);
        let size = (count(world.width), count(world.height));
        let photo = photo.shrunken(scale);
        let mut sum = [0_f64; 3];
        let mut found = 0;
        let colors = (0..size.0 * size.1)
            .map(|i| {
                let (x, y) = ((i % size.0) as f32 + 0.5, (i / size.0) as f32 + 0.5);
                let color = photo.color_at(P2::new(x / scale, y / scale))?;
                let encode = |value: f32| -> f32 { Srgb::from_linear(value.clamp(0., 1.)) };
                let color = [color.red, color.green, color.blue, color.alpha];
                let [red, green, blue, alpha] = color;
                if alpha < 0.5 {
                    return None;
                }
                let color = [red, green, blue].map(encode);
                (0..3).for_each(|i| sum[i] += f64::from(color[i]));
                found += 1;
                Some(color)
            })
            .collect();
        Self {
            scale,
            size,
            colors,
            mean: (found > 0).then(|| sum.map(|sum| (sum / f64::from(found)) as f32)),
        }
    }
}

impl Points {
    /// Returns the color for a stroke that touches the calm place, or `None` for others. It only comes
    /// from the photo inside of that place, so a title there keeps the contrast that it has on the photo.
    fn calm(&self, points: &[P2], width: f32, calm: Rect, level: &Level) -> Option<Color> {
        if !comes_near(points, calm, width / 2.) {
            return None;
        }
        let center = points[points.len() / 2];
        let range = |center: f32, from: f32, length: f32, count: usize| {
            let center = center.clamp(from, from + length);
            let start = (center - level.side / 2.).max(from) * self.scale;
            let end = (center + level.side / 2.).min(from + length) * self.scale;
            let start = (start.max(0.).ceil() as usize).min(count - 1);
            start..(end.max(0.) as usize).clamp(start + 1, count)
        };
        let from = calm.bottom_left;
        let columns = range(center.x, from.x, calm.width, self.size.0);
        let rows = range(center.y, from.y, calm.height, self.size.1);
        let (mut sum, mut found) = ([0.; 3], 0.);
        for y in rows {
            let row = &self.colors[y * self.size.0..][columns.clone()];
            for color in row.iter().flatten() {
                (0..3).for_each(|i| sum[i] += color[i]);
                found += 1.;
            }
        }
        (found > 0.).then(|| sum.map(|sum| sum / found))
    }
}

/// The photo with the mean color of small squares, for strokes of one size.
struct Level {
    /// The side of a square in the world.
    side: f32,
    size: (usize, usize),
    colors: Vec<Option<Color>>,
    /// The direction along the edges, from a larger area. Its length is from 0, where there is no
    /// direction, to 1.
    directions: Vec<V2>,
}

impl Level {
    fn new(photo: &Points, side: f32) -> Self {
        let points = side * photo.scale;
        let count = |all: usize| (all as f32 / points).ceil() as usize;
        let size = (count(photo.size.0), count(photo.size.1));
        let range = |i: usize, all: usize| {
            let from = (i as f32 * points) as usize;
            let to = ((i + 1) as f32 * points) as usize;
            from.min(all - 1)..to.clamp(from.min(all - 1) + 1, all)
        };
        let colors: Vec<_> = (0..size.0 * size.1)
            .map(|i| {
                let columns = range(i % size.0, photo.size.0);
                let rows = range(i / size.0, photo.size.1);
                let (mut sum, mut found) = ([0.; 3], 0.);
                let all = columns.len() * rows.len();
                for y in rows {
                    let row = &photo.colors[y * photo.size.0..][columns.clone()];
                    for color in row.iter().flatten() {
                        (0..3).for_each(|i| sum[i] += color[i]);
                        found += 1.;
                    }
                }
                (found * 2. >= all as f32).then(|| sum.map(|sum| sum / found))
            })
            .collect();
        let mut level = Self {
            side,
            size,
            colors,
            directions: vec![],
        };
        level.directions = level.find_directions();
        level
    }

    fn at(&self, x: isize, y: isize) -> Option<Color> {
        let x = x.clamp(0, self.size.0 as isize - 1) as usize;
        let y = y.clamp(0, self.size.1 as isize - 1) as usize;
        self.colors[y * self.size.0 + x]
    }

    fn find_directions(&self) -> Vec<V2> {
        let brightness = |x: isize, y: isize, other: Color| {
            let [red, green, blue] = self.at(x, y).unwrap_or(other);
            0.3 * red + 0.6 * green + 0.1 * blue
        };
        // Products of the changes in both directions. Unlike the changes, they can be added up: the two
        // sides of a line do not cancel each other.
        let changes: Vec<[f32; 3]> = (0..self.colors.len())
            .map(|i| {
                let Some(color) = self.colors[i] else {
                    return [0.; 3];
                };
                let (x, y) = ((i % self.size.0) as isize, (i / self.size.0) as isize);
                let dx = brightness(x + 1, y, color) - brightness(x - 1, y, color);
                let dy = brightness(x, y + 1, color) - brightness(x, y - 1, color);
                [dx * dx, dy * dy, dx * dy]
            })
            .collect();
        (0..self.colors.len())
            .map(|i| {
                let (x, y) = (i % self.size.0, i / self.size.0);
                let [mut xx, mut yy, mut xy] = [1e-6, 1e-6, 0.];
                for row in y.saturating_sub(2)..(y + 3).min(self.size.1) {
                    for column in x.saturating_sub(2)..(x + 3).min(self.size.0) {
                        let [a, b, c] = changes[row * self.size.0 + column];
                        xx += a;
                        yy += b;
                        xy += c;
                    }
                }
                // The direction with the least change.
                let half = (xx - yy) / 2.;
                let root = (half * half + xy * xy).sqrt();
                let along = if half > 0. {
                    V2::new(-xy, half + root)
                } else {
                    V2::new(root - half, -xy)
                };
                let length = along.length();
                if length < 1e-9 {
                    return V2::zero();
                }
                along / length * (2. * root / (xx + yy))
            })
            .collect()
    }

    fn index(&self, point: P2) -> Option<usize> {
        let (x, y) = (point.x / self.side, point.y / self.side);
        let is_inside = x >= 0. && y >= 0. && x < self.size.0 as f32 && y < self.size.1 as f32;
        is_inside.then(|| y as usize * self.size.0 + x as usize)
    }

    /// Returns the color at a place, or the nearest one if it is a bit outside of the picture.
    fn color(&self, point: P2) -> Option<Color> {
        let (x, y) = (point.x / self.side, point.y / self.side);
        self.at(x.floor() as isize, y.floor() as isize)
    }

    fn stroke(
        &self,
        center: P2,
        color: Color,
        size: f32,
        mark: Mark,
        [shade, length, turn]: [f32; 3],
    ) -> Stroke {
        // Small differences, as if the paint was not mixed well.
        let change = (shade - 0.5) * 0.06;
        let (width, length) = match mark {
            Mark::Dots => (size * (0.75 + 0.35 * length), 0.),
            Mark::Strokes => (size, size * (1.5 + 2.5 * length)),
            Mark::Lines => (size * 0.22, size * (3. + 5. * length)),
        };
        let mut points = vec![center];
        if length > 0. {
            // Where the photo has no direction, strokes are nearly level.
            let level = V2::new(1., (turn - 0.5) * 0.7);
            let ends =
                [1., -1.].map(|side| self.walk(center, level * side, color, length / 2., size));
            let [forward, back] = ends;
            points = back
                .into_iter()
                .rev()
                .chain(points)
                .chain(forward)
                .collect();
            if points.len() == 1 {
                // A short stroke, where the photo changes at once in both directions.
                let along = self.direction(center, level) * size * 0.3;
                points = vec![center - along, center + along];
            }
        }
        Stroke {
            color: decode(color.map(|value| value + change)),
            width,
            points,
        }
    }

    /// Returns the direction of a stroke with the length 1, on the same side as the last one.
    fn direction(&self, point: P2, last: V2) -> V2 {
        let last = last.normalize();
        let along = self.index(point).map_or(V2::zero(), |i| self.directions[i]);
        let along = if along.dot(last) < 0. { -along } else { along };
        // A weak direction changes the last one only a little.
        (along + last * (1. - along.length()) * 0.6 + last * 0.05).normalize()
    }

    /// Follows the edges of the photo until the color is another one.
    fn walk(&self, from: P2, mut last: V2, color: Color, length: f32, size: f32) -> Vec<P2> {
        let step = size * 0.5;
        let mut points = vec![];
        let mut point = from;
        for _ in 0..(length / step).ceil() as usize {
            last = self.direction(point, last);
            let next = point + last * step;
            match self.color(next) {
                Some(other) if distance(color, other) < 0.12 => {}
                _ => break,
            }
            points.push(next);
            point = next;
        }
        points
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{Image, Picture};

    fn world() -> World {
        World::new(600., 300., 7)
    }

    fn photo(paint: impl Fn(u32, u32) -> [u8; 3]) -> PlacedImage {
        let mut file = std::io::Cursor::new(vec![]);
        image::RgbImage::from_fn(600, 300, |x, y| image::Rgb(paint(x, y)))
            .write_to(&mut file, image::ImageFormat::Png)
            .unwrap();
        let image = Image::from_bytes(file.into_inner()).unwrap();
        image.covering(world().rect())
    }

    fn strokes(photo: &PlacedImage, options: &StrokeOptions, seed: u64) -> Strokes {
        let mut rng = rand::SeedableRng::seed_from_u64(seed);
        photo.strokes(&world(), options, &mut rng).unwrap()
    }

    /// Calm at the left, and small squares at the right.
    fn half_busy() -> PlacedImage {
        photo(|x, y| match x > 300 && (x / 12 + y / 12) % 2 == 0 {
            true => [230, 220, 200],
            false => [60, 80, 120],
        })
    }

    #[test]
    fn small_strokes_are_where_the_details_are() {
        let options = StrokeOptions::new(&world());
        let strokes = strokes(&half_busy(), &options, 1).strokes;
        let mut widths: Vec<_> = strokes.iter().map(|stroke| stroke.width).collect();
        assert!(widths.is_sorted_by(|a, b| a >= b));
        widths.dedup();
        assert_eq!(widths, [22.5, 15., 7.5, 3.75]);
        let (mut calm, mut busy) = (0, 0);
        for stroke in strokes.iter().filter(|stroke| stroke.width < 15.) {
            match stroke.points[stroke.points.len() / 2].x < 280. {
                true => calm += 1,
                false => busy += 1,
            }
        }
        assert!(calm == 0 && busy > 300, "{} {}", calm, busy);
    }

    #[test]
    fn strokes_follow_edges() {
        // Edges that rise by one in two.
        let photo = photo(|x, y| match (x + 2 * y) / 60 % 2 == 0 {
            true => [220, 200, 90],
            false => [40, 60, 130],
        });
        let options = StrokeOptions {
            detail: 0.,
            ..StrokeOptions::new(&world())
        };
        let strokes = strokes(&photo, &options, 1).strokes;
        let edge = V2::new(2., 1.).normalize();
        let along: Vec<f32> = strokes
            .iter()
            .map(|stroke| stroke.points[stroke.points.len() - 1] - stroke.points[0])
            .filter(|way| way.length() > 15.)
            .map(|way| way.normalize().dot(edge).abs())
            .collect();
        let mean = along.iter().sum::<f32>() / along.len() as f32;
        assert!(along.len() > 100 && mean > 0.97, "{} {}", along.len(), mean);
    }

    #[test]
    fn strokes_have_a_limit() {
        let photo = photo(|x, y| [(x * 37 + y * 91) as u8, (x * y) as u8, 90]);
        let new = StrokeOptions::new(&world());
        for mark in [Mark::Strokes, Mark::Dots, Mark::Lines] {
            let count = |detail, limit| {
                let options = StrokeOptions {
                    mark,
                    detail,
                    limit,
                    ..new.clone()
                };
                strokes(&photo, &options, 1).len()
            };
            assert!(count(0., 40_000) < count(0.5, 40_000));
            assert!(count(0.5, 40_000) < count(1., 40_000));
            assert_eq!(count(1., 5000), 5000, "{:?}", mark);
        }
        let few = StrokeOptions { limit: 100, ..new };
        let mut rng = rand::SeedableRng::seed_from_u64(1);
        assert!(photo.strokes(&world(), &few, &mut rng).is_err());
    }

    /// All strokes change the picture by about the same amount.
    #[test]
    fn limits_keep_equal_strokes() {
        let photo = photo(|x, y| [((x / 4 + y / 4) % 2 * 255) as u8; 3]);
        let count = |limit| {
            let options = StrokeOptions {
                size: 16.,
                limit,
                ..StrokeOptions::new(&world())
            };
            strokes(&photo, &options, 1).len()
        };
        let all = count(60_000);
        assert!(all > 3000, "{}", all);
        assert_eq!(count(all - 500), all - 500);
    }

    #[test]
    fn detail_comes_in_small_steps() {
        let photo = photo(|x, y| [(x * 37 + y * 91) as u8, (x * y) as u8, 90]);
        let count = |detail| {
            let options = StrokeOptions {
                detail,
                ..StrokeOptions::new(&world())
            };
            strokes(&photo, &options, 1).len()
        };
        let counts: Vec<_> = (0..=20).map(|i| count(i as f32 / 20.)).collect();
        assert!(counts.is_sorted(), "{:?}", counts);
        // The strokes just after a new layer starts are only a few more.
        for start in [0., 1. / 3., 2. / 3.] {
            let (before, after) = (count(start), count(start + 0.01));
            assert!(after < before + before / 10, "{} {}", before, after);
        }
    }

    #[test]
    fn seeds_change_strokes() {
        let options = StrokeOptions::new(&world());
        let points = |seed| {
            let strokes = strokes(&half_busy(), &options, seed).strokes;
            strokes
                .into_iter()
                .map(|stroke| stroke.points)
                .collect::<Vec<_>>()
        };
        assert_eq!(points(1), points(1));
        assert_ne!(points(1), points(2));
    }

    #[test]
    fn lines_come_near_between_their_points() {
        let rect = Rect {
            bottom_left: P2::new(40., 40.),
            width: 20.,
            height: 20.,
        };
        let ends = [P2::new(0., 50.), P2::new(100., 50.)];
        assert!(comes_near(&ends, rect, 1.));
        assert!(!comes_near(&[ends[0], P2::new(100., 200.)], rect, 1.));
    }

    #[test]
    fn titles_have_a_calm_place() {
        let calm = Rect {
            bottom_left: P2::new(350., 50.),
            width: 200.,
            height: 100.,
        };
        let options = StrokeOptions {
            calm: Some(calm),
            detail: 1.,
            ..StrokeOptions::new(&world())
        };
        let strokes = strokes(&half_busy(), &options, 1).strokes;
        let is_inside = |stroke: &&Stroke| stroke.points.iter().any(|p| is_near(*p, calm, 0.));
        let mut inside = strokes.iter().filter(is_inside);
        assert!(inside.all(|stroke| stroke.width >= 15.));
    }

    #[test]
    fn wrong_options_give_an_error() {
        let photo = half_busy();
        let new = StrokeOptions::new(&world());
        let calm = |width| {
            Some(Rect {
                bottom_left: P2::new(10., 10.),
                width,
                height: 10.,
            })
        };
        let wrong = [
            StrokeOptions {
                calm: calm(-1.),
                ..new.clone()
            },
            StrokeOptions {
                calm: calm(f32::NAN),
                ..new.clone()
            },
            StrokeOptions {
                size: 0.1,
                ..new.clone()
            },
            StrokeOptions {
                size: f32::NAN,
                ..new.clone()
            },
            StrokeOptions {
                detail: 1.1,
                ..new.clone()
            },
            StrokeOptions {
                detail: f32::NAN,
                ..new
            },
        ];
        for options in wrong {
            let mut rng = rand::SeedableRng::seed_from_u64(1);
            assert!(photo.strokes(&world(), &options, &mut rng).is_err());
        }
    }

    /// The next lines look as they did before.
    #[test]
    fn strokes_keep_the_look_of_lines() {
        let picture = Picture::paint(world(), 1, |world, rng| {
            let strokes = half_busy().strokes(&world, &StrokeOptions::new(&world), rng)?;
            Ok(move |_: crate::Context, canvas: &mut Canvas| {
                canvas.set_line_ends(LineEnds::Square);
                let look = canvas.line_look();
                canvas.paint(strokes.clone());
                assert_eq!(canvas.line_look(), look);
            })
        });
        picture.unwrap();
    }
}
