//! Checks what a painting saves and how its command line behaves.
//!
//! This has its own main, because it starts itself again as a painting, chosen with the variable
//! `PAINTING`.

use accent_paintr::prelude::*;
use accent_paintr_core::svg::Svg;
use image::{DynamicImage, GenericImageView};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

/// The tests of the core paint it too.
#[path = "../accent-paintr-core/tests/shared/harbor.rs"]
mod harbor;

/// The width and height of the world.
const SIZE: u32 = 64;

fn paint(name: &str, ctx: Context, canvas: &mut Canvas) {
    let world = ctx.world;
    let white = LinSrgb::new(1., 1., 1.);
    let black = LinSrgb::new(0., 0., 0.);
    match name {
        "blends" => paint_blends(ctx, canvas),
        "clips" => paint_clips(ctx, canvas),
        "crossings" => paint_crossings(ctx, canvas),
        // Red and green in the first half of the frames, then blue.
        "movie" => {
            canvas.set_color(if ctx.frame <= 60 {
                LinSrgb::new(0.8, 0., 0.)
            } else {
                LinSrgb::new(0., 0., 0.8)
            });
            canvas.paint(Filled(world));
            if ctx.frame > 60 {
                return;
            }
            canvas.clip(
                Rect {
                    bottom_left: P2::new(32., 0.),
                    width: 32.,
                    height: 64.,
                },
                |canvas| {
                    canvas.set_color(LinSrgb::new(0.1, 0.7, 0.2));
                    canvas.paint(Filled(world));
                },
            );
        }
        // Stripes from 0 to 2 percent of light.
        "dark" => {
            for x in 0..SIZE {
                let light = x as f32 / SIZE as f32 * 0.02;
                canvas.set_color(LinSrgb::new(light, light, light));
                canvas.paint(Filled(Rect {
                    bottom_left: P2::new(x as f32, 0.),
                    width: 1.,
                    height: world.height,
                }));
            }
        }
        "half" => {
            canvas.set_color_alpha(white, 0.5);
            canvas.paint(Filled(world));
        }
        "line" => {
            canvas.set_color(black);
            canvas.paint(Filled(world));
            canvas.set_color(white);
            canvas.move_to(P2::new(0., 32.));
            canvas.line_to(P2::new(world.width, 32.));
            canvas.stroke();
        }
        "ellipse" => {
            canvas.set_color(white);
            canvas.paint(Filled(world));
            canvas.set_color(black);
            canvas.paint(Filled(
                Ellipse::new(world.center(), V2::new(28., 10.)).with_phase(Angle::degrees(60.)),
            ));
        }
        // Shows the number of frames that the painting knows.
        "progress" => {
            let light = world.frames.map_or(0.5, |frames| 1. / frames as f32);
            canvas.set_color(LinSrgb::new(light, light, light));
            canvas.paint(Filled(world));
        }
        "gradients" => {
            let ends = (P2::new(0., 0.), P2::new(64., 64.));
            canvas.set_gradient(
                &Gradient::linear(ends.0, ends.1)
                    .color(0., white)
                    .color(1., black),
            );
            canvas.paint(Filled(world));
            let circle = Gradient::radial(world.center(), 20.);
            canvas.set_gradient(
                &circle
                    .color(0., black)
                    .color(0.9, white)
                    .color_alpha(1., white, 0.),
            );
            canvas.paint(Filled(world));
            // The next color ends the gradient.
            canvas.set_color(white);
            canvas.paint(Filled(Rect {
                bottom_left: P2::new(60., 60.),
                width: 4.,
                height: 4.,
            }));
        }
        // Half white and half black.
        "sharp_gradient" => {
            let ends = (P2::new(0., 0.), P2::new(64., 9.));
            let gradient = Gradient::linear(ends.0, ends.1)
                .color(0.5, white)
                .color(0.5, black);
            canvas.set_gradient(&gradient);
            canvas.paint(Filled(world));
        }
        "no_colors" => {
            canvas.set_gradient(&Gradient::radial(world.center(), 20.));
            canvas.paint(Filled(world));
        }
        "slope" => {
            canvas.move_to(P2::new(0., 0.));
            canvas.line_to(P2::new(64., 0.));
            canvas.line_to(P2::new(64., 33.));
            canvas.line_to(P2::new(0., 31.));
            canvas.fill();
        }
        "no_start" => {
            // The third corner is the origin.
            canvas.line_to(P2::new(64., 0.));
            canvas.line_to(P2::new(0., 64.));
            canvas.fill();
        }
        "arc_from_center" => {
            canvas.move_to(world.center());
            canvas.arc(
                world.center(),
                V2::new(20., 20.),
                Angle::two_pi(),
                Angle::zero(),
            );
            canvas.fill();
        }
        "nan" => {
            canvas.move_to(P2::new(0., 0.));
            canvas.line_to(P2::new(f32::NAN, 1.));
            canvas.line_to(P2::new(5., 5.));
            canvas.fill();
        }
        "nan_width" => canvas.paint(Stroked {
            element: world,
            width: f32::NAN,
        }),
        _ => panic!("there is no painting {}", name),
    }
}

/// Values of all kinds. The names of the fields are those in `VALUES`.
#[derive(UniformSet, Copy, Clone)]
struct Values {
    turn: [[f32; 3]; 3],
    stretch: [[f64; 2]; 2],
    before: (f32, f32, f32),
    precise: f64,
    flags: (bool, bool),
    count: u64,
    step: i32,
}

/// Paints red, green and blue with 1 if the values arrive.
const VALUES: &str = "#version 400
uniform mat3 turn; uniform dmat2 stretch;
uniform vec3 before;
uniform double precise; // A comment; with a semicolon.
uniform bvec2 flags;
uniform uint count;
uniform int step;
in vec2 v_position;
out vec4 frag;
void main() {
  vec3 turned = turn * vec3(1., 0., 0.);
  vec2 stretched = vec2(stretch * dvec2(0., 1.));
  bool matrices = turned == vec3(1., 2., 3.) && stretched == vec2(3., 4.);
  bool numbers = before == vec3(5., 6., 7.) && abs(precise - 0.25lf) < 0.001 && count == 8u;
  bool others = !flags.x && flags.y && step == -9 && v_position.x > 0.;
  frag = vec4(float(matrices), float(numbers), float(others), 1.);
}";

/// Colors without a pattern, some of them transparent.
fn noise(x: u32, y: u32) -> image::Rgba<u8> {
    let number = (x * 7919 + y * 104_729).wrapping_mul(2_654_435_761);
    let [red, green, blue, alpha] = number.to_le_bytes();
    image::Rgba([red, green, blue, if y < 32 { 255 } else { alpha | 128 }])
}

