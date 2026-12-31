//! Paints the documented examples and checks the colors at a few points of the picture. Paints the
//! gallery and compares it with the published pictures. Saves both as SVG files too, and compares
//! those with the PNG files.
//!
//! It paints with release builds, as the docs recommend.
//!
//! This needs a graphics card, or on Linux a Vulkan driver that paints without one, but no display.
//! It has its own `main` instead of the test harness, and paints one example at a time.

use accent_paintr_core::pixels;
use image::{DynamicImage, GenericImageView, imageops::FilterType};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

const WHITE: [u8; 3] = [255, 255, 255];
/// The colors of titles in the styles.
const LIGHT: [u8; 3] = [255, 253, 248];
const DARK: [u8; 3] = [20, 21, 26];
const RED: [u8; 3] = [255, 0, 0];
const MAGENTA: [u8; 3] = [255, 0, 255];

/// How far a color channel may be off, because GPUs round differently.
const TOLERANCE: i32 = 4;

/// Paintings with custom shaders, which SVG files cannot have.
const WITH_SHADERS: &[&str] = &[
    "simple",
    "docs_custom_shaders",
    "docs_shader_include",
    "gallery_estuary",
    "gallery_squall",
    "gallery_vesper",
];

/// Paintings with transparent colors. Programs for SVG files mix them in sRGB instead of linear light,
/// so only the shapes are the same.
const WITH_OPACITY: &[&str] = &["docs_gradients", "docs_paint_trait", "gallery_anemone"];

/// How much smaller the gallery pictures are when they are compared.
const SHRINK: u32 = 8;

struct Painting {
    example: &'static str,
    /// The directory to run in, because shaders are loaded relative to it.
    directory: &'static str,
    /// Points in the image, from the top left, and their colors.
    points: &'static [((u32, u32), [u8; 3])],
}

