//! Recipes: a few lines of text that name a painting and its values.
//!
//! ```yaml
//! style: rings
//! title: The quiet hours before a storm
//! seed: 42
//! color: "#ff7a3d"
//! ```
//!
//! This is a small part of YAML. Everything that would mean something else there is an error.
//!
//! With the feature `scripts`, a recipe can have a script after the line `---` in place of a style, see
//! the module `script`.

use crate::{
    Canvas, Context, Image, Limits, Picture, World,
    parameters::{Kind, Parameter, Parameters, Value},
};
use rand_chacha::ChaCha20Rng;
use std::{collections::HashMap, fmt};

/// Names that belong to the recipe. The last one is for later.
const RESERVED: [&str; 7] = [
    "style", "preset", "seed", "width", "height", "version", "script",
];

/// The frame that a recipe shows. The desktop tool saves the same one if nothing else is set.
const FRAME: usize = 1;

/// A mistake in a recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeError {
    /// The line, starting with 1, if the mistake is in one.
    pub line: Option<usize>,
    /// The character in the line, starting with 1, if the mistake is in a script.
    pub column: Option<usize>,
    pub message: String,
}

impl fmt::Display for RecipeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (self.line, self.column) {
            (Some(line), Some(column)) => {
                write!(f, "line {}, character {}: {}", line, column, self.message)
            }
            (Some(line), None) => write!(f, "line {}: {}", line, self.message),
            (None, _) => self.message.fmt(f),
        }
    }
}

impl std::error::Error for RecipeError {}

struct Line {
    number: usize,
    name: String,
    text: String,
}

impl Line {
    fn error(&self, message: impl Into<String>) -> RecipeError {
        RecipeError {
            line: Some(self.number),
            column: None,
            message: message.into(),
        }
    }

    /// Says that the value is wrong, and what is possible.
    fn wrong_value(&self, possible: &str) -> RecipeError {
        let mut text: String = self.text.chars().take(40).collect();
        if text.len() < self.text.len() {
            text += "…";
        }
        self.error(format!("{} cannot be {:?}: {}", self.name, text, possible))
    }
}