/// Returns an image file.
fn png(size: u32, pixel: impl Fn(u32, u32) -> image::Rgba<u8>) -> Vec<u8> {
    let mut file = std::io::Cursor::new(vec![]);
    let image = image::RgbaImage::from_fn(size, size, pixel);
    image.write_to(&mut file, image::ImageFormat::Png).unwrap();
    file.into_inner()
}

/// Red on the left and blue on the right, from a camera that was turned to the left.
fn turned_photo() -> Vec<u8> {
    let image = image::RgbImage::from_fn(64, 32, |x, _| match x < 32 {
        true => image::Rgb([255, 0, 0]),
        false => image::Rgb([0, 0, 255]),
    });
    let mut file = vec![];
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, 100);
    // A list with one entry: the orientation is 6.
    let mut exif = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0".to_vec();
    exif.extend([0; 4]);
    image::ImageEncoder::set_exif_metadata(&mut encoder, exif).unwrap();
    encoder.encode_image(&image).unwrap();
    file
}

fn with_image(name: &str) -> Result<PaintFn> {
    let image = match name {
        "image_turned" => Image::from_bytes(turned_photo())?,
        "image_edges" => Image::from_bytes(png(8, |_, _| image::Rgba([9, 9, 9, 255])))?,
        // A pattern of single pixels.
        "image_small" => Image::from_bytes(png(500, |x, y| {
            let light = (x + y) as u8 % 2 * 255;
            image::Rgba([light, light, light, 255])
        }))?,
        "image_missing" => Image::load("missing.png")?,
        _ => Image::from_bytes(png(SIZE, noise))?,
    };
    let name = name.to_string();
    Ok(Box::new(move |ctx, canvas| {
        let placed = image.within(ctx.world.rect());
        if name == "image_colors" {
            for x in 0..SIZE {
                for y in 0..SIZE {
                    let corner = P2::new(x as f32, y as f32);
                    let color = placed.color_at(corner + V2::new(0.5, 0.5)).unwrap();
                    canvas.set_color_alpha(color.color, color.alpha);
                    canvas.paint(Filled(Rect {
                        bottom_left: corner,
                        width: 1.,
                        height: 1.,
                    }));
                }
            }
            assert!(placed.color_at(P2::new(-0.1, 5.)).is_none());
            return;
        }
        if name == "image_edges" {
            canvas.set_image(&image.stretched(Rect {
                bottom_left: P2::new(10.25, 10.75),
                width: 40.,
                height: 40.,
            }));
            // The left and top edges are those of the image, the others those of the path. The second
            // path is outside of the picture.
            for x in [0., 100.] {
                canvas.paint(Filled(Rect {
                    bottom_left: P2::new(x, 20.75),
                    width: 40.25,
                    height: 60.,
                }));
            }
            return;
        }
        canvas.set_image(&placed);
        // Larger than the image.
        canvas.paint(Filled(ctx.world.rect().scale(2.)));
    }))
}

/// The file of the shader, in the folder for temporary files.
const EDITED: &str = "accent-paintr-edited.frag";

#[derive(UniformSet)]
struct Light {
    light: f32,
}

fn light(channel: &str) -> String {
    format!(
        "uniform float light; out vec4 frag; void main() {{ frag = vec4(0., 0., 0., 1.); \
         frag.{} = light; }}",
        channel
    )
}

type PaintFn = Box<dyn FnMut(Context, &mut Canvas)>;

/// Prepares a painting with a shader.
fn with_shader(name: &str, gpu: &Gpu) -> Result<PaintFn> {
    if name == "values" {
        fs::write(EDITED, VALUES)?;
        let shader = ShaderProgram::new(gpu, EDITED)?.try_bind(Values {
            turn: [[1., 2., 3.], [0.; 3], [0.; 3]],
            stretch: [[1., 2.], [3., 4.]],
            before: (5., 6., 7.),
            precise: 0.25,
            flags: (false, true),
            count: 8,
            step: -9,
        })?;
        return Ok(Box::new(move |ctx, canvas| {
            canvas.set_shader(shader.clone());
            canvas.paint(Filled(ctx.world));
        }));
    }
    // A person edits the shader while it runs, and makes a mistake.
    fs::write(EDITED, light("r"))?;
    let mut program = ShaderProgram::new(gpu, EDITED)?;
    Ok(Box::new(move |ctx, canvas| {
        match ctx.frame {
            2 => fs::write(EDITED, "out vec4 frag; void main() { frag = mistake; }").unwrap(),
            4 => fs::write(EDITED, light("g")).unwrap(),
            _ => {}
        }
        let light = if ctx.frame == 3 { 0.5 } else { 1. };
        canvas.set_shader(program.bind(Light { light }));
        canvas.paint(Filled(ctx.world));
    }))
}

/// A test, with a folder that it can use.
type Test = fn(&Path);

