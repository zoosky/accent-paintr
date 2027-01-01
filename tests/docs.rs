//! Keeps the code in `docs/content` working.
//!
//! Cargo compiles everything in `examples/` and the `src/` folders when it runs the tests. This test checks
//! that each code block in the docs appears there word for word (apart from indentation), so a
//! refactoring that breaks a documented example breaks the build, and fixing the example without
//! fixing the docs fails here.

use accent_paintr::prelude::*;
use clap::CommandFactory;
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Block {
    /// `page:line` of the opening fence.
    location: String,
    language: String,
    code: String,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Reads all files with the given extension below `dir`, with their paths relative to the crate.
fn read_files(dir: &Path, extension: &str) -> Vec<(String, String)> {
    let mut files = vec![];
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(read_files(&path, extension));
        } else if path.extension().is_some_and(|e| e == extension) {
            let name = path.strip_prefix(root()).unwrap().display().to_string();
            files.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    files.sort();
    files
}

fn blocks() -> Vec<Block> {
    let mut blocks = vec![];
    for (page, text) in read_files(&root().join("docs/content"), "md") {
        let mut open: Option<Block> = None;
        // A block can show another one, if it has more backticks.
        let mut end = String::new();
        for (i, line) in text.lines().enumerate() {
            let fence = line.trim();
            assert!(
                !fence.starts_with("~~~"),
                "{}:{}: use ``` fences, this test does not read ~~~",
                page,
                i + 1
            );
            match open.as_mut() {
                Some(_) if fence == end => blocks.extend(open.take()),
                Some(block) => {
                    block.code.push_str(line);
                    block.code.push('\n');
                }
                None if fence.starts_with("```") => {
                    let language = fence.trim_start_matches('`');
                    end = fence[..fence.len() - language.len()].to_string();
                    open = Some(Block {
                        location: format!("{}:{}", page, i + 1),
                        language: language.to_string(),
                        code: String::new(),
                    })
                }
                None => {}
            }
        }
        assert!(open.is_none(), "{}: unclosed code block", page);
    }
    blocks
}

/// Counts how many lines of `code` match `source` from its first line on, ignoring a common
/// indentation.
fn matching_lines(code: &[&str], source: &[&str]) -> usize {
    let indent = match (code.first(), source.first()) {
        (Some(c), Some(s)) if s.trim_start() == c.trim_start() => s.len() - s.trim_start().len(),
        _ => return 0,
    };
    code.iter()
        .zip(source)
        .take_while(|(c, s)| {
            if c.is_empty() {
                s.is_empty()
            } else {
                s.len() >= indent && s.is_char_boundary(indent) && {
                    let (margin, rest) = s.split_at(indent);
                    margin.trim().is_empty() && rest == **c
                }
            }
        })
        .count()
}

/// Returns a description of the problem if `code` is not in any of the sources.
fn find(code: &str, sources: &[(String, String)]) -> std::result::Result<(), String> {
    let code: Vec<&str> = code.lines().collect();
    if code.is_empty() {
        return Err("the block is empty".to_string());
    }
    let mut best = (0, String::new());
    for (name, text) in sources {
        let lines: Vec<&str> = text.lines().collect();
        for start in 0..lines.len() {
            let count = matching_lines(&code, &lines[start..]);
            if count == code.len() {
                return Ok(());
            }
            if count > best.0 {
                let found = lines.get(start + count).copied().unwrap_or("<end of file>");
                best = (
                    count,
                    format!(
                        "differs from {}:{}\n    docs: {}\n    code: {}",
                        name,
                        start + count + 1,
                        code[count].trim(),
                        found.trim()
                    ),
                );
            }
        }
    }
    Err(if best.0 == 0 {
        "is not in any file in examples/, src/ or accent-paintr-core/src/; add it to an example"
            .to_string()
    } else {
        best.1
    })
}

fn help() -> String {
    // The usage line in the docs comes from `cargo run --example simple -- --help`. The text has the
    // width that it gets without a terminal.
    Options::command()
        .bin_name("simple")
        .term_width(100)
        .render_long_help()
        .to_string()
}

fn without_trailing_space(text: &str) -> Vec<&str> {
    text.trim().lines().map(str::trim_end).collect()
}

/// Paints a recipe that the plugin for Accent CMS paints on the page, with the same limit for its size.
fn paint(recipe: &str) -> std::result::Result<(), String> {
    let photos = |name: &str| Image::linked(name, (1200, 630));
    let options = RecipeOptions {
        photos: &photos,
        ..RecipeOptions::default()
    };
    let font = include_bytes!("../examples/docs_text/InstrumentSans.ttf");
    let picture = styles::all(&Font::from_bytes(&font[..]).unwrap()).paint(recipe, &options);
    let svg = picture.and_then(|picture| {
        picture.svg(&SvgOptions {
            limit: 2_000_000,
            ..SvgOptions::new("docs")
        })
    });
    svg.map(|_| ())
        .map_err(|e| format!("cannot be painted: {e:#}"))
}

#[test]
fn the_page_about_scripts_has_all_calls() {
    let page = fs::read_to_string(root().join("docs/content/posts/scripts/default.md")).unwrap();
    let table = accent_paintr_core::script::table();
    assert!(
        page.contains(&table),
        "the table of the page has to be:\n\n{}",
        table
    );
}

#[test]
fn code_blocks_match_the_code() {
    let mut rust = read_files(&root().join("examples"), "rs");
    // Cargo only compiles `examples/*.rs` and `examples/*/main.rs`.
    rust.retain(|(name, _)| {
        let path = Path::new(name);
        path.components().count() == 2
            || (path.components().count() == 3 && path.ends_with("main.rs"))
    });
    for folder in [
        "src",
        "accent-paintr-core/src",
        "accent-paintr-core/examples",
        "plugin/template/src",
    ] {
        rust.extend(read_files(&root().join(folder), "rs"));
    }
    let shaders = read_files(&root().join("examples"), "frag");

    let settings = read_files(&root().join("plugin/tests/site"), "yaml");
    let settings: Vec<_> = settings
        .into_iter()
        .filter(|(name, _)| name == "plugin/tests/site/config.yaml")
        .collect();
    let template = read_files(&root().join("plugin/template"), "toml");

    let blocks = blocks();
    assert!(!blocks.is_empty(), "found no code blocks in docs/content");

    let mut problems = vec![];
    for (i, block) in blocks.iter().enumerate() {
        // The page shows a recipe, and then its picture.
        let is_painted = |code: &str| {
            let next = blocks.get(i + 1);
            next.is_some_and(|next| next.language == "paintr" && next.code == code)
        };
        let result = match block.language.as_str() {
            // Recipes are texts in the examples.
            "yaml" if is_painted(&block.code) => Ok(()),
            "yaml" if find(&block.code, &settings).is_ok() => Ok(()),
            "rust" | "yaml" => find(&block.code, &rust),
            "toml" => find(&block.code, &template),
            "markdown" => {
                let recipe = block.code.strip_prefix("```paintr\n");
                match recipe.and_then(|recipe| recipe.strip_suffix("```\n")) {
                    Some(recipe) if is_painted(recipe) => Ok(()),
                    _ => Err("does not show the picture that follows it".to_string()),
                }
            }
            "paintr" => {
                let before = &blocks[i.saturating_sub(1)];
                match before.code.contains(&block.code) {
                    true => paint(&block.code),
                    false => Err("needs its recipe in the block before it".to_string()),
                }
            }
            // GLSL, highlighted as C.
            "c" => {
                if shaders
                    .iter()
                    .any(|(_, s)| s.trim_end() == block.code.trim_end())
                {
                    Ok(())
                } else {
                    Err("is not the content of any .frag file in examples/".to_string())
                }
            }
            "" => {
                if without_trailing_space(&block.code) == without_trailing_space(&help()) {
                    Ok(())
                } else {
                    Err(format!("is not the current --help output:\n{}", help()))
                }
            }
            // Shell commands are not checked.
            "bash" => Ok(()),
            other => Err(format!(
                "has language {:?}, which this test cannot check",
                other
            )),
        };
        if let Err(problem) = result {
            problems.push(format!("{}: {}", block.location, problem));
        }
    }

    assert!(
        problems.is_empty(),
        "code blocks in the docs do not match the code:\n\n{}\n",
        problems.join("\n\n")
    );
}