fn read(recipe: &str) -> Result<Vec<Line>, RecipeError> {
    let recipe = recipe.strip_prefix('\u{feff}').unwrap_or(recipe);
    let mut lines: Vec<Line> = vec![];
    let mut names = HashMap::new();
    for (i, line) in recipe.lines().enumerate() {
        let error = |message: String| RecipeError {
            line: Some(i + 1),
            column: None,
            message,
        };
        let content = line.trim_matches([' ', '\t']);
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        if line.starts_with([' ', '\t']) {
            return Err(error("a line cannot start with a space".to_string()));
        }
        let name = content.split(':').next().unwrap_or_default();
        let is_name = |name: &str| {
            let is_valid = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            name.starts_with(|c: char| c.is_ascii_lowercase()) && name.chars().all(is_valid)
        };
        let Some(rest) = content[name.len()..]
            .strip_prefix(':')
            .filter(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
            .filter(|_| is_name(name))
        else {
            return Err(error(
                "a line needs a name in lowercase letters, a colon, a space and a value, such as \
                 `seed: 42`"
                    .to_string(),
            ));
        };
        if let Some(first) = names.insert(name, i + 1) {
            return Err(error(format!("line {} has {} already", first, name)));
        }
        lines.push(Line {
            number: i + 1,
            name: name.to_string(),
            text: read_value(rest.trim_matches([' ', '\t']))
                .map_err(|e| error(format!("{} {}", name, e)))?,
        });
    }
    Ok(lines)
}

/// Reads a value with or without quotes. The error goes on after the name.
fn read_value(text: &str) -> Result<String, String> {
    if text.contains(char::is_control) {
        return Err("cannot have control characters".to_string());
    }
    let (value, rest) = match text.chars().next() {
        Some('"') => read_double_quoted(&text[1..])?,
        Some('\'') => read_single_quoted(&text[1..])?,
        _ => return read_plain(text),
    };
    let comment = rest.trim_start_matches(' ');
    if comment.is_empty() || (comment.starts_with('#') && comment.len() < rest.len()) {
        return Ok(value);
    }
    Err("has something after the quotes".to_string())
}

const NO_END: &str = "starts with a quote, but does not end with one";

fn read_double_quoted(text: &str) -> Result<(String, &str), String> {
    let mut value = String::new();
    let mut characters = text.char_indices();
    while let Some((i, character)) = characters.next() {
        match character {
            '"' => return Ok((value, &text[i + 1..])),
            '\\' => match characters.next() {
                Some((_, escaped @ ('"' | '\\'))) => value.push(escaped),
                _ => return Err(r#"can only have \" and \\ after a backslash"#.to_string()),
            },
            _ => value.push(character),
        }
    }
    Err(NO_END.to_string())
}

fn read_single_quoted(text: &str) -> Result<(String, &str), String> {
    let mut value = String::new();
    let mut rest = text;
    while let Some(end) = rest.find('\'') {
        value += &rest[..end];
        rest = &rest[end + 1..];
        // Two of them are one in the text.
        match rest.strip_prefix('\'') {
            Some(more) => {
                value.push('\'');
                rest = more;
            }
            None => return Ok((value, rest)),
        }
    }
    Err(NO_END.to_string())
}

fn read_plain(text: &str) -> Result<String, String> {
    // This would be a comment, but it is nearly always a color.
    if text.starts_with('#') {
        return Err(format!("needs quotes: {}", quote(text)));
    }
    let end = text.find(" #").or(text.find("\t#")).unwrap_or(text.len());
    let text = text[..end].trim_end_matches([' ', '\t']);
    let mut characters = text.chars();
    let is_special = match characters.next() {
        Some('-' | '?' | ':') => matches!(characters.next(), None | Some(' ')),
        Some(first) => "!&*%@`|>{}[],\"'".contains(first),
        None => false,
    };
    if is_special || text.contains(": ") || text.contains(":\t") || text.ends_with(':') {
        return Err(format!("needs quotes: {}", quote(text)));
    }
    Ok(text.to_string())
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', r"\\").replace('"', "\\\""))
}

/// Returns a text as it can be written in a recipe.
fn write_value(text: &str) -> String {
    // Other programs would read these as something else than a text.
    let words = [
        "true", "false", "null", "yes", "no", "on", "off", "y", "n", "nan",
    ];
    let is_word = words.contains(&text.to_lowercase().as_str());
    let is_plain = text.starts_with(char::is_alphabetic) && !is_word;
    match read_plain(text) {
        Ok(same) if same == text && is_plain => same,
        _ => quote(text),
    }
}

/// Returns the recipe that paints these values.
#[doc(hidden)]
pub fn write(style: &str, world: &World, parameters: &[Parameter], values: &[Value]) -> String {
    let mut recipe = format!(
        "style: {}\nseed: {}\nwidth: {}\nheight: {}\n",
        write_value(style),
        world.seed,
        world.width,
        world.height
    );
    for (parameter, value) in parameters.iter().zip(values) {
        let text = parameter.text(value);
        // Nothing to say, such as a photo that is not there.
        if text.is_empty() && parameter.text(&parameter.default).is_empty() {
            continue;
        }
        let text = match parameter.kind {
            Kind::Number { .. } | Kind::Switch | Kind::Choice(_) => text,
            Kind::Text | Kind::Color | Kind::Photo => write_value(&text),
        };
        recipe += &format!("{}: {}\n", parameter.name, text);
    }
    recipe
}

/// Returns the seed of a painting that has a title but no seed. It never changes, or else pictures in
/// old articles would.
fn seed_from(title: &str) -> u64 {
    // FNV-1a.
    let hash = title.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    // Half the possible length keeps the number easy to write down.
    (hash >> 32) ^ (hash & 0xffff_ffff)
}