// The shader examples paint `mix(white, color, x / width)`, converted from linear color to sRGB.
const PAINTINGS: &[Painting] = &[
    Painting {
        example: "docs_home",
        directory: ".",
        points: &[((10, 10), WHITE), ((256, 325), RED), ((256, 175), RED)],
    },
    Painting {
        example: "docs_illustrator",
        directory: ".",
        points: &[((10, 10), WHITE), ((256, 325), RED), ((256, 175), WHITE)],
    },
    Painting {
        example: "docs_painting_the_canvas",
        directory: ".",
        points: &[
            ((10, 10), WHITE),
            ((256, 325), WHITE),
            ((256, 425), MAGENTA),
        ],
    },
    Painting {
        example: "docs_path_creation",
        directory: ".",
        points: &[
            ((10, 10), WHITE),
            ((256, 325), WHITE),
            ((256, 425), MAGENTA),
        ],
    },
    Painting {
        example: "docs_path_manipulation",
        directory: ".",
        points: &[((10, 10), WHITE), ((256, 325), RED)],
    },
    Painting {
        example: "docs_randomness",
        directory: ".",
        points: &[((269, 23), RED), ((338, 614), RED), ((71, 20), WHITE)],
    },
    Painting {
        example: "docs_paint_trait",
        directory: ".",
        points: &[
            ((10, 10), WHITE),
            ((120, 325), [255, 218, 255]),
            ((400, 325), WHITE),
        ],
    },
    Painting {
        example: "docs_gradients",
        directory: ".",
        points: &[
            ((10, 10), [53, 41, 109]),
            ((20, 400), [206, 95, 147]),
            // The sun and its glow.
            ((330, 390), [255, 231, 149]),
            ((256, 240), [189, 130, 138]),
            ((100, 640), [25, 25, 63]),
        ],
    },
    Painting {
        example: "docs_clipping",
        directory: ".",
        points: &[
            // A stripe, next to the circle in the same row, and between two stripes.
            ((256, 192), [39, 63, 124]),
            ((90, 192), WHITE),
            ((256, 60), WHITE),
            // Cyan, magenta, yellow, and all three.
            ((150, 440), [0, 203, 243]),
            ((360, 440), [243, 63, 170]),
            ((256, 600), [255, 231, 0]),
            ((256, 500), [0, 43, 0]),
        ],
    },
    Painting {
        example: "docs_image",
        directory: ".",
        points: &[
            // Between the dots, on a dot, and in the circle.
            ((16, 16), WHITE),
            ((200, 18), [200, 32, 29]),
            ((250, 240), [200, 32, 29]),
            ((380, 400), [28, 71, 156]),
        ],
    },
    Painting {
        example: "docs_lines",
        directory: ".",
        points: &[
            // Behind the ends of the lines.
            ((435, 175), WHITE),
            ((445, 350), MAGENTA),
            ((447, 333), WHITE),
            ((447, 508), MAGENTA),
        ],
    },
    Painting {
        example: "docs_open_path",
        directory: ".",
        points: &[
            ((10, 10), WHITE),
            ((64, 225), MAGENTA),
            ((192, 425), MAGENTA),
        ],
    },
    Painting {
        example: "docs_parameters",
        directory: ".",
        points: &[
            // Next to the rings, the inner ring, and the outer one.
            ((20, 20), [249, 243, 231]),
            ((256, 325), [182, 82, 49]),
            ((60, 325), [255, 203, 124]),
        ],
    },
    Painting {
        example: "docs_text",
        directory: ".",
        points: &[
            ((10, 10), WHITE),
            // Two parts of the V overlap here.
            ((78, 322), MAGENTA),
            // The o has a hole.
            ((128, 290), MAGENTA),
            ((155, 290), WHITE),
        ],
    },
    Painting {
        example: "docs_titles",
        directory: ".",
        points: &[
            ((10, 10), [11, 16, 32]),
            // Letters of the first and the last line.
            ((55, 285), [244, 239, 230]),
            ((265, 579), [244, 239, 230]),
        ],
    },
    Painting {
        example: "docs_looks",
        directory: ".",
        // One in each stripe, and one of the main colors.
        points: &[
            ((41, 20), [145, 45, 69]),
            ((113, 23), [67, 67, 67]),
            ((239, 20), [136, 31, 35]),
            ((314, 20), [75, 71, 91]),
            ((416, 20), [53, 29, 70]),
            ((256, 599), [41, 139, 136]),
        ],
    },
    Painting {
        example: "docs_photo_titles",
        directory: ".",
        // Letters of the title.
        points: &[((65, 62), WHITE), ((299, 155), WHITE)],
    },
    Painting {
        example: "docs_strokes",
        directory: ".",
        // Letters of the title.
        points: &[((54, 422), WHITE), ((240, 446), WHITE)],
    },
    Painting {
        example: "style_rings",
        directory: ".",
        // The first letter of the title, and a place beside it.
        points: &[((52, 560), LIGHT), ((75, 550), [17, 24, 39])],
    },
    Painting {
        example: "style_field",
        directory: ".",
        // The first letter of the title, and a place beside it.
        points: &[((52, 560), DARK), ((75, 550), [244, 239, 230])],
    },
    Painting {
        example: "style_blocks",
        directory: ".",
        // The first letter of the title, and a place beside it.
        points: &[((52, 560), DARK), ((75, 550), [244, 239, 230])],
    },
    Painting {
        example: "style_print",
        directory: ".",
        points: &[((52, 560), DARK), ((75, 550), [244, 239, 230])],
    },
    Painting {
        example: "style_layers",
        directory: ".",
        points: &[((20, 610), [17, 24, 39])],
    },
    Painting {
        example: "style_network",
        directory: ".",
        points: &[((52, 560), LIGHT), ((75, 550), [17, 24, 39])],
    },
    Painting {
        example: "style_strokes",
        directory: ".",
        points: &[((52, 560), LIGHT)],
    },
    Painting {
        example: "docs_transforms",
        directory: ".",
        points: &[((10, 10), WHITE), ((256, 205), RED), ((256, 325), WHITE)],
    },
    Painting {
        example: "docs_shader_include",
        directory: "examples/docs_shader_include",
        points: &[
            ((10, 10), WHITE),
            ((256, 325), RED),
            ((288, 325), [0, 0, 0]),
            ((304, 325), [192, 0, 0]),
        ],
    },
    Painting {
        example: "docs_custom_shaders",
        directory: "examples/docs_custom_shaders",
        points: &[
            ((10, 10), WHITE),
            ((130, 325), [246, 231, 231]),
            ((380, 325), [228, 172, 172]),
        ],
    },
    Painting {
        example: "simple",
        directory: ".",
        points: &[
            ((10, 10), WHITE),
            ((130, 325), [0, 246, 232]),
            ((380, 325), [0, 228, 174]),
        ],
    },
];

