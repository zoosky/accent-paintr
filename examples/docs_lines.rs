//! Code from `docs/content/posts/painting-the-canvas/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_lines`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, _world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(1., 0., 1.));
            zigzags(canvas);
        })
    })
}

fn zigzags(canvas: &mut Canvas) {
    let looks = [
        (LineEnds::Flat, LineCorners::Pointed),
        (LineEnds::Round, LineCorners::Round),
        (LineEnds::Square, LineCorners::Cut),
    ];
    for (i, (ends, corners)) in looks.into_iter().enumerate() {
        let y = 475. - 175. * i as f32;
        canvas.set_stroke_width(40.);
        canvas.set_line_ends(ends);
        canvas.set_line_corners(corners);
        canvas.move_to(P2::new(80., y));
        canvas.line_to(P2::new(200., y + 100.));
        canvas.line_to(P2::new(300., y));
        canvas.line_to(P2::new(430., y));
        canvas.stroke();
    }
}
