use crate::{prelude::*, recipe::RecipeError};

fn paintings() -> Paintings {
    let font = include_bytes!("../../../examples/docs_text/InstrumentSans.ttf");
    styles::all(&Font::from_bytes(&font[..]).unwrap())
}

fn paint(recipe: &str) -> Result<Picture> {
    let photos = |name: &str| Image::linked(name, (1200, 630));
    let options = RecipeOptions {
        photos: &photos,
        ..RecipeOptions::default()
    };
    paintings().paint(recipe, &options)
}

/// Returns the line, the character and the message of a mistake in a script, which starts in line 3.
fn mistake(script: &str) -> (Option<usize>, Option<usize>, String) {
    let Err(error) = paint(&format!("title: Wind\n---\n{}", script)) else {
        panic!("this should be a mistake: {}", script);
    };
    let error = error.downcast::<RecipeError>().unwrap();
    (error.line, error.column, error.message)
}

/// Runs a script that uses its own values to check something, and then paints.
fn check(script: &str) {
    let recipe = format!("title: Wind\n---\nbackground(\"#000\");\n{}", script);
    if let Err(error) = paint(&recipe) {
        panic!("{}: {}", error, script);
    }
}

/// Returns the least contrast between the letters and the painted pixels behind them.
#[cfg(feature = "pixels")]
fn least_contrast(picture: &mut Picture) -> f32 {
    let pixels = |picture: &Picture| {
        let file = picture.image_file(&ImageOptions::png()).unwrap();
        Image::from_bytes(file).unwrap()
    };
    let mut letters = picture.canvas_mut().elements_mut().pop().unwrap();
    let ink = letters.color.color;
    let behind = pixels(picture);
    // Only the letters, in white on nothing.
    letters.color = LinSrgba::new(1., 1., 1., 1.);
    *picture.canvas_mut().elements_mut() = vec![letters];
    let letters = pixels(picture);
    let pairs = letters.pixels().iter().zip(behind.pixels());
    let contrasts = pairs.filter(|(letter, _)| letter[3].to_f32() > 0.5);
    contrasts
        .map(|(_, behind)| {
            let [red, green, blue, _] = behind.map(half::f16::to_f32);
            contrast(LinSrgb::new(red, green, blue), ink)
        })
        .fold(f32::MAX, f32::min)
}

#[test]
fn mistakes_have_a_place() {
    for (script, line, column, message) in [
        (
            "background(\"#000\");\n\ncircle(1, 2);",
            5,
            1,
            "`circle` is written as `circle(x, y, radius, color, [opacity])`",
        ),
        (
            "circle(1, 2, \"a\", \"#fff\");",
            3,
            1,
            "`circle` needs a number, but this is \"a\". Write for example `circle(600, 315, 40,",
        ),
        (
            "let x = random([0, W]);",
            3,
            9,
            "but this is a list. Write for example `random(10, 20)`",
        ),
        (
            "  background(\"navy\");",
            3,
            3,
            "`background` needs a color, such as \"#4e8098\", but this is \"navy\"",
        ),
        (
            "line([[0, 0], 5], \"#fff\");",
            3,
            1,
            "`line` needs a list of points, such as `[[0, 0], [200, 90]]`, but one point is 5",
        ),
        (
            "let a = [1];\r\nlet b = a[3];\r\n",
            4,
            11,
            "index 3 out of bounds",
        ),
        (
            "let a = true ? 1 : 2;",
            3,
            14,
            "write `if a { b } else { c }`",
        ),
        ("let a = (1 + ;", 3, 14, "the script has a mistake"),
        ("circle(x, 1, 1, \"#fff\");", 3, 8, "Variable not found: x"),
        ("circle(1.0 / 0.0, 1, 1, \"#fff\");", 3, 1, "not finite"),
        ("circle(1e9, 1, 1, \"#fff\");", 3, 1, "too far away"),
        ("title(\"top left\");", 3, 1, "`place: top-left`"),
        ("title(\"red\");", 3, 1, "`title` needs a color"),
        ("pick([]);", 3, 1, "`pick([1, 2, 3])`"),
        ("photo();", 3, 1, "`photo: harbor.jpg`"),
        // In the function, and not where it is called.
        (
            "fn dot(x) {\n    circle(x, 1, 1, \"blue\");\n}\ndot(5);",
            4,
            5,
            "but this is \"blue\"",
        ),
    ] {
        let (found_line, found_column, text) = mistake(script);
        assert!(text.contains(message), "{}: {}", script, text);
        assert_eq!(
            (found_line, found_column),
            (Some(line), Some(column)),
            "{}",
            script
        );
    }
    assert!(mistake("let a = 1;").2.contains("paints nothing"));
}

