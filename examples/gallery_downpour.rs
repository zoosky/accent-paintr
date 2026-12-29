//! Downpour: paint poured and flung over raw canvas in many tangled layers, after the drip
//! paintings of Jackson Pollock.
//!
//! Run with `cargo run --release --example gallery_downpour`. Use `--seed` for another picture.

use accent_paintr::prelude::*;

/// A can of paint, and how it is poured. Sizes are relative to the picture.
struct Pour {
    color: u32,
    count: usize,
    /// The width of the line at a normal speed.
    width: f32,
    /// How far the arm travels.
    length: f32,
    /// How tightly the arm turns.
    curl: f32,
    /// How many drops fly off.
    spatter: f32,
}

struct Mark {
    shape: Polygon,
    color: LinSrgb,
    alpha: f32,
}

fn rgb(hex: u32) -> LinSrgb {
    let channel = |shift: u32| ((hex >> shift) & 255) as f32 / 255.;
    palette::Srgb::new(channel(16), channel(8), channel(0)).into_linear()
}

fn heading(angle: f32) -> V2 {
    V2::new(angle.cos(), angle.sin())
}

/// A pool of paint with an uneven edge, stretched along `direction`.
fn pool(center: P2, radius: f32, direction: V2, stretch: f32, rng: &mut ChaCha20Rng) -> Polygon {
    let side = V2::new(-direction.y, direction.x);
    let (phase, second) = (
        rng.random_range(0.0..2. * PI),
        rng.random_range(0.0..2. * PI),
    );
    (0..22)
        .map(|i| {
            let angle = i as f32 / 22. * 2. * PI;
            let edge = 1. + 0.13 * (angle * 2. + phase).sin() + 0.08 * (angle * 5. + second).sin();
            center + (direction * angle.cos() * stretch + side * angle.sin()) * radius * edge
        })
        .collect()
}

/// A drop that lands away from the line, often with a thin tail that points back to it.
fn drop(from: P2, direction: V2, unit: f32, size: f32, rng: &mut ChaCha20Rng) -> Polygon {
    let distance = unit * 0.075 * rng.random_range(0.1f32..1.).powi(2);
    // Many small drops, and few large ones.
    let radius = unit * size * (0.15 + 0.85 * rng.random_range(0f32..1.).powi(4));
    let stretch = rng.random_range(1.0..1.9);
    pool(from + direction * distance, radius, direction, stretch, rng)
}

fn pour(world: World, pour: &Pour, rng: &mut ChaCha20Rng) -> Vec<Mark> {
    let unit = world.width.min(world.height);
    let color = rgb(pour.color);
    let mut shapes = vec![];

    let mut at = P2::new(
        world.width * rng.random_range(0.04..0.96),
        world.height * rng.random_range(0.04..0.96),
    );
    let mut angle = rng.random_range(0.0..2. * PI);
    let mut turn = 0.;
    let mut speed = 1f32;
    let mut width = 0.;
    let mut edge: Option<(P2, P2)> = None;
    let mut left = pour.length * unit * rng.random_range(0.5..1.4);
    let total = left;

    while left > 0. {
        let step = unit * 0.0042;
        // The arm swings in long arcs that tighten into loops, and speeds up and slows down.
        turn = turn * 0.93 + rng.random_range(-1.0..1.) * 0.03 * pour.curl;
        if rng.random_bool(0.006) {
            // A flick of the wrist.
            turn += rng.random_range(-0.32..0.32) * pour.curl;
        }
        speed = (speed + rng.random_range(-0.11..0.11) + (1. - speed) * 0.02).clamp(0.25, 2.4);
        angle += turn;

        // Come back when the arm leaves the canvas.
        let center = world.center() - at;
        let outside = (center.x.abs() / world.width).max(center.y.abs() / world.height) - 0.44;
        if outside > 0. {
            let home = center.y.atan2(center.x);
            angle += (home - angle).sin() * outside.min(0.1) * 2.2;
        }

        let along = heading(angle);
        at += along * step;
        left -= step;

        // The slower the arm, the more paint lands. The line starts and ends thin.
        let ends = (left.min(total - left) / (unit * 0.03)).min(1.);
        let target = unit * pour.width * ends.max(0.08) / speed.powf(1.1);
        width += (target - width) * 0.16;
        let uneven = width * rng.random_range(0.93..1.07);
        let side = V2::new(-along.y, along.x) * uneven * 0.5;
        let next = (at + side, at - side);
        if let Some((a, b)) = edge {
            shapes.push(vec![a, next.0, next.1, b].into_iter().collect());
        }
        edge = Some(next);

        // Paint piles up where the arm almost stops.
        if speed < 0.45 && rng.random_bool(0.05) {
            let radius = width * rng.random_range(0.6..1.15);
            shapes.push(pool(at, radius, along, rng.random_range(1.0..1.5), rng));
        }
        // Drops keep flying straight on where the arm turns.
        let force = (speed * (0.25 + turn.abs() * 5.)).min(2.);
        if rng.random_bool((0.05 * pour.spatter * force).min(1.) as f64) {
            let away = heading(angle - turn.signum() * rng.random_range(0.1..1.5));
            for _ in 0..rng.random_range(1..4) {
                let from = at
                    + V2::new(rng.random_range(-1.0..1.), rng.random_range(-1.0..1.))
                        * unit
                        * 0.012;
                shapes.push(drop(from, away, unit, 0.0065, rng));
            }
        }
    }
    shapes
        .into_iter()
        .map(|shape| Mark {
            shape,
            color,
            alpha: 1.,
        })
        .collect()
}

