// SPDX-License-Identifier: GPL-3.0-only

//! What happens at the end of each line, for listening practice (SUB-065),
//! on top of the pause of SUB-026: the line is played again a few times, its
//! text comes only after the first listening, and playback goes on by itself
//! after a while. Pure logic, on the caller's clock.

use std::time::Duration;

use crate::subtitle_study::PracticeWait;

/// Near an end, mpv's positions can come a little early or late.
const NEAR_MS: i64 = 100;

/// What the user asks of the listening practice, from its panel or the
/// subtitle menu (SUB-066).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListenCommand {
    /// The line once more, from its start to its end.
    Again,
    /// The text of the line hidden for its first listening.
    Reveal,
    /// On to the next line.
    GoOn,
    /// What was written of a dictation; empty to see the line (SUB-067).
    Answer(String),
    /// A choice changed.
    Set(ListenChoice),
    /// No more pauses at the end of each line.
    Stop,
}

/// The choices of the listening practice (SUB-065, SUB-067).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListenChoice {
    /// The text comes only once the line was listened to.
    First(bool),
    /// How many times it is played again.
    Repeats(u8),
    /// The seconds after which playback goes on by itself, 0 for never.
    Wait(u8),
    /// The line is written before it is seen.
    Dictation(bool),
}

/// Where a line is, for the panel (SUB-066).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// It is played, or about to be, for the first time.
    Listen,
    /// It is played again, and will be so many times more.
    Again(u8),
    /// It ended, and the user decides.
    Ended,
    /// It ended, and playback goes on by itself in so many seconds.
    GoingOn(u8),
    /// The user writes what was heard.
    Write,
    /// What the user wrote is compared with the line.
    Compared,
}

impl Phase {
    /// For the harness.
    pub fn name(self) -> &'static str {
        match self {
            Self::Listen => "listen",
            Self::Again(_) => "again",
            Self::Ended => "ended",
            Self::GoingOn(_) => "going-on",
            Self::Write => "write",
            Self::Compared => "compared",
        }
    }
}

/// Where the listening of the current line is.
#[derive(Debug, Clone, Default)]
pub struct Listening {
    /// The start and end of the last line playback stopped at.
    line: Option<(i64, i64)>,
    /// The ends of the lines whose text the user asked for before.
    revealed: Vec<i64>,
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
        if !self.stopped_at(end) {
            self.left = repeats;
        }
        self.line = Some((start, end));
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        self.returning = Some((start, end));
        true
    }

    /// The user wants a line once more: it is played from its start, and
    /// stops at its end.
    pub fn again(&mut self, start: i64, end: i64) {
        self.wait.cancel();
        self.returning = Some((start, end));
    }

    /// The start and end of the last line playback stopped at.
    pub fn line(&self) -> Option<(i64, i64)> {
        self.line
    }

    fn stopped_at(&self, end: i64) -> bool {
        self.line.is_some_and(|(_, e)| e == end)
    }

    /// The text of the lines that end at `ends` is wanted now.
    pub fn reveal(&mut self, ends: Vec<i64>) {
        self.revealed = ends;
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

    /// Whether the line that ends at `end` was listened to once, or its
    /// text asked for: it can be shown.
    pub fn heard(&self, end: i64) -> bool {
        self.stopped_at(end) || self.revealed.contains(&end)
    }

    /// How many times the line is still to be played again.
    pub fn left(&self) -> u8 {
        self.left
    }

    /// Playback goes on by itself in `seconds`; 0 for never.
    pub fn go_on_in(&mut self, now: Duration, seconds: u8) {
        self.wait.schedule(now, u16::from(seconds) * 1000);
    }

    /// Playback goes on at the next tick: there is nothing to do here.
    pub fn go_on_soon(&mut self, now: Duration) {
        self.wait.schedule(now, 1);
    }

    /// The seconds before playback goes on by itself, the one begun
    /// included.
    pub fn seconds_left(&self, now: Duration) -> Option<u8> {
        let ms = self.wait.remaining(now)?;
        Some(u8::try_from(ms.div_ceil(1000)).unwrap_or(u8::MAX))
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

    // T-SUB-066: again by hand from the middle of a line, or once it ended;
    // a text asked for before its line ended
    #[test]
    fn a_line_is_asked_for_again_or_shown() {
        let mut l = Listening::default();
        l.again(1_000, 2_000);
        assert!(l.returning() && !l.heard(2_000));
        l.position(1_000);
        assert!(l.stopped(1_000, 2_000, 1), "its repetition is still due");
        l.position(1_000);
        assert!(!l.stopped(1_000, 2_000, 1));
        assert_eq!(l.line(), Some((1_000, 2_000)));
        l.again(1_000, 2_000);
        l.position(1_000);
        assert!(!l.stopped(1_000, 2_000, 1), "no more by itself");
        assert!(!l.heard(4_000));
        l.reveal(vec![4_000]);
        assert!(l.heard(4_000) && l.heard(2_000));
    }

    // T-SUB-066
    #[test]
    fn the_seconds_left_are_rounded_up() {
        let mut l = Listening::default();
        assert_eq!(l.seconds_left(Duration::ZERO), None);
        l.go_on_in(Duration::from_secs(10), 3);
        let left = |ms| l.seconds_left(Duration::from_millis(ms));
        assert_eq!(
            (left(10_000), left(10_001), left(12_999)),
            (Some(3), Some(3), Some(1))
        );
        l.go_on_soon(Duration::from_secs(20));
        assert!(!l.due(Duration::from_secs(20)));
        assert!(l.due(Duration::from_millis(20_001)));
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