/// Runs a painting, and stops it if it takes too long.
fn run(name: &str, args: &[&str]) -> Result<Output> {
    let size = SIZE.to_string();
    let mut size_args = vec![];
    for side in ["--width", "--height"] {
        if !args.contains(&side) {
            size_args.extend([side, &size]);
        }
    }
    let mut child = Command::new(env::current_exe()?)
        .args(size_args)
        .args(args)
        .current_dir(env::temp_dir())
        .env("PAINTING", name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    while child.try_wait()?.is_none() {
        if start.elapsed() > Duration::from_secs(20) {
            child.kill()?;
            child.wait()?;
            panic!("{} {:?} does not end", name, args);
        }
        sleep(Duration::from_millis(5));
    }
    Ok(child.wait_with_output()?)
}

/// Runs a painting and returns the files it saves, by name.
fn save(output: &Path, name: &str, args: &[&str]) -> Vec<PathBuf> {
    let _ = fs::remove_dir_all(output);
    let result = run(
        name,
        &[&["--output", output.to_str().unwrap()], args].concat(),
    )
    .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut files: Vec<_> = fs::read_dir(output)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    files
}

fn picture(output: &Path, name: &str, args: &[&str]) -> DynamicImage {
    let args = [&["--frames", "1"], args].concat();
    image::open(&save(output, name, &args)[0]).unwrap()
}

/// Expects an error message with the given text, and no panic.
fn fails_with(name: &str, args: &[&str], text: &str) {
    let result = run(name, args).unwrap();
    let message = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(!message.contains("panicked"), "{}", message);
    assert!(message.contains(text), "{}", message);
}

fn shaders_get_values_of_all_kinds(output: &Path) {
    let pixel = picture(output, "values", &[]).get_pixel(30, 30).0;
    assert_eq!(pixel, [255; 4]);
}

fn shaders_can_be_edited(output: &Path) {
    let _ = fs::remove_dir_all(output);
    let args = ["--frames", "4", "--output", output.to_str().unwrap()];
    let result = run("edited", &args).unwrap();
    let errors = String::from_utf8_lossy(&result.stderr);
    assert!(result.status.success(), "{}", errors);
    assert_eq!(errors.matches("Failed to load").count(), 1, "{}", errors);
    assert!(errors.contains("mistake"), "{}", errors);
    let color = |frame: u32| {
        let file = output.join(format!("0_{}.png", frame));
        image::open(file).unwrap().get_pixel(30, 30).0
    };
    assert_eq!(color(1), [255, 0, 0, 255]);
    // The last shader that worked goes on, and gets new values.
    assert_eq!(color(2), [255, 0, 0, 255]);
    assert_eq!(color(3), [188, 0, 0, 255]);
    assert_eq!(color(4), [0, 255, 0, 255]);
}

fn dark_tones_are_smooth(output: &Path) {
    let image = picture(output, "dark", &[]);
    let mut tones: Vec<_> = (0..SIZE).map(|x| image.get_pixel(x, 30).0[0]).collect();
    tones.dedup();
    assert!(tones.len() > 30, "only {:?}", tones);
}

/// Reads a PNG file with 16 bits per channel. `image` would round it to 8 bits.
fn read_16_bits(file: &Path) -> Vec<[u16; 4]> {
    let file = std::io::BufReader::new(fs::File::open(file).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    assert_eq!(
        reader.output_color_type(),
        (png::ColorType::Rgba, png::BitDepth::Sixteen)
    );
    assert!(reader.info().srgb.is_some());
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut bytes).unwrap();
    let channel = |p: &[u8], i: usize| u16::from_be_bytes([p[2 * i], p[2 * i + 1]]);
    bytes
        .chunks(8)
        .map(|p| [channel(p, 0), channel(p, 1), channel(p, 2), channel(p, 3)])
        .collect()
}

fn files_can_have_16_bits(output: &Path) {
    let args = ["--bits", "16"];
    let row = &read_16_bits(&save(output, "dark", &args)[0])[..SIZE as usize];
    // Every stripe has its own tone.
    assert!(row.windows(2).all(|p| p[0][0] < p[1][0]), "{:?}", row);
    // 2 percent of light is 38.6 of 255 in sRGB, and the last stripe is a bit darker.
    let last = f32::from(row[SIZE as usize - 1][0]) / 257.;
    assert!((last - 38.2).abs() < 0.3, "{}", last);

    let pixel = read_16_bits(&save(output, "half", &args)[0])[0];
    assert_eq!(pixel, [65535, 65535, 65535, 32768]);
    let output = output.to_str().unwrap();
    fails_with("half", &["--output", output, "--bits", "12"], "8 or 16");
}

fn edges_are_smooth(output: &Path) {
    let image = picture(output, "slope", &[]);
    let mut steps: Vec<_> = image.pixels().map(|(_, _, p)| p.0[3]).collect();
    steps.sort();
    steps.dedup();
    // The graphics card alone has 5 steps from empty to full.
    assert!(steps.len() >= 15, "only {:?}", steps);
}

fn transparency_is_saved(output: &Path) {
    let pixel = picture(output, "half", &[]).get_pixel(30, 30).0;
    assert_eq!(pixel, [255, 255, 255, 128]);
}

fn default_lines_scale(output: &Path) {
    let light = |scale: u32| {
        let image = picture(output, "line", &["--scale", &scale.to_string()]);
        let column = (0..image.height()).map(|y| image.get_pixel(image.width() / 2, y).0[0]);
        column.filter(|light| *light > 200).count()
    };
    assert_eq!(light(8), 8);
    assert_eq!(light(16), 16);
}

fn frames_and_seeds_start_empty(output: &Path) {
    let alphas = |args: &[&str]| -> Vec<u8> {
        let files = save(output, "half", args);
        let alpha = |file| image::open(file).unwrap().get_pixel(30, 30).0[3];
        files.iter().map(alpha).collect()
    };
    assert_eq!(alphas(&["--frames", "3"]), [128; 3]);
    assert_eq!(alphas(&["--frames", "3", "--brainstorm"]), [128; 3]);
    // Frame 0 is painted, but not saved.
    assert_eq!(alphas(&["--frames", "2", "--keep-paint"]), [191, 223]);
    let seeds = alphas(&["--frames", "2", "--brainstorm", "--keep-paint"]);
    assert_eq!(seeds, [191; 2]);
}

fn turned_ellipses_are_whole(output: &Path) {
    let image = picture(output, "ellipse", &["--scale", "4"]);
    let (mut left, mut right, mut top, mut bottom) = (u32::MAX, 0, u32::MAX, 0);
    let mut area = 0;
    for (x, y, pixel) in image.pixels() {
        if pixel.0[0] < 128 {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
            area += 1;
        }
    }
    // How far an ellipse with the radii 28 and 10, turned by 60 degrees, reaches from its center.
    let (sin, cos) = Angle::degrees(60.).sin_cos();
    let (x, y) = (
        (28. * cos).hypot(10. * sin) * 4.,
        (28. * sin).hypot(10. * cos) * 4.,
    );
    let edges = [
        (left, 128. - x),
        (right, 127. + x),
        (top, 128. - y),
        (bottom, 127. + y),
    ];
    for (edge, expected) in edges {
        assert!(
            (edge as f32 - expected).abs() <= 1.5,
            "{} is not {}",
            edge,
            expected
        );
    }
    let expected = PI * 28. * 10. * 16.;
    assert!((area as f32 / expected - 1.).abs() < 0.02, "area {}", area);
}

/// How many pixels are painted.
fn painted(output: &Path, name: &str) -> f32 {
    let image = picture(output, name, &[]);
    image.pixels().filter(|(_, _, p)| p.0[3] > 127).count() as f32
}

fn paths_without_a_start_begin_at_the_origin(output: &Path) {
    let area = painted(output, "no_start");
    assert!((area / (64. * 64. / 2.) - 1.).abs() < 0.03, "area {}", area);
}

fn arcs_can_start_at_their_center(output: &Path) {
    let area = painted(output, "arc_from_center");
    assert!((area / (PI * 400.) - 1.).abs() < 0.03, "area {}", area);
}

fn help_has_its_short_form(_: &Path) {
    let help = run("half", &["-h"]).unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage"));
}

fn one_frame_is_saved_by_default(output: &Path) {
    assert_eq!(save(output, "half", &[]), [output.join("0_1.png")]);
}

fn bad_input_gives_an_error(output: &Path) {
    let folder = output.to_str().unwrap();
    fails_with(
        "half",
        &["--watch", "--output", folder],
        "cannot be used with",
    );
    let output = output.to_str().unwrap();
    fails_with("nan", &["--output", output], "the point [NaN, 1.0]");
    fails_with("nan_width", &["--output", output], "the stroke width [NaN]");
    let file = env::current_exe().unwrap();
    let folder = file.join("folder");
    fails_with(
        "half",
        &["--output", folder.to_str().unwrap()],
        "could not create",
    );
    let sizes = ["--width", "200000", "--output", output];
    fails_with("half", &sizes, "this graphics card can only paint");
    for (option, value) in [
        ("--width", "0"),
        ("--height", "NaN"),
        ("--scale", "0"),
        ("--frames_per_second", "0"),
    ] {
        let text = format!("{} must be above 0", option);
        fails_with("half", &[option, value, "--output", output], &text);
    }
    let sizes = ["--scale", "0.001", "--output", output];
    fails_with("half", &sizes, "less than a pixel");
}

fn paper_sizes_are_saved(output: &Path) {
    // 64 by 64 dots of a 32nd of an inch.
    let file = &save(output, "half", &["--size", "2x2in", "--dpi", "32"])[0];
    assert_eq!(image::open(file).unwrap().dimensions(), (64, 64));
    let file = &save(output, "half", &["--size", "50.8x50.8mm"])[0];
    assert_eq!(image::open(file).unwrap().dimensions(), (600, 600));
    let resolution = |file: &Path| {
        let png = fs::read(file).unwrap();
        let start = png.windows(4).position(|name| name == b"pHYs")? + 4;
        Some(png[start..start + 9].to_vec())
    };
    // 300 dpi are 11811 dots per meter, in both directions.
    assert_eq!(resolution(file).unwrap(), [0, 0, 46, 35, 0, 0, 46, 35, 1]);
    // The painting fills the picture up to its edges.
    let image = image::open(file).unwrap();
    assert!(image.pixels().all(|(_, _, pixel)| pixel.0[3] == 128));

    // A resolution alone does not change the pixels.
    let file = &save(output, "half", &["--dpi", "300", "--scale", "2"])[0];
    assert_eq!(image::open(file).unwrap().dimensions(), (128, 128));
    assert!(resolution(file).is_some());
    let file = &save(output, "half", &[])[0];
    assert_eq!(resolution(file), None);
}

fn settings_paint_the_same_picture(output: &Path) {
    let texts = |file: &Path| -> Vec<(String, String)> {
        let file = std::io::BufReader::new(fs::File::open(file).unwrap());
        let reader = png::Decoder::new(file).read_info().unwrap();
        let texts = &reader.info().uncompressed_latin1_text;
        let text = |t: &png::text_metadata::TEXtChunk| (t.keyword.clone(), t.text.clone());
        texts.iter().map(text).collect()
    };
    let args = "--frames 2 --delay 1 --seed 5 --scale 1.7 --keep-paint --bits 16";
    let files = save(output, "slope", &args.split(' ').collect::<Vec<_>>());
    let file = files.last().unwrap();
    let (name, bytes) = (
        file.file_name().unwrap().to_owned(),
        fs::read(file).unwrap(),
    );
    let texts = texts(file);
    let get = |name: &str| &texts.iter().find(|(n, _)| n == name).unwrap().1;
    assert_eq!((get("Seed").as_str(), get("Frame").as_str()), ("5", "3"));
    assert_eq!(
        (get("Width").as_str(), get("Scale").as_str()),
        ("64", "1.7")
    );
    assert!(get("Software").starts_with("accent-paintr 0."));

    let folder = env::temp_dir();
    for private in [folder.to_str().unwrap(), env!("CARGO_MANIFEST_DIR")] {
        assert!(!texts.iter().any(|(_, text)| text.contains(private)));
    }

    // What the painting knows does not depend on how it is saved.
    let light = |args: &[&str]| {
        let file = &save(output, "progress", args)[0];
        image::open(file).unwrap().get_pixel(30, 30).0[0]
    };
    assert_eq!(light(&[]), 188);
    assert_eq!(light(&["--frames", "4"]), 137);
    assert_eq!(light(&["--frames", "4", "--brainstorm"]), 137);

    let settings: Vec<_> = get("Settings").split(' ').collect();
    let again = save(output, "slope", &settings);
    let again = again.iter().find(|f| f.file_name() == Some(&name)).unwrap();
    assert!(fs::read(again).unwrap() == bytes, "another picture");
}

fn gradients_look_the_same_at_every_scale(output: &Path) {
    let open = |args: &[&str]| image::open(&save(output, "gradients", args)[0]).unwrap();
    let small = open(&[]);
    // The middle of a pixel stays where it is.
    let large = open(&["--scale", "3"]);
    for x in 0..SIZE {
        for y in 0..SIZE {
            // Not at the edge of the circle and the square.
            let distance = (x as f32 - 31.5).hypot(y as f32 - 31.5);
            if (17. ..21.).contains(&distance) || (x > 58 && y < 5) {
                continue;
            }
            let (a, b) = (
                small.get_pixel(x, y).0,
                large.get_pixel(3 * x + 1, 3 * y + 1).0,
            );
            let same = a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3);
            assert!(same, "at {}, {}: {:?} and {:?}", x, y, a, b);
        }
    }
    assert!(small.get_pixel(1, 62).0[0] > 250);
    assert!(small.get_pixel(32, 32).0[0] < 60);
    assert_eq!(small.get_pixel(62, 1).0, [255; 4]);

    let args = ["--output", output.to_str().unwrap()];
    fails_with("no_colors", &args, "a gradient needs 1 to 16 colors");
}

