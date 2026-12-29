//! Values of a painting that a person can change with sliders and on the command line.

pub use accent_paintr_derive::{Choice, Parameters};

use crate::{
    Options, preview,
    watch::{self, State},
};
use clap::{
    Arg, ArgMatches, Command, CommandFactory, FromArgMatches,
    builder::{PossibleValuesParser, TypedValueParser},
};
use std::{ffi::OsString, panic::catch_unwind};

/// The values of a painting that can be changed. Derive it for a struct with [`Parameters`], and use
/// it with `run_fn_with`.
///
/// Fields can be numbers, `bool`, or an enum that derives [`Choice`].
pub trait Parameters: Sized {
    #[doc(hidden)]
    fn parameters() -> Vec<Parameter>;
    #[doc(hidden)]
    fn values(&self) -> Vec<Value>;
    #[doc(hidden)]
    fn from_values(values: &[Value]) -> Self;
}

/// A type that a parameter can have.
#[doc(hidden)]
pub trait ParameterType {
    fn kind(range: Option<(f64, f64)>) -> Kind;
    fn to_value(&self) -> Value;
    fn from_value(value: &Value) -> Self;
}

#[doc(hidden)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Switch(bool),
    /// The place in the list of choices.
    Choice(usize),
}

#[doc(hidden)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Kind {
    Number { min: f64, max: f64, digits: Digits },
    Switch,
    Choice(&'static [&'static str]),
}

/// How precise a number is.
#[doc(hidden)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Digits {
    None,
    Single,
    Double,
}

#[doc(hidden)]
#[derive(Debug, Copy, Clone)]
pub struct Parameter {
    /// As on the command line, such as `ring-count`.
    pub name: &'static str,
    pub help: &'static str,
    pub kind: Kind,
    pub default: Value,
}

impl Parameter {
    pub fn new<T: ParameterType>(
        name: &'static str,
        help: &'static str,
        range: Option<(T, T)>,
        default: T,
    ) -> Self {
        // The limits are rounded like all values, or else they could be outside of the range.
        let range = range.and_then(|(min, max)| match (min.to_value(), max.to_value()) {
            (Value::Number(min), Value::Number(max)) => Some((min, max)),
            _ => None,
        });
        let parameter = Self {
            name,
            help,
            kind: T::kind(range),
            default: default.to_value(),
        };
        if let Err(e) = parameter.parse(&parameter.text(parameter.default)) {
            panic!("the default of the parameter {} is wrong: {}", name, e);
        }
        if let Kind::Number { min, max, digits } = parameter.kind
            && digits == Digits::None
            && min.abs().max(max.abs()) > 9_007_199_254_740_992.
        {
            panic!("the parameter {} can have whole numbers up to 2^53", name);
        }
        parameter
    }

    /// Returns a value as it is written on the command line.
    pub fn text(&self, value: Value) -> String {
        match (value, self.kind) {
            (Value::Number(number), Kind::Number { digits, .. }) => match digits {
                Digits::None => format!("{:.0}", number),
                Digits::Single => (number as f32).to_string(),
                Digits::Double => number.to_string(),
            },
            (Value::Number(number), _) => number.to_string(),
            (Value::Switch(is_on), _) => is_on.to_string(),
            (Value::Choice(place), Kind::Choice(names)) => names[place].to_string(),
            (Value::Choice(place), _) => place.to_string(),
        }
    }

    fn parse(&self, text: &str) -> Result<Value, String> {
        match self.kind {
            Kind::Number { min, max, digits } => {
                let number = match digits {
                    Digits::Single => text.parse::<f32>().map(|number| number.to_value()),
                    _ => text.parse().map(Value::Number),
                };
                let Ok(Value::Number(number)) = number else {
                    return Err("it is not a number".to_string());
                };
                if digits == Digits::None && number.fract() != 0. {
                    return Err("it has to be a whole number".to_string());
                }
                if !(min..=max).contains(&number) {
                    return Err(format!("it has to be from {} to {}", min, max));
                }
                Ok(Value::Number(number))
            }
            Kind::Switch => match text {
                "true" => Ok(Value::Switch(true)),
                "false" => Ok(Value::Switch(false)),
                _ => Err("it has to be true or false".to_string()),
            },
            Kind::Choice(names) => names
                .iter()
                .position(|name| *name == text)
                .map(Value::Choice)
                .ok_or_else(|| format!("it has to be one of {}", names.join(", "))),
        }
    }