/// The gallery pieces and their seeds.
const GALLERY: &[(&str, u64)] = &[
    ("estuary", 0),
    ("anemone", 0),
    ("strata", 0),
    ("boulevard", 2),
    ("two_faces", 0),
    ("squall", 2),
    ("downpour", 0),
    ("vesper", 6),
];

/// Saves the first frame of an example, and returns the file.
fn save(
    example: &str,
    directory: &str,
    seed: u64,
    size: (u32, u32),
    format: &str,
    output: &Path,
) -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = output.join(example);
    let result = Command::new(env!("CARGO"))
        .args(["run", "--release", "--quiet", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .args(["--example", example, "--", "--frames", "1"])
        .args(["--seed", &seed.to_string()])
        .args(["--width", &size.0.to_string()])
        .args(["--height", &size.1.to_string()])
        .args(["--format", format])
        .arg("--output")
        .arg(&output)
        .current_dir(root.join(directory))
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(format!(
            "failed with {}\n{}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(output.join(format!("{}_1.{}", seed, format)))
}

/// Paints the first frame of an example. Without custom shaders, its SVG file has to look the same.
fn paint(
    example: &str,
    directory: &str,
    seed: u64,
    size: (u32, u32),
    output: &Path,
) -> Result<DynamicImage, String> {
    let save = |format| save(example, directory, seed, size, format, output);
    let open = |file: PathBuf| image::open(file).map_err(|e| e.to_string());
    if WITH_SHADERS.contains(&example) {
        return open(save("png")?);
    }
    let (png, svg) = thread::scope(|scope| {
        let svg = scope.spawn(|| draw_svg(&save("svg")?, size));
        (save("png").and_then(open), svg.join().unwrap())
    });
    let png = png?;
    let share = difference(&png, &svg?)?;
    let limit = match WITH_OPACITY.contains(&example) {
        true => 0.2,
        false => 0.02,
    };
    if share > limit {
        return Err(format!("{:.1}% of the SVG file differs", share * 100.));
    }
    Ok(png)
}

/// Draws an SVG file without a graphics card, like `Picture::image_file`.
fn draw_svg(file: &Path, size: (u32, u32)) -> Result<DynamicImage, String> {
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let pixels = pixels::draw(&text, size.0, size.1).map_err(|e| e.to_string())?;
    let png = pixels.encode_png().map_err(|e| e.to_string())?;
    image::load_from_memory(&png).map_err(|e| e.to_string())
}

/// Returns the share of the picture that looks different.
fn difference(a: &DynamicImage, b: &DynamicImage) -> Result<f32, String> {
    let size = a.dimensions();
    if b.dimensions() != size {
        return Err(format!("{:?} pixels, not {:?}", b.dimensions(), size));
    }
    // Edges of thin lines are smoothed differently. In a smaller picture this averages out, but
    // another shape, color or seed does not.
    let small = |image: &DynamicImage| {
        image.resize_exact(size.0 / SHRINK, size.1 / SHRINK, FilterType::Triangle)
    };
    let (a, b) = (small(a), small(b));
    let different = a
        .pixels()
        .zip(b.pixels())
        .filter(|((_, _, a), (_, _, b))| !is_close(&a.0, &b.0, 24))
        .count();
    Ok(different as f32 / (a.width() * a.height()) as f32)
}

fn is_close(a: &[u8], b: &[u8], tolerance: i32) -> bool {
    a.iter()
        .zip(b)
        .all(|(a, b)| (i32::from(*a) - i32::from(*b)).abs() <= tolerance)
}

fn check_points(painting: &Painting, output: &Path) -> Result<(), String> {
    let size = (512, 650);
    let image = paint(painting.example, painting.directory, 0, size, output)?;
    let mut problems = vec![];
    for ((x, y), expected) in painting.points {
        let actual = image.get_pixel(*x, *y).0;
        if actual[3] != 255 || !is_close(&actual[..3], expected, TOLERANCE) {
            problems.push(format!(
                "at ({}, {}): expected {:?}, painted {:?}",
                x, y, expected, actual
            ));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

fn check_gallery(name: &str, seed: u64, output: &Path) -> Result<(), String> {
    let published = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/content/posts/gallery")
        .join(format!("gallery-{}.png", name.replace('_', "-")));
    let published = image::open(published).map_err(|e| e.to_string())?;
    let size = published.dimensions();
    let painted = paint(&format!("gallery_{}", name), ".", seed, size, output)?;
    let share = difference(&published, &painted)?;
    if share > 0.01 {
        return Err(format!(
            "{:.1}% of the shrunken picture differs from the published one",
            share * 100.
        ));
    }
    Ok(())
}

/// Runs the example of the core, which has no command line and saves its pictures in the current folder.
fn run_core(example: &str, output: &Path) -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = output.join(example);
    fs::create_dir_all(&output).map_err(|e| e.to_string())?;
    let result = Command::new(env!("CARGO"))
        .args(["run", "--release", "--quiet", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .args(["-p", "accent-paintr-core"])
        .args(["--example", example])
        .current_dir(&output)
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    Ok(output)
}

const PAGE: &str = "docs/content/posts/other-programs";

fn check_hills(output: &Path) -> Result<(), String> {
    let output = run_core("docs_other_programs", output)?;
    let page = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(PAGE)
        .join("hills.jpg");
    let published = image::open(page).map_err(|e| e.to_string())?;
    let jpeg = image::open(output.join("hills.jpg")).map_err(|e| e.to_string())?;
    let svg = draw_svg(&output.join("hills.svg"), published.dimensions())?;
    for (name, picture) in [("hills.jpg", jpeg), ("hills.svg", svg)] {
        let share = difference(&published, &picture)?;
        if share > 0.01 {
            return Err(format!("{:.1}% of {} differs", share * 100., name));
        }
    }
    Ok(())
}

fn check_recipe(output: &Path) -> Result<(), String> {
    let output = run_core("docs_recipes", output)?;
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE);
    let [published, painted] = [page, output].map(|folder| fs::read(folder.join("tide.svg")));
    match published.map_err(|e| e.to_string())? == painted.map_err(|e| e.to_string())? {
        true => Ok(()),
        false => Err("tide.svg differs from the one on the page".to_string()),
    }
}

fn check_styles(output: &Path) -> Result<(), String> {
    let output = run_core("docs_styles", output)?;
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/content/posts/styles");
    for style in [
        "rings", "field", "strokes", "blocks", "layers", "print", "network", "series",
    ] {
        let name = format!("{}.jpg", style);
        let [published, painted] = [&page, &output].map(|folder| image::open(folder.join(&name)));
        let published = published.map_err(|e| e.to_string())?;
        let share = difference(&published, &painted.map_err(|e| e.to_string())?)?;
        if share > 0.01 {
            return Err(format!("{:.1}% of {} differs", share * 100., name));
        }
    }
    Ok(())
}

/// Returns the `docs_*` and `gallery_*` examples that are not listed above.
fn missing() -> Vec<String> {
    fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("docs_") || name.starts_with("gallery_"))
        .filter(|name| PAINTINGS.iter().all(|p| p.example != name))
        .filter(|name| {
            GALLERY
                .iter()
                .all(|(g, _)| format!("gallery_{}", g) != *name)
        })
        .collect()
}

fn main() {
    let output = env::temp_dir().join(format!("accent-paintr-render-{}", std::process::id()));
    let mut failed = false;
    let mut report = |name: &str, result: Result<(), String>| match result {
        Ok(()) => println!("render {} ... ok", name),
        Err(problem) => {
            failed = true;
            println!("render {} ... FAILED\n{}", name, problem);
        }
    };

    for painting in PAINTINGS {
        report(painting.example, check_points(painting, &output));
    }
    for (name, seed) in GALLERY {
        report(name, check_gallery(name, *seed, &output));
    }
    report("docs_other_programs", check_hills(&output));
    report("docs_recipes", check_recipe(&output));
    report("docs_styles", check_styles(&output));
    for name in missing() {
        report(
            &name,
            Err("add it to the lists in tests/render.rs".to_string()),
        );
    }

    if failed {
        println!("\nthe pictures are in {}", output.display());
        std::process::exit(1);
    }
    fs::remove_dir_all(&output).unwrap();
}
