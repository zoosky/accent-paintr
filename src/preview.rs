//! What a person can do in the preview window.

use glium::glutin::event::VirtualKeyCode;
use rand::random;

/// The keys of the preview, for the terminal.
pub const KEYS: &str = "\
Keys: Left and Right for the previous and next seed, R for a random seed,
      Space to pause, Enter to start again, Escape to close";

/// Something that a person asks for with a key.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Action {
    Quit,
    Pause,
    Restart,
    PreviousSeed,
    NextSeed,
    RandomSeed,
}

impl Action {
    pub fn from_key(key: VirtualKeyCode) -> Option<Self> {
        match key {
            VirtualKeyCode::Escape => Some(Self::Quit),
            VirtualKeyCode::Space => Some(Self::Pause),
            VirtualKeyCode::Return | VirtualKeyCode::NumpadEnter => Some(Self::Restart),
            VirtualKeyCode::Left => Some(Self::PreviousSeed),
            VirtualKeyCode::Right => Some(Self::NextSeed),
            VirtualKeyCode::R => Some(Self::RandomSeed),
            _ => None,
        }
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

    /// Goes to the seed that was shown after this one, or else to the next number.
    pub fn next(&mut self) {
        if self.position + 1 == self.seeds.len() {
            self.seeds.push(self.current().saturating_add(1));
        }
        self.position += 1;
    }

    /// Goes to the seed that was shown before this one, or else to the previous number.
    pub fn previous(&mut self) {
        if self.position == 0 {
            self.seeds.insert(0, self.current().saturating_sub(1));
        } else {
            self.position -= 1;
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
            Action::NextSeed => self.next(),
            // Half the possible length keeps the number easy to type.
            Action::RandomSeed => self.jump(random::<u32>().into()),
            Action::Quit | Action::Pause | Action::Restart => {}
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
    fn seeds_count_up_and_down_to_zero() {
        let mut seeds = Seeds::new(1);
        seeds.previous();
        assert_eq!(seeds.current(), 0);
        seeds.previous();
        assert_eq!(seeds.current(), 0);
        let mut seeds = Seeds::new(u64::MAX);
        seeds.next();
        assert_eq!(seeds.current(), u64::MAX);
    }
}
