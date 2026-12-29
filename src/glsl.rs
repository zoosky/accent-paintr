//! Loads GLSL files, and adapts them to the graphics library.
//!
//! Shaders are written for OpenGL, with single uniforms. The graphics library expects GLSL for
//! Vulkan, where uniforms are in a block, and inputs and outputs have numbers.

use crate::{Result, uniforms::UniformValue};
use anyhow::{Context, anyhow, bail};
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};
use wgpu::naga::{
    ShaderStage,
    front::glsl::{Frontend, Options},
    valid::{Capabilities, ValidationFlags, Validator},
};

/// A GLSL file together with the files it includes.
#[derive(Debug)]
pub struct Source {
    path: PathBuf,
    folders: Vec<PathBuf>,
    /// All files, and when they were changed.
    files: Vec<(PathBuf, Option<SystemTime>)>,
    text: String,
}

impl Source {
    /// Loads a file. It searches included files as they are written, then in the folders, and then
    /// next to the file that includes them.
    pub fn load(path: PathBuf, folders: Vec<PathBuf>) -> Result<Self> {
        let mut source = Self {
            path: path.clone(),
            folders,
            files: vec![],
            text: String::new(),
        };
        source.add(path)?;
        Ok(source)
    }

    /// Loads the files again.
    pub fn reload(&self) -> Result<Self> {
        Self::load(self.path.clone(), self.folders.clone())
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether one of the files has changed since it was loaded.
    pub fn has_changed(&self) -> bool {
        self.files
            .iter()
            .any(|(path, changed)| change_time(path) != *changed)
    }

    /// Adds the text of a file. Each file is only added once, so that several files can include the
    /// same functions.
    fn add(&mut self, path: PathBuf) -> Result<()> {
        // There can be several ways to write the path of a file.
        let id = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if self.files.iter().any(|(known, _)| *known == id) {
            return Ok(());
        }
        // The time comes first, so that a change while reading is noticed.
        let time = change_time(&id);
        self.files.push((id, time));
        let text = fs::read_to_string(&path)
            .with_context(|| format!("could not read the shader {}", path.display()))?;
        for line in text.lines() {
            match included_file(line) {
                Some(name) => self.add(self.find(name, &path)?)?,
                None => {
                    self.text.push_str(line);
                    self.text.push('\n');
                }
            }
        }
        Ok(())
    }

    fn find(&self, name: &str, from: &Path) -> Result<PathBuf> {
        std::iter::once(Path::new(""))
            .chain(self.folders.iter().map(PathBuf::as_path))
            .chain(from.parent())
            .map(|folder| folder.join(name))
            .find(|path| path.is_file())
            .ok_or_else(|| {
                anyhow!(
                    "{} includes {}, which is not in the folders {:?}",
                    from.display(),
                    name,
                    self.folders
                )
            })
    }
}

fn change_time(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|data| data.modified()).ok()
}

