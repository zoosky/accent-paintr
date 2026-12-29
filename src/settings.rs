//! What a PNG file says about how it was painted.

use crate::Options;
use std::{env, process::Command, sync::OnceLock};

/// Returns names and values. People publish these files, so there are no names of people or folders.
pub fn describe(
    options: &Options,
    frame: usize,
    commit: Option<&str>,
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
        ("Settings", arguments(options, frame)),
    ];
    if let Some(commit) = commit {
        texts.push(("Commit", commit.to_string()));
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
    // A painting can use the number of frames, so it stays. Without one, a single frame is saved.
    let delay = match world.frames {
        Some(frames) => {
            add("frames", &frames);
            options.delay
        }
        None => frame.saturating_sub(1),
    };
    if delay > 0 {
        add("delay", &delay);
    }
    if options.keep_paint {
        text += " --keep-paint";
    }
    text
}

/// Returns the git commit of the painting, with `-dirty` if there are changes that are not in it.
///
/// Only cargo says where the project of the painting is. The current folder can be another one.
pub fn commit() -> Option<&'static str> {
    static COMMIT: OnceLock<Option<String>> = OnceLock::new();
    let find = || {
        let output = Command::new("git")
            .arg("-C")
            .arg(env::var_os("CARGO_MANIFEST_DIR")?)
            // Without tags, because their names can say anything.
            .args([
                "describe",
                "--always",
                "--dirty",
                "--abbrev=40",
                "--exclude=*",
            ])
            .output()
            .ok()?;
        let commit = String::from_utf8(output.stdout).ok()?.trim().to_string();
        (output.status.success() && !commit.is_empty()).then_some(commit)
    };
    COMMIT.get_or_init(find).as_deref()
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
        let args = "--seed 7 --width 210.5 --height 297 --size 21x29.7cm --dpi 150 --bits 16 \
                    --frames_per_second 10 --frames 5 --delay 2 --keep-paint";
        let args: Vec<_> = args.split(' ').collect();
        let text = settings(&args, 4);
        assert_eq!(text, args.join(" ").replace("21x29.7cm", "210x297mm"));
    }
}
