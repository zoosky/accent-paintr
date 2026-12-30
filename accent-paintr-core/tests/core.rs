//! Paints without the desktop tool. CI also runs this in WebAssembly.

// Programs that only use the core give it this name in their `Cargo.toml`.
extern crate accent_paintr_core as accent_paintr;

#[path = "shared/harbor.rs"]
mod harbor;

use accent_paintr::{parameters::Parameters as _, prelude::*, svg::Svg};
use harbor::{LOOK, Light, Look, harbor};

fn paint(seed: u64, look: Look) -> Picture {
    let world = World::new(300., 200., seed);
    Picture::paint(world, 1, |world, rng| harbor(world, look, rng)).unwrap()
}

fn page(prefix: &str) -> SvgOptions {
    SvgOptions {
        title: Some("A \"harbor\" & <boats>".to_string()),
        description: Some("Seven boats".to_string()),
        ..SvgOptions::new(prefix)
    }
}

/// Returns what stands between two texts, for each place where they are.
fn between<'a>(text: &'a str, start: &'a str, end: &'a str) -> Vec<&'a str> {
    let parts = text.split(start).skip(1);
    parts.map(|part| part.split(end).next().unwrap()).collect()
}

/// The file is the same on each system, also in WebAssembly. After a wanted change, write it again:
/// `UPDATE=1 cargo test -p accent-paintr-core`.
#[test]
fn the_same_painting_gives_the_same_bytes() {
    let svg = paint(3, LOOK).svg(&page("harbor")).unwrap();
    if std::env::var_os("UPDATE").is_some() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shared/harbor.svg");
        std::fs::write(folder, &svg).unwrap();
        return;
    }
    let expected = include_str!("shared/harbor.svg");
    for (line, expected) in svg.lines().zip(expected.lines()) {
        assert_eq!(line, expected);
    }
    assert_eq!(svg.len(), expected.len());
    assert!(svg != paint(4, LOOK).svg(&page("harbor")).unwrap());
}

#[test]
fn pictures_in_one_page_share_no_id() {
    // The prefix can be a word that the SVG has too.
    let svg = paint(3, LOOK).svg(&page("mask")).unwrap();
    let ids = between(&svg, " id=\"", "\"");
    for kind in [
        "title",
        "desc",
        "gradient-1",
        "clip-1",
        "clip-2",
        "image-1",
        "place-1",
    ] {
        let id = format!("mask-{}", kind);
        assert_eq!(ids.iter().filter(|other| **other == id).count(), 1);
    }
    let mut used = between(&svg, "url(#", ")");
    used.extend(between(&svg, "href=\"#", "\""));
    used.extend(between(&svg, "aria-labelledby=\"", "\""));
    used.extend(between(&svg, "aria-describedby=\"", "\""));
    assert!(used.len() >= 7, "{:?}", used);
    assert!(used.iter().all(|id| ids.contains(id)), "{:?}", used);
    assert!(ids.iter().all(|id| id.starts_with("mask-")), "{:?}", ids);
    assert!(svg.contains("<clipPath ") && svg.contains("<mask "));

    for wrong in ["", "a b", "a\"><script>", "\u{e9}"] {
        assert!(paint(3, LOOK).svg(&SvgOptions::new(wrong)).is_err());
    }
}

#[test]
fn texts_and_links_are_escaped() {
    let svg = paint(3, LOOK).svg(&page("a")).unwrap();
    let title = "<title id=\"a-title\">A &quot;harbor&quot; &amp; &lt;boats&gt;</title>";
    assert!(svg.contains(title), "{}", svg);
    assert!(svg.contains("href=\"/photo.png?w=9&amp;h=9\""));
    assert!(!svg.contains("base64"));
    let plain = paint(3, LOOK).svg(&SvgOptions::new("a")).unwrap();
    assert!(!plain.contains("aria-") && !plain.contains("role="));
}

#[test]
fn large_pictures_say_how_large_they_are() {
    let picture = paint(3, LOOK);
    let size = picture.svg(&page("a")).unwrap().len();
    let with_limit = |limit| {
        let options = SvgOptions { limit, ..page("a") };
        picture.svg(&options).map_err(|e| e.to_string())
    };
    assert_eq!(with_limit(size).unwrap().len(), size);
    for limit in [0, 1, 1000, size - 1] {
        let error = with_limit(limit).unwrap_err();
        let expected = format!("have {} bytes as SVG, but the limit is {}", size, limit);
        assert!(error.contains(&expected), "{}", error);
    }
}