/// Returns the name in a line such as `#include "wave.frag"`.
fn included_file(line: &str) -> Option<&str> {
    let name = line.trim().strip_prefix('#')?.trim_start();
    let name = name.strip_prefix("include")?.trim_start();
    let end = match name.chars().next()? {
        '"' => '"',
        '<' => '>',
        _ => return None,
    };
    name[1..].split_once(end).map(|(name, _)| name)
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Number {
    Float,
    Int,
    Uint,
    Bool,
}

/// The type of a uniform.
#[derive(Debug, Copy, Clone, PartialEq)]
struct Type {
    number: Number,
    /// More than one for a matrix.
    columns: usize,
    rows: usize,
}

impl Type {
    fn parse(name: &str) -> Option<Self> {
        let new = |number, columns, rows| {
            Some(Self {
                number,
                columns,
                rows,
            })
        };
        let side = |text: &str| match text {
            "2" => Some(2),
            "3" => Some(3),
            "4" => Some(4),
            _ => None,
        };
        match name {
            "float" => return new(Number::Float, 1, 1),
            "int" => return new(Number::Int, 1, 1),
            "uint" => return new(Number::Uint, 1, 1),
            "bool" => return new(Number::Bool, 1, 1),
            _ => {}
        }
        if let Some(size) = name.strip_prefix("mat") {
            let (columns, rows) = size.split_once('x').unwrap_or((size, size));
            return new(Number::Float, side(columns)?, side(rows)?);
        }
        let (number, size) = if let Some(size) = name.strip_prefix("vec") {
            (Number::Float, size)
        } else if let Some(size) = name.strip_prefix("ivec") {
            (Number::Int, size)
        } else if let Some(size) = name.strip_prefix("uvec") {
            (Number::Uint, size)
        } else {
            (Number::Bool, name.strip_prefix("bvec")?)
        };
        new(number, 1, side(size)?)
    }
}

/// A uniform of a shader.
#[derive(Debug, Clone)]
struct Uniform {
    name: String,
    type_name: String,
    kind: Type,
    /// The name of a macro that exists if the declaration is not switched off with `#if`.
    condition: Option<String>,
}

/// A fragment shader for the graphics library.
#[derive(Debug)]
pub struct Fragment {
    pub glsl: String,
    uniforms: Vec<Uniform>,
    /// The start values of global variables, for `main`. They may need uniforms, which have no
    /// values before.
    starts: String,
    /// Lines for the end of `main`. The colors of the shader are not multiplied with their opacity, but
    /// blending needs that.
    ends: String,
    /// How many macros there are for conditions.
    conditions: usize,
}

/// The first line for the graphics library.
const VERSION: &str = "#version 450\n";

/// Returns an error with the place of a mistake.
pub fn check(glsl: &str) -> Result<()> {
    let module = Frontend::default()
        .parse(&Options::from(ShaderStage::Fragment), glsl)
        .map_err(|e| anyhow!("{}", e.emit_to_string(glsl)))?;
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("{}", e.emit_to_string(glsl)))?;
    Ok(())
}

/// The size of each column of a uniform in the uniform buffer. All types fit, and no type needs
/// special rules for its place.
const COLUMN: usize = 16;

impl Fragment {
    /// Adapts a fragment shader for OpenGL.
    pub fn new(source: &str) -> Result<Self> {
        let mut fragment = Self {
            glsl: String::new(),
            uniforms: vec![],
            starts: String::new(),
            ends: String::new(),
            conditions: 0,
        };
        let mut has_output = false;
        // How many `#if` are open.
        let mut depth = 0;
        for part in split(&replace_words(&remove_comments(source))) {
            match part {
                Part::Other(text) => fragment.glsl.push_str(text),
                Part::Directive(line) => {
                    let name = first_word(line.trim_start()[1..].trim_start());
                    match name {
                        "if" | "ifdef" | "ifndef" => depth += 1,
                        "endif" => depth -= 1,
                        _ => {}
                    }
                    // Included files can have a version too, but only the first line may.
                    let is_version = name == "version";
                    fragment.glsl.push_str(if is_version { "\n" } else { line });
                }
                Part::Declaration(text) => {
                    let condition = (depth > 0).then(|| {
                        fragment.conditions += 1;
                        format!("_PAINTR_{}", fragment.conditions)
                    });
                    let new = fragment.declare(text, &mut has_output, condition.as_deref())?;
                    if let Some(condition) = condition
                        && (fragment.uniforms.iter())
                            .any(|uniform| uniform.condition.as_ref() == Some(&condition))
                            | [&fragment.starts, &fragment.ends]
                                .iter()
                                .any(|lines| lines.contains(&format!("{}\n", condition)))
                    {
                        fragment.glsl += &format!("\n#define {}\n", condition);
                    }
                    fragment.glsl.push_str(&new);
                    // Errors show line numbers.
                    let lines = text.matches('\n').count() - new.matches('\n').count();
                    fragment.glsl.push_str(&"\n".repeat(lines));
                }
            }
        }
        // The first line is mostly free, because the version was there.
        let first = fragment.glsl.find('\n').map_or(0, |end| end + 1);
        let end = if fragment.glsl[..first].trim().is_empty() {
            first
        } else {
            0
        };
        fragment.glsl.replace_range(..end, VERSION);
        fragment.add_main();
        Ok(fragment)
    }

