//! The calls that a script can use, and the engine that runs it.

use super::{Script, Shape, shade::line_boxes, shapes::Color};
use crate::{Limits, P2, PlacedImage, Rect, Title, World, recipe::RecipeError};
use palette::LinSrgb;
use rand::RngExt;
use rand_chacha::ChaCha20Rng;
use rhai::{
    Array, Dynamic, Engine, EvalAltResult, FLOAT, INT, Map, Module, NativeCallContext,
    ParseErrorType, Position, Scope,
};
use std::{any::TypeId, cell::RefCell, rc::Rc};

/// The most steps of a script. Every operation counts as one. Pictures of the test needed up to 5 million.
const STEPS: u64 = 30_000_000;
/// The most values in a list, with those of the lists in it. A point has three.
const LIST: usize = 30_000;
/// The most characters of a script.
const LENGTH: usize = 50_000;
/// The most shapes, and the most points of all shapes.
const SHAPES: usize = 20_000;
const POINTS: usize = 500_000;
/// Numbers can be outside of the picture, but not as far as this.
const FAR: f64 = 1e6;

/// A call that a script can use.
pub struct Call {
    pub name: &'static str,
    /// How it is written. Arguments in square brackets can be left out.
    pub form: &'static str,
    pub about: &'static str,
    /// A call that works, for messages.
    pub example: &'static str,
    /// The least and the most arguments.
    arguments: (usize, usize),
}

const fn call(
    name: &'static str,
    form: &'static str,
    arguments: (usize, usize),
    about: &'static str,
    example: &'static str,
) -> Call {
    Call {
        name,
        form,
        about,
        example,
        arguments,
    }
}

/// All calls. Pictures in articles use them for years: add new ones, but never change what one does.
pub const CALLS: &[Call] = &[
    call(
        "background",
        "background(color)",
        (1, 1),
        "Fills the whole picture",
        r##"background("#0b1020")"##,
    ),
    call(
        "photo",
        "photo()",
        (0, 0),
        "Shows the photo from the line `photo` of the recipe in the whole picture",
        "photo()",
    ),
    call(
        "line",
        "line(points, color, [width], [opacity])",
        (2, 4),
        "A line with corners through a list of points, such as `[[0, 0], [200, 90]]`",
        r##"line([[0, 0], [200, 90]], "#4e8098", 2, 0.5)"##,
    ),
    call(
        "curve",
        "curve(points, color, [width], [opacity])",
        (2, 4),
        "A smooth line through a list of points",
        r##"curve([[0, 0], [200, 90], [400, 0]], "#4e8098", 2, 0.5)"##,
    ),
    call(
        "polygon",
        "polygon(points, color, [opacity])",
        (2, 3),
        "A filled shape with these corners",
        r##"polygon([[0, 0], [200, 90], [0, 90]], "#4e8098", 0.5)"##,
    ),
    call(
        "circle",
        "circle(x, y, radius, color, [opacity])",
        (4, 5),
        "A filled circle",
        r##"circle(600, 315, 40, "#4e8098", 0.5)"##,
    ),
    call(
        "rect",
        "rect(x, y, width, height, color, [opacity])",
        (5, 6),
        "A filled rectangle. `x` and `y` are its upper left corner",
        r##"rect(100, 50, 200, 90, "#4e8098", 0.5)"##,
    ),
    call(
        "random",
        "random([from, to])",
        (0, 2),
        "A random number between two numbers, or from 0 to 1. The same seed gives the same numbers",
        "random(10, 20)",
    ),
    call(
        "noise",
        "noise(x, [y])",
        (1, 2),
        "A smooth random value from -1 to 1. Use small steps, such as `noise(x * 0.004)`",
        "noise(x * 0.004, 2.5)",
    ),
    call(
        "pick",
        "pick(list)",
        (1, 1),
        "A random element of a list",
        r##"pick(["#e4572e", "#2f7f86"])"##,
    ),
    call(
        "mix",
        "mix(color, color, amount)",
        (3, 3),
        "A color between two colors. The amount 0 gives the first one, and 1 the second one",
        r##"mix("#0b1020", "#ffffff", 0.25)"##,
    ),
    call(
        "palette",
        "palette(color)",
        (1, 1),
        "A list of 6 colors that suit this one: 5 tones from dark to bright, and a contrast color",
        r##"palette("#2f7f86")"##,
    ),
    call(
        "title",
        "title([color])",
        (0, 1),
        "Sets the color of the title, and returns its box with `x`, `y`, `w` and `h`. The picture always \
         paints the title last, also without this call",
        r##"title("#f4efe6")"##,
    ),
    call(
        "free",
        "free(x, y)",
        (2, 2),
        "Whether a point is away from the title",
        "free(x, y)",
    ),
];

