//! What a person can do in the preview window.

use rand::random;
use std::{
    collections::HashSet,
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
};
use winit::{
    event::{ElementState, WindowEvent},
    keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey},
};

/// The keys of the preview, for the terminal.
pub const KEYS: &str = "\
Keys: Left and Right for the previous and next seed, R for a random seed,
      S to save, Space to pause, Enter to start again, Escape to close,
      W to switch the view between print colors and web colors,
      C to copy the values as a recipe";

/// Prints a line in the terminal. It does not matter if nobody reads it.
pub fn tell(line: &str) {
    let _ = writeln!(io::stdout(), "{}", line);
}

/// Returns the largest size with the proportions of the picture that fits into the space.
pub fn fit(picture: (u32, u32), space: (u32, u32)) -> (u32, u32) {
    let (width, height) = (f64::from(picture.0), f64::from(picture.1));
    let scale = (f64::from(space.0) / width).min(f64::from(space.1) / height);
    let side = |length: f64, space: u32| {
        let side = (length * scale).round() as u32;
        // A window has whole pixels, so its proportions can be off by one.
        if side + 1 >= space { space } else { side }
    };
    (side(width, space.0).max(1), side(height, space.1).max(1))
}

/// Writes a file named after the seed and the frame, and returns its path. It never replaces a file,
/// but adds a number to the name instead.
pub fn write_new_file(
    folder: &Path,
    seed: u64,
    frame: usize,
    extension: &str,
    content: &[u8],
) -> io::Result<PathBuf> {
    let mut path = folder.join(format!("{}_{}.{}", seed, frame, extension));
    for number in 2.. {
        match File::options().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(content) {
                    // Part of a picture is of no use.
                    let _ = std::fs::remove_file(&path);
                    return Err(e);
                }
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                path = folder.join(format!("{}_{}_{}.{}", seed, frame, number, extension));
            }
            Err(e) => return Err(e),
        }
    }
    Ok(path)
}

/// Something that a person asks for with a key.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Action {
    Quit,
    Save,
    Pause,
    Restart,
    PreviousSeed,
    NextSeed,
    RandomSeed,
    /// Switches the view between print colors and web colors.
    WebColors,
    /// Copies the seed, the size and the parameters as a recipe.
    Copy,
    /// Goes on with the new code.
    Replace,
    /// Shows or hides the sliders.
    Parameters,
    /// Paints again with new values of the sliders.
    Change,
}

impl Action {
    /// Returns the action for what is written on a key, or for its place on keyboards without Latin
    /// letters.
    fn from_key(key: &Key, place: PhysicalKey) -> Option<Self> {
        match key {
            Key::Named(NamedKey::Escape) => Some(Self::Quit),
            Key::Named(NamedKey::Space) => Some(Self::Pause),
            Key::Named(NamedKey::Enter) => Some(Self::Restart),
            Key::Named(NamedKey::ArrowLeft) => Some(Self::PreviousSeed),
            Key::Named(NamedKey::ArrowRight) => Some(Self::NextSeed),
            Key::Character(letter) if letter.is_ascii() => {
                match letter.to_ascii_lowercase().as_str() {
                    "s" => Some(Self::Save),
                    "r" => Some(Self::RandomSeed),
                    "p" => Some(Self::Parameters),
                    "w" => Some(Self::WebColors),
                    "c" => Some(Self::Copy),
                    " " => Some(Self::Pause),
                    _ => None,
                }
            }
            Key::Character(_) => match place {
                PhysicalKey::Code(KeyCode::KeyS) => Some(Self::Save),
                PhysicalKey::Code(KeyCode::KeyR) => Some(Self::RandomSeed),
                PhysicalKey::Code(KeyCode::KeyP) => Some(Self::Parameters),
                PhysicalKey::Code(KeyCode::KeyW) => Some(Self::WebColors),
                PhysicalKey::Code(KeyCode::KeyC) => Some(Self::Copy),
                _ => None,
            },
            _ => None,
        }
    }
}

/// The keys that are held down.
#[derive(Debug, Default)]
pub struct Keys {
    held: HashSet<PhysicalKey>,
    modifiers: ModifiersState,
}

impl Keys {
    /// Returns what the person asks for with this event.
    pub fn read(&mut self, event: &WindowEvent) -> Option<Action> {
        match event {
            WindowEvent::CloseRequested => Some(Action::Quit),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                None
            }
            WindowEvent::Focused(false) => {
                *self = Self::default();
                None
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => match event.state {
                ElementState::Pressed => {
                    self.press(&event.logical_key, event.physical_key, *is_synthetic)
                }
                ElementState::Released => {
                    self.held.remove(&event.physical_key);
                    None
                }
            },
            _ => None,
        }
    }

    /// Only the first press counts, because a key that is held down repeats it. Synthetic presses
    /// are of keys that were already down when the window got the focus. Shortcuts with other keys
    /// belong to the desktop.
    fn press(&mut self, key: &Key, place: PhysicalKey, is_synthetic: bool) -> Option<Action> {
        let shortcut = ModifiersState::CONTROL | ModifiersState::ALT | ModifiersState::SUPER;
        if self.modifiers.intersects(shortcut) || !self.held.insert(place) || is_synthetic {
            return None;
        }
        Action::from_key(key, place)
    }
}

/// The current seed, and the ones before and after it.
#[derive(Debug)]
pub struct Seeds {
    seeds: Vec<u64>,
    position: usize,
}

impl Seeds {
    pub fn new(seed: u64) -> Self {
        Self {
            seeds: vec![seed],
            position: 0,
        }
    }