    /// Returns the new text for a declaration outside of functions.
    fn declare(
        &mut self,
        text: &str,
        has_output: &mut bool,
        condition: Option<&str>,
    ) -> Result<String> {
        let mut rest = text.trim_start();
        let indent = &text[..text.len() - rest.len()];
        let mut storage = None;
        loop {
            if let Some(layout) = after_word(rest, "layout") {
                let Some((_, after)) = layout.split_once(')') else {
                    return Ok(text.to_string());
                };
                rest = after.trim_start();
                continue;
            }
            let word = first_word(rest);
            match word {
                "uniform" | "in" | "out" => storage = Some(word),
                "smooth" | "flat" | "noperspective" | "centroid" | "highp" | "mediump" | "lowp" => {
                }
                // The library has only one precision.
                "precision" => return Ok(indent.to_string()),
                _ => break,
            }
            rest = rest[word.len()..].trim_start();
        }
        let Some(storage) = storage else {
            return Ok(self
                .move_starts(rest, condition)
                .map_or_else(|| text.to_string(), |new| format!("{}{}", indent, new)));
        };

        let type_name = first_word(rest);
        let names = rest[type_name.len()..].trim_end().trim_end_matches(';');
        if names.contains('{') {
            bail!(
                "the shader has the {} block {}, but only single values work",
                storage,
                type_name
            );
        }
        let mut new = indent.to_string();
        for name in names.split(',').map(str::trim) {
            if name.is_empty() || first_word(name) != name {
                bail!(
                    "the shader declares `{} {} {}`, but lists and start values do not work there",
                    storage,
                    type_name,
                    name
                );
            }
            match storage {
                "uniform" => {
                    self.add_uniform(name, type_name, condition)?;
                    write!(new, "{} {}; ", type_name, name)?;
                }
                "in" => {
                    let number = match (type_name, name) {
                        ("vec2", "v_position") => 0,
                        ("vec4", "v_color") => 1,
                        _ => bail!(
                            "the shader has the input `{} {}`, but there are only `vec2 v_position` \
                             and `vec4 v_color`",
                            type_name,
                            name
                        ),
                    };
                    write!(
                        new,
                        "layout(location = {}) in {} {}; ",
                        number, type_name, name
                    )?;
                }
                _ => {
                    // With `#if`, there can be one for each case.
                    let is_second = condition.is_none() && std::mem::replace(has_output, true);
                    if type_name != "vec4" || is_second {
                        bail!(
                            "the shader has the output `{} {}`, but it needs a single one of the \
                             type vec4",
                            type_name,
                            name
                        );
                    }
                    write!(new, "layout(location = 0) out vec4 {}; ", name)?;
                    // The shader can have macros with names like `a`, so this does not use `.a`.
                    let alpha = format!("{}[3]", name);
                    let line = format!("{name} *= vec4({alpha}, {alpha}, {alpha}, 1.);\n");
                    self.ends += &with_condition(condition, &line);
                }
            }
        }
        Ok(new)
    }

    /// Moves the start values of global variables to `main`. Returns the declarations without them,
    /// or nothing if there are none, or if they are constant.
    fn move_starts(&mut self, text: &str, condition: Option<&str>) -> Option<String> {
        let type_name = first_word(text);
        let names = text[type_name.len()..].trim_end().strip_suffix(';')?;
        // `float[] a` and `struct` have more than a word before the name.
        if ["const", "struct", ""].contains(&type_name) || !names.starts_with(char::is_whitespace) {
            return None;
        }
        let names = split_list(names);
        if names.iter().all(|name| !name.contains('=')) {
            return None;
        }
        let mut new = String::new();
        let mut starts = String::new();
        for name in names {
            let (name, value) = match name.split_once('=') {
                Some((name, value)) => (name.trim(), Some(value.trim())),
                None => (name.trim(), None),
            };
            // The size of a list comes from its start value.
            if name.replace(' ', "").contains("[]") {
                return None;
            }
            new += &format!("{} {}; ", type_name, name);
            if let Some(value) = value {
                starts += &format!("{} = {};\n", first_word(name), value.replace('\n', " "));
            }
        }
        self.starts += &with_condition(condition, &starts);
        Some(new)
    }

    fn add_uniform(&mut self, name: &str, type_name: &str, condition: Option<&str>) -> Result<()> {
        let kind = Type::parse(type_name).ok_or_else(|| {
            anyhow!(
                "the uniform {} has the type {}, which does not work",
                name,
                type_name
            )
        })?;
        self.uniforms.push(Uniform {
            name: name.to_string(),
            type_name: type_name.to_string(),
            kind,
            condition: condition.map(str::to_string),
        });
        Ok(())
    }

