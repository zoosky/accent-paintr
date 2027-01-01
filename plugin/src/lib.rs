//! A plugin for Accent CMS that turns a recipe in a `paintr` code block into a picture.

#[allow(warnings)]
#[rustfmt::skip]
mod bindings;
mod memory;
mod photo;

use accent_paintr_core::{prelude::*, recipe::RecipeError};
use bindings::accent::plugin::config;
use bindings::exports::accent::plugin::diagram_v2::{
    Diagnostic, DiagnosticCode, Guest, RenderInput, RenderOutput,
};
use std::{
    cell::OnceCell,
    rc::Rc,
    time::{Duration, Instant},
};

/// A site can show articles of other people, so no picture can take longer. Accent itself stops a
/// plugin after 5 s, without a message for the author.
const LONGEST: Duration = Duration::from_secs(3);

/// The most bytes of a picture. All styles fit with their usual values. Web servers compress it to
/// about a third.
const LARGEST: usize = 2_000_000;

thread_local! {
    static PAINTINGS: OnceCell<Paintings> = const { OnceCell::new() };
}

struct Component;

impl Guest for Component {
    fn render(input: RenderInput) -> std::result::Result<RenderOutput, Diagnostic> {
        paint(&input)
    }
}

fn paint(input: &RenderInput) -> std::result::Result<RenderOutput, Diagnostic> {
    let sides = [input.options.width, input.options.height];
    if sides.contains(&Some(0)) {
        return Err(diagnostic(&anyhow::anyhow!(
            "the width and the height must be above 0"
        )));
    }
    let start = Instant::now();
    let options = RecipeOptions {
        limits: Limits {
            stop: Some(Rc::new(move || start.elapsed() > LONGEST)),
            full: Some(Rc::new(memory::is_full)),
            ..Limits::default()
        },
        ..RecipeOptions::default()
    };
    let picture = PAINTINGS.with(|paintings| {
        let paintings = paintings.get_or_init(|| {
            let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
            styles::all(&Font::from_bytes(&font[..]).expect("the font is a part of the plugin"))
        });
        let world = paintings.world(&input.source, &options)?;
        let width = width_on_page(sides, &world);
        let size = photo::size(width, width * world.height / world.width);
        let languages = config::get("languages").unwrap_or_default();
        let folder = photo::folder(&input.settings, input.page_path.as_deref(), &languages);
        let photos = |name: &str| photo::linked(folder.as_deref(), name, size);
        let options = RecipeOptions {
            photos: &photos,
            ..options
        };
        paintings.paint(&input.source, &options)
    });
    let picture = picture.map_err(|error| match error.to_string().contains("only a link") {
        true => diagnostic(&anyhow::anyhow!(
            "this style cannot show a photo in Accent, but rings, blocks and layers can"
        )),
        false => diagnostic(&error),
    })?;
    let world = picture.world();
    let width = width_on_page(sides, world);
    let svg = picture.svg(&SvgOptions {
        width: Some(width),
        limit: LARGEST,
        ..SvgOptions::new(&input.diagram_id)
    });
    // Accent only shows a suggestion if the mistake is in a line.
    let svg = svg.map_err(|error| {
        diagnostic(&error.context(match input.source.contains("\n---") {
            true => "the picture is too large, paint fewer shapes",
            false => "the picture is too large, try `preset: bold`",
        }))
    })?;
    // Themes know nothing about these pictures: not that they can be too wide, and not the space around them.
    let svg = svg.replacen(
        "<svg ",
        "<svg style=\"max-width:100%;height:auto;display:block;margin:1.5rem auto\" ",
        1,
    );
    Ok(RenderOutput {
        svg,
        diagram_type: Some("illustration".to_string()),
        width,
        height: width * world.height / world.width,
        links: vec![],
        title: picture.description().map(str::to_string),
        description: None,
        warnings: vec![],
        properties: vec![],
    })
}

/// Returns the width of the largest picture that fits, with the proportions of the recipe.
fn width_on_page(sides: [Option<u32>; 2], world: &World) -> f32 {
    let [width, height] = sides.map(|side| side.map(|side| side as f32));
    let from_height = height.map(|height| height * world.width / world.height);
    match (width, from_height) {
        (Some(width), Some(other)) => width.min(other),
        (width, other) => width.or(other).unwrap_or(world.width),
    }
}

/// Says what is wrong, and in which line of the code block.
fn diagnostic(error: &anyhow::Error) -> Diagnostic {
    let recipe = error.downcast_ref::<RecipeError>();
    Diagnostic {
        code: match recipe {
            Some(_) => DiagnosticCode::Semantic,
            None => DiagnosticCode::Limit,
        },
        message: match recipe {
            Some(error) => error.message.clone(),
            None => format!("{error:#}"),
        },
        line: recipe.and_then(|error| error.line).map(|line| line as u32),
        col: recipe
            .and_then(|error| error.column)
            .map(|column| column as u32),
        length: None,
        expected: None,
        suggestion: None,
    }
}

bindings::export!(Component with_types_in bindings);