fn sharp_edges_in_gradients_are_smooth(output: &Path) {
    let image = image::open(&save(output, "sharp_gradient", &[])[0]).unwrap();
    let mut between = 0;
    for y in 0..SIZE {
        let row: Vec<_> = (0..SIZE).map(|x| image.get_pixel(x, y).0[0]).collect();
        assert!(row.is_sorted_by(|a, b| a >= b), "{:?}", row);
        assert_eq!((row[0], row[SIZE as usize - 1]), (255, 0));
        between += row.iter().filter(|v| (1..255).contains(*v)).count();
    }
    // About one pixel in each row.
    assert!(
        (SIZE as usize / 2..SIZE as usize * 2).contains(&between),
        "{}",
        between
    );
}

const MODES: [BlendMode; 4] = [
    BlendMode::Normal,
    BlendMode::Multiply,
    BlendMode::Screen,
    BlendMode::Add,
];
/// Paint, with its opacity. Without opacity, there is nothing.
const BELOW: [[f32; 4]; 3] = [[0.5, 0.2, 0.9, 1.], [0.5, 0.2, 0.9, 0.5], [0., 0., 0., 0.]];
const ABOVE: [[f32; 4]; 2] = [[0.4, 0.5, 0.05, 1.], [0.4, 0.5, 0.05, 0.6]];