    pub fn current(&self) -> u64 {
        self.seeds[self.position]
    }

    /// Goes to the seed that was shown after this one, or else to the next number. Returns whether
    /// there is one.
    pub fn next(&mut self) -> bool {
        if self.position + 1 == self.seeds.len() {
            match self.current().checked_add(1) {
                Some(seed) => self.seeds.push(seed),
                None => return false,
            }
        }
        self.position += 1;
        true
    }

    /// Goes to the seed that was shown before this one, or else to the previous number, if there is
    /// one.
    fn previous(&mut self) {
        if self.position > 0 {
            self.position -= 1;
        } else if let Some(seed) = self.current().checked_sub(1) {
            self.seeds.insert(0, seed);
        }
    }

    /// Goes to a new seed. The way back leads to the current one.
    fn jump(&mut self, seed: u64) {
        self.seeds.truncate(self.position + 1);
        self.seeds.push(seed);
        self.position += 1;
    }

    /// Changes the seed as the action asks.
    pub fn apply(&mut self, action: Action) {
        match action {
            Action::PreviousSeed => self.previous(),
            Action::NextSeed => {
                self.next();
            }
            // Half the possible length keeps the number easy to type.
            Action::RandomSeed => self.jump(random::<u32>().into()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_way_back_leads_to_the_seeds_before() {
        let mut seeds = Seeds::new(7);
        seeds.apply(Action::RandomSeed);
        let random = seeds.current();
        seeds.apply(Action::NextSeed);
        assert_eq!(seeds.current(), random + 1);
        seeds.apply(Action::PreviousSeed);
        assert_eq!(seeds.current(), random);
        seeds.apply(Action::PreviousSeed);
        assert_eq!(seeds.current(), 7);
        // And forward again, to the same random seed.
        seeds.apply(Action::NextSeed);
        assert_eq!(seeds.current(), random);
        seeds.apply(Action::Restart);
        assert_eq!(seeds.current(), random);
    }

    #[test]
    fn seeds_stop_at_the_ends() {
        let mut seeds = Seeds::new(1);
        for _ in 0..3 {
            seeds.previous();
        }
        assert_eq!(seeds.current(), 0);
        assert!(seeds.next());
        assert_eq!(seeds.current(), 1);

        let mut seeds = Seeds::new(u64::MAX);
        assert!(!seeds.next());
        assert_eq!(seeds.current(), u64::MAX);
    }

    #[test]
    fn pictures_fit_with_their_proportions() {
        // Too wide, too high, and just right.
        assert_eq!(fit((400, 500), (1000, 500)), (400, 500));
        assert_eq!(fit((400, 500), (200, 900)), (200, 250));
        assert_eq!(fit((4000, 5000), (800, 1000)), (800, 1000));
        // Rounding leaves no line at the edge.
        assert_eq!(fit((512, 650), (301, 383)), (301, 383));
        // Minimized, or extremely narrow.
        assert_eq!(fit((4000, 5000), (0, 0)), (1, 1));
        assert_eq!(fit((10000, 1), (100, 100)), (100, 1));
    }

    #[test]
    fn saving_never_overwrites() {
        let folder =
            std::env::temp_dir().join(format!("accent-paintr-free-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in ["7_12.png", "7_12_2.png", "7_12_3.png"] {
            let file = write_new_file(&folder, 7, 12, "png", name.as_bytes()).unwrap();
            assert_eq!(file, folder.join(name));
        }
        let first = std::fs::read_to_string(folder.join("7_12.png")).unwrap();
        assert_eq!(first, "7_12.png");
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(write_new_file(&folder, 7, 12, "png", b"").is_err());
    }

    #[test]
    fn only_deliberate_presses_count() {
        let mut keys = Keys::default();
        let right = PhysicalKey::Code(KeyCode::ArrowRight);
        let press = |keys: &mut Keys, is_synthetic| {
            keys.press(&Key::Named(NamedKey::ArrowRight), right, is_synthetic)
        };
        assert_eq!(press(&mut keys, false), Some(Action::NextSeed));
        // Held down.
        assert_eq!(press(&mut keys, false), None);
        keys.held.clear();
        // Already down when the window got the focus, and then repeated.
        assert_eq!(press(&mut keys, true), None);
        assert_eq!(press(&mut keys, false), None);
        keys.held.clear();
        // A shortcut of the desktop.
        keys.modifiers = ModifiersState::CONTROL | ModifiersState::ALT;
        assert_eq!(press(&mut keys, false), None);
        keys.modifiers = ModifiersState::SHIFT;
        assert_eq!(press(&mut keys, false), Some(Action::NextSeed));
    }

    #[test]
    fn letters_work_on_every_keyboard() {
        let action = |letter: &str, place| {
            Action::from_key(&Key::Character(letter.into()), PhysicalKey::Code(place))
        };
        assert_eq!(action("s", KeyCode::KeyS), Some(Action::Save));
        assert_eq!(action("S", KeyCode::KeyS), Some(Action::Save));
        // The Dvorak layout has other letters in these places.
        assert_eq!(action("o", KeyCode::KeyS), None);
        assert_eq!(action("r", KeyCode::KeyO), Some(Action::RandomSeed));
        assert_eq!(action("w", KeyCode::KeyW), Some(Action::WebColors));
        assert_eq!(action("c", KeyCode::KeyC), Some(Action::Copy));
        // A Cyrillic layout.
        assert_eq!(action("\u{446}", KeyCode::KeyW), Some(Action::WebColors));
        assert_eq!(action("\u{44b}", KeyCode::KeyS), Some(Action::Save));
    }
}
