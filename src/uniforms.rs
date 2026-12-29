//! Uniform interface for shaders.

pub use accent_paintr_derive::UniformSet;

use std::fmt;

/// A set of values for the uniforms of a shader. Derive it with [`UniformSet`].
pub trait OwnedUniforms {
    fn visit_owned_values(&self, f: &mut dyn FnMut(&str, &dyn IntoUniformValue));
}

/// The value of a uniform.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum UniformValue {
    /// A number, a vector, or a matrix with several columns, one column after the other. Shaders get
    /// it as `float`.
    Float {
        columns: usize,
        values: Vec<f64>,
    },
    /// A whole number or a vector of them. Shaders get it as `int` or `uint`.
    Int(Vec<i128>),
    Bool(Vec<bool>),
}

/// Shows the values for an error.
impl fmt::Display for UniformValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let values: Vec<_> = match self {
            Self::Float { values, .. } => values.iter().map(f64::to_string).collect(),
            Self::Int(values) => values.iter().map(i128::to_string).collect(),
            Self::Bool(values) => values.iter().map(bool::to_string).collect(),
        };
        write!(f, "({})", values.join(", "))
    }
}

/// A trait for types which can represent themselves as a [`UniformValue`].
pub trait IntoUniformValue {
    #[expect(
        clippy::wrong_self_convention,
        reason = "renaming a public method breaks its users"
    )]
    fn into_uniform_value(&self) -> UniformValue;
}

/// Implements the trait for a type, and for tuples and arrays of two to four of it.
macro_rules! uniform_values {
    ($number:ty, $wrapper:expr) => {
        impl IntoUniformValue for $number {
            fn into_uniform_value(&self) -> UniformValue {
                $wrapper(vec![(*self).into()])
            }
        }
        impl IntoUniformValue for ($number, $number) {
            fn into_uniform_value(&self) -> UniformValue {
                <[$number; 2]>::from(*self).into_uniform_value()
            }
        }
        impl IntoUniformValue for ($number, $number, $number) {
            fn into_uniform_value(&self) -> UniformValue {
                <[$number; 3]>::from(*self).into_uniform_value()
            }
        }
        impl IntoUniformValue for ($number, $number, $number, $number) {
            fn into_uniform_value(&self) -> UniformValue {
                <[$number; 4]>::from(*self).into_uniform_value()
            }
        }
        uniform_values!($number, $wrapper, 2, 3, 4);
    };
    ($number:ty, $wrapper:expr, $($size:literal),*) => {$(
        impl IntoUniformValue for [$number; $size] {
            fn into_uniform_value(&self) -> UniformValue {
                $wrapper(self.iter().map(|v| (*v).into()).collect())
            }
        }
    )*};
}

macro_rules! matrices {
    ($number:ty, $($size:literal),*) => {$(
        impl IntoUniformValue for [[$number; $size]; $size] {
            fn into_uniform_value(&self) -> UniformValue {
                UniformValue::Float {
                    columns: $size,
                    values: self.iter().flatten().map(|v| (*v).into()).collect(),
                }
            }
        }
    )*};
}

fn vector(values: Vec<f64>) -> UniformValue {
    UniformValue::Float { columns: 1, values }
}

uniform_values!(f32, vector);
uniform_values!(f64, vector);
uniform_values!(i32, UniformValue::Int);
uniform_values!(u32, UniformValue::Int);
uniform_values!(i64, UniformValue::Int);
uniform_values!(u64, UniformValue::Int);
uniform_values!(bool, UniformValue::Bool);
matrices!(f32, 2, 3, 4);
matrices!(f64, 2, 3, 4);

#[cfg(test)]
mod test {
    use super::*;
    use accent_paintr_derive::UniformSet;

    #[derive(UniformSet)]
    pub struct MyUniforms {
        camera: [f32; 3],
        flipped: bool,
        size: (u32, u32),
        turn: [[f32; 2]; 2],
    }

    #[test]
    fn fields_become_values() {
        let uniforms = MyUniforms {
            camera: [0., 0.5, 1.],
            flipped: true,
            size: (4, 5),
            turn: [[0., 1.], [-1., 0.]],
        };
        let mut values = vec![];
        uniforms.visit_owned_values(&mut |name, value| {
            values.push((name.to_string(), value.into_uniform_value()));
        });
        let float = |columns, values: &[f64]| UniformValue::Float {
            columns,
            values: values.to_vec(),
        };
        assert_eq!(
            values,
            [
                ("camera".to_string(), float(1, &[0., 0.5, 1.])),
                ("flipped".to_string(), UniformValue::Bool(vec![true])),
                ("size".to_string(), UniformValue::Int(vec![4, 5])),
                ("turn".to_string(), float(2, &[0., 1., -1., 0.])),
            ]
        );
    }
}
