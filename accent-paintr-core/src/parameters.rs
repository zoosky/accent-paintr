//! Values of a painting that a person can change with sliders and on the command line.

pub use accent_paintr_derive::{Choice, Parameters};

use crate::Image;
use palette::{LinSrgb, Srgb};
use std::fmt;

/// The most characters of a text.
#[doc(hidden)]
pub const LONGEST_TEXT: usize = 500;

/// Returns a color as web pages and other programs write it, for example `hex(0xff7a3d)` for
/// `#ff7a3d`.
pub fn hex(color: u32) -> LinSrgb {
    let [_, red, green, blue] = color.to_be_bytes();
    Srgb::new(red, green, blue).into_linear()
}

/// The values of a painting that can be changed. Derive it for a struct with [`Parameters`], and use
/// it with `run_fn_with`.
///
/// Fields can be numbers, `bool`, an enum that derives [`Choice`], `String`, `LinSrgb` for a color, or
/// [`Photo`].
pub trait Parameters: Sized {
    #[doc(hidden)]
    fn parameters() -> Vec<Parameter>;
    #[doc(hidden)]
    fn values(&self) -> Vec<Value>;
    #[doc(hidden)]
    fn from_values(values: &[Value]) -> Self;
    /// The photos, which have only a name after `from_values`.
    #[doc(hidden)]
    fn photos(&mut self) -> Vec<&mut Photo>;
}

/// A photo as a parameter. The desktop tool reads the file with this name. In other programs, the one
/// who paints decides what the name means.
#[derive(Clone, Default)]
pub struct Photo {
    name: String,
    image: Option<Image>,
}

impl Photo {
    /// Returns a photo that is not loaded yet.
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            image: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the image, or nothing if the painting has no photo.
    pub fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }

    /// Loads the image with this function, if there is a name.
    #[doc(hidden)]
    pub fn load(&mut self, load: impl FnOnce(&str) -> crate::Result<Image>) -> crate::Result<()> {
        self.image = match self.name.as_str() {
            "" => None,
            name => Some(load(name)?),
        };
        Ok(())
    }
}

impl fmt::Debug for Photo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Photo({:?})", self.name)
    }
}

/// A type that a parameter can have.
#[doc(hidden)]
pub trait ParameterType {
    fn kind(range: Option<(f64, f64)>) -> Kind;
    fn to_value(&self) -> Value;
    fn from_value(value: &Value) -> Self;
    fn photo(&mut self) -> Option<&mut Photo> {
        None
    }
}

#[doc(hidden)]
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Switch(bool),
    /// The place in the list of choices.
    Choice(usize),
    Text(String),
    /// Red, green and blue as sRGB.
    Color([u8; 3]),
    /// The name of a photo, or an empty text for none.
    Photo(String),
}

#[doc(hidden)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Kind {
    Number { min: f64, max: f64, digits: Digits },
    Switch,
    Choice(&'static [&'static str]),
    Text,
    Color,
    Photo,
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
#[derive(Debug, Clone)]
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
        if let Err(e) = parameter.parse(&parameter.text(&parameter.default)) {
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
    pub fn text(&self, value: &Value) -> String {
        match (value, self.kind) {
            (Value::Number(number), Kind::Number { digits, .. }) => match digits {
                Digits::None => format!("{:.0}", number),
                Digits::Single => (*number as f32).to_string(),
                Digits::Double => number.to_string(),
            },
            (Value::Number(number), _) => number.to_string(),
            (Value::Switch(is_on), _) => is_on.to_string(),
            (Value::Choice(place), Kind::Choice(names)) => names[*place].to_string(),
            (Value::Choice(place), _) => place.to_string(),
            (Value::Text(text) | Value::Photo(text), _) => text.clone(),
            (Value::Color([red, green, blue]), _) => {
                format!("#{:02x}{:02x}{:02x}", red, green, blue)
            }
        }
    }

    /// Reads a value as it is written on the command line. The error says what is possible.
    pub fn parse(&self, text: &str) -> Result<Value, String> {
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
            Kind::Text => check_text(text).map(Value::Text),
            Kind::Photo => check_text(text).map(Value::Photo),
            Kind::Color => parse_color(text)
                .map(Value::Color)
                .ok_or_else(|| "it has to be a color, such as \"#ff7a3d\"".to_string()),
        }
    }

    /// Returns a value from a slider with the digits that the painting gets.
    pub fn round(&self, value: Value) -> Value {
        self.parse(&self.text(&value)).unwrap_or(value)
    }
}