fn color_pairs() -> impl Iterator<Item = ([f32; 4], [f32; 4])> {
    BELOW
        .into_iter()
        .flat_map(|below| ABOVE.into_iter().map(move |above| (below, above)))
}

fn to_srgb(light: f32) -> f32 {
    match light <= 0.003_130_8 {
        true => light * 12.92,
        false => 1.055 * light.powf(1. / 2.4) - 0.055,
    }
}

/// A column for each blend mode, and a row for each pair of colors.
fn paint_blends(ctx: Context, canvas: &mut Canvas) {
    let column = ctx.world.width / MODES.len() as f32;
    let set_color = |canvas: &mut Canvas, [red, green, blue, alpha]: [f32; 4]| {
        canvas.set_color_alpha(LinSrgb::new(red, green, blue), alpha);
    };
    for (row, (below, above)) in color_pairs().enumerate() {
        for (i, blend) in MODES.into_iter().enumerate() {
            let rect = Rect {
                bottom_left: P2::new(i as f32 * column, row as f32 * 10.),
                width: column,
                height: 10.,
            };
            set_color(canvas, below);
            canvas.set_blend_mode(BlendMode::Normal);
            canvas.paint(Filled(rect));
            set_color(canvas, above);
            canvas.set_blend_mode(blend);
            canvas.paint(Filled(rect));
        }
    }
}

fn blend_modes_have_the_right_colors(output: &Path) {
    let picture = image::open(&save(output, "blends", &[])[0]).unwrap();
    for (row, (below, above)) in color_pairs().enumerate() {
        for (i, blend) in MODES.into_iter().enumerate() {
            let (a, b) = (above[3], below[3]);
            let alpha = a + b - a * b;
            let mut expected = [0., 0., 0., alpha];
            for c in 0..3 {
                let (new, old) = (above[c], below[c]);
                // The formula of the W3C, for paint on transparent paper.
                let mixed = match blend {
                    BlendMode::Normal => new,
                    BlendMode::Multiply => new * old,
                    BlendMode::Screen => new + old - new * old,
                    // Its opacity is different there.
                    BlendMode::Add => new + old,
                };
                let light = a * (1. - b) * new + b * (1. - a) * old + a * b * mixed;
                expected[c] = to_srgb((light / alpha).min(1.));
            }
            let place = (i as u32 * 16 + 8, SIZE - 1 - (row as u32 * 10 + 5));
            let painted = picture.get_pixel(place.0, place.1).0;
            for (painted, expected) in painted.into_iter().zip(expected) {
                assert!(
                    (f32::from(painted) - expected * 255.).abs() <= 1.1,
                    "{:?} of {:?} on {:?}: {:?}",
                    blend,
                    above,
                    below,
                    picture.get_pixel(place.0, place.1)
                );
            }
        }
    }
}

fn paint_clips(ctx: Context, canvas: &mut Canvas) {
    let square = |x: f32, y: f32, side: f32| Rect {
        bottom_left: P2::new(x, y),
        width: side,
        height: side,
    };
    let everything = |canvas: &mut Canvas| canvas.paint(Filled(ctx.world));
    canvas.set_color(LinSrgb::new(1., 0., 0.));
    canvas.clip(square(4.25, 4.75, 20.), |canvas| {
        canvas.paint(Filled(ctx.world));
        canvas.set_color(LinSrgb::new(0., 1., 0.));
        // Only the part in both.
        canvas.clip(square(14., 14., 30.), |canvas| {
            canvas.paint(Filled(ctx.world))
        });
        canvas.set_color(LinSrgb::new(0., 0., 1.));
        canvas.paint(Filled(square(0., 0., 8.)));
    });
    // Two shapes that overlap, one of them a line.
    let shapes = Shapes(square(40., 8., 12.), square(44., 12., 12.));
    canvas.clip(shapes, everything);
    // Nothing is inside of these.
    canvas.clip(Nothing, everything);
    canvas.clip(square(1., 1., 0.), everything);
    canvas.clip(square(4., 40., 8.), |canvas| {
        canvas.clip(square(20., 40., 8.), everything);
    });
    canvas.paint(Filled(square(50., 50., 8.)));
}

struct Nothing;

impl Paint for Nothing {
    fn paint(&self, _: &mut Canvas) {}
}

struct Shapes(Rect, Rect);

impl Paint for Shapes {
    fn paint(&self, canvas: &mut Canvas) {
        // The paint inside of the clip keeps its own look.
        canvas.set_color(LinSrgb::new(0., 1., 1.));
        canvas.set_blend_mode(BlendMode::Add);
        canvas.paint(Filled(self.0));
        canvas.paint(Stroked {
            element: self.1,
            width: 2.,
        });
    }
}

fn clips_limit_the_paint(output: &Path) {
    let picture = image::open(&save(output, "clips", &[])[0]).unwrap();
    for (x, y, color, part) in [
        (10, 20, [255, 0, 0], 1.),
        (20, 20, [0, 255, 0], 1.),
        (6, 6, [0, 0, 255], 1.),
        (30, 20, [0, 0, 0], 0.),
        // Edges between two pixels.
        (4, 20, [255, 0, 0], 0.75),
        (24, 10, [255, 0, 0], 0.25),
        (12, 4, [255, 0, 0], 0.25),
        (12, 24, [255, 0, 0], 0.75),
        // The first shape, both, only the line, and the inside of the line.
        (42, 10, [0, 0, 255], 1.),
        (44, 13, [0, 0, 255], 1.),
        (55, 20, [0, 0, 255], 1.),
        (53, 21, [0, 0, 0], 0.),
        // The clips without a common part.
        (6, 44, [0, 0, 0], 0.),
        (24, 44, [0, 0, 0], 0.),
        (54, 54, [0, 0, 255], 1.),
        (1, 62, [0, 0, 0], 0.),
    ] {
        let [red, green, blue, alpha] = picture.get_pixel(x, SIZE - 1 - y).0;
        let is_right = (f32::from(alpha) - part * 255.).abs() < 20.
            && (part == 0. || [red, green, blue] == color);
        assert!(is_right, "{}, {}: {:?}", x, y, [red, green, blue, alpha]);
    }

    let svg = fs::read_to_string(&save(output, "clips", &["--format", "svg"])[0]).unwrap();
    assert_eq!(svg.matches("<g").count(), svg.matches("</g>").count());
    assert!(svg.contains("<clipPath") && svg.contains("<mask"));
}