#[test]
fn numbers_are_as_precise_as_the_screen_needs() {
    let line = |world: f32, width| {
        let world = World::new(world, world, 0);
        let picture = Picture::paint(world, 0, |world, _| {
            Ok(move |_: Context, canvas: &mut Canvas| {
                canvas.move_to(P2::new(world.width / 3., 0.));
                canvas.line_to(P2::new(world.width, world.height));
                canvas.stroke();
            })
        });
        let options = SvgOptions {
            width,
            ..SvgOptions::new("a")
        };
        picture.unwrap().svg(&options).unwrap()
    };
    let normal = line(100., None);
    assert!(normal.contains("d=\"M33.3 100L100 0\""), "{}", normal);
    assert!(normal.contains("width=\"100\" height=\"100\" viewBox=\"0 0 100 100\""));
    let large = line(100., Some(2000.));
    assert!(large.contains("d=\"M33.333 100L100 0\""), "{}", large);
    assert!(large.contains("width=\"2000\" height=\"2000\" viewBox=\"0 0 100 100\""));
    // A world with a width of 1, as in many shaders.
    let unit = line(1., Some(100.));
    assert!(unit.contains("d=\"M0.333 1L1 0\""), "{}", unit);
}

#[test]
fn short_gradients_keep_their_angle() {
    let world = World::new(300., 200., 0);
    let picture = Picture::paint(world, 0, |world, _| {
        let gradient = Gradient::linear(P2::new(150.01, 0.), P2::new(150.04, 0.02))
            .color(0., LinSrgb::new(1., 0., 0.))
            .color(1., LinSrgb::new(0., 0., 1.));
        Ok(move |_: Context, canvas: &mut Canvas| {
            canvas.set_gradient(&gradient);
            canvas.paint(Filled(world));
        })
    });
    let svg = picture.unwrap().svg(&SvgOptions::new("a")).unwrap();
    let ends = "x1=\"150.01\" y1=\"200\" x2=\"150.04\" y2=\"199.98\"";
    assert!(svg.contains(ends), "{}", svg);
}

#[test]
fn files_store_an_image_once() {
    let world = World::new(30., 20., 0);
    let picture = Picture::paint(world, 0, |world, _| {
        let photo = include_bytes!("../../docs/content/posts/images/image.png");
        let photo = Image::from_bytes(&photo[..])?;
        let photos = [photo.clone(), photo.with_link("/a.jpg")];
        Ok(move |_: Context, canvas: &mut Canvas| {
            for photo in &photos {
                canvas.set_image(&photo.within(world.rect()));
                canvas.paint(Filled(world));
            }
        })
    })
    .unwrap();
    let mut file = Svg::new(&world, None);
    file.add(picture.canvas().elements()).unwrap();
    assert_eq!(file.file(&[]).unwrap().matches("<image ").count(), 1);
    // Only one of them is a link in a page.
    let page = picture.svg(&SvgOptions::new("a")).unwrap();
    assert_eq!(page.matches("<image ").count(), 2);
    assert_eq!(page.matches("href=\"/a.jpg\"").count(), 1);
}

#[test]
fn linked_images_need_no_file() {
    let paint = || {
        let image = Image::linked("/storm.jpg", (1200, 630))?;
        Picture::paint(World::new(120., 63., 0), 0, |world, _| {
            let placed = image.within(world.rect());
            assert!(placed.color_at(world.center()).is_none());
            Ok(move |_: Context, canvas: &mut Canvas| {
                canvas.set_image(&placed);
                canvas.paint(Filled(world));
            })
        })
    };
    let picture = paint().unwrap();
    let svg = picture.svg(&SvgOptions::new("a")).unwrap();
    assert!(svg.contains("height=\"630\" preserveAspectRatio=\"none\" href=\"/storm.jpg\""));
    // A file for printing cannot load it.
    let mut file = Svg::new(picture.world(), None);
    let error = file.add(picture.canvas().elements()).unwrap_err();
    assert!(error.to_string().contains("/storm.jpg is only a link"));
    assert!(Image::linked("/storm.jpg", (0, 630)).is_err());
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
