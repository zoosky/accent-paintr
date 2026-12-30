//! Code from `docs/content/posts/text/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_titles`.

use accent_paintr::prelude::*;

#[derive(Parameters)]
struct Cover {
    #[parameter(default = "The quiet hours before a storm")]
    title: String,
    #[parameter(default = "Field notes")]
    note: String,
}

fn main() -> Result<()> {
    let (options, look) = Options::with_parameters::<Cover>();
    run_fn_with(options, look, |_gpu, world, look, _rng| {
        let font = Font::from_bytes(include_bytes!("docs_text/InstrumentSans.ttf"))?;
        let margin = world.width / 12.;
        let space = Rect {
            bottom_left: P2::new(margin, margin),
            width: world.width - 2. * margin,
            height: world.height / 2.,
        };
        let title = font.title(
            &look.title,
            space,
            &TitleStyle {
                note: Some(look.note),
                ..TitleStyle::new(&world)
            },
        )?;

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(hex(0x0b1020));
            canvas.paint(Filled(ctx.world));

            // The arcs start at the top right corner of the title.
            let used = title.bounds();
            let corner = used.bottom_left + V2::new(used.width, used.height);
            canvas.set_color(hex(0xff7a3d));
            for ring in 1..=30 {
                canvas.paint(Stroked {
                    element: Ellipse::circle(corner, ring as f32 * 14.),
                    width: 1.5,
                });
            }

            // A line around the letters keeps the arcs away from them.
            canvas.set_color(hex(0x0b1020));
            canvas.set_line_corners(LineCorners::Round);
            canvas.paint(Stroked {
                element: title.clone(),
                width: title.size() / 3.,
            });
            canvas.set_color(hex(0xf4efe6));
            canvas.paint(Filled(title.clone()));
        })
    })
}
