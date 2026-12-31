//! Paints without the desktop tool. CI also runs this in WebAssembly.

// Programs that only use the core give it this name in their `Cargo.toml`.
extern crate accent_paintr_core as accent_paintr;

#[path = "shared/harbor.rs"]
mod harbor;

use accent_paintr::{canvas::Limits, look, parameters::Parameters as _, prelude::*, svg::Svg};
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
    assert!(
        svg.contains("height=\"630\" preserveAspectRatio=\"xMidYMid slice\" href=\"/storm.jpg\"")
    );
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

#[derive(Parameters, Debug)]
struct Cover {
    /// Shown at the top
    #[parameter(default = "Untitled")]
    title: String,
    #[parameter(default = hex(0xff7a3d))]
    color: LinSrgb,
    #[parameter(default = 3, min = 1, max = 5000)]
    dots: u32,
    #[parameter(default = false)]
    round: bool,
    photo: Photo,
}

fn paintings() -> Paintings {
    Paintings::new()
        .add("harbor", harbor)
        .add("cover", |world: World, look: Cover, rng| {
            let start: f32 = rng.random_range(0.0..world.width);
            Ok(move |_: Context, canvas: &mut Canvas| {
                if let Some(image) = look.photo.image() {
                    canvas.set_image(&image.covering(world.rect()));
                    canvas.paint(Filled(world));
                }
                canvas.set_color(look.color);
                for i in 0..look.dots {
                    let place = P2::new((start + i as f32 * 9.) % world.width, world.height / 2.);
                    canvas.paint(Filled(match look.round {
                        true => Ellipse::circle(place, 3.),
                        false => Ellipse::new(place, V2::new(3., 1.)),
                    }));
                }
            })
        })
}

fn svg_of(recipe: &str) -> Result<String> {
    let options = RecipeOptions {
        photos: &|name| match name {
            "storm.jpg" => Image::linked("/media/storm.jpg", (1200, 800)),
            _ => anyhow::bail!("there is no such file"),
        },
        ..Default::default()
    };
    let picture = paintings().paint(recipe, &options)?;
    picture.svg(&SvgOptions::new("a"))
}

#[test]
fn recipes_set_everything() {
    let recipe =
        "# For the front page\nstyle: harbor\nseed: 3\nwidth: 300\nheight: 200\nboats: 7\n";
    let picture = paintings().paint(recipe, &Default::default()).unwrap();
    let same = paint(3, LOOK).svg(&page("a")).unwrap();
    assert_eq!(picture.svg(&page("a")).unwrap(), same);

    let plain = svg_of("style: cover").unwrap();
    assert!(plain.contains("viewBox=\"0 0 1200 630\""), "{}", plain);
    assert_eq!(plain, svg_of("style: cover").unwrap());
    let mut all = vec![plain];
    for line in [
        "title: Wind",
        "color: \"#0088ff\"",
        "dots: 4",
        "round: true",
        "photo: storm.jpg",
        "seed: 9",
        "width: 640",
        "height: 640",
    ] {
        let svg = svg_of(&format!("style: cover\n{}\n", line)).unwrap();
        assert!(!all.contains(&svg), "{} changes nothing", line);
        all.push(svg);
    }
    assert!(all[5].contains("/media/storm.jpg"));
}

#[test]
fn titles_give_a_seed() {
    let seed = |recipe: &str| {
        let recipe = format!("style: cover\n{}", recipe);
        let picture = paintings().paint(&recipe, &Default::default()).unwrap();
        picture.world().seed
    };
    assert_eq!(seed("title: Wind"), seed("dots: 9\ntitle: \"Wind\" # new"));
    assert_ne!(seed("title: Wind"), seed("title: Winds"));
    assert_eq!(seed("title: Wind\nseed: 5"), 5);
    assert_eq!(seed("title: \"\""), 0);
    // It is written on the command line.
    assert!(seed("title: Wind") <= u32::MAX.into());
}

#[test]
fn mistakes_in_recipes_say_where_and_what_is_possible() {
    for (recipe, line, message) in [
        ("title: a", None, "one of harbor, cover"),
        (
            "\nstyle: harbour",
            Some(2),
            "\"harbour\": it has to be one of harbor, cover",
        ),
        (
            "style: cover\n\ncolour: 1",
            Some(3),
            "has title, color, dots, round, photo, seed, width",
        ),
        ("style: cover\ndots: 5001", Some(2), "from 1 to 5000"),
        ("style: cover\ndots:", Some(2), "it is not a number"),
        ("style: cover\ncolor: red", Some(2), "such as \"#ff7a3d\""),
        ("style: cover\nround: yes", Some(2), "true or false"),
        ("style: harbor\nlight: dawn", Some(2), "one of dusk, noon"),
        ("style: cover\nseed: -1", Some(2), "from 0 to 2^64 - 1"),
        ("style: cover\nwidth: 0", Some(2), "above 0"),
        ("style: cover\nheight: NaN", Some(2), "above 0"),
        (
            "style: cover\ntitle: b.jpg\nphoto: b.jpg",
            Some(3),
            "\"b.jpg\": there is no such",
        ),
        (
            "style: cover\nstyle: harbor",
            Some(2),
            "line 1 has style already",
        ),
    ] {
        let error = svg_of(recipe).unwrap_err();
        let mistake = error.downcast_ref::<RecipeError>().unwrap();
        assert_eq!(mistake.line, line, "{}", error);
        assert!(mistake.message.contains(message), "{}", error);
    }
    let error = paintings().paint("style: cover\nphoto: a", &Default::default());
    let error = error.err().unwrap().to_string();
    assert!(error.starts_with("line 2: could not use the photo \"a\": photos are not"));
}