/// What the program decides that paints a recipe.
pub struct RecipeOptions<'a> {
    /// The width and height for recipes that do not set them.
    pub size: (f32, f32),
    /// The pixels for each unit of the width and height.
    pub scale: f32,
    /// The size, the scale and the seed, if they do not come from the recipe and the fields above. A
    /// preview uses it to show other seeds.
    pub world: Option<World>,
    pub limits: Limits,
    /// Returns the photo with the name in the recipe, for example from `Image::load` or
    /// `Image::linked`. Recipes can come from other people, so check the name, and the size of the
    /// file, before you load it.
    pub photos: &'a dyn Fn(&str) -> crate::Result<Image>,
}

impl Default for RecipeOptions<'_> {
    /// Returns options for a picture with 1200 by 630 pixels and without photos.
    fn default() -> Self {
        Self {
            size: (1200., 630.),
            scale: 1.,
            world: None,
            limits: Limits::default(),
            photos: &|_| anyhow::bail!("photos are not possible here"),
        }
    }
}

/// Only the painting for scripts gets a text, which is the whole recipe.
type PaintFn = dyn Fn(
    &str,
    World,
    &[Value],
    &Limits,
    &dyn Fn(&str) -> crate::Result<Image>,
) -> crate::Result<Picture>;

struct Painting {
    name: String,
    parameters: Vec<Parameter>,
    /// Their names, and the places of parameters with their values.
    presets: Vec<(String, Vec<(usize, Value)>)>,
    paint: Box<PaintFn>,
}

/// A recipe with values that are possible.
struct Prepared<'a> {
    painting: &'a Painting,
    world: World,
    values: Vec<Value>,
    lines: Vec<Line>,
}

/// The paintings that a recipe can name.
#[derive(Default)]
pub struct Paintings {
    paintings: Vec<Painting>,
    /// Paints recipes that have a script.
    #[cfg(feature = "scripts")]
    scripts: Option<Painting>,
}

impl Paintings {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a painting with its name, in lowercase letters. The function is the one for `run_fn_with`
    /// in the desktop tool, but without the graphics card.
    ///
    /// Panics if the name is taken, or if a parameter has a name that every recipe has, such as
    /// `seed`.
    pub fn add<P, F>(
        mut self,
        name: &str,
        setup: impl Fn(World, P, &mut ChaCha20Rng) -> crate::Result<F> + 'static,
    ) -> Self
    where
        P: Parameters,
        F: FnMut(Context, &mut Canvas),
    {
        let parameters = P::parameters();
        assert!(
            self.paintings.iter().all(|painting| painting.name != name),
            "there are two paintings with the name {}",
            name
        );
        for parameter in &parameters {
            assert!(
                !RESERVED.contains(&parameter.name),
                "the painting {} cannot have the parameter {}, because every recipe has it",
                name,
                parameter.name
            );
        }
        self.paintings.push(Painting {
            name: name.to_string(),
            parameters,
            presets: vec![],
            paint: Box::new(move |_, world, values, limits, photos| {
                let mut values = P::from_values(values);
                for photo in values.photos() {
                    photo.load(photos)?;
                }
                Picture::paint_within(limits, world, FRAME, |world, rng| setup(world, values, rng))
            }),
        });
        self
    }

    /// Permits recipes with a script in place of a style. The texts have these fonts.
    #[cfg(feature = "scripts")]
    pub fn with_scripts(mut self, fonts: impl Into<crate::styles::Fonts>) -> Self {
        let fonts = fonts.into();
        self.scripts = Some(Painting {
            name: "script".to_string(),
            parameters: crate::styles::Scripted::parameters(),
            presets: vec![],
            paint: Box::new(move |recipe, world, values, limits, photos| {
                let mut look = crate::styles::Scripted::from_values(values);
                for photo in look.photos() {
                    photo.load(photos)?;
                }
                let (_, script) = crate::script::split(recipe);
                let script = script.expect("only recipes with a script come here");
                Picture::paint_within(limits, world, FRAME, |world, rng| {
                    crate::styles::scripted(&fonts, world, look, script, limits, rng)
                })
            }),
        });
        self
    }

