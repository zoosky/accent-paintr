//! Parameters on the command line, and those of a running painting.

pub use accent_paintr_core::parameters::*;

use crate::{
    Options, World, preview,
    watch::{self, State, Watched},
};
use accent_paintr_core::recipe;
use clap::{
    Arg, ArgMatches, Command, CommandFactory, FromArgMatches,
    builder::{PossibleValuesParser, TypedValueParser},
};
use std::{ffi::OsString, panic::catch_unwind, path::Path};

/// Other options have no ids like this one.
fn id(parameter: &Parameter) -> String {
    format!("parameter-{}", parameter.name)
}

fn argument(parameter: Parameter) -> Arg {
    let help = match parameter.kind {
        Kind::Number { min, max, .. } => format!("{} [from {} to {}]", parameter.help, min, max),
        _ => parameter.help.to_string(),
    };
    let argument = Arg::new(id(&parameter))
        .long(parameter.name)
        .help(help.trim().to_string())
        .help_heading("Parameters of this painting")
        .allow_negative_numbers(true);
    let default = parameter.text(&parameter.default);
    let argument = match default.as_str() {
        "" => argument,
        _ => argument.default_value(default),
    };
    match parameter.kind {
        Kind::Number { .. } => argument
            .value_name("NUMBER")
            .value_parser(move |text: &str| parameter.parse(text)),
        Kind::Switch => argument.value_name("VALUE").value_parser(
            PossibleValuesParser::new(["true", "false"])
                .try_map(move |text| parameter.parse(&text)),
        ),
        Kind::Choice(names) => argument.value_name("VALUE").value_parser(
            PossibleValuesParser::new(names).try_map(move |text| parameter.parse(&text)),
        ),
        Kind::Text => argument
            .value_name("TEXT")
            .value_parser(move |text: &str| parameter.parse(text)),
        Kind::Color => argument
            .value_name("COLOR")
            .value_parser(move |text: &str| parameter.parse(text)),
        Kind::Photo => argument
            .value_name("FILE")
            .value_parser(move |text: &str| parameter.parse(text)),
    }
}

fn command<P: Parameters>() -> Command {
    let mut command = Options::command();
    for parameter in P::parameters() {
        let is_taken = command
            .get_arguments()
            .any(|argument| argument.get_long() == Some(parameter.name));
        // clap adds this one later.
        if is_taken || ["help", "version"].contains(&parameter.name) {
            panic!(
                "a parameter cannot have the name {}, because there is an option with this name",
                parameter.name
            );
        }
        command = command.arg(argument(parameter));
    }
    command
}

fn read<P: Parameters>(matches: &ArgMatches) -> Result<(Options, P), clap::Error> {
    let options = Options::from_arg_matches(matches)?;
    let values: Vec<_> = P::parameters()
        .iter()
        .map(|parameter| {
            matches
                .get_one(&id(parameter))
                .unwrap_or(&parameter.default)
                .clone()
        })
        .collect();
    Ok((options, P::from_values(&values)))
}

impl Options {
    /// Reads the options and the parameters of the painting from the command line. Ends the program
    /// if they are wrong, or to show the help.
    pub fn with_parameters<P: Parameters>() -> (Self, P) {
        let read_all = || read::<P>(&command::<P>().try_get_matches()?);
        if State::resume().is_none() {
            return read_all().unwrap_or_else(|e| e.exit());
        }
        // With `--watch`, a mistake in the new code must not end the preview.
        let (options, parameters) = match catch_unwind(read_all) {
            Ok(Ok(all)) => all,
            failed => {
                // Panics are printed already.
                if let Ok(Err(e)) = failed {
                    let _ = e.print();
                }
                preview::tell("the painting cannot start, change the code to go on");
                watch::start_again(&Watched::Code)
            }
        };
        let mut controls = Controls::new(&parameters);
        controls.restore(&State::resume_parameters()[0]);
        (options, P::from_values(&controls.values))
    }
}

