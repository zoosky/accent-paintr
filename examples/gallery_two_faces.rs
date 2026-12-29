//! Two Faces: a portrait seen from the front and from the side at once, broken into facets,
//! after the cubist portraits of Pablo Picasso.
//!
//! Run with `cargo run --release --example gallery_two_faces`. Use `--seed` for another picture.

use accent_paintr::prelude::*;

/// A shape that light breaks into facets, and that may have an outline.
struct Shape {
    facets: Vec<(Polygon, LinSrgb)>,
    outline: Option<(Polygon, f32)>,
}

/// Lines across the whole picture, along which the shapes break: a point and a normal.
type Cracks = Vec<(P2, V2)>;

const INK: u32 = 0x17151c;

fn rgb(hex: u32) -> LinSrgb {
    let channel = |shift: u32| ((hex >> shift) & 255) as f32 / 255.;
    palette::Srgb::new(channel(16), channel(8), channel(0)).into_linear()
}

/// Keeps the part of the polygon on the side of the line through `origin` that `normal` points to.
fn cut(polygon: &Polygon, origin: P2, normal: V2) -> Polygon {
    let side = |p: P2| (p - origin).dot(normal);
    let next = polygon.vertices().skip(1).chain(polygon.vertices().take(1));
    let mut kept = vec![];
    for (a, b) in polygon.vertices().zip(next) {
        let (from, to) = (side(a), side(b));
        if from >= 0. {
            kept.push(a);
        }
        if (from >= 0.) != (to >= 0.) {
            kept.push(a + (b - a) * (from / (from - to)));
        }
    }
    kept.into_iter().collect()
}

fn polygon(points: &[(f32, f32)]) -> Polygon {
    points.iter().map(|(x, y)| P2::new(*x, *y)).collect()
}

/// A closed curve through the points.
fn curve(points: &[(f32, f32)]) -> Polygon {
    let at = |i: usize| {
        let (x, y) = points[i % points.len()];
        V2::new(x, y)
    };
    let n = points.len();
    (0..n)
        .flat_map(|i| {
            let (a, b, c, d) = (at(i + n - 1), at(i), at(i + 1), at(i + 2));
            (0..12).map(move |step| {
                let t = step as f32 / 12.;
                let point = b * 2.
                    + (c - a) * t
                    + (a * 2. - b * 5. + c * 4. - d) * (t * t)
                    + (b * 3. - a - c * 3. + d) * (t * t * t);
                (point * 0.5).to_point()
            })
        })
        .collect()
}

/// Breaks a shape along the cracks. Facets next to each other get different tones.
fn shape(whole: Polygon, color: u32, contrast: f32, outline: f32, cracks: &Cracks) -> Shape {
    let mut facets = vec![(whole.clone(), 0u32)];
    for (i, (origin, normal)) in cracks.iter().enumerate() {
        facets = facets
            .into_iter()
            .flat_map(|(facet, sides)| {
                let kept = cut(&facet, *origin, *normal);
                let rest = cut(&facet, *origin, *normal * -1.);
                vec![(kept, sides), (rest, sides | 1 << i)]
            })
            .filter(|(facet, _)| facet.vertices().count() > 2)
            .collect();
    }
    let facets = facets
        .into_iter()
        .map(|(facet, sides)| {
            let tone: f32 = [0.1, -0.75, 0.6, -0.25, 0.9]
                [(sides.wrapping_mul(2_654_435_761) >> 16) as usize % 5];
            let target = if tone > 0. { 0xfff3d6 } else { 0x1b2140 };
            (facet, rgb(color).mix(rgb(target), tone.abs() * contrast))
        })
        .collect();
    Shape {
        facets,
        outline: if outline > 0. {
            Some((whole, outline))
        } else {
            None
        },
    }
}

fn eye(center: (f32, f32), size: f32, tilt: f32, iris: u32, cracks: &Cracks) -> Vec<Shape> {
    let (x, y) = center;
    let turn = |(dx, dy): (f32, f32)| {
        let (sin, cos) = tilt.sin_cos();
        (
            x + (dx * cos - dy * sin) * size,
            y + (dx * sin + dy * cos) * size,
        )
    };
    let almond: Vec<_> = [
        (-1., 0.),
        (-0.45, 0.42),
        (0.15, 0.5),
        (0.7, 0.25),
        (1.05, -0.08),
        (0.4, -0.34),
        (-0.3, -0.36),
    ]
    .iter()
    .map(|p| turn(*p))
    .collect();
    let round = |radius: f32| -> Polygon {
        let (x, y) = turn((0.08, 0.05));
        Polygon::from(Ngon::new(P2::new(x, y), 40, radius * size))
    };
    vec![
        shape(curve(&almond), 0xfbf6e8, 0.12, 0.018, cracks),
        shape(round(0.36), iris, 0.3, 0.01, cracks),
        shape(round(0.17), INK, 0., 0., &vec![]),
    ]
}

