//! Builds the painting again when its code changes, and replaces the running program with the new one.

use crate::{Result, parameters::Controls, preview};
use anyhow::{anyhow, bail};
use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
    str::{FromStr, Split},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, SystemTime},
};

/// Tells the new program what the old one showed.
const VARIABLE: &str = "ACCENT_PAINTR_RESUME";
/// The parameters from the command line, and those that were changed with sliders.
const PARAMETERS: [&str; 2] = ["ACCENT_PAINTR_PARAMETERS", "ACCENT_PAINTR_CHANGES"];

/// How often the files are checked.
const INTERVAL: Duration = Duration::from_millis(300);

/// What a preview shows.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct State {
    pub seed: u64,
    /// The seed that the program started with. If a person has not changed the seed, the next program
    /// starts with its own, because a recipe file can have another one now.
    pub first_seed: u64,
    /// Whether it shows the colors of the web.
    pub web_colors: bool,
    pub window: WindowState,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct WindowState {
    /// The size of the painting in pixels. If it is another one, the window needs a new size.
    pub picture: (u32, u32),
    /// In the unit that windows are placed with on this system.
    pub size: (f64, f64),
    /// Not all systems tell it.
    pub position: Option<(f64, f64)>,
    pub has_focus: bool,
}

impl State {
    /// Returns what the program before this one showed, if this one has replaced it.
    pub fn resume() -> Option<Self> {
        Self::parse(&env::var(VARIABLE).ok()?)
    }

    /// Returns the parameters of the program before this one: those of the command line, and those
    /// that were changed with sliders.
    pub fn resume_parameters() -> [String; 2] {
        PARAMETERS.map(|name| env::var(name).unwrap_or_default())
    }

    fn parse(text: &str) -> Option<Self> {
        fn next<T: FromStr>(words: &mut Split<char>) -> Option<T> {
            words.next()?.parse().ok()
        }
        let words = &mut text.split(' ');
        let seed = next(words)?;
        let first_seed = next(words)?;
        let web_colors = next(words)?;
        let picture = (next(words)?, next(words)?);
        let size = (next(words)?, next(words)?);
        let has_focus = next(words)?;
        let position = next(words).zip(next(words));
        let window = WindowState {
            picture,
            size,
            position,
            has_focus,
        };
        Some(Self {
            seed,
            first_seed,
            web_colors,
            window,
        })
    }

    fn write(&self) -> String {
        let WindowState {
            picture,
            size,
            position,
            has_focus,
        } = self.window;
        let mut text = format!(
            "{} {} {} {} {} {} {} {}",
            self.seed,
            self.first_seed,
            self.web_colors,
            picture.0,
            picture.1,
            size.0,
            size.1,
            has_focus
        );
        if let Some((x, y)) = position {
            text += &format!(" {} {}", x, y);
        }
        text
    }
}

/// What can change while a preview is open.
#[derive(Debug, Clone)]
pub enum Watched {
    /// The code of the painting, which has to be built.
    Code,
    /// A file that the program reads when it starts.
    Recipe(PathBuf),
}

impl Watched {
    /// How messages name it.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Code => "the code",
            Self::Recipe(_) => "the recipe",
        }
    }
}

/// Watches the code of the running painting, or its recipe.
pub struct Watcher {
    program: PathBuf,
    is_ready: Arc<AtomicBool>,
}

impl Watcher {
    /// If this program has replaced another one, files may have changed since it was built.
    pub fn start(watched: &Watched, is_replacement: bool) -> Result<Self> {
        if !cfg!(unix) {
            bail!("--watch works only on macOS and Linux");
        }
        match watched {
            Watched::Code => Self::watch_code(is_replacement),
            Watched::Recipe(file) => Self::watch_file(file),
        }
    }

    /// The same program reads the file again. So a change of its size or its seed works like a new start.
    fn watch_file(file: &Path) -> Result<Self> {
        let program = env::current_exe()?;
        let is_ready = Arc::new(AtomicBool::new(false));
        // Some editors replace the file, so for a moment there is none.
        let content = |file: &Path| fs::read(file).ok();
        let first = content(file);
        thread::spawn({
            let (file, is_ready) = (file.to_path_buf(), is_ready.clone());
            move || {
                loop {
                    thread::sleep(INTERVAL);
                    let now = content(&file);
                    if now.is_none() || now == first {
                        continue;
                    }
                    // It can be written in several parts.
                    thread::sleep(INTERVAL / 3);
                    if content(&file) == now {
                        is_ready.store(true, Ordering::Relaxed);
                        return;
                    }
                }
            }
        });
        Ok(Self { program, is_ready })
    }