/// Returns the calls as a table in Markdown.
pub fn table() -> String {
    let mut text = "| Call | What it does |\n| --- | --- |\n".to_string();
    for call in CALLS {
        text += &format!("| `{}` | {} |\n", call.form, call.about);
    }
    text
}

/// Returns a description of one page in Markdown, for agents that write scripts. The numbers and the calls
/// come from the code.
pub fn describe() -> String {
    format!(
        r##"# Scripts for `paintr`

A recipe with a script has lines with names and values, then a line `---`, and then a script in Rhai (https://rhai.rs), a small language similar to Rust and JavaScript. The script runs once and paints one picture:

title: The quiet hours before a storm
place: top-left
---
background("#0b1020");
for i in 0..60 {{
    let y = 390 + i * 4;
    let wave = [];
    for x in 0..61 {{
        wave.push([x * 20, y + noise(x * 0.2, i * 0.3) * 8]);
    }}
    curve(wave, "#4e8098", 1.2, 0.5);
}}
title("#f4efe6");

Lines above `---`, all optional: `title`, `note` (a second, smaller text), `place` (where the title is: `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`), `weight` (`normal`, `bold`), `photo` (a file beside the article), `description` (for people who cannot see the picture), `seed`, `width` and `height`. A text with `: ` or `#` needs quotes.

The size is `W` by `H`, 1200 by 630 if the recipe does not set it. x goes to the right, and y goes down. Later shapes cover earlier ones. Arguments in square brackets can be left out.

{}
- Colors are texts such as "#1d3557". Opacity goes from 0 to 1, and is 1 if it is left out.
- The title is always on top, in a size that fits. If the art behind it is too busy, a soft shade covers that art. So keep the place of the title calm, and use `free(x, y)` for small things such as stars.
- Rhai has no `a ? b : c`. Write `if a {{ b }} else {{ c }}`, which also gives a value: `let r = if x > 9 {{ 2 }} else {{ 1 }};`
- There is no `Math`. Write `sin(x)`, `cos(x)`, `sqrt(x)`, `abs(x)`, `floor(x)`, `min(a, b)`, `max(a, b)`, `x ** 2` and `PI`. Angles are in radians.
- `7 / 2` is 3, because both are whole numbers. Write `7.0 / 2`. Only whole numbers are places in a list: `list[x.to_int()]`.
- Loops: `for i in 0..10 {{ }}`. Lists: `let a = []; a.push([1, 2]); a.len()`. Functions: `fn tree(x, y) {{ }}`. A function sees its arguments, `W`, `H` and `PI`, but no other variables from outside.
- A picture can have {SHAPES} shapes with {POINTS} points, and a script {} million steps.
"##,
        table(),
        STEPS / 1_000_000,
    )
}

/// What a script finds when it starts.
pub(crate) struct Setting<'a> {
    pub world: World,
    pub title: &'a Title,
    pub photo: Option<PlacedImage>,
    pub limits: &'a Limits,
}

struct Scene {
    world: World,
    /// The lines of the title, and the distance that `free` keeps.
    lines: Vec<Rect>,
    distance: f32,
    title: Rect,
    photo: Option<PlacedImage>,
    is_photo_shown: bool,
    rng: ChaCha20Rng,
    shapes: Vec<Shape>,
    points: usize,
    ink: Option<LinSrgb>,
}

/// The message goes on after the name of the call.
type Answer<T> = Result<T, String>;

fn error<T>(message: impl Into<String>) -> Answer<T> {
    Err(message.into())
}