    /// Adds a preset to a painting: a name for some of its values, as lines of a recipe. A recipe uses it
    /// with `preset: name`, and its own lines are stronger.
    ///
    /// Panics if there is no such painting, if it has this preset already, or if a value is wrong.
    pub fn preset(mut self, painting: &str, name: &str, values: &str) -> Self {
        let found = self.paintings.iter_mut().find(|p| p.name == painting);
        let Some(painting) = found else {
            panic!("there is no painting with the name {}", painting);
        };
        let problem = |e: &dyn fmt::Display| -> ! {
            panic!("the preset {} of {} is wrong: {}", name, painting.name, e)
        };
        if painting.presets.iter().any(|(other, _)| other == name) {
            problem(&"there are two with this name");
        }
        let lines = read(values).unwrap_or_else(|e| problem(&e));
        let values = lines.iter().map(|line| {
            let place = painting.parameters.iter().position(|p| p.name == line.name);
            let place = place.unwrap_or_else(|| problem(&format!("there is no {}", line.name)));
            let value = painting.parameters[place].parse(&line.text);
            (
                place,
                value.unwrap_or_else(|e| problem(&line.wrong_value(&e))),
            )
        });
        let values = values.collect();
        painting.presets.push((name.to_string(), values));
        self
    }

    /// Paints a recipe. A mistake in it is a [`RecipeError`] with its line.
    ///
    /// Without a seed, the seed comes from the title, so each title has its own picture. If somebody
    /// changes the title, the whole picture changes. `Picture::world` tells the seed, for people who
    /// want to keep it.
    pub fn paint(&self, recipe: &str, options: &RecipeOptions) -> crate::Result<Picture> {
        let Prepared {
            painting,
            world,
            values,
            lines,
        } = self.prepare(recipe, options)?;
        let is_photo = |name: &str| {
            let mut parameters = painting.parameters.iter();
            parameters.any(|p| p.name == name && p.kind == Kind::Photo)
        };
        (painting.paint)(recipe, world, &values, &options.limits, &|name| {
            (options.photos)(name).map_err(|e| {
                let line = lines
                    .iter()
                    .find(|line| line.text == name && is_photo(&line.name));
                RecipeError {
                    line: line.map(|line| line.number),
                    column: None,
                    message: format!("could not use the photo {:?}: {:#}", name, e),
                }
                .into()
            })
        })
    }

    /// Returns the size and the seed of the picture without painting it. Use it to select photos of the
    /// right size.
    pub fn world(&self, recipe: &str, options: &RecipeOptions) -> crate::Result<World> {
        Ok(self.prepare(recipe, options)?.world)
    }

