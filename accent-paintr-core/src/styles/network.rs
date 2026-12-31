//! Points that are joined by thin lines.

use super::{layers::between, print::lightness, *};
use std::collections::BTreeSet;

/// How many more points a photo needs.
const FOR_PHOTOS: usize = 4;

parameters! {
    /// The parameters of [`network`].
    Network {
        /// Where the title is
        #[parameter(default = Place::Auto)]
        pub place: Place,
        /// How many points there are, or a quarter of them with a photo
        #[parameter(default = 500, min = 100, max = 2000)]
        pub points: u32,
        /// How many lines start at a point
        #[parameter(default = 3, min = 1, max = 6)]
        pub links: u32,
        /// How thick the points and lines are
        #[parameter(default = 1., min = 0.5, max = 3.)]
        pub thickness: f32,
    }
}

/// Points around the title, joined by thin lines. With a photo, they are at its edges.
pub fn network(
    fonts: &Fonts,
    world: World,
    look: Network,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        place: look.place,
        ..look.basics()
    };
    let mut palette = Palette::new(&basics, Colors::Night);
    let photo = basics.photo(&world, &palette);
    if let Some(photo) = &photo {
        photo.image.check_pixels()?;
        if look.colors == Colors::Auto {
            let main = photo.image.colors(1)?.first().copied();
            let main = main.unwrap_or(look.color);
            (palette.ground, palette.ink) = readable(tone(main, 0.17, 0.5, 0.));
        }
    }
    let plain = Layout::new(fonts, &world, &basics, None, &palette)?;
    let layout = match &photo {
        Some(photo) => Layout {
            title: Layout::new(fonts, &world, &basics, Some(photo), &palette)?.title,
            ..plain
        },
        None => plain,
    };
    let short = world.width.min(world.height);
    let quiet = Quiet::new(&layout.title);
    let count = look.points as usize * if photo.is_some() { FOR_PHOTOS } else { 1 };
    let usual = (world.width * world.height / count as f32).sqrt();
    let width = short * if photo.is_some() { 0.0024 } else { 0.0028 } * look.thickness;
    let largest = width * 5.;
    let pad = layout.title.size() * 0.3 + largest;

    let edges = photo.as_ref().map(|photo| Edges::new(photo, &world));
    // A photo can be transparent in some places.
    let is_visible = |point: P2| {
        let color = photo.as_ref().map(|photo| photo.color_at(point));
        color.is_none_or(|color| color.is_some_and(|color| color.alpha >= 0.5))
    };
    let density = Perlin::new(rng.random());
    let mut taken = Taken::new(&world, usual * 1.6);
    let mut points: Vec<P2> = vec![];
    for _ in 0..count * 40 {
        if points.len() == count {
            break;
        }
        let place: [f32; 3] = rng.random();
        let point = P2::new(place[0] * world.width, place[1] * world.height);
        let distance = quiet.distance(point) - pad;
        if distance <= 0. {
            continue;
        }
        if !is_visible(point) {
            continue;
        }
        let space = match &edges {
            Some(edges) => {
                let edge = edges.at(point);
                if place[2] > edge + 0.02 {
                    continue;
                }
                usual * (0.9 - 0.65 * edge)
            }
            None => {
                let at = [point.x / short, point.y / short].map(|x| f64::from(x) * 1.7);
                let noise = density.get(at) as f32;
                let near = 1. - (distance / (short * 0.5)).min(1.);
                usual * (0.65 + 0.4 * near + 0.5 * noise).clamp(0.35, 1.6)
            }
        };
        if !taken.is_near(point, space) {
            taken.add(point);
            points.push(point);
        }
    }

    let is_free = |a: P2, b: P2| {
        let middle = |i: i32| a.lerp(b, i as f32 / 12.);
        (1..12).all(|i| quiet.distance(middle(i)) > pad && is_visible(middle(i)))
    };
    let links = links(&world, &points, look.links as usize, usual * 2.4, is_free);
    let color_at = |point: P2| -> Option<LinSrgb> {
        let color = photo.as_ref()?.color_at(point)?;
        if look.colors != Colors::Auto {
            // The photo is only visible in the places of the points.
            return Some(palette.art[0]);
        }
        // Dark parts of the photo have to be visible on the dark ground.
        let color = LinSrgb::new(color.red, color.green, color.blue);
        Some(within(color, 0.62, 0.95))
    };
    let lines: Vec<_> = links
        .into_iter()
        .map(|(a, b)| {
            let (a, b) = (points[a], points[b]);
            let color = match color_at(a.lerp(b, 0.5)) {
                Some(color) => between(palette.ground, color, 0.75),
                // Short lines are stronger.
                None => {
                    let part = 1. - ((b - a).length() / (usual * 2.4)).min(1.);
                    between(palette.ground, palette.art[0], 0.4 + 0.5 * part)
                }
            };
            (a, b, color)
        })
        .collect();
    let dots: Vec<_> = points
        .iter()
        .map(|point| {
            let is_large = photo.is_none() && rng.random_bool(0.06);
            let size = rng.random_range(1.2..2.1);
            let color = match (color_at(*point), is_large) {
                (Some(color), _) => color,
                (None, true) => palette.art[1],
                (None, false) => palette.art[if rng.random_bool(0.2) { 2 } else { 0 }],
            };
            (
                *point,
                width * if is_large { size * 2.4 } else { size },
                color,
            )
        })
        .collect();

    // So dark that people can read the title on all parts of it.
    let behind = photo.filter(|_| look.colors == Colors::Auto);
    let behind = behind.map(|photo| PlacedImage {
        image: photo.image.with_look(Look::shade(palette.ground, 0.76)),
        ..photo
    });

    let text = basics.describe("points that are joined by thin lines");
    let ground = palette.ground;
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(canvas, &world, behind.as_ref(), ground, None);
        canvas.set_line_ends(LineEnds::Flat);
        for (from, to, color) in &lines {
            canvas.set_color(*color);
            canvas.move_to(*from);
            canvas.line_to(*to);
            canvas.set_stroke_width(width);
            canvas.stroke();
        }
        for (point, radius, color) in &dots {
            canvas.set_color(*color);
            canvas.paint(crate::Filled(crate::Ellipse::circle(*point, *radius)));
        }
        layout.paint(canvas);
    })
}