#[test]
fn recipes_with_a_script_have_no_style() {
    let message = |recipe: &str| {
        let Err(error) = paint(recipe) else {
            panic!("this should be a mistake: {}", recipe);
        };
        error.to_string()
    };
    let script = "---\nbackground(\"#000\");";
    assert!(
        message(&format!("style: rings\n{script}"))
            .starts_with("line 1: a recipe with a script has no style")
    );
    assert!(
        message(&format!("color: \"#123\"\n{script}"))
            .contains("a recipe with a script has no color, but it has title, note")
    );
    assert!(message(&format!("version: 2\n{script}")).contains("this program knows 1"));
    assert!(message(&format!("photo: a.jpg\n{script}")).contains("does not show it"));
    assert!(paint(&format!("version: 1\n{script}")).is_ok());
    assert!(paint(script).is_ok());
    assert!(paint(&format!("photo: a.jpg\n{script}\nphoto();")).is_ok());
    // Without scripts, the line means nothing.
    let none = Paintings::new().paint(script, &RecipeOptions::default());
    assert!(none.is_err());
}

#[test]
fn too_much_work_stops_with_its_line() {
    for (script, line, message) in [
        (
            "let i = 0;\nloop { i += 1; }",
            4,
            "more than 30 million steps",
        ),
        (
            "let a = [];\nloop {\n    a.push([1, 2]);\n}",
            5,
            "a list can have 30000 values",
        ),
        ("let a = \"a\";\nloop {\n    a += a;\n}", 5, "too large"),
        ("fn f(x) { f(x + 1) }\nf(1);", 4, "without an end"),
        (
            "loop {\n    circle(1, 1, 1, \"#fff\");\n}",
            4,
            "20000 shapes",
        ),
        (
            "let a = [];\nfor i in 0..9000 { a.push([i, 1]); }\nloop {\n    line(a, \"#fff\");\n}",
            6,
            "500000 points",
        ),
    ] {
        let first = mistake(script);
        assert!(first.2.contains(message), "{}: {}", script, first.2);
        assert_eq!(first.0, Some(line), "{}: {}", script, first.2);
    }
    let long = "1;".repeat(30_000);
    assert!(mistake(&long).2.contains("60000 characters"));
    // Brackets without an end must not use all of the stack.
    assert!(mistake(&"(".repeat(5_000)).2.contains("mistake"));
    assert!(mistake(&"[".repeat(5_000)).2.contains("mistake"));
}

#[test]
fn memory_and_time_have_limits() {
    let message = |limits: Limits, line: usize| {
        let options = RecipeOptions {
            limits,
            ..RecipeOptions::default()
        };
        let recipe = "---\nbackground(\"#000\");\nloop { }";
        let error = paintings().paint(recipe, &options).err().unwrap();
        assert_eq!(
            error.downcast_ref::<RecipeError>().unwrap().line,
            Some(line)
        );
        error.to_string()
    };
    let full = Limits {
        full: Some(std::rc::Rc::new(|| true)),
        ..Limits::default()
    };
    assert!(message(full, 2).contains("too much memory"));
    let late = Limits {
        stop: Some(std::rc::Rc::new(|| true)),
        ..Limits::default()
    };
    assert!(message(late, 3).contains("took too long"));
}

/// The script itself is quick, but not the search for what is behind the title.
#[test]
fn the_protection_of_the_title_has_a_time_limit() {
    let script = "let a = []; a.pad(9900, [600, 100]); a[0] = [0, 90];\nfor i in 0..50 { line(a, \"#fff\", 2000); }";
    // The script needs only a few of these checks. The time itself is different on each computer.
    let checks = std::cell::Cell::new(0);
    let options = RecipeOptions {
        limits: Limits {
            stop: Some(std::rc::Rc::new(move || {
                checks.set(checks.get() + 1);
                checks.get() > 1000
            })),
            ..Limits::default()
        },
        ..RecipeOptions::default()
    };
    let recipe = format!("title: Wind\n---\n{script}");
    let error = paintings().paint(&recipe, &options).err().unwrap();
    assert!(
        error.to_string().contains("fewer or shorter lines"),
        "{}",
        error
    );
}

