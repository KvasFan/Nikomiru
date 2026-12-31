// SPDX-License-Identifier: GPL-3.0-only

//! What happens at the end of each line, for listening practice (SUB-065),
//! on top of the pause of SUB-026: the line is played again a few times, its
//! text comes only after the first listening, and playback goes on by itself
//! after a while. Pure logic, on the caller's clock.

use std::time::Duration;

use crate::subtitle_study::PracticeWait;

/// Near an end, mpv's positions can come a little early or late.
const NEAR_MS: i64 = 100;

/// Where the listening of the current line is.
#[derive(Debug, Clone, Default)]
pub struct Listening {
    /// The end of the last line playback stopped at.
    line: Option<i64>,
    /// How many times it is still to be played again.
    left: u8,
    /// The start and end of the line playback is going back into.
    returning: Option<(i64, i64)>,
    wait: PracticeWait,
}

impl Listening {
    /// Playback stopped at the end of a line, `start..end`: whether to play
    /// it again. A line stopped at again without another in between was
    /// already repeated.
    pub fn stopped(&mut self, start: i64, end: i64, repeats: u8) -> bool {
        self.wait.cancel();
        if self.line != Some(end) {
            self.line = Some(end);
            self.left = repeats;
        }
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        self.returning = Some((start, end));
        true
    }

    /// A position reported by the player: it left the line's end.
    pub fn position(&mut self, pos: i64) {
        if let Some((start, end)) = self.returning
            && (pos < end - NEAR_MS || pos <= start + NEAR_MS / 2 || pos > end + NEAR_MS)
        {
            self.returning = None;
        }
    }

    /// Playback was sent back to the line's start and has not got there:
    /// the stop at its end stays.
    pub fn returning(&self) -> bool {
        self.returning.is_some()
    }

    /// Whether the line that ends at `end` was listened to once: its text
    /// can be shown.
    pub fn heard(&self, end: i64) -> bool {
        self.line == Some(end)
    }

    /// How many times the line is still to be played again.
    pub fn left(&self) -> u8 {
        self.left
    }

    /// Playback goes on by itself in `seconds`; 0 for never.
    pub fn go_on_in(&mut self, now: Duration, seconds: u8) {
        self.wait.schedule(now, u16::from(seconds) * 1000);
    }

    /// The user took over: playback does not go on by itself.
    pub fn touched(&mut self) {
        self.wait.cancel();
    }

    /// A wait is running.
    pub fn waiting(&self) -> bool {
        self.wait.pending()
    }

    /// The wait is over, told once.
    pub fn due(&mut self, now: Duration) -> bool {
        self.wait.take_due(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-SUB-065
    #[test]
    fn a_line_is_repeated_then_stays() {
        let mut l = Listening::default();
        assert!(!l.heard(2_000));
        assert!(l.stopped(1_000, 2_000, 2));
        assert!(l.heard(2_000) && l.returning());
        // late positions at the end, then the line from its start
        l.position(1_960);
        assert!(l.returning());
        l.position(1_010);
        assert!(!l.returning());
        assert!(l.stopped(1_000, 2_000, 2));
        l.position(1_000);
        assert!(!l.stopped(1_000, 2_000, 2), "twice, then it stays");
        // played again by hand: no more repetitions, the text stays
        assert!(!l.stopped(1_000, 2_000, 2));
        assert!(l.heard(2_000));
        // the next line starts over
        assert!(!l.heard(4_000));
        assert!(l.stopped(3_000, 4_000, 1));
        assert!(!l.heard(2_000));
        // sought elsewhere before getting there
        l.position(9_000);
        assert!(!l.returning());
        // no repetitions asked for
        assert!(!l.stopped(5_000, 6_000, 0));
        assert!(l.heard(6_000));
    }

    // T-SUB-065: a line shorter than the margin is not waited for for ever
    #[test]
    fn a_very_short_line_is_returned_to() {
        let mut l = Listening::default();
        assert!(l.stopped(1_000, 1_080, 1));
        l.position(1_000);
        assert!(!l.returning());
    }

    // T-SUB-065
    #[test]
    fn playback_goes_on_once_unless_touched() {
        let at = Duration::from_secs;
        let mut l = Listening::default();
        l.go_on_in(at(10), 0);
        assert!(!l.waiting());
        l.go_on_in(at(10), 3);
        assert!(l.waiting() && !l.due(at(12)));
        assert!(l.due(at(13)) && !l.due(at(14)));
        l.go_on_in(at(20), 3);
        l.touched();
        assert!(!l.due(at(30)));
        l.go_on_in(at(40), 3);
        l.stopped(0, 1_000, 1);
        assert!(!l.due(at(50)), "another stop takes its place");
    }
}
