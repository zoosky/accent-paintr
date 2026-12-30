//! Values of a painting that a person can change with sliders and on the command line.

pub use accent_paintr_derive::{Choice, Parameters};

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
        }
    }

    /// Returns a value from a slider with the digits that the painting gets.
    pub fn round(&self, value: Value) -> Value {
        self.parse(&self.text(value)).unwrap_or(value)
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
