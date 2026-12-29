//! Anemone: thousands of threads that wander outwards from a ring.
//!
//! Run with `cargo run --release --example gallery_anemone`. Use `--seed` for another picture.

use accent_paintr::prelude::*;
use std::f32::consts::PI as HALF_TURN;

const THREADS: usize = 5200;
/// Each thread changes color this many times.
const PIECES: usize = 14;
const STEPS_PER_PIECE: usize = 9;

struct Piece {
    points: Vec<P2>,
    color: LinSrgb,
    alpha: f32,
}

fn rgb(hex: u32) -> LinSrgb {
    let channel = |shift: u32| ((hex >> shift) & 255) as f32 / 255.;
    palette::Srgb::new(channel(16), channel(8), channel(0)).into_linear()
}

/// The color at `t` between the ring (0) and the tip of a thread (1).
fn color_at(t: f32) -> LinSrgb {
    let stops = [
        rgb(0x27306b),
        rgb(0x2a7fa8),
        rgb(0x3fc1a5),
        rgb(0xf3c65a),
        rgb(0xf26b4e),
        rgb(0xd93a7c),
    ];
    let position = t.clamp(0., 0.999) * (stops.len() - 1) as f32;
    let index = position as usize;
    stops[index].mix(stops[index + 1], position.fract())
}

fn thread(world: World, fbm: &Fbm<Perlin>, rng: &mut ChaCha20Rng) -> Vec<Piece> {
    let unit = world.width.min(world.height);
    let angle = rng.random_range(0.0..2. * HALF_TURN);
    let direction = V2::new(angle.cos(), angle.sin());

    // Neighboring threads have similar lengths, which gives the fringe its lobes.
    let lobe = fbm.noise(P2::new(direction.x * 1.6 + 7., direction.y * 1.6));
    let length = unit * (0.25 + 0.13 * lobe) * rng.random_range(0.72..1.04);
    let step = length / (PIECES * STEPS_PER_PIECE) as f32;

    let ring = unit * (0.105 + rng.random_range(-0.004..0.004));
    let mut at = world.center() + direction * ring;
    let mut wobble = 0.;
    let shade = rng.random_range(-0.09..0.09);

    let mut pieces = vec![];
    for piece in 0..PIECES {
        let t = piece as f32 / PIECES as f32;
        let mut points = vec![at];
        for _ in 0..STEPS_PER_PIECE {
            let p = at.to_vector() / unit;
            let current = fbm.noise(P2::new(p.x * 3.2, p.y * 3.2 + 40.)) * 1.5 * t;
            wobble = wobble * 0.86 + rng.random_range(-0.34..0.34);
            let heading = angle + current + wobble;
            at += V2::new(heading.cos(), heading.sin()) * step;
            points.push(at);
        }
        pieces.push(Piece {
            points,
            color: color_at(t + shade),
            alpha: 0.75 - 0.25 * t,
        });
    }
    pieces
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let fbm = Fbm::<Perlin>::new(rng.random());
        let unit = world.width.min(world.height);

        let mut threads: Vec<Vec<Piece>> = (0..THREADS).map(|_| thread(world, &fbm, rng)).collect();
        // Sparks that came loose from the tips.
        let sparks: Vec<(P2, f32, LinSrgb)> = (0..900)
            .map(|_| {
                let source = &threads[rng.random_range(0..THREADS)];
                let tip = *source.last().unwrap().points.last().unwrap();
                let away = (tip - world.center()) * rng.random_range(0.02f32..0.75).powi(2);
                let size = unit * rng.random_range(0.0005..0.0016);
                (tip + away, size, color_at(rng.random_range(0.6..1.)))
            })
            .collect();
        // Paint the outer pieces first, so that the dark ring stays on top.
        threads.iter_mut().for_each(|pieces| pieces.reverse());

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(rgb(0x0e1020));
            canvas.paint(Filled(ctx.world));

            for (center, size, color) in &sparks {
                canvas.set_color_alpha(*color, 0.8);
                canvas.paint(Filled(Ngon::diamond(*center, *size)));
            }

            canvas.set_stroke_width(unit * 0.0009);
            for layer in 0..PIECES {
                for piece in threads.iter().map(|pieces| &pieces[layer]) {
                    canvas.set_color_alpha(piece.color, piece.alpha);
                    canvas.move_to(piece.points[0]);
                    piece.points[1..].iter().for_each(|p| canvas.line_to(*p));
                    canvas.stroke();
                }
            }
        })
    })
}