    fn prepare(&self, recipe: &str, options: &RecipeOptions) -> crate::Result<Prepared<'_>> {
        #[cfg(feature = "scripts")]
        if let (above, Some(_)) = crate::script::split(recipe)
            && let Some(scripts) = &self.scripts
        {
            let lines = read(above)?;
            if let Some(line) = lines
                .iter()
                .find(|l| ["style", "preset"].contains(&&*l.name))
            {
                let message = format!(
                    "a recipe with a script has no {}, delete this line",
                    line.name
                );
                return Err(line.error(message).into());
            }
            return Ok(Self::prepare_with(scripts, lines, options)?);
        }
        let lines = read(recipe)?;
        let line = |name: &str| lines.iter().find(|line| line.name == name);
        let names: Vec<_> = self.paintings.iter().map(|p| p.name.as_str()).collect();
        let names = names.join(", ");
        let Some(style) = line("style") else {
            let message = format!("a recipe needs a line with its style, one of {}", names);
            return Err(RecipeError {
                line: None,
                column: None,
                message,
            }
            .into());
        };
        let painting = self
            .paintings
            .iter()
            .find(|painting| painting.name == style.text)
            .ok_or_else(|| style.wrong_value(&format!("it has to be one of {}", names)))?;
        Ok(Self::prepare_with(painting, lines, options)?)
    }

    fn prepare_with<'a>(
        painting: &'a Painting,
        lines: Vec<Line>,
        options: &RecipeOptions,
    ) -> Result<Prepared<'a>, RecipeError> {
        let line = |name: &str| lines.iter().find(|line| line.name == name);
        let mut world = World {
            scale: options.scale,
            ..World::new(options.size.0, options.size.1, 0)
        };
        let mut values: Vec<_> = painting
            .parameters
            .iter()
            .map(|parameter| parameter.default.clone())
            .collect();
        if let Some(line) = line("preset") {
            let preset = painting.presets.iter().find(|(name, _)| *name == line.text);
            let Some((_, preset)) = preset else {
                let names: Vec<_> = painting.presets.iter().map(|(n, _)| n.as_str()).collect();
                let possible = match names[..] {
                    [] => format!("the style {} has no presets", painting.name),
                    _ => format!("it has to be one of {}", names.join(", ")),
                };
                return Err(line.wrong_value(&possible));
            };
            for (place, value) in preset {
                values[*place] = value.clone();
            }
        }
        for line in &lines {
            match line.name.as_str() {
                "style" | "preset" => {}
                "seed" => {
                    world.seed = line.text.parse().map_err(|_| {
                        line.wrong_value("it has to be a whole number from 0 to 2^64 - 1")
                    })?;
                }
                "width" => world.width = read_length(line)?,
                "height" => world.height = read_length(line)?,
                #[cfg(feature = "scripts")]
                "version" if painting.name == "script" => {
                    if line.text != crate::script::VERSION {
                        let possible = format!("this program knows {}", crate::script::VERSION);
                        return Err(line.wrong_value(&possible));
                    }
                }
                name => {
                    let place = painting.parameters.iter().position(|p| p.name == name);
                    let Some(place) = place else {
                        let possible = painting.parameters.iter().map(|p| p.name);
                        let possible: Vec<_> =
                            possible.chain(["seed", "width", "height"]).collect();
                        let what = match painting.name.as_str() {
                            "script" => "a recipe with a script".to_string(),
                            style => format!("the style {}", style),
                        };
                        let message = format!(
                            "{} has no {}, but it has {}",
                            what,
                            name,
                            possible.join(", ")
                        );
                        return Err(line.error(message));
                    };
                    values[place] = painting.parameters[place]
                        .parse(&line.text)
                        .map_err(|e| line.wrong_value(&e))?;
                }
            }
        }
        if line("seed").is_none() {
            let titles = painting.parameters.iter().zip(&values);
            let title = titles.into_iter().find_map(|(p, value)| match value {
                Value::Text(title) if p.name == "title" => Some(title.as_str()),
                _ => None,
            });
            world.seed = title.filter(|t| !t.is_empty()).map_or(0, seed_from);
        }
        Ok(Prepared {
            painting,
            world: options.world.unwrap_or(world),
            values,
            lines,
        })
    }
}

fn read_length(line: &Line) -> Result<f32, RecipeError> {
    let length = line.text.parse().ok();
    length
        .filter(|length: &f32| length.is_finite() && *length > 0.)
        .ok_or_else(|| line.wrong_value("it has to be a number above 0"))
}

#[cfg(test)]
mod test {
    use super::*;

    fn value(text: &str) -> Result<String, String> {
        read(&format!("name: {}", text))
            .map(|lines| lines[0].text.clone())
            .map_err(|e| e.to_string())
    }

    #[derive(Parameters, Clone)]
    struct Tide {
        #[parameter(default = 5, min = 1, max = 9)]
        waves: u32,
        #[parameter(default = 1, min = 1, max = 9)]
        boats: u32,
    }

    fn tides() -> Paintings {
        let tide = |_: World, look: Tide, _: &mut ChaCha20Rng| {
            Ok(move |_: Context, canvas: &mut Canvas| {
                canvas.set_description(format!("{} {}", look.waves, look.boats));
            })
        };
        Paintings::new().add("tide", tide)
    }

    #[test]
    fn lines_are_stronger_than_presets() {
        let paintings = tides().preset("tide", "high", "waves: 9\nboats: 3");
        let paint = |recipe: &str| {
            let picture = paintings.paint(recipe, &RecipeOptions::default());
            picture.map(|picture| picture.description().unwrap().to_string())
        };
        assert_eq!(paint("style: tide").unwrap(), "5 1");
        assert_eq!(paint("style: tide\npreset: high").unwrap(), "9 3");
        assert_eq!(paint("waves: 2\npreset: high\nstyle: tide").unwrap(), "2 3");
        let error = paint("style: tide\npreset: low").unwrap_err().to_string();
        assert_eq!(
            error,
            "line 2: preset cannot be \"low\": it has to be one of high"
        );
    }