/// A brushful flung at the canvas: a pool with rays of drops around it.
fn splash(world: World, color: u32, rng: &mut ChaCha20Rng) -> Vec<Mark> {
    let unit = world.width.min(world.height);
    let center = P2::new(
        world.width * rng.random_range(0.06..0.94),
        world.height * rng.random_range(0.06..0.94),
    );
    let main = heading(rng.random_range(0.0..2. * PI));
    let radius = unit * rng.random_range(0.006..0.017);
    let mut shapes = vec![pool(center, radius, main, 1.4, rng)];
    for _ in 0..rng.random_range(14..40) {
        let away =
            heading(main.y.atan2(main.x) + rng.random_range(-1.0..1.) * rng.random_range(0.2..2.2));
        shapes.push(drop(center + away * radius, away, unit * 1.3, 0.0045, rng));
    }
    shapes
        .into_iter()
        .map(|shape| Mark {
            shape,
            color: rgb(color),
            alpha: 1.,
        })
        .collect()
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let unit = world.width.min(world.height);
        let can = |color, count, width, length, curl, spatter| Pour {
            color,
            count,
            width,
            length,
            curl,
            spatter,
        };
        let (black, white, silver) = (0x16140f, 0xf1ebdc, 0x9a9c98);
        let (ochre, teal, rust, yellow) = (0xb98a3c, 0x4f7f80, 0x9c3f22, 0xe3b92f);

        // Thin paint that soaks into the canvas first.
        let mut marks = vec![];
        for _ in 0..46 {
            let center = P2::new(
                rng.random_range(0.0..world.width),
                rng.random_range(0.0..world.height),
            );
            let radius = unit * rng.random_range(0.02..0.09);
            let color = [0x8d8a7c, 0xa58d62, 0x7d8f8c][rng.random_range(0..3)];
            for i in 0..6 {
                let direction = heading(rng.random_range(0.0..2. * PI));
                marks.push(Mark {
                    shape: pool(center, radius * (1. - i as f32 * 0.09), direction, 1.4, rng),
                    color: rgb(color),
                    alpha: 0.055,
                });
            }
        }

        // The cans are used in turns, so that every color lies over and under the others.
        let rounds = [
            vec![
                can(silver, 9, 0.0052, 2.6, 0.8, 0.7),
                can(teal, 6, 0.0042, 2., 1., 0.8),
                can(black, 9, 0.0085, 3.2, 0.7, 1.),
            ],
            vec![
                can(ochre, 8, 0.0046, 2.2, 1.1, 1.),
                can(white, 9, 0.0052, 2.8, 0.9, 1.1),
                can(black, 9, 0.0062, 3.2, 1., 1.2),
            ],
            vec![
                can(rust, 3, 0.0036, 1.1, 1.3, 1.2),
                can(silver, 10, 0.0026, 2.4, 1.2, 1.),
                can(white, 12, 0.003, 2.6, 1.3, 1.5),
                can(black, 14, 0.0026, 3.4, 1.4, 1.5),
                can(yellow, 3, 0.0036, 0.8, 1.4, 1.4),
            ],
        ];
        for cans in &rounds {
            for can in cans {
                for _ in 0..can.count {
                    marks.extend(pour(world, can, rng));
                }
                for _ in 0..can.count / 2 {
                    marks.extend(splash(world, can.color, rng));
                }
                // A fine spray from shaking the brush.
                for _ in 0..can.count * 28 {
                    let at = P2::new(
                        rng.random_range(0.0..world.width),
                        rng.random_range(0.0..world.height),
                    );
                    let direction = heading(rng.random_range(0.0..2. * PI));
                    marks.push(Mark {
                        shape: drop(at, direction, unit, 0.0034, rng),
                        color: rgb(can.color),
                        alpha: 1.,
                    });
                }
            }
        }

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(rgb(0xd6c6a4));
            canvas.paint(Filled(ctx.world));
            for mark in &marks {
                canvas.set_color_alpha(mark.color, mark.alpha);
                canvas.paint(Filled(&mark.shape));
            }
        })
    })
}
