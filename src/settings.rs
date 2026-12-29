//! What a PNG file says about how it was painted.

use crate::{FileFormat, Options};
use std::{
    cell::Cell,
    env,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

/// Returns names and values. People publish these files, so there are no names of people or folders.
pub fn describe(
    options: &Options,
    frame: usize,
    commit: Option<&Commit>,
    parameters: &str,
) -> Vec<(&'static str, String)> {
    let world = &options.world;
    let mut texts = vec![
        (
            "Software",
            format!("accent-paintr {}", env!("CARGO_PKG_VERSION")),
        ),
        ("Seed", world.seed.to_string()),
        ("Frame", frame.to_string()),
        ("Width", world.width.to_string()),
        ("Height", world.height.to_string()),
        ("Scale", world.scale.to_string()),
    ];
    // Exports start with frame 1.
    if frame > 0 {
        let mut settings = arguments(options, frame);
        if !parameters.is_empty() {
            settings += &format!(" {}", parameters);
        }
        texts.push(("Settings", settings));
    }
    if !parameters.is_empty() {
        texts.push(("Parameters", parameters.to_string()));
    }
    if let Some(commit) = commit {
        texts.push(("Commit", commit.describe()));
    }
    texts
}

/// Returns names and values for a video of all frames.
pub fn describe_video(
    options: &Options,
    commit: Option<&Commit>,
    parameters: &str,
) -> Vec<(&'static str, String)> {
    let mut texts = describe(options, options.delay + 1, commit, parameters);
    texts.retain(|(name, _)| *name != "Frame");
    for (name, text) in &mut texts {
        if *name == "Settings" {
            *text += &format!(" --format {}", options.format.extension());
            if options.brainstorm {
                *text += " --brainstorm";
            }
        }
    }
    texts
}

/// Returns the options that paint the same picture again. They save it with the same frame number.
fn arguments(options: &Options, frame: usize) -> String {
    let world = &options.world;
    let mut text = format!(
        "--seed {} --width {} --height {}",
        world.seed, world.width, world.height
    );
    let mut add = |name: &str, value: &dyn ToString| {
        text += &format!(" --{} {}", name, value.to_string());
    };
    match &options.size {
        Some(size) => add("size", &format!("{}x{}mm", size.width, size.height)),
        None => add("scale", &world.scale),
    }
    if let Some(dpi) = &options.dpi {
        add("dpi", dpi);
    }
    add("bits", &options.bits);
    add("frames_per_second", &world.framerate);
    // Without a number of frames, only the first one after the delay is saved. The preview also shows
    // the frames before the end of the delay.
    let delay = match world.frames {
        Some(frames) => {
            add("frames", &frames);
            options.delay.min(frame.saturating_sub(1))
        }
        None => frame.saturating_sub(1),
    };
    if delay > 0 {
        add("delay", &delay);
    }
    if options.format == FileFormat::Svg {
        text += " --format svg";
    }
    if options.keep_paint {
        text += " --keep-paint";
    }
    text
}

/// The git commit of the painting when it was started.
pub struct Commit {
    folder: PathBuf,
    id: String,
    /// Whether there are changes that are not in the commit, and when this was checked.
    dirty: Cell<(bool, Instant)>,
}

impl Commit {
    /// Returns nothing if the painting was not started with cargo, or has no commit. Only cargo says
    /// where its project is. The current folder can be another one.
    pub fn find() -> Option<Self> {
        let folder = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR")?);
        let id = git(&folder, &["rev-parse", "HEAD"])?.trim().to_string();
        let dirty = Cell::new((is_dirty(&folder, &id), Instant::now()));
        Some(Self { folder, id, dirty })
    }

    /// Returns the commit, with `-dirty` if there are changes that are not in it. A person can edit
    /// shaders while the painting runs, so this checks again, but not for every frame of a video.
    pub fn describe(&self) -> String {
        let (mut dirty, checked) = self.dirty.get();
        // The Rust code is the one from the start, so it stays dirty.
        if !dirty && checked.elapsed() > Duration::from_secs(1) {
            dirty = is_dirty(&self.folder, &self.id);
            self.dirty.set((dirty, Instant::now()));
        }
        format!("{}{}", self.id, if dirty { "-dirty" } else { "" })
    }
}

fn git(folder: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    output.status.success().then_some(text)
}

/// Whether the project has other code than the commit.
fn is_dirty(folder: &Path, id: &str) -> bool {
    let head = git(folder, &["rev-parse", "HEAD"]);
    let status = git(folder, &["status", "--porcelain", "--untracked-files=all"]);
    head.is_none_or(|head| head.trim() != id)
        || status.is_none_or(|status| status.lines().any(is_change))
}

/// Whether a line of `git status` is a change of the code. Saved pictures are not.
fn is_change(line: &str) -> bool {
    let code = [".rs", ".toml", ".frag", ".vert", ".glsl"];
    line.strip_prefix("?? ").is_none_or(|new| {
        let new = new.trim_end_matches('"');
        code.iter().any(|end| new.ends_with(end))
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use clap::Parser;

    fn settings(args: &[&str], frame: usize) -> String {
        arguments(&Options::parse_from([&["test"], args].concat()), frame)
    }

    #[test]
    fn settings_have_all_that_changes_the_picture() {
        assert_eq!(
            settings(&[], 1),
            "--seed 0 --width 512 --height 650 --scale 1 --bits 8 --frames_per_second 24"
        );
        // Frame 30 of a preview is the first one after a delay of 29.
        assert!(settings(&[], 30).ends_with(" --delay 29"));
        // A preview before the end of the delay.
        let early = settings(&["--frames", "100", "--delay", "50"], 30);
        assert!(early.ends_with(" --frames 100 --delay 29"));
        let args = "--seed 7 --width 210.5 --height 297 --size 21x29.7cm --dpi 150 --bits 16 \
                    --frames_per_second 10 --frames 5 --delay 2 --keep-paint";
        let args: Vec<_> = args.split(' ').collect();
        let text = settings(&args, 4);
        assert_eq!(text, args.join(" ").replace("21x29.7cm", "210x297mm"));
    }

    #[test]
    fn frame_0_has_no_settings() {
        let options = Options::parse_from(["test"]);
        let has_settings = |frame| {
            let texts = describe(&options, frame, None, "");
            texts.iter().any(|(name, _)| *name == "Settings")
        };
        assert!(!has_settings(0));
        assert!(has_settings(1));
    }

    #[test]
    fn new_code_makes_a_commit_dirty() {
        assert!(is_change(" M src/main.rs"));
        assert!(is_change(" D picture.png"));
        assert!(is_change("?? examples/new.rs"));
        assert!(is_change("?? \"with space.frag\""));
        assert!(!is_change("?? 7_12.png"));
    }
}