    fn watch_code(is_replacement: bool) -> Result<Self> {
        let program = env::current_exe()?;
        let project = env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
        let list = PathBuf::from([program.as_os_str(), ".d".as_ref()].join("".as_ref()));
        let (Some(project), Some(arguments)) = (project, arguments(&program)) else {
            bail!("--watch works only for paintings that are started with `cargo run`");
        };
        let read_list = move || {
            fs::read_to_string(&list)
                .map_err(|e| anyhow!("could not read the list of files {}: {}", list.display(), e))
        };
        let mut code = Code {
            project,
            files: source_files(&read_list()?),
        };
        let is_ready = Arc::new(AtomicBool::new(false));
        let start = change_time(&program);
        let mut last = code.times();
        let mut is_old = is_replacement || last.values().any(|time| *time > start);
        thread::spawn({
            let (program, is_ready) = (program.clone(), is_ready.clone());
            move || {
                loop {
                    thread::sleep(INTERVAL);
                    let mut now = code.times();
                    let has_changed = now != last;
                    if !has_changed && !std::mem::take(&mut is_old) {
                        continue;
                    }
                    // Editors can save several files, one after the other.
                    loop {
                        thread::sleep(INTERVAL / 3);
                        let next = code.times();
                        if next == now {
                            break;
                        }
                        now = next;
                    }
                    last = now;
                    // Without a change, cargo has nothing to do, or a reason of its own.
                    if has_changed {
                        preview::tell("the code has changed, building it again");
                    }
                    if !build(&code.project, &arguments) {
                        preview::tell("the preview goes on with the old code");
                        continue;
                    }
                    // A file that was saved during the build may be missing in it.
                    if code.times() != last {
                        continue;
                    }
                    if change_time(&program) != start {
                        is_ready.store(true, Ordering::Relaxed);
                        return;
                    }
                    if let Ok(list) = read_list() {
                        code.files = source_files(&list);
                        last = code.times();
                    }
                }
            }
        });
        Ok(Self { program, is_ready })
    }

    /// Whether there is a new program.
    pub fn is_ready(&self) -> bool {
        self.is_ready.load(Ordering::Relaxed)
    }

    /// Replaces this program with the new one. This returns only if it does not work.
    pub fn replace(&self, state: State, controls: &Controls) -> anyhow::Error {
        // The new code may not have the parameters of the command line any more.
        let arguments = controls.remove_from(env::args_os().skip(1));
        let mut command = Command::new(&self.program);
        command.args(arguments).env(VARIABLE, state.write());
        command.envs(PARAMETERS.into_iter().zip(controls.changes()));
        run_instead(command)
    }
}

/// Waits for a change after a mistake that comes before the window, and then starts it. The new
/// program gets the same state as this one.
pub fn start_again(watched: &Watched) -> ! {
    let error = match Watcher::start(watched, true) {
        Ok(watcher) => {
            while !watcher.is_ready() {
                thread::sleep(INTERVAL);
            }
            let mut command = Command::new(&watcher.program);
            command.args(env::args_os().skip(1));
            run_instead(command)
        }
        Err(e) => e,
    };
    eprintln!("Error: {:?}", error);
    std::process::exit(1);
}

/// Replaces this program. This returns only if it does not work.
#[cfg(unix)]
fn run_instead(mut command: Command) -> anyhow::Error {
    let error = std::os::unix::process::CommandExt::exec(&mut command);
    anyhow!("could not start the new code: {}", error)
}

#[cfg(not(unix))]
fn run_instead(_: Command) -> anyhow::Error {
    anyhow!("this system cannot replace programs")
}

/// Runs cargo, which prints the errors. Returns whether it worked.
fn build(project: &Path, arguments: &[OsString]) -> bool {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--quiet", "--manifest-path"])
        .arg(project.join("Cargo.toml"))
        .args(arguments)
        .status();
    match status {
        Ok(status) => status.success(),
        Err(e) => {
            eprintln!("could not start cargo: {}", e);
            false
        }
    }
}

/// Returns the arguments for `cargo build` that make this program, or nothing if cargo did not make
/// it. Its path is `target/debug/examples/name`, for example.
fn arguments(program: &Path) -> Option<Vec<OsString>> {
    let name = program.file_name()?;
    let mut folder = program.parent()?;
    let is_example = folder.ends_with("examples");
    if is_example {
        folder = folder.parent()?;
    }
    let profile = folder.file_name()?;
    // With `--target`, there is a folder for the system in between.
    let mut target = folder.parent()?;
    let mut system = None;
    let is_target = |folder: &Path| folder.join("CACHEDIR.TAG").is_file();
    if !is_target(target) {
        system = Some(target.file_name()?);
        target = target.parent()?;
        if !is_target(target) {
            return None;
        }
    }

    let mut arguments: Vec<OsString> = vec![];
    let mut add = |option: &str, value: OsString| arguments.extend([option.into(), value]);
    add(if is_example { "--example" } else { "--bin" }, name.into());
    add(
        "--profile",
        match profile.to_str() {
            Some("debug") => "dev".into(),
            _ => profile.into(),
        },
    );
    add("--target-dir", target.into());
    if let Some(system) = system {
        add("--target", system.into());
    }
    Some(arguments)
}