#[test]
fn curves_are_near_their_straight_parts() {
    use crate::P2;
    let points = [P2::new(0., 0.), P2::new(600., 600.), P2::new(1200., 0.)];
    let (line, distance) = crate::script::shapes::flat(&points);
    assert!(
        distance <= 0.1 && line.len() > 20,
        "{} {}",
        distance,
        line.len()
    );
    let (line, distance) = crate::script::shapes::flat(&[P2::new(0., 0.), P2::new(9., 9.)]);
    assert!(distance <= 0.1 && line.len() < 10);
}

/// The squares around the letters have the colors of the photo too.
#[test]
fn bright_photos_get_no_shade_behind_dark_letters() {
    let mut file = std::io::Cursor::new(vec![]);
    let pixels = image::RgbImage::from_pixel(120, 63, image::Rgb([250; 3]));
    pixels.write_to(&mut file, image::ImageFormat::Png).unwrap();
    let photo = |_: &str| Image::from_bytes(file.get_ref().clone());
    let options = RecipeOptions {
        photos: &photo,
        ..RecipeOptions::default()
    };
    let recipe = "title: Wind\nphoto: snow.jpg\n---\nphoto(); title(\"#000\");";
    let picture = paintings().paint(recipe, &options).unwrap();
    assert_eq!(picture.canvas().elements().len(), 2);
}

#[test]
fn scripts_reach_nothing_else() {
    for script in [
        "eval(\"1\");",
        "import \"a\" as a;",
        "let a = timestamp();",
        "let a = open(\"/etc/hosts\");",
        "sleep(100000);",
        "sleep(1e5);",
        "Fn(\"sleep\").call(100000);",
        "100000.sleep();",
    ] {
        mistake(script);
    }
    // These are only ignored.
    check("print(\"a\"); debug(1);");
}

#[test]
fn numbers_work_as_people_expect() {
    for test in [
        "W == 1200 && H == 630",
        "W / 2 == 600",
        "abs(PI - 3.14159) < 0.001",
        "0.sin() == 0.0 && sin(0) == 0.0 && cos(0.0) == 1.0",
        "9.sqrt() == 3.0 && 2.5.floor() == 2.0 && 7.floor() == 7.0",
        "2 ** 3 == 8 && 2.0 ** 3 == 8.0 && 2 ** 0.5 == 2.sqrt()",
        "2 ** (3 ** 2) == 512 && 2 * 3 ** 2 == 18 && -2 ** 2 == 4 && 2.0 ** -1 == 0.5",
        "pow(2, 3) == 8.0",
        "min(1, 2.5) == 1.0 && max(1.5, 2) == 2.0",
        "random() < 1.0 && random(5, 6) >= 5.0 && random(3) <= 3.0",
        "noise(3) != 0.0 && abs(noise(0.5, 7)) <= 1.0 && noise(3) == noise(3.0, 0)",
        "pick([4]) == 4",
        "mix(\"#000\", \"#ffffff\", 0) == \"#000000\" && mix(\"#000000\", \"#fff\", 1) == \"#ffffff\"",
        "mix(\"#2f7f86\", \"#2f7f86\", 0.4) == \"#2f7f86\"",
        "palette(\"#2f7f86\").len() == 6",
        "title().x > 0 && title(\"#fff\").y > 300",
        "!free(title().x + 5, title().y + 5) && free(1100, 20)",
    ] {
        check(&format!("if !({test}) {{ throw \"this is not true\"; }}"));
    }
    // Values are also there in functions.
    check("fn middle() { W / 2 + PI }\ncircle(middle(), H, 9, \"#fff\");");
    // A function of the script is stronger than a call with the same name.
    check("fn rect(x, y) { 7 }\nif rect(1, 2) != 7 { throw \"other\"; }");
}