    /// Adds the block with the uniforms, and a `main` that copies them to their names before it
    /// calls the one of the shader.
    fn add_main(&mut self) {
        let mut block = String::new();
        let mut copies = String::new();
        let mut index = 0;
        for uniform in &self.uniforms {
            let Type {
                number,
                columns,
                rows,
            } = uniform.kind;
            let parts = &[".x", ".xy", ".xyz", ""][rows - 1];
            let mut values = vec![];
            for _ in 0..columns {
                let vector = match number {
                    Number::Float => "vec4",
                    Number::Int => "ivec4",
                    Number::Uint | Number::Bool => "uvec4",
                };
                block += &format!("{} _paintr_{}; ", vector, index);
                values.push(format!("_paintr_{}{}", index, parts));
                index += 1;
            }
            let value = match (number, rows) {
                (Number::Bool, 1) => format!("{} != 0u", values[0]),
                (Number::Bool, _) => format!("notEqual({}, uvec{}(0u))", values[0], rows),
                _ if columns == 1 => values.remove(0),
                _ => format!("{}({})", uniform.type_name, values.join(", ")),
            };
            copies += &with_condition(
                uniform.condition.as_deref(),
                &format!("{} = {};\n", uniform.name, value),
            );
        }
        if !block.is_empty() {
            self.glsl += &format!(
                "\nlayout(set = 1, binding = 0) uniform _PaintrUniforms {{ {}}};",
                block
            );
        }
        self.glsl += &format!(
            "\nvoid main() {{\n{}{}_paintr_main();\n{}}}\n",
            copies, self.starts, self.ends
        );
    }

    /// Returns the content of the uniform buffer. Uniforms without a value are 0.
    pub fn encode(&self, values: &HashMap<String, UniformValue>) -> Result<Vec<u8>> {
        let mut bytes = vec![];
        let mut errors = vec![];
        let mut written = HashSet::new();
        for uniform in &self.uniforms {
            let start = bytes.len();
            bytes.resize(start + uniform.kind.columns * COLUMN, 0);
            if let Some(value) = values.get(&uniform.name) {
                match uniform.write(value, &mut bytes[start..]) {
                    Ok(()) => drop(written.insert(&uniform.name)),
                    Err(e) => errors.push((&uniform.name, e)),
                }
            }
        }
        // With `#if`, a uniform can have several types, and only one of them has to fit.
        errors.retain(|(name, _)| !written.contains(name));
        if let Some((_, error)) = errors.into_iter().next() {
            return Err(error);
        }
        // A buffer cannot be empty.
        bytes.resize(bytes.len().max(COLUMN), 0);
        Ok(bytes)
    }
}

impl Uniform {
    fn write(&self, value: &UniformValue, bytes: &mut [u8]) -> Result<()> {
        let Type {
            number,
            columns,
            rows,
        } = self.kind;
        let numbers: Option<Vec<[u8; 4]>> = match (number, value) {
            (
                Number::Float,
                UniformValue::Float {
                    columns: actual,
                    values,
                },
            ) if *actual == columns => {
                Some(values.iter().map(|v| (*v as f32).to_ne_bytes()).collect())
            }
            (Number::Int, UniformValue::Int(values)) => values
                .iter()
                .map(|v| i32::try_from(*v).ok().map(i32::to_ne_bytes))
                .collect(),
            (Number::Uint, UniformValue::Int(values)) => values
                .iter()
                .map(|v| u32::try_from(*v).ok().map(u32::to_ne_bytes))
                .collect(),
            (Number::Bool, UniformValue::Bool(values)) => {
                Some(values.iter().map(|v| u32::from(*v).to_ne_bytes()).collect())
            }
            _ => None,
        };
        let Some(numbers) = numbers.filter(|numbers| numbers.len() == columns * rows) else {
            bail!(
                "the value {} does not fit the uniform `{} {}`",
                value,
                self.type_name,
                self.name
            );
        };
        for (i, number) in numbers.into_iter().enumerate() {
            let start = i / rows * COLUMN + i % rows * 4;
            bytes[start..start + 4].copy_from_slice(&number);
        }
        Ok(())
    }
}