fn portrait(rng: &mut ChaCha20Rng) -> Vec<Shape> {
    let cracks: Cracks = (0..6)
        .map(|i| {
            let angle = i as f32 / 6. * PI + rng.random_range(-0.25..0.25);
            let offset = rng.random_range(-0.45..0.45);
            let normal = V2::new(angle.cos(), angle.sin());
            ((normal * offset).to_point(), normal)
        })
        .collect();
    let palettes = [
        // Background left and right, front and side of the face, hat, coat.
        [0xc99a4b, 0x4f7486, 0xe9a48a, 0x7fa99b, 0xb8322f, 0x24416e],
        [0x8c4a3c, 0x3f6f73, 0xf0c27b, 0x6f8fc0, 0x2f7a5b, 0x6b2f4a],
        [0x6b7f9e, 0xc77f4f, 0xf2b8a2, 0xe2c35a, 0x3a3f7a, 0x8f2f35],
    ];
    let [left, right, front, side, hat, coat] = palettes[rng.random_range(0..palettes.len())];

    let mut shapes = vec![
        shape(
            polygon(&[(-3., -3.), (0.1, -3.), (-0.15, 3.), (-3., 3.)]),
            left,
            0.34,
            0.,
            &cracks,
        ),
        shape(
            polygon(&[(0.1, -3.), (3., -3.), (3., 3.), (-0.15, 3.)]),
            right,
            0.34,
            0.,
            &cracks,
        ),
    ];

    // Hair behind the head, on one side only.
    let hair = [
        (-0.35, 0.75),
        (-0.68, 0.45),
        (-0.74, 0.),
        (-0.8, -0.42),
        (-0.5, -0.5),
        (-0.3, -0.1),
    ];
    shapes.push(shape(curve(&hair), 0x3a2430, 0.3, 0.02, &cracks));

    let neck = [
        (-0.2, -0.3),
        (0.2, -0.3),
        (0.27, -0.74),
        (0.02, -0.95),
        (-0.27, -0.74),
    ];
    shapes.push(shape(polygon(&neck), front, 0.4, 0.02, &cracks));

    // A coat on one shoulder, and a striped shirt on the other.
    let shirt = polygon(&[
        (0.02, -0.93),
        (0.27, -0.7),
        (0.72, -0.86),
        (0.98, -1.4),
        (0.02, -1.4),
    ]);
    shapes.push(shape(shirt.clone(), 0xf4ecd8, 0.15, 0., &cracks));
    for i in 0..5 {
        let top = P2::new(0., -0.8 - i as f32 * 0.12);
        let down = V2::new(0.12, -1.);
        let stripe = cut(&cut(&shirt, top, down), top + down * 0.055, down * -1.);
        shapes.push(shape(stripe, coat, 0.2, 0., &cracks));
    }
    shapes.push(Shape {
        facets: vec![],
        outline: Some((shirt, 0.02)),
    });
    let coat_shape = [
        (0.02, -0.93),
        (-0.27, -0.7),
        (-0.78, -0.82),
        (-1.02, -1.4),
        (0.02, -1.4),
    ];
    shapes.push(shape(polygon(&coat_shape), coat, 0.4, 0.02, &cracks));

    // The whole head, seen from the front.
    let head = [
        (0., 0.8),
        (0.36, 0.68),
        (0.53, 0.32),
        (0.5, -0.08),
        (0.3, -0.42),
        (0.02, -0.58),
        (-0.3, -0.44),
        (-0.5, -0.1),
        (-0.54, 0.32),
        (-0.36, 0.68),
    ];
    shapes.push(shape(curve(&head), side, 0.36, 0.024, &cracks));

    // The other half is a profile, whose nose points into the first face.
    let profile = [
        (0.03, 0.8),
        (0.1, 0.52),
        (0.05, 0.31),
        (0.16, 0.12),
        (0.3, -0.05),
        (0.27, -0.11),
        (0.1, -0.12),
        (0.09, -0.18),
        (0.18, -0.225),
        (0.1, -0.265),
        (0.16, -0.32),
        (0.07, -0.38),
        (0.1, -0.48),
        (0.02, -0.58),
        (-0.16, -0.54),
        (-0.32, -0.42),
        (-0.45, -0.22),
        (-0.53, 0.05),
        (-0.54, 0.32),
        (-0.47, 0.54),
        (-0.33, 0.7),
        (-0.15, 0.78),
    ];
    shapes.push(shape(polygon(&profile), front, 0.32, 0.024, &cracks));

    let ear = [
        (-0.52, 0.2),
        (-0.65, 0.23),
        (-0.67, 0.06),
        (-0.57, -0.07),
        (-0.5, -0.02),
    ];
    shapes.push(shape(curve(&ear), front, 0.4, 0.018, &cracks));
    let earring = [(-0.58, -0.1), (-0.5, -0.27), (-0.66, -0.27)];
    shapes.push(shape(polygon(&earring), 0xf0c22f, 0.2, 0.014, &cracks));

    let cheek = [(-0.44, -0.02), (-0.2, -0.04), (-0.3, -0.26)];
    shapes.push(shape(polygon(&cheek), hat, 0.35, 0., &cracks));

    let lips = [
        (-0.17, -0.265),
        (0.02, -0.19),
        (0.09, -0.18),
        (0.18, -0.225),
        (0.1, -0.265),
    ];
    shapes.push(shape(polygon(&lips), 0xb3202c, 0.15, 0.012, &cracks));
    let lower = [
        (-0.17, -0.265),
        (0.1, -0.265),
        (0.16, -0.32),
        (0.07, -0.36),
        (-0.06, -0.35),
    ];
    shapes.push(shape(polygon(&lower), 0xd8434a, 0.15, 0.012, &cracks));

    shapes.extend(eye((-0.23, 0.22), 0.19, 0.06, 0x2f6f9f, &cracks));
    shapes.extend(eye((0.31, 0.34), 0.13, -0.5, 0x8a5a24, &cracks));
    let brows = [
        [(-0.45, 0.36), (-0.22, 0.46), (0.02, 0.4), (-0.22, 0.42)],
        [(0.18, 0.56), (0.32, 0.55), (0.46, 0.42), (0.31, 0.51)],
    ];
    for brow in &brows {
        shapes.push(shape(polygon(brow), INK, 0., 0.014, &vec![]));
    }

    let brim = [
        (-0.72, 0.58),
        (-0.1, 0.72),
        (0.6, 0.52),
        (0.68, 0.62),
        (0.02, 0.86),
        (-0.7, 0.7),
    ];
    let crown = [
        (-0.5, 0.7),
        (-0.44, 1.02),
        (-0.06, 1.12),
        (0.4, 0.98),
        (0.46, 0.66),
        (0., 0.8),
    ];
    shapes.push(shape(polygon(&crown), hat, 0.45, 0.022, &cracks));
    shapes.push(shape(polygon(&brim), INK, 0.12, 0.02, &cracks));
    shapes
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let shapes = portrait(rng);

        // The portrait uses its own coordinates: 2 wide, 2.5 high, with the origin in the center.
        let size = (world.width / 2.).min(world.height / 2.5);
        let place = move |p: P2| world.center() + p.to_vector() * size;
        let place_all = move |shape: &Polygon| Polygon::from(shape.vertices().map(place));

        Ok(move |_ctx: Context, canvas: &mut Canvas| {
            for shape in &shapes {
                for (facet, color) in &shape.facets {
                    canvas.set_color(*color);
                    canvas.paint(Filled(place_all(facet)));
                }
                if let Some((outline, width)) = &shape.outline {
                    canvas.set_color(rgb(INK));
                    canvas.paint(Stroked {
                        element: place_all(outline),
                        width: width * size,
                    });
                }
            }
            // Hatching in the shade of the second face.
            canvas.set_color(rgb(INK));
            for i in 0..6 {
                let start = P2::new(0.31 + i as f32 * 0.02, -0.2 + i as f32 * 0.012);
                canvas.move_to(place(start));
                canvas.line_to(place(start + V2::new(0.05, 0.16)));
                canvas.set_stroke_width(0.007 * size);
                canvas.stroke();
            }
        })
    })
}