/// Agents copy these.
#[test]
fn examples_of_calls_work() {
    for call in crate::script::CALLS {
        let recipe = format!(
            "title: Wind\nphoto: a.jpg\n---\nphoto();\nlet x = 1;\nlet y = 2;\n{};",
            call.example
        );
        if let Err(error) = paint(&recipe) {
            panic!("{}: {}", call.example, error);
        }
        assert!(call.form.starts_with(&format!("{}(", call.name)));
        assert!(crate::script::describe().contains(call.form));
    }
}

#[test]
fn the_description_is_right() {
    let text = crate::script::describe();
    let start = text.find("title: The quiet").unwrap();
    let end = text.find("\nLines above").unwrap();
    assert!(paint(&text[start..end]).is_ok());
    // One page.
    assert!(text.split_whitespace().count() < 800);
    check("if 7 / 2 != 3 || 7.0 / 2 != 3.5 { throw \"no\"; }");
    check(
        "let list = [1, 2]; let r = if W > 9 { list[1.7.to_int()] } else { 1 }; if r != 2 { throw \"no\"; }",
    );
    check("let n = sin(1) + cos(1) + sqrt(2) + abs(-1) + floor(1.5) + min(1, 2) + 3 ** 2;");
}

/// If the file changes, pictures in old articles change too. After a wanted change, write it again:
/// `UPDATE=1 cargo test -p accent-paintr-core`.
#[test]
fn all_calls_give_the_same_bytes() {
    let recipe = include_str!("../../tests/shared/script.paintr").replace("\r\n", "\n");
    for call in crate::script::CALLS {
        assert!(recipe.contains(&format!("{}(", call.name)), "{}", call.name);
    }
    let options = SvgOptions {
        limit: 500_000,
        ..SvgOptions::new("script")
    };
    let svg = paint(&recipe).unwrap().svg(&options).unwrap();
    if std::env::var_os("UPDATE").is_some() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/shared/script.svg");
        std::fs::write(file, &svg).unwrap();
        return;
    }
    let expected = include_str!("../../tests/shared/script.svg");
    for (line, expected) in svg.lines().zip(expected.lines()) {
        assert_eq!(line, expected);
    }
    assert_eq!(svg.len(), expected.len());
}

/// Whatever is behind the title, and also if the script does not think of it.
#[cfg(feature = "pixels")]
#[test]
fn titles_can_always_be_read() {
    let stripes = "for i in 0..200 { line([[i * 6, 0], [i * 6, H]], pick([\"#ffffff\", \"#000000\", \"#ff0000\"]), 2); }";
    let dots = "for i in 0..3000 { circle(random(W), random(H), random(1, 30), pick([\"#ff0000\", \"#00ff00\", \"#ffffff\"]), random()); }";
    for art in [
        "",
        "background(\"#808080\");",
        "background(\"#fff\"); rect(0, 0, W, H / 2, \"#000\");",
        "background(\"#fff\"); polygon([[0, 0], [W, 0], [0, H], [W, H]], \"#000\");",
        "background(\"#123\"); curve([[0, 600], [300, 300], [600, 600], [W, 200]], \"#ffffff\", 1);",
        "background(\"#123\"); line([[0, 500], [W, 520]], \"#ffe000\", 90, 0.9);",
        "circle(200, 500, 300, \"#00ff00\");",
        stripes,
        dots,
    ] {
        for color in [
            "",
            "\"#fff\"",
            "\"#000\"",
            "\"#777777\"",
            "\"#ff0000\"",
            "\"#ffff00\"",
        ] {
            let recipe = format!(
                "title: The quiet hours\nnote: By Jo\n---\nbackground(\"#eee\");{art}\ntitle({color});"
            );
            let contrast = least_contrast(&mut paint(&recipe).unwrap());
            assert!(contrast >= 4.5, "{}: {}", contrast, recipe);
        }
    }
}

#[test]
fn readable_pictures_get_no_shade() {
    let paths = |script: &str| {
        let picture = paint(&format!("title: Wind\n---\n{}", script)).unwrap();
        picture.canvas().elements().len()
    };
    assert_eq!(paths("background(\"#123\");"), 2);
    // Beside the title.
    assert_eq!(
        paths("background(\"#123\"); circle(1000, 90, 60, \"#fff\");"),
        3
    );
    assert!(paths("background(\"#123\"); circle(100, 550, 60, \"#fff\");") > 10);
}