/// Puts lines for `main` between `#ifdef` and `#endif`, if there is a condition.
fn with_condition(condition: Option<&str>, lines: &str) -> String {
    match condition {
        Some(condition) => format!("#ifdef {}\n{}#endif\n", condition, lines),
        None => lines.to_string(),
    }
}

/// Splits at commas that are not in brackets.
fn split_list(text: &str) -> Vec<&str> {
    let mut parts = vec![];
    let (mut start, mut depth) = (0, 0);
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// Replaces comments with spaces, and keeps the lines.
fn remove_comments(source: &str) -> String {
    let mut text = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("//").into_iter().chain(rest.find("/*")).min() {
        text.push_str(&rest[..start]);
        text.push(' ');
        let comment = &rest[start..];
        let end = if comment.starts_with("//") {
            comment.find('\n')
        } else {
            comment[2..].find("*/").map(|end| end + 4)
        };
        let end = end.unwrap_or(comment.len());
        text.push_str(&"\n".repeat(comment[..end].matches('\n').count()));
        rest = &comment[end..];
    }
    text.push_str(rest);
    text
}

/// Renames `main`, which gets a new one around it, and uses single precision, because not all
/// graphics cards have double precision.
fn replace_words(source: &str) -> String {
    let mut text = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        let is_word = first.is_ascii_alphanumeric() || first == '_';
        let end = rest
            .find(|c: char| (c.is_ascii_alphanumeric() || c == '_') != is_word)
            .unwrap_or(rest.len());
        let word = &rest[..end];
        if first.is_ascii_digit() || (first.eq_ignore_ascii_case(&'l') && text.ends_with('.')) {
            // A number such as 0.5lf. The part before the point is a word of its own.
            let number = word.strip_suffix("lf").or_else(|| word.strip_suffix("LF"));
            text.push_str(number.unwrap_or(word));
        } else if word == "main" {
            text.push_str("_paintr_main");
        } else if word == "double" {
            text.push_str("float");
        } else if word.starts_with("dvec") || word.starts_with("dmat") {
            text.push_str(&word[1..]);
        } else {
            text.push_str(word);
        }
        rest = &rest[end..];
    }
    text
}

enum Part<'a> {
    /// A statement outside of functions, with its semicolon.
    Declaration(&'a str),
    /// A line such as `#ifdef`, outside of functions.
    Directive(&'a str),
    Other(&'a str),
}

/// Splits a shader into its declarations and the rest.
fn split(source: &str) -> Vec<Part<'_>> {
    let mut parts = vec![];
    let mut start = 0;
    let mut depth = 0;
    let mut offset = 0;
    let mut continues = false;
    for line in source.split_inclusive('\n') {
        let is_directive = continues || line.trim_start().starts_with('#');
        continues = is_directive && line.trim_end().ends_with('\\');
        if is_directive {
            if depth == 0 {
                parts.push(Part::Other(&source[start..offset]));
                parts.push(if line.trim_start().starts_with('#') {
                    Part::Directive(line)
                } else {
                    Part::Other(line)
                });
                start = offset + line.len();
            }
        } else {
            for (i, c) in line.char_indices() {
                let end = offset + i + 1;
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        // The end of a function. Structs and blocks end with a semicolon.
                        let word = first_word(source[start..].trim_start());
                        if depth == 0 && !["struct", "uniform", "layout", "const"].contains(&word) {
                            parts.push(Part::Other(&source[start..end]));
                            start = end;
                        }
                    }
                    ';' if depth == 0 => {
                        parts.push(Part::Declaration(&source[start..end]));
                        start = end;
                    }
                    _ => {}
                }
            }
        }
        offset += line.len();
    }
    parts.push(Part::Other(&source[start..]));
    parts
}

/// Returns the word at the start, which can be empty.
fn first_word(text: &str) -> &str {
    let end = text.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    &text[..end.unwrap_or(text.len())]
}

