//! Paints a recipe file with the desktop tool, such as the text of a `paintr` code block for Accent CMS.

use crate::{
    Options, Result,
    parameters::Controls,
    prelude::*,
    preview, run_loop,
    watch::{self, State, Watched},
};
use clap::{ArgMatches, CommandFactory, FromArgMatches, parser::ValueSource};
use std::{
    fs,
    path::{Path, PathBuf},
    process,
};

/// The command line for [`run_recipe`].
#[derive(Parser, Debug, Clone)]
#[command(
    name = "accent-paintr",
    version,
    about = "Paints a recipe, with a style or a script."
)]
pub struct RecipeArguments {
    /// The file with the recipe, the same text as in a `paintr` code block of Accent CMS. Its photos are
    /// beside it. The size and the seed come from the recipe, if the options do not set them.
    pub recipe: PathBuf,

    /// The font for the texts, a TTF, OTF, WOFF or WOFF2 file. Without this, it is Instrument Sans, as in
    /// the plugin for Accent CMS.
    #[arg(long = "font")]
    pub font: Option<PathBuf>,

    #[command(flatten)]
    pub options: Options,
}

/// Paints the recipe that the command line names, in a window or to files.
///
/// With `--watch`, the preview changes when the file is saved.
pub fn run_recipe() -> Result<()> {
    let matches = RecipeArguments::command().get_matches();
    let arguments = RecipeArguments::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    let watched = Watched::Recipe(arguments.recipe.clone());
    let is_watched = arguments.options.watch;
    let job = match Job::read(&arguments, &matches) {
        Ok(job) => job,
        Err(error) if is_watched => {
            eprintln!("Error: {error:#}");
            preview::tell("the painting cannot start, change the recipe to go on");
            watch::start_again(&watched)
        }
        Err(error) => {
            eprintln!("Error: {}: {:#}", arguments.recipe.display(), error);
            process::exit(1);
        }
    };
    // A mistake must not open a window first.
    if State::resume().is_none() && !is_watched {
        job.paint(job.options.world.into())?;
    }
    let options = job.options.clone();
    let controls = Controls {
        file: Some(job.recipe.clone()),
        ..Controls::default()
    };
    run_loop(options, controls, watched, |_, world, _, _| {
        let picture = job.paint(world)?;
        Ok(move |_: Context, canvas: &mut Canvas| picture.paint(canvas))
    })
}

struct Job {
    paintings: Paintings,
    recipe: String,
    /// The folder of the recipe.
    folder: PathBuf,
    /// With the size and the seed of the recipe.
    options: Options,
}

impl Job {
    fn read(arguments: &RecipeArguments, matches: &ArgMatches) -> Result<Self> {
        let file = &arguments.recipe;
        let recipe = fs::read_to_string(file)
            .map_err(|e| anyhow::anyhow!("could not read {}: {}", file.display(), e))?;
        let font = match &arguments.font {
            Some(file) => Font::load(file)?,
            None => {
                let font = include_bytes!("../examples/docs_text/InstrumentSans.ttf");
                Font::from_bytes(&font[..])?
            }
        };
        let paintings = styles::all(&font);
        let mut options = arguments.options.clone();
        let is_set = |name: &str| matches.value_source(name) == Some(ValueSource::CommandLine);
        let world = paintings.world(&recipe, &RecipeOptions::default())?;
        if !is_set("seed") {
            options.world.seed = world.seed;
        }
        if !is_set("width") {
            options.world.width = world.width;
        }
        if !is_set("height") {
            options.world.height = world.height;
        }
        Ok(Self {
            paintings,
            recipe,
            folder: file.parent().unwrap_or(Path::new("")).to_path_buf(),
            options,
        })
    }

    fn paint(&self, world: World) -> Result<Picture> {
        let photos = |name: &str| Image::load(self.folder.join(name));
        let options = RecipeOptions {
            world: Some(world),
            // The size is a wish of the person at the computer, and it can be for a large print.
            limits: Limits {
                pixels: u64::MAX,
                ..Limits::default()
            },
            photos: &photos,
            ..RecipeOptions::default()
        };
        self.paintings.paint(&self.recipe, &options)
    }
}