/// Runs a script. Returns what it paints, and the color for the title if it sets one.
pub(crate) fn run(
    script: Script,
    setting: Setting,
    rng: &mut ChaCha20Rng,
) -> Result<(Vec<Shape>, Option<LinSrgb>), RecipeError> {
    let fail = |message: String| RecipeError {
        line: None,
        column: None,
        message,
    };
    if script.text.len() > LENGTH {
        return Err(fail(format!(
            "the script has {} characters, but it can have {}",
            script.text.len(),
            LENGTH
        )));
    }
    let has_photo = setting.photo.is_some();
    let scene = Rc::new(RefCell::new(Scene {
        world: setting.world,
        lines: line_boxes(setting.title),
        distance: setting.title.size() * 0.3,
        title: setting.title.bounds(),
        photo: setting.photo,
        is_photo_shown: false,
        rng: rng.clone(),
        shapes: vec![],
        points: 0,
        ink: None,
    }));
    let engine = engine(&scene, setting.limits);
    let mut scope = Scope::new();
    engine
        .run_with_scope(&mut scope, script.text)
        .map_err(|error| explain(*error, script.lines_before))?;
    drop(engine);
    let scene = Rc::into_inner(scene)
        .expect("the engine is gone")
        .into_inner();
    *rng = scene.rng;
    if scene.shapes.is_empty() {
        return Err(fail(
            "the script paints nothing, start with `background(\"#0b1020\");`".to_string(),
        ));
    }
    if has_photo && !scene.is_photo_shown {
        return Err(fail(
            "the recipe has a photo, but the script does not show it with `photo();`".to_string(),
        ));
    }
    Ok((scene.shapes, scene.ink))
}

fn engine(scene: &Rc<RefCell<Scene>>, limits: &Limits) -> Engine {
    let mut engine = Engine::new();
    engine
        .set_max_operations(STEPS)
        .set_max_call_levels(32)
        .set_max_expr_depths(64, 32)
        .set_max_variables(500)
        .set_max_functions(200)
        .set_max_array_size(LIST)
        .set_max_map_size(1_000)
        .set_max_string_size(10_000)
        // `print` is for other programs. Nobody would see it here.
        .on_print(|_| {})
        .on_debug(|_, _, _| {})
        .disable_symbol("eval");

    // The number of steps is the limit. The time only helps if a computer is very slow, and the memory if many
    // lists are large.
    let (stop, full) = (limits.stop.clone(), limits.full.clone());
    engine.on_progress(move |steps| {
        // Each step can copy a large list.
        if full.as_ref().is_some_and(|full| full()) {
            return Some("the script needs too much memory".into());
        }
        if steps % 256 != 0 {
            return None;
        }
        let is_late = stop.as_ref().is_some_and(|stop| stop());
        is_late.then(|| "the script took too long".into())
    });

    let mut values = Module::new();
    let world = scene.borrow().world;
    // Values in a module can also be used in functions.
    values.set_var("W", FLOAT::from(world.width));
    values.set_var("H", FLOAT::from(world.height));
    values.set_var("PI", std::f64::consts::PI);
    engine.register_global_module(values.into());

    for (i, call) in CALLS.iter().enumerate() {
        // Another number of arguments gives a message of our own.
        for count in 0..=8 {
            let scene = scene.clone();
            let types = vec![TypeId::of::<Dynamic>(); count];
            engine.register_raw_fn(
                call.name,
                types,
                move |_: NativeCallContext,
                      arguments: &mut [&mut Dynamic]|
                      -> Result<Dynamic, Box<EvalAltResult>> {
                    let call = &CALLS[i];
                    let (least, most) = call.arguments;
                    if !(least..=most).contains(&arguments.len()) {
                        return Err(format!("`{}` is written as `{}`", call.name, call.form).into());
                    }
                    let arguments: Vec<&Dynamic> = arguments.iter().map(|value| &**value).collect();
                    let answer = answer(call.name, &arguments, &mut scene.borrow_mut());
                    answer.map_err(|problem| {
                        let text = format!("`{}` {}", call.name, problem);
                        match problem.contains('`') || problem.contains("such as") {
                            true => text.into(),
                            // A right one helps more than the name of the mistake.
                            false => {
                                format!("{}. Write for example `{}`", text, call.example).into()
                            }
                        }
                    })
                },
            );
        }
    }
    add_numbers(&mut engine);

    // Rhai would really wait, and no limit would stop it.
    let no_sleep = || {
        Err(Box::<EvalAltResult>::from(
            "a picture cannot wait, so there is no `sleep`",
        ))
    };
    engine.register_fn("sleep", move |_: INT| -> Result<(), Box<EvalAltResult>> {
        no_sleep()
    });
    engine.register_fn("sleep", move |_: FLOAT| -> Result<(), Box<EvalAltResult>> {
        no_sleep()
    });
    engine
}