struct Code {
    project: PathBuf,
    /// What the program was built from.
    files: Vec<PathBuf>,
}

impl Code {
    /// Returns when the files were changed. If a new file has a mistake, it is not in the list of
    /// cargo yet, so this looks for more Rust files in the same folders.
    fn times(&self) -> BTreeMap<PathBuf, Option<SystemTime>> {
        let time = |path: PathBuf| {
            let time = change_time(&path);
            (path, time)
        };
        let mut times: BTreeMap<_, _> = self.files.iter().cloned().map(time).collect();
        times.extend([time(self.project.join("Cargo.toml"))]);
        let mut folders: Vec<_> = self.files.iter().filter_map(|file| file.parent()).collect();
        folders.sort();
        folders.dedup();
        for folder in folders {
            for path in rust_files(folder) {
                times.entry(path.clone()).or_insert_with(|| time(path).1);
            }
        }
        times
    }
}

/// Returns the Rust files in a folder, and in the ones directly in it.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let list = |folder: &Path| -> Vec<PathBuf> {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).collect()
    };
    let is_rust = |path: &PathBuf| path.extension().is_some_and(|end| end == "rs");
    let (mut files, others): (Vec<_>, Vec<_>) = list(folder).into_iter().partition(is_rust);
    for folder in others.iter().filter(|path| path.is_dir()) {
        files.extend(list(folder).into_iter().filter(is_rust));
    }
    files
}

fn change_time(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|data| data.modified()).ok()
}

/// Reads the list that cargo writes, such as `target/debug/name: src/main.rs src/a\ b.rs`.
fn source_files(list: &str) -> Vec<PathBuf> {
    let Some((_, files)) = list.lines().next().and_then(|line| line.split_once(": ")) else {
        return vec![];
    };
    // Spaces in names have a backslash.
    let files = files.replace("\\ ", "\0");
    files
        .split(' ')
        .filter(|file| !file.is_empty())
        .map(|file| file.replace('\0', " ").into())
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn states_are_the_same_after_a_restart() {
        for position in [None, Some((-1200.5, 40.))] {
            let state = State {
                seed: u64::MAX,
                first_seed: 3,
                web_colors: true,
                window: WindowState {
                    picture: (512, 650),
                    size: (1024., 1300.25),
                    position,
                    has_focus: true,
                },
            };
            assert_eq!(State::parse(&state.write()), Some(state));
        }
        assert_eq!(State::parse("1 2 3"), None);
    }

    #[test]
    fn the_files_of_a_program_are_found() {
        let list = "/a b/target/debug/x: /a\\ b/src/main.rs /a\\ b/src/wave.frag\n\nmore: c\n";
        assert_eq!(
            source_files(list),
            [
                Path::new("/a b/src/main.rs"),
                Path::new("/a b/src/wave.frag")
            ]
        );
        assert!(source_files("").is_empty());
    }

    #[test]
    fn programs_are_built_with_the_same_arguments() {
        let target = env::temp_dir().join(format!("accent-paintr-watch-{}", std::process::id()));
        fs::create_dir_all(&target).unwrap();
        let text = |program: &str| {
            let arguments = arguments(&target.join(program))?;
            let words = arguments.iter().map(|word| word.to_str().unwrap());
            let folder = target.to_str().unwrap();
            Some(words.collect::<Vec<_>>().join(" ").replace(folder, "T"))
        };
        assert_eq!(text("debug/moon"), None);
        fs::write(target.join("CACHEDIR.TAG"), "").unwrap();
        let expected = [
            ("debug/moon", "--bin moon --profile dev --target-dir T"),
            (
                "release/examples/moon",
                "--example moon --profile release --target-dir T",
            ),
            (
                "aarch64-apple-darwin/fast/moon",
                "--bin moon --profile fast --target-dir T --target aarch64-apple-darwin",
            ),
        ];
        for (program, arguments) in expected {
            assert_eq!(text(program).as_deref(), Some(arguments));
        }
        fs::remove_dir_all(&target).unwrap();
    }
}