/// A line break would be lost in a recipe and between two programs with `--watch`.
fn check_text(text: &str) -> Result<String, String> {
    if text.contains(char::is_control) {
        return Err("it cannot have line breaks, tabs or other control characters".to_string());
    }
    if text.chars().count() > LONGEST_TEXT {
        return Err(format!("it can have {} characters", LONGEST_TEXT));
    }
    Ok(text.to_string())
}

fn parse_color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    let digits: Vec<_> = digits
        .chars()
        .map(|digit| digit.to_digit(16))
        .collect::<Option<_>>()?;
    let byte = |high: u32, low: u32| (high * 16 + low) as u8;
    match digits[..] {
        [r, g, b] => Some([byte(r, r), byte(g, g), byte(b, b)]),
        [r0, r1, g0, g1, b0, b1] => Some([byte(r0, r1), byte(g0, g1), byte(b0, b1)]),
        _ => None,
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

impl ParameterType for String {
    fn kind(_: Option<(f64, f64)>) -> Kind {
        Kind::Text
    }

    fn to_value(&self) -> Value {
        Value::Text(self.clone())
    }

    fn from_value(value: &Value) -> Self {
        match value {
            Value::Text(text) => text.clone(),
            _ => Self::new(),
        }
    }
}

impl ParameterType for LinSrgb {
    fn kind(_: Option<(f64, f64)>) -> Kind {
        Kind::Color
    }

    fn to_value(&self) -> Value {
        let color: Srgb<u8> = Srgb::from_linear(*self);
        Value::Color([color.red, color.green, color.blue])
    }

    fn from_value(value: &Value) -> Self {
        match value {
            Value::Color([red, green, blue]) => Srgb::new(*red, *green, *blue).into_linear(),
            _ => Self::default(),
        }
    }
}

impl ParameterType for Photo {
    fn kind(_: Option<(f64, f64)>) -> Kind {
        Kind::Photo
    }

    fn to_value(&self) -> Value {
        Value::Photo(self.name.clone())
    }

    fn from_value(value: &Value) -> Self {
        match value {
            Value::Photo(name) => Self::named(name.as_str()),
            _ => Self::default(),
        }
    }

    fn photo(&mut self) -> Option<&mut Photo> {
        Some(self)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn colors_keep_all_steps() {
        for step in 0..=255 {
            let value = Value::Color([step, 255 - step, 7]);
            assert_eq!(LinSrgb::from_value(&value).to_value(), value);
        }
        assert_eq!(hex(0xff7a3d).to_value(), Value::Color([255, 122, 61]));
        assert_eq!(parse_color("#FF7a3d"), Some([255, 122, 61]));
        assert_eq!(parse_color("08f"), Some([0, 136, 255]));
        for wrong in ["", "#", "#12", "#12345", "#1234567", "+12345", "red"] {
            assert_eq!(parse_color(wrong), None, "{}", wrong);
        }
    }

    #[test]
    fn texts_are_a_single_line() {
        assert!(check_text("Wind & \"waves\": 漢").is_ok());
        assert!(check_text("two\nlines").is_err());
        assert!(check_text(&"é".repeat(LONGEST_TEXT)).is_ok());
        assert!(check_text(&"é".repeat(LONGEST_TEXT + 1)).is_err());
    }
}