/// Replaces the functions whose last digits are different on each system. Whole numbers work too.
fn add_numbers(engine: &mut Engine) {
    // Rhai has its own fast way for operators, which would use the `powf` of the system. As an operator of
    // our own, with the same precedence, it uses the function below.
    engine.disable_symbol("**").disable_symbol("**=");
    let operator = engine.register_custom_operator("**", 190);
    operator.expect("the operator is free now");
    // Whole numbers stay whole, as in Rhai.
    engine.register_fn("**", |x: INT, y: INT| match u32::try_from(y) {
        Ok(power) => x
            .checked_pow(power)
            .ok_or_else(|| Box::<EvalAltResult>::from("the result of `**` is too large")),
        Err(_) => Err("`**` needs a number with a point for this, such as `2.0 ** -1`".into()),
    });
    macro_rules! numbers {
        ($($name:literal => $function:expr),* $(,)?) => {$(
            let function: fn(FLOAT) -> FLOAT = $function;
            engine.register_fn($name, move |x: FLOAT| function(x));
            engine.register_fn($name, move |x: INT| function(x as FLOAT));
        )*};
    }
    numbers!(
        "sin" => libm::sin,
        "cos" => libm::cos,
        "tan" => libm::tan,
        "asin" => libm::asin,
        "acos" => libm::acos,
        "atan" => libm::atan,
        "sinh" => libm::sinh,
        "cosh" => libm::cosh,
        "tanh" => libm::tanh,
        "asinh" => libm::asinh,
        "acosh" => libm::acosh,
        "atanh" => libm::atanh,
        "exp" => libm::exp,
        "ln" => libm::log,
        "log" => libm::log10,
        "sqrt" => libm::sqrt,
        "floor" => libm::floor,
        "ceiling" => libm::ceil,
        "ceil" => libm::ceil,
        "round" => libm::round,
    );
    macro_rules! pairs {
        ($($name:literal => $function:expr),* $(,)?) => {$(
            let function: fn(FLOAT, FLOAT) -> FLOAT = $function;
            engine.register_fn($name, move |x: FLOAT, y: FLOAT| function(x, y));
            engine.register_fn($name, move |x: FLOAT, y: INT| function(x, y as FLOAT));
            engine.register_fn($name, move |x: INT, y: FLOAT| function(x as FLOAT, y));
        )*};
    }
    pairs!(
        "atan" => libm::atan2,
        "atan2" => libm::atan2,
        "hypot" => libm::hypot,
        "log" => |x, base| libm::log(x) / libm::log(base),
        "pow" => libm::pow,
        "**" => libm::pow,
    );
    for name in ["atan", "atan2", "hypot"] {
        let function = if name == "hypot" {
            libm::hypot
        } else {
            libm::atan2
        };
        engine.register_fn(name, move |x: INT, y: INT| function(x as FLOAT, y as FLOAT));
    }
    engine.register_fn("pow", |x: INT, y: INT| libm::pow(x as FLOAT, y as FLOAT));
}