    /// Returns a value from a slider with the digits that the painting gets.
    pub fn round(&self, value: Value) -> Value {
        self.parse(&self.text(value)).unwrap_or(value)
    }

    /// Other options have no ids like this one.
    fn id(&self) -> String {
        format!("parameter-{}", self.name)
    }

    fn argument(&self) -> Arg {
        let help = match self.kind {
            Kind::Number { min, max, .. } => format!("{} [from {} to {}]", self.help, min, max),
            _ => self.help.to_string(),
        };
        let argument = Arg::new(self.id())
            .long(self.name)
            .help(help.trim().to_string())
            .help_heading("Parameters of this painting")
            .allow_negative_numbers(true)
            .default_value(self.text(self.default));
        let parameter = *self;
        match self.kind {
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
        }
    }
}

macro_rules! numbers {
    ($digits:expr, $($number:ty),*) => {$(
        impl ParameterType for $number {
            fn kind(range: Option<(f64, f64)>) -> Kind {
                let (min, max) = range.expect("a parameter with a number needs min and max");
                Kind::Number { min, max, digits: $digits }
            }

            fn to_value(&self) -> Value {
                // 0.3 as `f32` is 0.30000001192 as `f64`, but the text is always short.
                Value::Number(self.to_string().parse().unwrap_or(f64::NAN))
            }

            fn from_value(value: &Value) -> Self {
                match value {
                    Value::Number(number) => *number as $number,
                    _ => Default::default(),
                }
            }
        }
    )*};
}

numbers!(
    Digits::None,
    u8,
    u16,
    u32,
    u64,
    usize,
    i8,
    i16,
    i32,
    i64,
    isize
);
numbers!(Digits::Single, f32);
numbers!(Digits::Double, f64);

impl ParameterType for bool {
    fn kind(_: Option<(f64, f64)>) -> Kind {
        Kind::Switch
    }

    fn to_value(&self) -> Value {
        Value::Switch(*self)
    }

    fn from_value(value: &Value) -> Self {
        *value == Value::Switch(true)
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
        command = command.arg(parameter.argument());
    }
    command
}

fn read<P: Parameters>(matches: &ArgMatches) -> Result<(Options, P), clap::Error> {
    let options = Options::from_arg_matches(matches)?;
    let values: Vec<_> = P::parameters()
        .iter()
        .map(|parameter| {
            *matches
                .get_one(&parameter.id())
                .unwrap_or(&parameter.default)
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
                watch::start_again()
            }
        };
        let mut controls = Controls::new(&parameters);
        controls.restore(&State::resume_parameters()[0]);
        (options, P::from_values(&controls.values))
    }
}

/// The parameters of a running painting.
#[derive(Debug, Clone, Default)]
pub(crate) struct Controls {
    pub parameters: Vec<Parameter>,
    pub values: Vec<Value>,
    /// The values from the command line.
    pub start: Vec<Value>,
}

impl Controls {
    pub fn new<P: Parameters>(parameters: &P) -> Self {
        let values = parameters.values();
        Self {
            parameters: P::parameters(),
            start: values.clone(),
            values,
        }
    }

    pub fn has_changed(&self) -> bool {
        self.values != self.start
    }

    /// Returns the options for the command line that set these values.
    pub fn arguments(&self) -> String {
        let options = self.parameters.iter().zip(&self.values);
        let options: Vec<_> = options
            .map(|(parameter, value)| format!("--{} {}", parameter.name, parameter.text(*value)))
            .collect();
        options.join(" ")
    }

    /// Returns the values of the command line, and those that were changed with sliders, both for
    /// `restore`.
    pub fn changes(&self) -> [String; 2] {
        let defaults: Vec<_> = self.parameters.iter().map(|p| p.default).collect();
        [(&self.start, &defaults), (&self.values, &self.start)].map(|(values, before)| {
            let mut text = String::new();
            for ((parameter, value), before) in self.parameters.iter().zip(values).zip(before) {
                if value != before {
                    text += &format!("{}={}\n", parameter.name, parameter.text(*value));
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