/// A column for each blend mode. A line crosses itself in it, in a clip, and below it is paint on top
/// of more light than white.
fn paint_crossings(ctx: Context, canvas: &mut Canvas) {
    let gray = |light| LinSrgb::new(light, light, light);
    canvas.set_color(gray(0.25));
    canvas.paint(Filled(ctx.world));
    for (i, blend) in MODES.into_iter().enumerate() {
        let x = i as f32 * 16.;
        let column = Rect {
            bottom_left: P2::new(x, 0.),
            width: 16.,
            height: 64.,
        };
        canvas.clip(column, |canvas| {
            canvas.set_color(gray(0.5));
            canvas.set_blend_mode(blend);
            canvas.move_to(P2::new(x - 4., 36.));
            canvas.line_to(P2::new(x + 20., 60.));
            canvas.line_to(P2::new(x + 20., 36.));
            canvas.line_to(P2::new(x - 4., 60.));
            canvas.set_stroke_width(6.);
            canvas.stroke();

            canvas.set_color(gray(1.));
            for _ in 0..2 {
                canvas.paint(Filled(Rect {
                    height: 20.,
                    ..column
                }));
            }
            canvas.set_color(gray(0.5));
            canvas.set_blend_mode(BlendMode::Multiply);
            canvas.paint(Filled(Rect {
                height: 20.,
                ..column
            }));
        });
        canvas.set_blend_mode(BlendMode::Normal);
    }
}

fn crossings_are_mixed_once(output: &Path) {
    let picture = image::open(&save(output, "crossings", &[])[0]).unwrap();
    let light = |x, y: u32| f32::from(picture.get_pixel(x, SIZE - 1 - y).0[0]);
    for (i, line, below) in [
        (0, 0.5, 0.5),
        (1, 0.125, 0.125),
        (2, 0.625, 0.5),
        (3, 0.75, 0.5),
    ] {
        let x = i * 16 + 8;
        // The crossing, one arm, next to the line, and the paint below.
        for (x, y, expected) in [
            (x, 48, line),
            (x - 6, 42, line),
            (x, 38, 0.25),
            (x, 10, below),
        ] {
            let expected = to_srgb(expected) * 255.;
            let painted = light(x, y);
            assert!(
                (painted - expected).abs() <= 1.1,
                "{}, {}: {} and not {}",
                x,
                y,
                painted,
                expected
            );
        }
    }
}

const MOVIE: [&str; 4] = ["--frames", "120", "--format", "gif"];

fn gif_files_have_all_frames(output: &Path) {
    let files = save(output, "movie", &MOVIE);
    assert_eq!(files, [output.join("0.gif")]);
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut gif = options
        .read_info(fs::File::open(&files[0]).unwrap())
        .unwrap();
    let (mut frames, mut length) = (0, 0);
    while let Some(frame) = gif.read_next_frame().unwrap() {
        frames += 1;
        length += u32::from(frame.delay);
        let color = |x: usize| &frame.buffer[(30 * 64 + x) * 4..][..4];
        let expected = |red, green, blue| {
            [red, green, blue]
                .map(|light| (to_srgb(light) * 255.).round() as u8)
                .into_iter()
                .chain([255])
                .collect::<Vec<_>>()
        };
        let (left, right) = match frames <= 60 {
            true => (expected(0.8, 0., 0.), expected(0.1, 0.7, 0.2)),
            false => (expected(0., 0., 0.8), expected(0., 0., 0.8)),
        };
        assert_eq!((color(10), color(50)), (&left[..], &right[..]));
    }
    // In hundredths of a second.
    assert_eq!((frames, length), (120, 500));
    let content = fs::read(&files[0]).unwrap();
    let text = b"--frames 120 --format gif";
    assert!(content.windows(text.len()).any(|part| part == text));

    let folder = output.to_str().unwrap();
    let args = ["--output", folder, "--format", "gif"];
    fails_with("movie", &args, "--frames 120");
    let empty = [&args[..], &["--frames", "0"]].concat();
    fails_with("movie", &empty, "--frames 120");
    let args = [&args[..], &["--frames", "9", "-r", "60"]].concat();
    fails_with("movie", &args, "at most 50 frames per second");
    // An error keeps the older file, and leaves nothing else.
    assert_eq!(fs::read(&files[0]).unwrap(), content);
    assert_eq!(fs::read_dir(output).unwrap().count(), 1);
}

/// This needs ffmpeg. The message without it is checked everywhere.
fn mp4_files_have_all_frames(output: &Path) {
    let _ = fs::remove_dir_all(output);
    let folder = output.to_str().unwrap();
    let args = ["--output", folder, "--format", "mp4", "--frames", "120"];
    let result = Command::new(env::current_exe().unwrap())
        .args(args)
        .env("PAINTING", "movie")
        .env("PATH", "")
        .output()
        .unwrap();
    let message = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(message.contains("need the program ffmpeg"), "{}", message);
    assert!(message.contains("install ffmpeg"), "{}", message);

    if Command::new("ffmpeg").arg("-version").output().is_err() {
        println!("ffmpeg is not installed, so no MP4 file is checked");
        return;
    }
    // An odd width.
    let files = save(output, "movie", &[&args[2..], &["--width", "65"]].concat());
    assert_eq!(files, [output.join("0.mp4")]);
    let read = |args: &[&str]| {
        let result = Command::new("ffprobe")
            .args(["-v", "error", "-of", "csv=p=0"])
            .args(args)
            .arg(&files[0])
            .output()
            .unwrap();
        String::from_utf8(result.stdout).unwrap().trim().to_string()
    };
    let entries = "stream=width,height,pix_fmt,duration,nb_frames";
    let info = read(&["-show_entries", entries]);
    assert_eq!(info, "64,64,yuv420p,5.000000,120");
    assert!(read(&["-show_entries", "format_tags=comment"]).contains("--seed 0"));

    for (time, x, light) in [
        ("1", 10, [0.8, 0., 0.]),
        ("1", 50, [0.1, 0.7, 0.2]),
        ("4", 50, [0., 0., 0.8]),
    ] {
        let frame = Command::new("ffmpeg")
            .args(["-v", "error", "-ss", time, "-i"])
            .arg(&files[0])
            .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
            .output()
            .unwrap();
        let color = &frame.stdout[(30 * 64 + x) * 3..][..3];
        for (painted, light) in color.iter().zip(light) {
            let expected = to_srgb(light) * 255.;
            assert!((f32::from(*painted) - expected).abs() < 6., "{:?}", color);
        }
    }
}

#[derive(Parameters)]
struct Look {
    #[parameter(default = 0.25, min = 0., max = 1.)]
    red: f32,
    #[parameter(default = false)]
    is_blue: bool,
    #[parameter(default = Tone::Hell)]
    tone: Tone,
}

