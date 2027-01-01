//! Pictures from a script, with a title like that of the styles.

use super::*;
use crate::script::{Script, Setting, protect, run};

/// What a recipe with a script can set. The script sets everything else.
#[derive(Parameters, Debug, Clone)]
pub struct Scripted {
    #[parameter(default = "")]
    pub title: String,
    /// A second line, such as the name of the author
    #[parameter(default = "")]
    pub note: String,
    /// The weight of the title
    #[parameter(default = Weight::Auto)]
    pub weight: Weight,
    /// Where the title is
    #[parameter(default = Place::Auto)]
    pub place: Place,
    /// The photo that `photo()` shows
    pub photo: Photo,
    /// What screen readers say instead of the title
    #[parameter(default = "")]
    pub description: String,
}

/// Runs a script, and puts the title on top of what it paints.
pub fn scripted(
    fonts: &Fonts,
    world: World,
    look: Scripted,
    script: Script,
    limits: &crate::Limits,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        title: &look.title,
        note: &look.note,
        weight: look.weight,
        photo: look.photo.image(),
        description: &look.description,
        color: hex(0xe4572e),
        colors: Colors::Auto,
        place: look.place,
    };
    let palette = Palette::new(&basics, Colors::Night);
    let photo = basics.photo(&world, &palette);
    let title = Layout::new(fonts, &world, &basics, photo.as_ref(), &palette)?.title;
    let setting = Setting {
        world,
        title: &title,
        photo,
        limits,
    };
    let (shapes, ink) = run(script, setting, rng)?;
    let letters = protect(&title, ink, &shapes, limits).ok_or_else(|| crate::RecipeError {
        line: None,
        column: None,
        message: "the script took too long, paint fewer or shorter lines".to_string(),
    })?;
    let description = basics.describe("a painted illustration");
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&description);
        for shape in &shapes {
            shape.paint(&world, canvas);
        }
        letters.paint_shade(canvas);
        canvas.set_color(letters.ink);
        canvas.paint(crate::Filled(title.clone()));
    })
}