    #[test]
    #[should_panic(expected = "the preset high of tide is wrong")]
    fn presets_have_valid_values() {
        tides().preset("tide", "high", "waves: 10");
    }

    #[test]
    fn values_mean_the_same_as_in_yaml() {
        for (text, expected) in [
            ("plain words  ", "plain words"),
            ("4 # a comment", "4"),
            ("C# is a language", "C# is a language"),
            ("ends at 10:30", "ends at 10:30"),
            ("-5", "-5"),
            ("?why", "?why"),
            ("it's \"fine\"", "it's \"fine\""),
            ("\"a: b # c\" # d", "a: b # c"),
            (r#""a \"b\" \\ c""#, r#"a "b" \ c"#),
            (r"'it''s \n'", r"it's \n"),
            ("''", ""),
            ("", ""),
        ] {
            assert_eq!(value(text).as_deref(), Ok(expected), "{}", text);
        }
        for (wrong, message) in [
            ("#ff7a3d", "needs quotes: \"#ff7a3d\""),
            ("Wind: a story", "needs quotes: \"Wind: a story\""),
            ("Why:", "needs quotes"),
            ("- a", "needs quotes"),
            ("-", "needs quotes"),
            ("[a, b]", "needs quotes"),
            ("*star*", "needs quotes"),
            ("@home", "needs quotes"),
            ("| ", "needs quotes"),
            ("\"open", "does not end with one"),
            ("'open''", "does not end with one"),
            ("\"a\" b", "after the quotes"),
            ("\"a\"#b", "after the quotes"),
            (r#""a\n""#, "after a backslash"),
            ("a\u{7}", "control characters"),
        ] {
            let error = value(wrong).unwrap_err();
            assert!(error.starts_with("line 1: name "), "{}", error);
            assert!(error.contains(message), "{}", error);
        }
    }

    #[test]
    fn lines_have_a_name() {
        let names = |text: &str| -> Result<Vec<_>, (Option<usize>, String)> {
            let lines = read(text).map_err(|e| (e.line, e.message))?;
            Ok(lines
                .into_iter()
                .map(|line| (line.number, line.name))
                .collect())
        };
        let recipe = "\u{feff}# first\r\nstyle: a\r\n\r\n  # more\ntop-2:\n";
        let expected = [(2, "style".to_string()), (5, "top-2".to_string())];
        assert_eq!(names(recipe).unwrap(), expected);
        for wrong in [
            "a", "a:b", "A: b", "a b: c", ": b", "- a: b", "---", " a: b", "\"a\": b",
        ] {
            let error = names(&format!("\n{}\n", wrong)).unwrap_err();
            assert_eq!(error.0, Some(2), "{}", wrong);
        }
        let error = names("a: 1\nb: 2\na: 3").unwrap_err();
        assert_eq!(error, (Some(3), "line 1 has a already".to_string()));
    }

    #[test]
    fn written_values_are_read_again() {
        for text in [
            "The quiet hours",
            "",
            " ",
            "a ",
            "#ff7a3d",
            "true",
            "No",
            "2026",
            "007",
            "~",
            "a: b",
            "a #b",
            "\"",
            "\\",
            "it's",
            "- x",
            "漢字",
            "é",
            "…",
            "10:30",
            "a\u{a0}",
        ] {
            let written = write_value(text);
            assert_eq!(value(&written).as_deref(), Ok(text), "{}", written);
        }
        assert_eq!(write_value("The quiet hours"), "The quiet hours");
        assert_eq!(write_value("2026"), "\"2026\"");
    }

    /// If this fails, pictures in old articles change.
    #[test]
    fn seeds_from_titles_stay_the_same() {
        assert_eq!(seed_from("a"), 0xaf63_dc4c ^ 0x8601_ec8c);
        assert_ne!(seed_from("The quiet hours"), seed_from("The quiet hour"));
    }
}
