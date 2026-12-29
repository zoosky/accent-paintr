//! How far an export is.

use std::{
    io::{IsTerminal, Write, stderr},
    path::Path,
    time::{Duration, Instant},
};

/// Shows in the terminal how many pictures are finished. Scripts and files get nothing.
pub struct Progress {
    total: usize,
    finished: usize,
    start: Instant,
    /// When the line was written the last time.
    shown: Option<Instant>,
    enabled: bool,
}

/// Lines are filled with spaces, so that nothing of a longer one before stays.
const WIDTH: usize = 60;

impl Progress {
    /// A single picture needs no progress.
    pub fn new(total: usize) -> Self {
        Self {
            total,
            finished: 0,
            start: Instant::now(),
            shown: None,
            enabled: total > 1 && stderr().is_terminal(),
        }
    }

    /// Counts a finished picture.
    pub fn finish_one(&mut self) {
        self.finished += 1;
        // Writing for each frame would slow down fast paintings.
        let is_due = self
            .shown
            .is_none_or(|shown| shown.elapsed() > Duration::from_millis(100));
        if self.enabled && is_due {
            let line = describe(self.finished, self.total, self.start.elapsed());
            let _ = write!(stderr(), "\r{:<WIDTH$}", line);
            self.shown = Some(Instant::now());
        }
    }

    /// Replaces the progress with a summary.
    pub fn end(mut self, folder: &Path) {
        if self.enabled {
            let line = format!("saved {} pictures in {}", self.finished, folder.display());
            let _ = writeln!(stderr(), "\r{:<WIDTH$}", line);
            self.shown = None;
        }
    }
}

/// After an error, its message gets its own line.
impl Drop for Progress {
    fn drop(&mut self) {
        if self.shown.is_some() {
            let _ = writeln!(stderr());
        }
    }
}

fn describe(finished: usize, total: usize, elapsed: Duration) -> String {
    let mut text = format!("{} of {} pictures", finished, total);
    // The first pictures say little about the rest.
    if elapsed > Duration::from_secs(2) && finished < total {
        let left = elapsed.as_secs_f64() / finished as f64 * (total - finished) as f64;
        text += &format!(", about {} left", duration(left));
    }
    text
}

fn duration(seconds: f64) -> String {
    let seconds = seconds.ceil() as u64;
    match seconds {
        0..60 => format!("{} s", seconds),
        60..3600 => format!("{} min", seconds.div_ceil(60)),
        _ => format!("{} h {} min", seconds / 3600, seconds % 3600 / 60),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_time_left_follows_the_time_so_far() {
        let text = |finished, seconds| describe(finished, 100, Duration::from_secs(seconds));
        assert_eq!(text(1, 1), "1 of 100 pictures");
        assert_eq!(text(25, 10), "25 of 100 pictures, about 30 s left");
        assert_eq!(text(10, 60), "10 of 100 pictures, about 9 min left");
        assert_eq!(text(1, 100), "1 of 100 pictures, about 2 h 45 min left");
        assert_eq!(text(100, 100), "100 of 100 pictures");
    }
}