/// Does what a call says.
fn answer(name: &str, arguments: &[&Dynamic], scene: &mut Scene) -> Answer<Dynamic> {
    let count = arguments.len();
    let number = |i: usize| number(arguments[i]);
    let color = |i: usize| color(arguments[i]);
    let opacity = |i: usize| -> Answer<f32> {
        match i < count {
            true => Ok(number(i)?.clamp(0., 1.) as f32),
            false => Ok(1.),
        }
    };
    let painted = |i: usize, opacity: f32| -> Answer<Color> {
        let color = color(i)?;
        Ok(Color {
            alpha: color.alpha * opacity,
            ..color
        })
    };
    // y goes down in a script.
    let height = scene.world.height;
    let point = |x: f64, y: f64| P2::new(x as f32, height - y as f32);
    let mut answer = Dynamic::UNIT;
    match name {
        "background" => scene.add(Shape::Ground(color(0)?), 4)?,
        "photo" => {
            let Some(photo) = scene.photo.clone() else {
                return error("needs a line in the recipe, such as `photo: harbor.jpg`");
            };
            scene.is_photo_shown = true;
            scene.add(Shape::Photo(photo), 4)?;
        }
        "line" | "curve" => {
            let points = points(arguments[0], point)?;
            let width = if count > 2 { number(2)? as f32 } else { 1. };
            let color = painted(1, opacity(3)?)?;
            // Nothing to see. Such values are normal at the ends of a loop.
            if points.len() < 2 || width <= 0. || color.alpha == 0. {
                return Ok(answer);
            }
            let size = points.len();
            match name {
                "line" => scene.add(Shape::Line(points, width, color), size)?,
                _ => scene.add(Shape::Curve(points, width, color), size * 3)?,
            }
        }
        "polygon" => {
            let points = points(arguments[0], point)?;
            let color = painted(1, opacity(2)?)?;
            if points.len() > 2 && color.alpha > 0. {
                let size = points.len();
                scene.add(Shape::Fill(points, color), size)?;
            }
        }
        "circle" => {
            let (center, radius) = (point(number(0)?, number(1)?), number(2)? as f32);
            let color = painted(3, opacity(4)?)?;
            if radius > 0. && color.alpha > 0. {
                scene.add(Shape::Circle(center, radius, color), 12)?;
            }
        }
        "rect" => {
            let [x, y, width, height] = [number(0)?, number(1)?, number(2)?, number(3)?];
            let color = painted(4, opacity(5)?)?;
            if width != 0. && height != 0. && color.alpha > 0. {
                let (right, bottom) = (x + width, y + height);
                let corners = [(x, y), (right, y), (right, bottom), (x, bottom)];
                let corners = corners.map(|(x, y)| point(x, y)).to_vec();
                scene.add(Shape::Fill(corners, color), 4)?;
            }
        }
        "random" => {
            let (from, to) = match count {
                0 => (0., 1.),
                1 => (0., number(0)?),
                _ => (number(0)?, number(1)?),
            };
            answer = (from + (to - from) * scene.rng.random::<f64>()).into();
        }
        "noise" => {
            let y = if count > 1 { number(1)? } else { 0. };
            answer = noise(scene.world.seed, number(0)?, y).into();
        }
        "pick" => {
            let list = arguments[0].read_lock::<Array>();
            let Some(list) = list.filter(|list| !list.is_empty()) else {
                return error("needs a list with elements, such as `pick([1, 2, 3])`");
            };
            // The same with 32 and with 64 bits.
            let place = scene.rng.random_range(0..list.len() as u64);
            answer = list[place as usize].clone();
        }
        "mix" => {
            let amount = number(2)?.clamp(0., 1.);
            answer = mix(color(0)?, color(1)?, amount).into();
        }
        "palette" => {
            let colors: Array = palette(color(0)?).into_iter().map(Dynamic::from).collect();
            answer = colors.into();
        }
        "title" => {
            if count > 0 {
                if color(0).is_err() && arguments[0].is_string() && is_place(arguments[0]) {
                    return error(
                        "has only a color. Its place is a line of the recipe, such as `place: top-left`",
                    );
                }
                scene.ink = Some(color(0)?.light());
            }
            let Rect {
                bottom_left,
                width,
                height: lines,
            } = scene.title;
            let sides = [
                ("x", bottom_left.x),
                ("y", height - bottom_left.y - lines),
                ("w", width),
                ("h", lines),
            ];
            let sides = sides.map(|(name, side)| (name.into(), FLOAT::from(side).into()));
            answer = sides.into_iter().collect::<Map>().into();
        }
        "free" => {
            let point = point(number(0)?, number(1)?);
            let near = |line: &Rect| {
                let grown = scene.distance;
                let from = point - line.bottom_left;
                (-grown..=line.width + grown).contains(&from.x)
                    && (-grown..=line.height + grown).contains(&from.y)
            };
            answer = (!scene.lines.iter().any(near)).into();
        }
        _ => unreachable!("there is no call {name}"),
    }
    Ok(answer)
}

