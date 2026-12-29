//! Boulevard: a canvas divided again and again by black lines, with a few fields in primary
//! colors, after the abstract paintings of Piet Mondrian.
//!
//! Run with `cargo run --release --example gallery_boulevard`. Use `--seed` for another picture.

use accent_paintr::prelude::*;

fn rgb(hex: u32) -> LinSrgb {
    let channel = |shift: u32| ((hex >> shift) & 255) as f32 / 255.;
    palette::Srgb::new(channel(16), channel(8), channel(0)).into_linear()
}

fn area(field: &Rect) -> f32 {
    field.width * field.height
}

/// Divides `field` until the parts are small enough, and collects the parts and dividing lines.
fn divide(
    field: Rect,
    depth: usize,
    unit: f32,
    rng: &mut ChaCha20Rng,
    fields: &mut Vec<Rect>,
    lines: &mut Vec<Rect>,
) {
    let smallest = unit * 0.075;
    let (width, height) = (field.width, field.height);
    let longest = width.max(height);
    // Stopping early now and then leaves the large, calm fields.
    let stop = depth > 2 && rng.random_bool(0.07 * depth as f64);
    if longest < smallest * 2.2 || stop {
        fields.push(field);
        return;
    }

    // Stay away from the middle, because even divisions look like a table.
    let mut ratio = rng.random_range(0.2..0.4);
    if rng.random() {
        ratio = 1. - ratio;
    }
    let at = (longest * ratio).max(smallest).min(longest - smallest);
    let line = unit * [0.009, 0.014, 0.02][rng.random_range(0..3)];
    let P2 { x, y, .. } = field.bottom_left;
    let rect = |x, y, width, height| Rect {
        bottom_left: P2::new(x, y),
        width,
        height,
    };

    let (first, second) = if width > height {
        lines.push(rect(x + at - line / 2., y, line, height));
        (rect(x, y, at, height), rect(x + at, y, width - at, height))
    } else {
        lines.push(rect(x, y + at - line / 2., width, line));
        (rect(x, y, width, at), rect(x, y + at, width, height - at))
    };
    divide(first, depth + 1, unit, rng, fields, lines);
    divide(second, depth + 1, unit, rng, fields, lines);
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let unit = world.width.min(world.height);
        let (mut fields, mut lines) = (vec![], vec![]);
        divide(world.rect(), 0, unit, rng, &mut fields, &mut lines);
        fields.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());

        // One large field in a strong color, balanced by smaller ones.
        let (red, blue, yellow, black) = (0xc8201c, 0x1c479c, 0xf2c51d, 0x15151a);
        let mut accents = vec![black, blue, yellow, red, yellow, blue, yellow, blue];
        let mut colors: Vec<u32> = fields
            .iter()
            .map(|_| [0xf3efe4, 0xebe7dc, 0xf7f4ec, 0xe2e1da][rng.random_range(0..4)])
            .collect();
        colors[rng.random_range(0..3)] = red;
        while let Some(accent) = accents.pop() {
            if fields.len() > 4 {
                colors[rng.random_range(3..fields.len())] = accent;
            }
        }

        Ok(move |_ctx: Context, canvas: &mut Canvas| {
            for (field, color) in fields.iter().zip(&colors) {
                canvas.set_color(rgb(*color));
                canvas.paint(Filled(*field));
            }
            canvas.set_color(rgb(0x15151a));
            for line in &lines {
                canvas.paint(Filled(*line));
            }
        })
    })
}
