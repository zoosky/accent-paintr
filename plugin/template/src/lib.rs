//! A plugin for Accent CMS with an own style. Change `sunrise`, or add more functions like it.

#[allow(warnings)]
#[rustfmt::skip]
mod bindings;

use accent_paintr::{prelude::*, recipe::RecipeError};
use bindings::exports::accent::plugin::diagram_v2::{
    Diagnostic, DiagnosticCode, Guest, RenderInput, RenderOutput,
};

/// The lines that authors can write in a recipe.
#[derive(Parameters)]
struct Sunrise {
    #[parameter(default = "Untitled")]
    title: String,
    #[parameter(default = hex(0xe4572e))]
    color: LinSrgb,
    #[parameter(default = 9, min = 1, max = 40)]
    rays: u32,
}

fn sunrise(
    world: World,
    look: Sunrise,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    let font = Font::from_bytes(&include_bytes!("../font/InstrumentSans.ttf")[..])?;
    let margin = world.width / 20.;
    let space = Rect {
        bottom_left: P2::new(margin, margin),
        width: world.width * 0.6 - margin,
        height: world.height - margin * 2.,
    };
    let title = font.title(&look.title, space, &TitleStyle::new(&world))?;
    let sun = P2::new(world.width * rng.random_range(0.7..0.85), world.height / 2.);

    Ok(move |_: Context, canvas: &mut Canvas| {
        // Screen readers say this.
        canvas.set_description(format!("“{}”, beside a sun", look.title));
        canvas.set_color(hex(0xf4efe6));
        canvas.paint(Filled(world));
        canvas.set_color(look.color);
        for ray in 1..=look.rays {
            let radius = world.height * (0.12 + 0.03 * ray as f32);
            canvas.paint(Stroked {
                width: world.height / 200.,
                element: Ellipse::circle(sun, radius),
            });
        }
        canvas.paint(Filled(Ellipse::circle(sun, world.height * 0.12)));
        canvas.set_color(hex(0x1d1d1f));
        canvas.paint(Filled(title.clone()));
    })
}

struct Component;

impl Guest for Component {
    fn render(input: RenderInput) -> std::result::Result<RenderOutput, Diagnostic> {
        let paintings = Paintings::new().add("sunrise", sunrise);
        let picture = paintings
            .paint(&input.source, &RecipeOptions::default())
            .map_err(|error| diagnostic(&error))?;
        let svg = picture
            .svg(&SvgOptions::new(&input.diagram_id))
            .map_err(|error| diagnostic(&error))?;
        let world = picture.world();
        Ok(RenderOutput {
            // Themes know nothing about these pictures: not that they can be too wide, and not the space around them.
            svg: svg.replacen(
                "<svg ",
                "<svg style=\"max-width:100%;height:auto;display:block;margin:1.5rem auto\" ",
                1,
            ),
            diagram_type: Some("illustration".to_string()),
            width: world.width,
            height: world.height,
            links: vec![],
            title: picture.description().map(str::to_string),
            description: None,
            warnings: vec![],
            properties: vec![],
        })
    }
}

/// Says what is wrong, and in which line of the code block.
fn diagnostic(error: &anyhow::Error) -> Diagnostic {
    let mistake = error.downcast_ref::<RecipeError>();
    Diagnostic {
        code: DiagnosticCode::Semantic,
        message: mistake.map_or_else(|| error.to_string(), |mistake| mistake.message.clone()),
        line: mistake
            .and_then(|mistake| mistake.line)
            .map(|line| line as u32),
        col: None,
        length: None,
        expected: None,
        suggestion: None,
    }
}

bindings::export!(Component with_types_in bindings);