/// Not all letters are Latin.
#[derive(Choice)]
enum Tone {
    Hell,
    Тёмный,
}

fn parameters_are_saved(output: &Path) {
    let color = |light| (to_srgb(light) * 255.).round() as u8;
    let args = ["--red", "0.7", "--is-blue", "true"];
    let first = fs::read(&save(output, "parameters", &args)[0]).unwrap();
    let pixel = image::load_from_memory(&first).unwrap().get_pixel(9, 9).0;
    assert_eq!(pixel, [color(0.7), 0, 255, 255]);

    let reader = png::Decoder::new(std::io::Cursor::new(&first))
        .read_info()
        .unwrap();
    let texts = &reader.info().uncompressed_latin1_text;
    let text = |name: &str| &texts.iter().find(|text| text.keyword == name).unwrap().text;
    assert_eq!(text("Parameters"), "--red 0.7 --is-blue true --tone hell");
    let settings: Vec<_> = text("Settings").split(' ').collect();
    let again = fs::read(&save(output, "parameters", &settings)[0]).unwrap();
    assert!(first == again);

    let dark = ["--tone", "тёмный"];
    let pixel = picture(output, "parameters", &dark).get_pixel(9, 9).0;
    assert_eq!(pixel, [color(0.25), 255, 0, 255]);
    let default = picture(output, "parameters", &[]).get_pixel(9, 9).0;
    assert_eq!(default, [color(0.25), 0, 0, 255]);
    let folder = ["--output", output.to_str().unwrap()];
    let args = [&folder[..], &["--red", "2"]].concat();
    fails_with("parameters", &args, "it has to be from 0 to 1");
}

fn images_keep_their_colors(output: &Path) {
    let open = |name: &str| image::open(&save(output, name, &[])[0]).unwrap();
    for name in ["image", "image_colors", "image_twice"] {
        let image = open(name);
        for (x, y, pixel) in image.pixels() {
            let expected = noise(x, y);
            let limit = if expected.0[3] == 255 { 0 } else { 1 };
            let same = expected.0.iter().zip(pixel.0);
            let same = same.clone().all(|(a, b)| a.abs_diff(b) <= limit);
            assert!(
                same,
                "{} at {}, {}: {:?} and {:?}",
                name, x, y, expected, pixel
            );
        }
    }

    // Half of the light, and not some of the pixels.
    let small = open("image_small");
    assert!(small.pixels().all(|(_, _, p)| p.0[0].abs_diff(188) <= 3));

    let turned = open("image_turned");
    let (top, bottom) = (turned.get_pixel(32, 5).0, turned.get_pixel(32, 58).0);
    assert!(top[0] > 250 && top[2] < 5, "{:?}", top);
    assert!(bottom[0] < 5 && bottom[2] > 250, "{:?}", bottom);
    // It is half as wide as high, and there is nothing next to it.
    assert_eq!(turned.get_pixel(5, 32).0[3], 0);

    // Edges between two pixels are smooth, no matter if they are those of the image or the path.
    let edges = open("image_edges");
    let alpha = |x, y| i32::from(edges.get_pixel(x, y).0[3]);
    // Files start at the top.
    for (x, y, part) in [
        (10, 30, 0.75),
        (40, 30, 0.25),
        (25, 13, 0.75),
        (25, 43, 0.25),
        (25, 30, 1.),
        (9, 30, 0.),
        (25, 12, 0.),
    ] {
        let expected = (part * 255.) as i32;
        assert!(
            (alpha(x, y) - expected).abs() < 20,
            "{}, {}: {}",
            x,
            y,
            alpha(x, y)
        );
    }
    let svg = &save(output, "image_edges", &["--format", "svg"])[0];
    let svg = fs::read_to_string(svg).unwrap();
    assert_eq!(svg.matches("<pattern ").count(), 1);

    let args = ["--output", output.to_str().unwrap()];
    fails_with(
        "image_missing",
        &args,
        "could not load the image missing.png",
    );
}

fn svg_files_hold_the_paths(output: &Path) {
    let text = |files: &[PathBuf]| fs::read_to_string(files.last().unwrap()).unwrap();
    let paths = |text: &str| text.matches("<path ").count();

    // No graphics card can paint this many pixels, but a path has none.
    let line = save(output, "line", &["--format", "svg", "--scale", "4000"]);
    assert_eq!(line[0].file_name().unwrap(), "0_1.svg");
    let line = text(&line);
    assert!(line.contains("width=\"64\" height=\"64\" viewBox=\"0 0 64 64\""));
    assert!(
        line.contains("stroke-width=\"1\" d=\"M0 32L64 32\"/>"),
        "{}",
        line
    );
    assert_eq!(paths(&line), 2);

    // Frames 0 to 3.
    let args = "--format svg --keep-paint --delay 2 --frames 1";
    let kept = text(&save(output, "line", &args.split(' ').collect::<Vec<_>>()));
    assert_eq!(paths(&kept), 8);

    let settings = kept.lines().find_map(|l| l.strip_prefix("Settings: "));
    let settings: Vec<_> = settings.unwrap().split(' ').collect();
    assert!(text(&save(output, "line", &settings)) == kept);
}

/// The harbor does not know which crate paints it.
fn the_core_paints_the_same(output: &Path) {
    let args = ["--format", "svg", "--seed", "3"];
    let desktop = fs::read_to_string(&save(output, "harbor", &args)[0]).unwrap();

    let world = World::new(SIZE as f32, SIZE as f32, 3);
    let picture = Picture::paint(world, 1, |world, rng| {
        harbor::harbor(world, harbor::LOOK, rng)
    });
    let mut svg = Svg::new(&world, None);
    svg.add(picture.unwrap().canvas().elements()).unwrap();
    let core = svg.file(&[]).unwrap();

    let paths = |file: &str| file.split("</metadata>").nth(1).unwrap().to_string();
    assert!(paths(&core) == paths(&desktop));
}

fn svg_files_warn_about_shaders(output: &Path) {
    let warnings = |name: &str| {
        let args = ["--format", "svg", "--frames", "3", "--output"];
        let args = [&args[..], &[output.to_str().unwrap()]].concat();
        let result = run(name, &args).unwrap();
        assert!(result.status.success());
        let text = String::from_utf8(result.stderr).unwrap();
        text.matches("cannot have custom shaders").count()
    };
    assert_eq!(warnings("values"), 1);
    assert_eq!(warnings("line"), 0);
}

fn wrong_paper_sizes_give_an_error(output: &Path) {
    let output = output.to_str().unwrap();
    let fails = |args: &[&str], text| {
        fails_with("half", &[&["--output", output], args].concat(), text);
    };
    fails(&["--size", "A4"], "210 by 297 mm");
    fails(&["--size", "A33"], "30x40cm");
    fails(&["--size", "2x2in", "--scale", "2"], "cannot be used with");
    fails(&["--dpi", "0"], "--dpi must be above 0");
}

