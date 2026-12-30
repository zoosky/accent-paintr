//! Paints without the desktop tool. CI also runs this in WebAssembly.

// Programs that only use the core give it this name in their `Cargo.toml`.
extern crate accent_paintr_core as accent_paintr;

#[path = "shared/harbor.rs"]
mod harbor;

use accent_paintr::{parameters::Parameters as _, prelude::*, svg::Svg};
use harbor::{LOOK, Light, Look, harbor};

fn paint(seed: u64, look: Look) -> String {
    let world = World::new(300., 200., seed);
    let picture = Picture::paint(world, 1, |world, rng| harbor(world, look, rng)).unwrap();
    let mut svg = Svg::new(&world, None);
    svg.add(picture.canvas().elements()).unwrap();
    svg.file(&[]).unwrap()
}

#[test]
fn a_painting_works_without_the_desktop_tool() {
    let svg = paint(3, LOOK);
    for part in ["linearGradient", "clipPath", "pattern", "mix-blend-mode"] {
        assert!(svg.contains(part), "there is no {}", part);
    }
    assert!(svg == paint(3, LOOK));
    assert!(svg != paint(4, LOOK));
}

#[test]
fn parameters_can_be_read_from_texts() {
    let texts = [("boats", "2"), ("light", "noon")];
    let values: Vec<_> = Look::parameters()
        .iter()
        .zip(texts)
        .map(|(parameter, (name, text))| {
            assert_eq!(parameter.name, name);
            parameter.parse(text).unwrap()
        })
        .collect();
    let look = Look::from_values(&values);
    assert_eq!((look.boats, look.light), (2, Light::Noon));
    let error = Look::parameters()[0].parse("41").unwrap_err();
    assert!(error.contains("from 1 to 40"), "{}", error);
}

#[test]
fn mistakes_give_an_error() {
    let paint = |world: World, x: f32| {
        let picture = Picture::paint(world, 0, |_, _| {
            Ok(move |_: Context, canvas: &mut Canvas| {
                canvas.line_to(P2::new(x, 1.));
                canvas.stroke();
            })
        });
        picture.err().map(|e| e.to_string())
    };
    assert_eq!(paint(World::new(9., 9., 0), 1.), None);
    let point = paint(World::new(9., 9., 0), f32::NAN).unwrap();
    assert!(point.contains("not finite"), "{}", point);
    let size = paint(World::new(9., 0., 0), 1.).unwrap();
    assert!(size.contains("height must be above 0"), "{}", size);
}