#[test]
fn long_recipes_are_read_quickly() {
    let lines: String = (0..100_000).map(|i| format!("a{}:\n", i)).collect();
    let start = std::time::Instant::now();
    assert!(svg_of(&lines).is_err());
    assert!(start.elapsed().as_secs() < 5);
    assert!(svg_of("style: cover\nwidth: 0.9\nheight: 0.5").is_ok());
}

#[test]
fn recipes_stay_within_their_limits() {
    let with = |recipe: &str, limits| {
        let options = RecipeOptions {
            limits,
            ..Default::default()
        };
        let picture = paintings().paint(&format!("style: cover\n{}", recipe), &options);
        picture.map(|_| ()).map_err(|e| e.to_string())
    };
    let limits = Limits::default;
    let error = with("width: 5000\nheight: 4000", limits()).unwrap_err();
    assert!(
        error.contains("has 20000000 pixels, but the limit is 16000000"),
        "{}",
        error
    );
    assert!(with("width: 1e30\nheight: 1e30", limits()).is_err());

    let paths = |paths| Limits { paths, ..limits() };
    assert_eq!(with("dots: 50", paths(50)), Ok(()));
    let error = with("dots: 51", paths(50)).unwrap_err();
    assert_eq!(error, "the painting has more than 50 paths");
    let points = |points| Limits { points, ..limits() };
    assert!(with("dots: 50", points(5000)).is_ok());
    assert!(
        with("dots: 5000", points(5000))
            .unwrap_err()
            .contains("5000 points")
    );

    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let stop = std::rc::Rc::new({
        let calls = calls.clone();
        move || {
            calls.set(calls.get() + 1);
            calls.get() > 70
        }
    });
    let limits = Limits {
        stop: Some(stop),
        ..limits()
    };
    let error = with("dots: 5000", limits).unwrap_err();
    assert_eq!(error, "painting took too long");
    assert_eq!(calls.get(), 71);
}

#[test]
fn limits_count_clips_and_unfinished_paths() {
    let limits = Limits {
        paths: 10,
        points: 100,
        ..Default::default()
    };
    let paint = |f: fn(&mut Canvas)| {
        let world = World::new(10., 10., 0);
        let picture = Picture::paint_within(&limits, world, 0, |_, _| {
            Ok(move |_: Context, canvas: &mut Canvas| f(canvas))
        });
        picture.err().map(|e| e.to_string())
    };
    assert_eq!(paint(|canvas| canvas.line_to(P2::new(1., 1.))), None);
    let endless = paint(|canvas| (0..1000).for_each(|i| canvas.line_to(P2::new(i as f32, 1.))));
    assert!(endless.unwrap().contains("100 points"));
    let clips = paint(|canvas| {
        for _ in 0..6 {
            canvas.clip(Filled(Ellipse::circle(P2::new(5., 5.), 1.)), |canvas| {
                canvas.paint(Filled(Ellipse::circle(P2::new(5., 5.), 1.)));
            });
        }
    });
    assert!(clips.unwrap().contains("10 paths"));
}

/// Each photo is stored once, whatever looks it has. A photo that is only a link can have one too.
#[test]
fn looks_need_no_second_file() {
    let page = |photo: Image| {
        let picture = Picture::paint(World::new(300., 100., 0), 1, |_, _| {
            let looks = [
                look::Look::gray(1.),
                look::Look::gray(0.5),
                look::Look::gray(1.),
            ];
            let photos = looks.map(|look| photo.with_look(look));
            Ok(move |ctx: Context, canvas: &mut Canvas| {
                canvas.set_image(&photo.covering(ctx.world.rect()));
                canvas.paint(Filled(ctx.world));
                for (i, photo) in photos.iter().enumerate() {
                    let circle = Ellipse::circle(P2::new(50. + 100. * i as f32, 50.), 40.);
                    canvas.set_image(&photo.covering(ctx.world.rect()));
                    canvas.paint(Filled(circle));
                }
            })
        });
        picture.unwrap().svg(&SvgOptions::new("a")).unwrap()
    };
    let png = include_bytes!("../../docs/content/posts/images/image.png");
    let mut jpeg = vec![];
    let encoder = image::codecs::jpeg::JpegEncoder::new(&mut jpeg);
    let pixels = image::RgbImage::from_pixel(30, 10, image::Rgb([200, 100, 50]));
    pixels.write_with_encoder(encoder).unwrap();
    for photo in [
        Image::from_bytes(&png[..]).unwrap(),
        Image::from_bytes(jpeg).unwrap(),
        Image::linked("/storm.jpg", (1200, 630)).unwrap(),
    ] {
        let svg = page(photo);
        assert_eq!(svg.matches("<image ").count(), 1);
        assert_eq!(svg.matches("<filter ").count(), 2);
        assert_eq!(svg.matches(" filter=\"url(#a-look-1)\"").count(), 2);
    }
    let linked = Image::linked("/storm.jpg", (1200, 630)).unwrap();
    assert!(linked.with_look(look::Look::gray(1.)).colors(3).is_err());
}