impl Scene {
    fn add(&mut self, shape: Shape, points: usize) -> Answer<()> {
        self.points += points;
        if self.shapes.len() >= SHAPES {
            return error(format!(
                "is one too many, a picture can have {SHAPES} shapes"
            ));
        }
        if self.points > POINTS {
            return error(format!(
                "is too much, all shapes together can have {POINTS} points"
            ));
        }
        self.shapes.push(shape);
        Ok(())
    }
}

fn number(value: &Dynamic) -> Answer<f64> {
    let number = match (value.as_float(), value.as_int()) {
        (Ok(number), _) => number,
        (_, Ok(number)) => number as f64,
        _ => return error(format!("needs a number, but this is {}", show(value))),
    };
    if !number.is_finite() {
        return error("has a number that is not finite. Is there a division by 0?");
    }
    if number.abs() > FAR {
        return error(format!("has the number {number}, which is too far away"));
    }
    Ok(number)
}

fn points(value: &Dynamic, point: impl Fn(f64, f64) -> P2) -> Answer<Vec<P2>> {
    const FORM: &str = "needs a list of points, such as `[[0, 0], [200, 90]]`";
    let Some(list) = value.read_lock::<Array>() else {
        return error(format!("{FORM}, but this is {}", show(value)));
    };
    let points = list.iter().map(|value| match value.read_lock::<Array>() {
        Some(pair) if pair.len() == 2 => Ok(point(number(&pair[0])?, number(&pair[1])?)),
        _ => error(format!("{FORM}, but one point is {}", show(value))),
    });
    points.collect()
}

fn color(value: &Dynamic) -> Answer<Color> {
    const FORM: &str = "needs a color, such as \"#4e8098\"";
    let Ok(text) = value.as_immutable_string_ref() else {
        return error(format!("{FORM}, but this is {}", show(value)));
    };
    let digits = text.strip_prefix('#').unwrap_or_default();
    let digits: Option<Vec<u32>> = digits.chars().map(|digit| digit.to_digit(16)).collect();
    let digits = digits.unwrap_or_default();
    let srgb = match digits[..] {
        [red, green, blue] => [red * 17, green * 17, blue * 17],
        [a, b, c, d, e, f] => [a * 16 + b, c * 16 + d, e * 16 + f],
        _ => return error(format!("{FORM}, but this is {}", show(value))),
    };
    Ok(Color {
        srgb: srgb.map(|value| value as u8),
        alpha: 1.,
    })
}

fn is_place(value: &Dynamic) -> bool {
    let text = value.to_string();
    let words = ["top", "left", "right", "bottom", "center", "middle"];
    words.iter().any(|word| text.contains(word))
}

/// Returns a value as a message shows it.
fn show(value: &Dynamic) -> String {
    if value.is_unit() {
        return "nothing".to_string();
    }
    let text = match value.as_immutable_string_ref() {
        Ok(text) => format!("{:?}", text.chars().take(40).collect::<String>()),
        Err(_) if value.is_array() => "a list".to_string(),
        Err(_) => value.to_string(),
    };
    match text.char_indices().nth(60) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}

