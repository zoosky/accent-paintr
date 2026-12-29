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
    /// When the first picture was finished.
    first: Option<Instant>,
    /// When the line was written the last time.
    shown: Option<Instant>,
    enabled: bool,
}

/// Lines are filled with spaces, so that nothing of a longer one before stays.
const WIDTH: usize = 60;

impl Progress {
    /// A single picture needs no progress, but frames before it do.
    pub fn new(total: usize, delay: usize) -> Self {
        let enabled = total > 1 || (total == 1 && delay > 0);
        Self {
            total,
            finished: 0,
            first: None,
            shown: None,
            enabled: enabled && stderr().is_terminal(),
        }
    }

    /// Shows a frame that is not saved, because it is before the end of the delay.
    pub fn skip(&mut self, frame: usize, delay: usize) {
        if delay > 0 {
            self.show(|_| format!("frame {} of {} that are not saved", frame, delay));
        }
    }

    /// Counts a finished picture.
    pub fn finish_one(&mut self) {
        self.finished += 1;
        let first = *self.first.get_or_insert_with(Instant::now);
        self.show(|progress| describe(progress.finished, progress.total, first.elapsed()));
    }

    fn show(&mut self, line: impl FnOnce(&Self) -> String) {
        // Writing for each frame would slow down fast paintings.
        let is_due = self
            .shown
            .is_none_or(|shown| shown.elapsed() > Duration::from_millis(100));
        if self.enabled && is_due {
            let _ = write!(stderr(), "\r{:<WIDTH$}", line(self));
            self.shown = Some(Instant::now());
        }
    }

    /// Replaces the progress with a summary.
    pub fn end(mut self, folder: &Path) {
        if self.enabled {
            let line = {
                let s = if self.finished == 1 { "" } else { "s" };
                format!(
                    "saved {} picture{} in {}",
                    self.finished,
                    s,
                    folder.display()
                )
            };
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

/// The time is the one since the first picture was finished. What came before it, such as the setup,
/// says nothing about the rest.
fn describe(finished: usize, total: usize, elapsed: Duration) -> String {
    let mut text = format!("{} of {} pictures", finished, total);
    if elapsed > Duration::from_secs(2) && finished < total {
        let left = elapsed.as_secs_f64() / (finished - 1) as f64 * (total - finished) as f64;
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
        assert_eq!(text(1, 0), "1 of 100 pictures");
        assert_eq!(text(5, 1), "5 of 100 pictures");
        assert_eq!(text(26, 10), "26 of 100 pictures, about 30 s left");
        assert_eq!(text(11, 60), "11 of 100 pictures, about 9 min left");
        assert_eq!(text(2, 100), "2 of 100 pictures, about 2 h 43 min left");
        assert_eq!(text(100, 100), "100 of 100 pictures");
    }
}
