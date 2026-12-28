//! Code from `docs/content/posts/path-manipulation/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_path_manipulation`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(1., 0.8, 0.8));
            square(world, canvas);
            canvas.set_color(LinSrgb::new(1., 0.4, 0.4));
            noise(world, &ctx, canvas);
            canvas.set_color(LinSrgb::new(1., 0., 0.));
            cloth(world, &ctx, canvas);
        })
    })
}

fn square(world: World, canvas: &mut Canvas) {
    let square = Polygon::from(Ngon::square(world.center(), 200.));
    canvas.paint(Filled(square));
}

fn noise(world: World, ctx: &Context, canvas: &mut Canvas) {
    let fbm = Fbm::new().set_seed(world.seed as u32);
    let shift_by_timed_noise = |v: P2| {
        let sample_point = P3::new(v.x, v.y, ctx.time.as_secs_f32().sin() / 5.);
        let t = fbm.noise(sample_point) * 60.;
        v.translate(V2::new(t, t))
    };

    let square = Polygon::from(Ngon::square(world.center(), 200.));
    let square = Polygon::from(square.vertices().map(shift_by_timed_noise));

    canvas.paint(Filled(square));
}

fn cloth(world: World, ctx: &Context, canvas: &mut Canvas) {
    let fbm = Fbm::new().set_seed(world.seed as u32);
    let shift_by_timed_noise = |(v, strength): (P2, f32)| {
        let sample_point = P3::new(v.x / 100., v.y / 100., ctx.time.as_secs_f32().sin() / 2.);
        let t = fbm.noise(sample_point) * strength;
        v.translate(V2::new(t, t))
    };

    let square = Polygon::from(Ngon::square(world.center(), 200.));
    let initial_strength = 15.;
    let splotches = std::iter::successors(Some((square, initial_strength)), |(shape, strength)| {
        let next_strength = strength / 1.5;
        let next_shape = Polygon::from(
            shape
                .clone()
                .subdivide()
                .vertices()
                .map(|v| (v, *strength))
                .map(shift_by_timed_noise),
        );

        Some((next_shape, next_strength))
    })
    .map(|(s, _)| s);

    for splotch in splotches.skip(8).take(1) {
        canvas.paint(Filled(splotch));
    }
}