/// Returns the recipe with another seed and size.
fn with_world(recipe: &str, world: &World) -> String {
    let mut values = vec![
        ("seed", world.seed.to_string()),
        ("width", world.width.to_string()),
        ("height", world.height.to_string()),
    ];
    let mut text = String::new();
    let mut is_script = false;
    for line in recipe.trim_start_matches('\u{feff}').split_inclusive('\n') {
        is_script |= line.trim_end() == "---";
        let name = line.split(':').next().unwrap_or_default();
        match values.iter().position(|(other, _)| *other == name) {
            Some(i) if !is_script => {
                let (name, value) = values.remove(i);
                text += &format!("{}: {}\n", name, value);
            }
            _ => text += line,
        }
    }
    // Those that the recipe does not have.
    let new = values
        .iter()
        .map(|(name, value)| format!("{}: {}\n", name, value));
    new.chain([text]).collect()
}

/// The parameters of a running painting.
#[derive(Debug, Clone, Default)]
pub(crate) struct Controls {
    pub parameters: Vec<Parameter>,
    pub values: Vec<Value>,
    /// The values from the command line.
    pub start: Vec<Value>,
    /// The text of a recipe file, if the painting comes from one.
    pub file: Option<String>,
}

impl Controls {
    pub fn new<P: Parameters>(parameters: &P) -> Self {
        let values = parameters.values();
        Self {
            parameters: P::parameters(),
            start: values.clone(),
            values,
            file: None,
        }
    }

    pub fn has_changed(&self) -> bool {
        self.values != self.start
    }

    /// Returns the values as people can publish them. The folders of photos stay private.
    fn public_values(&self) -> Vec<Value> {
        let values = self.values.iter().cloned();
        values
            .map(|value| match value {
                Value::Photo(name) => {
                    let file = Path::new(&name).file_name();
                    Value::Photo(file.map_or(name.clone(), |file| file.to_string_lossy().into()))
                }
                value => value,
            })
            .collect()
    }

    /// Returns the options for the command line that set these values.
    pub fn arguments(&self) -> String {
        let values = self.public_values();
        let options = self.parameters.iter().zip(&values);
        let options: Vec<_> = options
            .map(|(parameter, value)| {
                let text = parameter.text(value);
                // Otherwise it looks like an option.
                let is_text = matches!(parameter.kind, Kind::Text | Kind::Photo);
                let space = if is_text && text.starts_with('-') {
                    '='
                } else {
                    ' '
                };
                format!("--{}{}{}", parameter.name, space, quote(&text))
            })
            .collect();
        options.join(" ")
    }

    /// Returns a recipe with these values. The painting has the name of the running program.
    pub fn recipe(&self, world: &World) -> String {
        if let Some(file) = &self.file {
            return with_world(file, world);
        }
        let program = std::env::current_exe().unwrap_or_default();
        let name = program.file_stem().unwrap_or_default().to_string_lossy();
        let name = name.replace('_', "-").to_lowercase();
        recipe::write(&name, world, &self.parameters, &self.public_values())
    }

    /// Returns the values of the command line, and those that were changed with sliders, both for
    /// `restore`.
    pub fn changes(&self) -> [String; 2] {
        let defaults: Vec<_> = self.parameters.iter().map(|p| p.default.clone()).collect();
        [(&self.start, &defaults), (&self.values, &self.start)].map(|(values, before)| {
            let mut text = String::new();
            for ((parameter, value), before) in self.parameters.iter().zip(values).zip(before) {
                if value != before {
                    text += &format!("{}={}\n", parameter.name, parameter.text(value));
                }
            }
            text
        })
    }

    /// Sets the values that the painting before had. The code may have changed, so parameters can be
    /// missing or have other limits.
    pub fn restore(&mut self, changes: &str) {
        for (name, text) in changes.lines().filter_map(|line| line.split_once('=')) {
            let place = self.parameters.iter().position(|p| p.name == name);
            match place.map(|i| (i, self.parameters[i].parse(text))) {
                Some((i, Ok(value))) => self.values[i] = value,
                _ => preview::tell(&format!("--{} {} does not work any more", name, text)),
            }
        }
    }

