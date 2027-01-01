//! Scripts in recipes: a short program in the language [Rhai](https://rhai.rs) that paints a picture.
//!
//! The lines above `---` are a recipe, and the script is below. It gets only the calls in [`CALLS`]: no
//! files, no network and no clock. Its work, its shapes and its lists have limits, which are counted, so a
//! script stops at the same place on each computer.

mod calls;
mod shade;
mod shapes;

pub use calls::{CALLS, Call, describe, table};
pub(crate) use calls::{Setting, run};
pub(crate) use shade::protect;
pub(crate) use shapes::Shape;

/// The version of the calls. Pictures in old articles must not change, so a call keeps its meaning within a
/// version.
pub const VERSION: &str = "1";

/// A script as it is in a recipe.
#[derive(Debug, Copy, Clone)]
pub(crate) struct Script<'a> {
    pub text: &'a str,
    /// How many lines of the recipe are before it.
    pub lines_before: usize,
}

/// Returns the recipe and the script below its line `---`.
pub(crate) fn split(recipe: &str) -> (&str, Option<Script<'_>>) {
    let mut start = 0;
    for (i, line) in recipe.split_inclusive('\n').enumerate() {
        let end = start + line.len();
        if line.trim_end() == "---" {
            let script = Script {
                text: &recipe[end..],
                lines_before: i + 1,
            };
            return (&recipe[..start], Some(script));
        }
        start = end;
    }
    (recipe, None)
}

#[cfg(test)]
mod test;