fn seeds_do_not_repeat_at_the_end(output: &Path) {
    let output = output.to_str().unwrap();
    let last = u64::MAX.to_string();
    let args = [
        "--brainstorm",
        "--frames",
        "2",
        "--seed",
        &last,
        "--output",
        output,
    ];
    fails_with("half", &args, "there is no seed after");
}

/// The program for recipe files, which is not this one.
fn recipe_files_are_painted(output: &Path) {
    let folder = output.join("recipes");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join("wind.paintr");
    let run = |recipe: &str, arguments: &[&str]| {
        fs::write(&file, recipe).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_accent-paintr"));
        command.arg(&file).arg("--output").arg(&folder);
        command.args(arguments).output().unwrap()
    };
    let recipe = "title: Wind\nseed: 5\nwidth: 400\nheight: 300\n---\nbackground(\"#ff0000\");";
    let size = |name: &str| {
        let content = fs::read(folder.join(name)).unwrap();
        Image::from_bytes(content).unwrap().size()
    };
    assert!(run(recipe, &[]).status.success());
    assert_eq!(size("5_1.png"), (400, 300));
    // The command line is stronger.
    assert!(
        run(recipe, &["--seed", "6", "--width", "200", "--scale", "2"])
            .status
            .success()
    );
    assert_eq!(size("6_1.png"), (400, 600));
    assert!(
        run("style: rings\ntitle: Wind", &["--seed", "7"])
            .status
            .success()
    );
    assert_eq!(size("7_1.png"), (1200, 630));

    let wrong = run("title: Wind\n---\ncircle(1);", &[]);
    assert!(!wrong.status.success());
    let message = String::from_utf8(wrong.stderr).unwrap();
    assert!(
        message.contains("line 3, character 1: `circle` is written as"),
        "{}",
        message
    );
}

fn main() -> Result<()> {
    if let Ok(name) = env::var("PAINTING") {
        if name == "parameters" {
            let (options, look) = Options::with_parameters::<Look>();
            return run_fn_with(options, look, |_gpu, _world, look, _rng| {
                let green = match look.tone {
                    Tone::Hell => 0.,
                    Tone::Тёмный => 1.,
                };
                Ok(move |ctx: Context, canvas: &mut Canvas| {
                    canvas.set_color(LinSrgb::new(look.red, green, f32::from(look.is_blue as u8)));
                    canvas.paint(Filled(ctx.world));
                })
            });
        }
        // A program can keep an image for several paintings.
        if name == "image_twice" {
            let image = Image::from_bytes(png(SIZE, noise))?;
            for _ in 0..2 {
                run_fn(Options::from_args(), |_gpu, world, _rng| {
                    let placed = image.within(world.rect());
                    Ok(move |ctx: Context, canvas: &mut Canvas| {
                        canvas.set_image(&placed);
                        canvas.paint(Filled(ctx.world));
                    })
                })?;
            }
            return Ok(());
        }
        return run_fn(Options::from_args(), |gpu, world, rng| -> Result<PaintFn> {
            if name == "values" || name == "edited" {
                return with_shader(&name, &gpu);
            }
            if name.starts_with("image") {
                return with_image(&name);
            }
            if name == "harbor" {
                return Ok(Box::new(harbor::harbor(world, harbor::LOOK, rng)?));
            }
            let name = name.clone();
            Ok(Box::new(move |ctx, canvas| paint(&name, ctx, canvas)))
        });
    }

    let output = env::temp_dir().join(format!("accent-paintr-painting-{}", std::process::id()));
    let tests: [(&str, Test); 31] = [
        ("recipe_files_are_painted", recipe_files_are_painted),
        ("parameters_are_saved", parameters_are_saved),
        ("gif_files_have_all_frames", gif_files_have_all_frames),
        ("mp4_files_have_all_frames", mp4_files_have_all_frames),
        ("crossings_are_mixed_once", crossings_are_mixed_once),
        (
            "blend_modes_have_the_right_colors",
            blend_modes_have_the_right_colors,
        ),
        ("clips_limit_the_paint", clips_limit_the_paint),
        ("images_keep_their_colors", images_keep_their_colors),
        (
            "sharp_edges_in_gradients_are_smooth",
            sharp_edges_in_gradients_are_smooth,
        ),
        (
            "gradients_look_the_same_at_every_scale",
            gradients_look_the_same_at_every_scale,
        ),
        ("svg_files_hold_the_paths", svg_files_hold_the_paths),
        ("the_core_paints_the_same", the_core_paints_the_same),
        ("svg_files_warn_about_shaders", svg_files_warn_about_shaders),
        (
            "settings_paint_the_same_picture",
            settings_paint_the_same_picture,
        ),
        ("edges_are_smooth", edges_are_smooth),
        (
            "shaders_get_values_of_all_kinds",
            shaders_get_values_of_all_kinds,
        ),
        ("shaders_can_be_edited", shaders_can_be_edited),
        ("dark_tones_are_smooth", dark_tones_are_smooth),
        ("files_can_have_16_bits", files_can_have_16_bits),
        ("transparency_is_saved", transparency_is_saved),
        ("default_lines_scale", default_lines_scale),
        ("frames_and_seeds_start_empty", frames_and_seeds_start_empty),
        ("turned_ellipses_are_whole", turned_ellipses_are_whole),
        (
            "paths_without_a_start_begin_at_the_origin",
            paths_without_a_start_begin_at_the_origin,
        ),
        (
            "arcs_can_start_at_their_center",
            arcs_can_start_at_their_center,
        ),
        ("help_has_its_short_form", help_has_its_short_form),
        (
            "one_frame_is_saved_by_default",
            one_frame_is_saved_by_default,
        ),
        ("bad_input_gives_an_error", bad_input_gives_an_error),
        ("paper_sizes_are_saved", paper_sizes_are_saved),
        (
            "wrong_paper_sizes_give_an_error",
            wrong_paper_sizes_give_an_error,
        ),
        (
            "seeds_do_not_repeat_at_the_end",
            seeds_do_not_repeat_at_the_end,
        ),
    ];
    let mut failed = false;
    for (name, test) in tests {
        // The panic message says what is wrong.
        let ok = std::panic::catch_unwind(|| test(&output)).is_ok();
        println!("painting {} ... {}", name, if ok { "ok" } else { "FAILED" });
        failed |= !ok;
    }
    let _ = fs::remove_dir_all(&output);
    let _ = fs::remove_file(env::temp_dir().join(EDITED));
    if failed {
        std::process::exit(1);
    }
    Ok(())
}