    /// Returns the arguments of the command line without the parameters.
    pub fn remove_from(&self, arguments: impl Iterator<Item = OsString>) -> Vec<OsString> {
        let mut others = vec![];
        let mut arguments = arguments;
        while let Some(argument) = arguments.next() {
            let text = argument.to_string_lossy();
            let name = text.strip_prefix("--").unwrap_or_default();
            let (name, has_value) = match name.split_once('=') {
                Some((name, _)) => (name, true),
                None => (name, false),
            };
            if !self.parameters.iter().any(|p| p.name == name) {
                others.push(argument);
            } else if !has_value {
                arguments.next();
            }
        }
        others
    }
}

/// Returns a text as a single word for a shell.
fn quote(text: &str) -> String {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "-_./:,+".contains(c);
    match !text.is_empty() && text.chars().all(is_plain) {
        true => text.to_string(),
        false => format!("'{}'", text.replace('\'', r"'\''")),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[derive(Choice, Debug, PartialEq)]
    enum Palette {
        Warm,
        DeepSea,
    }

    #[derive(Parameters, Debug, PartialEq)]
    struct Look {
        /// How many rings there are.
        ///
        /// This part is not in the help.
        #[parameter(default = 12, min = 1, max = 40)]
        ring_count: u32,
        #[parameter(default = 0.3, min = -1., max = 1.)]
        wobble: f32,
        #[parameter(default = true)]
        filled: bool,
        #[parameter(default = Palette::DeepSea)]
        palette: Palette,
    }

    fn parse(arguments: &str) -> Result<(Options, Look), clap::Error> {
        let words = format!("test {}", arguments);
        read(&command::<Look>().try_get_matches_from(words.trim().split(' '))?)
    }

    #[test]
    fn parameters_are_read_from_the_command_line() {
        let (_, look) = parse("").unwrap();
        let expected = Look {
            ring_count: 12,
            wobble: 0.3,
            filled: true,
            palette: Palette::DeepSea,
        };
        assert_eq!(look, expected);

        let (options, look) =
            parse("--seed 4 --ring-count 7 --wobble -0.25 --filled false --palette warm").unwrap();
        assert_eq!(options.world.seed, 4);
        let expected = Look {
            ring_count: 7,
            wobble: -0.25,
            filled: false,
            palette: Palette::Warm,
        };
        assert_eq!(look, expected);
        // The text for the settings gives the same values.
        let text = Controls::new(&look).arguments();
        assert_eq!(parse(&text).unwrap().1, look);

        for (wrong, message) in [
            ("--ring-count 41", "from 1 to 40"),
            ("--ring-count 1.5", "whole number"),
            ("--wobble NaN", "from -1 to 1"),
            ("--palette cold", "deep-sea"),
        ] {
            let error = parse(wrong).unwrap_err().to_string();
            assert!(error.contains(message), "{}", error);
        }
        let help = command::<Look>().render_long_help().to_string();
        assert!(help.contains("How many rings there are. [from 1 to 40]"));
        assert!(!help.contains("not in the help"));
    }

    #[test]
    fn changed_values_are_restored() {
        let (_, look) = parse("--ring-count 9").unwrap();
        let mut controls = Controls::new(&look);
        assert_eq!(controls.changes(), ["ring-count=9\n", ""]);
        controls.values[1] = Value::Number(0.5);
        controls.values[3] = Value::Choice(0);
        let changes = controls.changes();
        assert_eq!(changes, ["ring-count=9\n", "wobble=0.5\npalette=warm\n"]);

        let mut new = Controls::new(&parse("").unwrap().1);
        new.restore(&changes[1]);
        // The code has changed.
        new.restore("wobble=7\nmissing=1\n");
        let expected = "--ring-count 12 --wobble 0.5 --filled true --palette warm";
        assert_eq!(new.arguments(), expected);

        let arguments = "--watch --ring-count 9 --seed 4 --wobble=0.5 -f 3";
        let others = new.remove_from(arguments.split(' ').map(OsString::from));
        assert_eq!(others, ["--watch", "--seed", "4", "-f", "3"]);
    }

    #[derive(Parameters, Debug)]
    struct Cover {
        #[parameter(default = "The quiet hours")]
        title: String,
        #[parameter(default = crate::prelude::hex(0xff7a3d))]
        color: crate::prelude::LinSrgb,
        /// Behind the title
        photo: Photo,
    }

    fn cover(arguments: &[&str]) -> Controls {
        let arguments = [&["test"], arguments].concat();
        let matches = command::<Cover>().try_get_matches_from(arguments).unwrap();
        Controls::new(&read::<Cover>(&matches).unwrap().1)
    }

    #[test]
    fn recipe_files_are_copied_with_their_script() {
        let controls = Controls {
            file: Some("title: Wind\nseed: 4\n---\nlet seed = 1;\nseed: 1\n".to_string()),
            ..Controls::default()
        };
        assert_eq!(
            controls.recipe(&World::new(1200., 630., 42)),
            "width: 1200\nheight: 630\ntitle: Wind\nseed: 42\n---\nlet seed = 1;\nseed: 1\n"
        );
    }

    #[test]
    fn texts_colors_and_photos_are_read_and_written() {
        let controls = cover(&[]);
        let text = "--title 'The quiet hours' --color '#ff7a3d' --photo ''";
        assert_eq!(controls.arguments(), text);
        assert_eq!(
            cover(&["--title", "The quiet hours", "--photo", ""]).arguments(),
            text
        );

        let title = "- it's \"5 $HOME\"";
        let title_option = format!("--title={}", title);
        let photo = "/home/somebody/storm at sea.jpg";
        let controls = cover(&[&title_option, "--color", "08f", "--photo", photo]);
        // The folder is private, because people publish this.
        let text = "--title='- it'\\''s \"5 $HOME\"' --color '#0088ff' --photo 'storm at sea.jpg'";
        assert_eq!(controls.arguments(), text);
        let recipe = controls.recipe(&World::new(1200., 630., 42));
        let end = "seed: 42\nwidth: 1200\nheight: 630\ntitle: \"- it's \\\"5 $HOME\\\"\"\n\
                   color: \"#0088ff\"\nphoto: storm at sea.jpg\n";
        assert!(recipe.starts_with("style: "));
        assert!(recipe.ends_with(end), "{}", recipe);

        // Another program goes on with the whole path.
        let mut new = cover(&[]);
        new.restore(&controls.changes()[0]);
        assert_eq!(new.values, controls.values);
        if cfg!(unix) {
            let script = format!("printf '%s|' {}", text);
            let shell = std::process::Command::new("sh")
                .args(["-c", &script])
                .output();
            let words = format!(
                "--title={}|--color|#0088ff|--photo|storm at sea.jpg|",
                title
            );
            assert_eq!(String::from_utf8(shell.unwrap().stdout).unwrap(), words);
        }
        // zsh would replace this with the path of the program.
        assert_eq!(quote("=ls"), "'=ls'");
        for wrong in ["--color=red", "--title=a\nb"] {
            assert!(
                command::<Cover>()
                    .try_get_matches_from(["test", wrong])
                    .is_err()
            );
        }
    }

    #[derive(Parameters)]
    struct Limits {
        #[parameter(default = std::f32::consts::TAU, min = 0., max = std::f32::consts::TAU)]
        angle: f32,
        #[parameter(default = 1, min = 0, max = 4294967295)]
        large: u32,
        /// There is an option with this name in the code, but not on the command line.
        #[parameter(default = 5, min = 1, max = 60)]
        framerate: u32,
    }

    #[test]
    fn limits_are_in_their_range() {
        let read = |text: &str| {
            let words = format!("test {}", text);
            let words = words.trim().split(' ');
            let matches = command::<Limits>().try_get_matches_from(words).unwrap();
            read::<Limits>(&matches).unwrap()
        };
        let (_, limits) = read("");
        assert_eq!(limits.angle, std::f32::consts::TAU);
        let text = Controls::new(&limits).arguments();
        assert_eq!(text, "--angle 6.2831855 --large 1 --framerate 5");
        let (options, limits) = read("--angle 6.2831855 --large 4294967295 --framerate 7");
        assert_eq!((limits.large, limits.framerate), (u32::MAX, 7));
        assert_eq!(limits.angle, std::f32::consts::TAU);
        assert_eq!(options.world.framerate, 24);
    }
}