fn after_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    (first_word(text) == word).then(|| &text[word.len()..])
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::uniforms::IntoUniformValue;

    fn encode(glsl: &str, values: &[(&str, &dyn IntoUniformValue)]) -> Result<Vec<u8>> {
        let values = values
            .iter()
            .map(|(name, value)| (name.to_string(), value.into_uniform_value()))
            .collect();
        Fragment::new(glsl)?.encode(&values)
    }

    fn floats(bytes: &[u8]) -> Vec<f32> {
        bytes
            .chunks(4)
            .map(|b| f32::from_ne_bytes(b.try_into().unwrap()))
            .collect()
    }

    #[test]
    fn declarations_are_adapted() {
        let shader = Fragment::new(
            "#version 400\n\
             uniform vec3 color; // uniform float old;\n\
             uniform float a, b;\n\
             in vec2\n  v_position;\n\
             layout(location = 0) out vec4 frag;\n\
             struct Line { float width; };\n\
             float f(in float x) { return x; }\n\
             void main() { double d = 0.5lf + 1lf; frag = vec4(f(d)); }\n",
        )
        .unwrap();
        let lines: Vec<_> = shader.glsl.lines().map(str::trim).collect();
        assert_eq!(
            lines,
            [
                "#version 450",
                "vec3 color;",
                "float a; float b;",
                "layout(location = 0) in vec2 v_position;",
                "",
                "layout(location = 0) out vec4 frag;",
                "struct Line { float width; };",
                "float f(in float x) { return x; }",
                "void _paintr_main() { float d = 0.5 + 1; frag = vec4(f(d)); }",
                "",
                "layout(set = 1, binding = 0) uniform _PaintrUniforms { vec4 _paintr_0; \
                 vec4 _paintr_1; vec4 _paintr_2; };",
                "void main() {",
                "color = _paintr_0.xyz;",
                "a = _paintr_1.x;",
                "b = _paintr_2.x;",
                "_paintr_main();",
                "frag *= vec4(frag[3], frag[3], frag[3], 1.);",
                "}",
            ]
        );
    }

    #[test]
    fn values_get_their_place() {
        let bytes = encode(
            "uniform mat3 m; uniform vec2 v; uniform float missing;",
            &[
                ("v", &(10_f64, 11_f64)),
                ("m", &[[1_f32, 2., 3.], [4., 5., 6.], [7., 8., 9.]]),
                ("unknown", &1_f32),
            ],
        )
        .unwrap();
        assert_eq!(
            floats(&bytes),
            [
                1., 2., 3., 0., 4., 5., 6., 0., 7., 8., 9., 0., // m
                10., 11., 0., 0., // v
                0., 0., 0., 0., // missing
            ]
        );
        let bytes = encode("uniform bvec2 b; uniform int i;", &[("b", &(false, true))]).unwrap();
        assert_eq!(bytes[..8], [[0; 4], 1_u32.to_ne_bytes()].concat());
    }

    #[test]
    fn wrong_values_are_errors() {
        let error = |glsl, value: &dyn IntoUniformValue| {
            encode(glsl, &[("x", value)]).unwrap_err().to_string()
        };
        assert_eq!(
            error("uniform vec3 x;", &1_f32),
            "the value (1) does not fit the uniform `vec3 x`"
        );
        error("uniform float x;", &1_i32);
        error("uniform uint x;", &-1_i32);
        error("uniform uint x;", &(1_u64 << 32));
        error("uniform mat2 x;", &[0_f32; 4]);
        assert!(encode("uniform uint x;", &[("x", &7_u64)]).is_ok());
    }

    #[test]
    fn what_does_not_work_is_an_error() {
        for glsl in [
            "uniform sampler2D t;",
            "uniform float list[3];",
            "uniform float x = 1.;",
            "uniform Block { float x; };",
            "in vec3 normal;",
            "out vec3 frag;",
            "out vec4 one; out vec4 two;",
        ] {
            assert!(Fragment::new(glsl).is_err(), "{}", glsl);
        }
    }

    #[test]
    fn start_values_can_use_uniforms() {
        let shader = Fragment::new(
            "uniform vec2 size;\nvec2 center = size / 2., corner;\nconst float one = 1.;\n\
             float list[2] = float[2](one, center.x);\nout vec4 frag;\n\
             void main() { frag = vec4(center, corner.x, list[1]); }\n",
        )
        .unwrap();
        check(&shader.glsl).unwrap();
        assert!(shader.glsl.contains("vec2 center; vec2 corner;"));
        assert!(shader.glsl.contains("const float one = 1.;"));
        let main = shader.glsl.split("void main() {").nth(1).unwrap();
        let lines: Vec<_> = main.trim().lines().collect();
        assert_eq!(lines[0], "size = _paintr_0.xy;");
        assert_eq!(lines[1], "center = size / 2.;");
        assert_eq!(lines[2], "list = float[2](one, center.x);");
    }

    #[test]
    fn declarations_can_have_conditions() {
        // A guard as in included files, which is defined afterwards.
        let shader = "#ifndef GUARD\n#define GUARD\nuniform float kept;\n#endif\n\
                      #ifdef MISSING\nuniform float a;\nout vec4 frag;\nfloat b = a;\n#else\n\
                      uniform vec2 a;\nout vec4 frag;\nvec2 b = a;\n#endif\n\
                      void main() { frag = vec4(b, a.x, kept); }\n";
        let shader = Fragment::new(shader).unwrap();
        check(&shader.glsl).unwrap();
        let values = |value: &dyn IntoUniformValue| {
            HashMap::from([("a".to_string(), value.into_uniform_value())])
        };
        let bytes = shader.encode(&values(&(1_f32, 2_f32))).unwrap();
        assert_eq!(floats(&bytes)[8..10], [1., 2.]);
        assert!(shader.encode(&values(&(1_f32, 2_f32, 3_f32))).is_err());
        let main = shader.glsl.split("void main() {").nth(1).unwrap();
        assert!(main.contains("#ifdef _PAINTR_1\nkept = _paintr_0.x;\n#endif"));
    }

    #[test]
    fn included_files_can_have_a_version() {
        let shader = "// Mine\n#version 400\n#version 330 core\nout vec4 frag;\n\
                      void main() { frag = vec4(1.); }\n";
        let shader = Fragment::new(shader).unwrap();
        check(&shader.glsl).unwrap();
        assert_eq!(shader.glsl.matches("#version").count(), 1);
        assert_eq!(
            shader.glsl.lines().nth(3),
            Some("layout(location = 0) out vec4 frag; ")
        );
    }

    #[test]
    fn outputs_can_have_conditions() {
        let shader = "#define a 0.5\n#define rgb 1\n#define A\n#ifdef A\nout vec4 one;\n#else\nout vec4 two;\n#endif\n\
                      void main() {\n#ifdef A\none = vec4(1.);\n#else\ntwo = vec4(1.);\n#endif\n}\n";
        let shader = Fragment::new(shader).unwrap();
        check(&shader.glsl).unwrap();
        assert!(shader.glsl.contains("#define _PAINTR_1\n"));
        assert!(
            shader
                .glsl
                .contains("#ifdef _PAINTR_1\none *= vec4(one[3], one[3], one[3], 1.);\n#endif")
        );
    }

    #[test]
    fn mistakes_have_a_place() {
        let shader = "#version 400\nout vec4 frag;\nvoid main() {\n  frag = mistake;\n}\n";
        let error = check(&Fragment::new(shader).unwrap().glsl).unwrap_err();
        let error = error.to_string();
        assert!(error.contains(":4:"), "{}", error);
        assert!(error.contains("frag = mistake;"), "{}", error);
    }

    #[test]
    fn files_are_included_once_and_watched() {
        let folder =
            std::env::temp_dir().join(format!("accent-paintr-glsl-{}", std::process::id()));
        fs::create_dir_all(folder.join("lib")).unwrap();
        let write = |name: &str, text: &str| fs::write(folder.join(name), text).unwrap();
        write("main.frag", "#include \"a.frag\"\n#include <b.frag>\nend");
        write("lib/a.frag", "a");
        // Includes itself and a file next to it.
        write(
            "lib/b.frag",
            "#include \"b.frag\"\n# include \"../lib/a.frag\"\nb",
        );

        let source = Source::load(folder.join("main.frag"), vec![folder.join("lib")]).unwrap();
        assert_eq!(source.text(), "a\nb\nend\n");
        assert!(!source.has_changed());

        let file = fs::File::options()
            .write(true)
            .open(folder.join("lib/a.frag"))
            .unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        assert!(source.has_changed());
        assert!(!source.reload().unwrap().has_changed());

        // A whole path, or one from the folder that the painting runs in.
        let whole = folder.join("lib/a.frag");
        write("main.frag", &format!("#include {:?}", whole));
        assert_eq!(source.reload().unwrap().text(), "a\n");

        write("main.frag", "#include \"missing.frag\"");
        assert!(source.reload().is_err());
        fs::remove_dir_all(&folder).unwrap();
    }
}