/// Returns the lines from each point to its nearest ones, as places in the list. There are no two
/// between the same points.
fn links(
    world: &World,
    points: &[P2],
    count: usize,
    reach: f32,
    is_free: impl Fn(P2, P2) -> bool,
) -> BTreeSet<(usize, usize)> {
    let columns = (world.width / reach).ceil() as usize + 1;
    let rows = (world.height / reach).ceil() as usize + 1;
    let cell = |point: P2| {
        let (x, y) = ((point.x / reach) as usize, (point.y / reach) as usize);
        (x.min(columns - 1), y.min(rows - 1))
    };
    let mut cells = vec![vec![]; columns * rows];
    for (i, point) in points.iter().enumerate() {
        let (x, y) = cell(*point);
        cells[y * columns + x].push(i);
    }
    let mut links = BTreeSet::new();
    for (i, point) in points.iter().enumerate() {
        let (x, y) = cell(*point);
        let mut near = vec![];
        for row in y.saturating_sub(1)..=(y + 1).min(rows - 1) {
            for column in x.saturating_sub(1)..=(x + 1).min(columns - 1) {
                for other in &cells[row * columns + column] {
                    let distance = (points[*other] - *point).length();
                    if *other != i && distance < reach {
                        near.push((distance, *other));
                    }
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let free = near
            .into_iter()
            .filter(|(_, j)| is_free(*point, points[*j]));
        links.extend(free.take(count).map(|(_, j)| (i.min(j), i.max(j))));
    }
    links
}

/// How strong the edges in a photo are, from 0 to 1.
struct Edges {
    columns: usize,
    rows: usize,
    side: f32,
    strengths: Vec<f32>,
}

impl Edges {
    fn new(photo: &PlacedImage, world: &World) -> Self {
        let side = (world.width * world.height / 40_000.).sqrt();
        let photo = photo.shrunken(1. / side);
        let count = |length: f32| (length / side).ceil() as usize;
        let (columns, rows) = (count(world.width), count(world.height));
        let light: Vec<_> = (0..columns * rows)
            .map(|i| {
                let (x, y) = ((i % columns) as f32 + 0.5, (i / columns) as f32 + 0.5);
                let point = P2::new(
                    (x * side).min(world.width * 0.999),
                    (y * side).min(world.height * 0.999),
                );
                lightness(&photo, point)
            })
            .collect();
        let at = |x: usize, y: usize| light[y.min(rows - 1) * columns + x.min(columns - 1)];
        let mut strengths: Vec<_> = (0..columns * rows)
            .map(|i| {
                let (x, y) = (i % columns, i / columns);
                let ends = [
                    (at(x.saturating_sub(1), y), at(x + 1, y)),
                    (at(x, y.saturating_sub(1)), at(x, y + 1)),
                ];
                let [across, up] = ends.map(|(a, b)| Some(a? - b?));
                // Nothing where the photo is transparent.
                match (at(x, y), across, up) {
                    (Some(_), Some(across), Some(up)) => across.hypot(up),
                    _ => 0.,
                }
            })
            .collect();
        let mut sorted = strengths.clone();
        sorted.sort_by(f32::total_cmp);
        let strong = sorted[sorted.len() * 94 / 100].max(0.02);
        for strength in &mut strengths {
            *strength = (*strength / strong).min(1.).powf(1.4);
        }
        Self {
            columns,
            rows,
            side,
            strengths,
        }
    }

    fn at(&self, point: P2) -> f32 {
        let index = |place: f32, count: usize| ((place / self.side) as usize).min(count - 1);
        self.strengths[index(point.y, self.rows) * self.columns + index(point.x, self.columns)]
    }
}