/// Returns a smooth random value. Whole numbers are not special, unlike in Perlin noise, which is 0 there.
fn noise(seed: u64, x: f64, y: f64) -> f64 {
    let corner = |x: i64, y: i64| {
        // The end of SplitMix64.
        let mut hash = seed
            ^ (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (y as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
        hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        hash ^= hash >> 31;
        (hash >> 32) as f64 / f64::from(u32::MAX) * 2. - 1.
    };
    let (left, top) = (x.floor(), y.floor());
    let soft = |part: f64| part * part * part * (part * (part * 6. - 15.) + 10.);
    let (across, down) = (soft(x - left), soft(y - top));
    let (column, row) = (left as i64, top as i64);
    let between = |a: f64, b: f64, part: f64| a + (b - a) * part;
    let upper = between(corner(column, row), corner(column + 1, row), across);
    let lower = between(corner(column, row + 1), corner(column + 1, row + 1), across);
    between(upper, lower, down)
}

/// A color as its lightness, and two numbers for its hue and strength: Oklab, in which equal steps look equal.
/// The crate `palette` has it too, but its last digits are not the same on all systems.
fn to_oklab(color: Color) -> [f64; 3] {
    let [red, green, blue] = color.srgb.map(|value| {
        let value = f64::from(value) / 255.;
        match value <= 0.040_45 {
            true => value / 12.92,
            false => libm::pow((value + 0.055) / 1.055, 2.4),
        }
    });
    let l = 0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_994_9 * blue;
    let m = 0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue;
    let s = 0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue;
    let [l, m, s] = [l, m, s].map(libm::cbrt);
    [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
}

/// Returns the color as a script writes it. Values that no screen can show are cut.
fn from_oklab([lightness, a, b]: [f64; 3]) -> String {
    let l = lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m = lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s = lightness - 0.089_484_177_5 * a - 1.291_485_548 * b;
    let [l, m, s] = [l, m, s].map(|value| value * value * value);
    let light = [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ];
    let [red, green, blue] = light.map(|value| {
        let value = match value <= 0.003_130_8 {
            true => value * 12.92,
            false => 1.055 * libm::pow(value, 1. / 2.4) - 0.055,
        };
        (value * 255.).round().clamp(0., 255.) as u8
    });
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn mix(from: Color, to: Color, amount: f64) -> String {
    let (from, to) = (to_oklab(from), to_oklab(to));
    from_oklab(std::array::from_fn(|i| {
        from[i] + (to[i] - from[i]) * amount
    }))
}

fn palette(color: Color) -> Vec<String> {
    let [_, a, b] = to_oklab(color);
    let mut colors: Vec<String> = [
        (0.25, 0.5),
        (0.42, 0.85),
        (0.6, 1.),
        (0.78, 0.75),
        (0.94, 0.3),
    ]
    .map(|(lightness, strength)| from_oklab([lightness, a * strength, b * strength]))
    .to_vec();
    // The other side of the color wheel.
    colors.push(from_oklab([0.68, -a, -b]));
    colors
}

/// Returns an error for the author: what is wrong, and where in the code block.
fn explain(error: EvalAltResult, lines_before: usize) -> RecipeError {
    let mut error = error;
    let mut place = error.position();
    // The place in the function, and not the one where it is called.
    while let EvalAltResult::ErrorInFunctionCall(_, _, inner, _) = error {
        error = *inner;
        if !error.position().is_none() {
            place = error.position();
        }
    }
    // It is in the message already, with the line of the script and not of the code block.
    error.set_position(Position::NONE);
    let message = match &error {
        EvalAltResult::ErrorParsing(ParseErrorType::UnknownOperator(operator), _)
            if operator == "?" =>
        {
            "the script has a `?`, write `if a { b } else { c }` in place of `a ? b : c`"
                .to_string()
        }
        EvalAltResult::ErrorParsing(kind, _) => format!("the script has a mistake: {kind}"),
        EvalAltResult::ErrorTooManyOperations(_) => {
            format!(
                "the script has more than {} million steps",
                STEPS / 1_000_000
            )
        }
        EvalAltResult::ErrorDataTooLarge(..) => {
            format!("a list or a text is too large, a list can have {LIST} values")
        }
        EvalAltResult::ErrorStackOverflow(_) => {
            "functions call each other too often, or without an end".to_string()
        }
        EvalAltResult::ErrorTerminated(reason, _) | EvalAltResult::ErrorRuntime(reason, _) => {
            reason.to_string()
        }
        other => other.to_string(),
    };
    let (line, column) = match place {
        Position::NONE => (None, None),
        place => (
            place.line().map(|line| line + lines_before),
            place.position(),
        ),
    };
    RecipeError {
        line,
        column,
        message,
    }
}
