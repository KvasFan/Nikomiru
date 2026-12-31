// SPDX-License-Identifier: GPL-3.0-only

//! The session's side of what happens at the end of each line (SUB-065), of
//! its panel (SUB-066) and of dictation (SUB-067).

use super::{Obscure, STOP_SLACK_MS, Session};
use crate::dictation::{Dictation, can_be_written};
use crate::listening::{ListenChoice, ListenCommand, Phase};

impl Session {
    /// Playback has just stopped: when it is at the end of a line, the line
    /// is played again or the wait starts, as the user chose.
    pub(super) fn line_end(&mut self) {
        let c = &self.services.config.subtitles;
        if !c.auto_pause || self.replaying || self.practice.is_some() || self.popups.is_open() {
            return;
        }
        let pos = self.position_ms();
        let Some(end) = self.auto_pause_end.filter(|end| pos >= end - STOP_SLACK_MS) else {
            return;
        };
        let (repeats, wait) = (c.line_repeats, c.line_wait);
        let t = self.subs.timeline();
        let start = t
            .cues()
            .iter()
            .filter(|q| q.end_ms + t.delay_ms == end)
            .map(|q| (q.start_ms + t.delay_ms).max(0))
            .min()
            .unwrap_or(pos);
        if self.listening.stopped(start, end, repeats) {
            let p = &self.services.player;
            let sent = p
                .stop_at(Some(end as f64 / 1000.0))
                .and_then(|()| p.seek_absolute(start as f64 / 1000.0))
                .and_then(|()| p.set_pause(false));
            if let Err(e) = sent {
                tracing::warn!("the line again: {e}");
                self.listening = Default::default();
            }
            return;
        }
        let now = self.services.clock.monotonic();
        if !self.services.config.subtitles.dictation {
            self.listening.go_on_in(now, wait);
            return;
        }
        if self.dictation.as_ref().is_some_and(|d| d.span.1 == end) {
            // listened to once more: the user is still at it
            return;
        }
        let line = self.line_text_at(end);
        if can_be_written(&line) {
            // both are split into words before the answer comes
            self.words.ask(&line);
            self.dictation = Some(Dictation::new((start, end), line));
        } else {
            self.dictation = None;
            self.listening.go_on_soon(now);
        }
    }

    /// The text of the lines that end at `end`.
    fn line_text_at(&self, end: i64) -> String {
        let t = self.subs.timeline();
        let lines: Vec<&str> = t
            .cues()
            .iter()
            .filter(|q| q.end_ms + t.delay_ms == end)
            .map(|q| q.plain_text.trim())
            .collect();
        lines.join("\n")
    }

    /// Playback goes on by itself once the wait at a line's end is over; the
    /// pointer over the text, which is being read, holds it.
    pub(super) fn line_go_on(&mut self) {
        if !self.listening.waiting() || (self.subs.hovered && !self.popups.is_open()) {
            return;
        }
        if !self.view.loaded
            || !self.view.paused
            || self.popups.is_open()
            || !self.services.config.subtitles.auto_pause
        {
            self.listening.touched();
        } else if self.listening.due(self.services.clock.monotonic()) {
            let _ = self.services.player.set_pause(false);
        }
    }

    /// The user did something: playback waits for them again (SUB-065).
    pub fn listening_touched(&mut self) {
        self.listening.touched();
    }

    /// How many times the line is still to be played again, and whether
    /// playback is about to go on by itself, for the tests.
    pub fn listening(&self) -> (u8, bool) {
        (self.listening.left(), self.listening.waiting())
    }

    /// The main subtitle hidden for the first listening of a line playback
    /// will stop at, whose text comes with the stop; `None` for its usual
    /// mode.
    pub(super) fn first_listening(&self) -> Option<Obscure> {
        let c = &self.services.config.subtitles;
        if !(c.auto_pause && c.listen_first) || self.replaying || self.practice.is_some() {
            return None;
        }
        let new_only = c.word_colors && c.auto_pause_new_only;
        let delay = self.subs.timeline().delay_ms;
        let mut shown = self.subs.shown(false).peekable();
        shown.peek()?;
        shown
            .any(|s| {
                !self.listening.heard(s.cue.end_ms + delay)
                    && !(new_only && self.words.new_words(&s.cue.plain_text) == Some(0))
            })
            .then_some(Obscure::Hidden)
    }

    /// The listening practice is on: its panel is shown (SUB-066).
    fn listening_on(&self) -> bool {
        let c = &self.services.config.subtitles;
        c.auto_pause
            && (c.listen_first || c.line_repeats > 0 || c.line_wait > 0 || c.dictation)
            && self.view.loaded
            && self.practice.is_none()
            && !self.subs.timeline().cues().is_empty()
    }

    /// Where the current line is, while the panel is shown.
    pub fn listening_phase(&self) -> Option<Phase> {
        if !self.listening_on() {
            return None;
        }
        if let Some(d) = &self.dictation {
            return Some(if d.answer.is_some() {
                Phase::Compared
            } else {
                Phase::Write
            });
        }
        let now = self.services.clock.monotonic();
        if let Some(seconds) = self.listening.seconds_left(now) {
            return Some(Phase::GoingOn(seconds));
        }
        let pos = self.position_ms();
        Some(match self.listening.line() {
            Some((_, end)) if self.view.paused && (pos - end).abs() <= STOP_SLACK_MS => {
                Phase::Ended
            }
            Some((start, end)) if (start - STOP_SLACK_MS..=end).contains(&pos) => {
                Phase::Again(self.listening.left())
            }
            _ => Phase::Listen,
        })
    }

    /// The dictation under way (SUB-067).
    pub fn dictation(&self) -> Option<&Dictation> {
        self.dictation.as_ref()
    }

    /// The lines written since the video was opened, and their mean score.
    pub fn dictated(&self) -> Option<(u32, u32)> {
        let (lines, sum) = self.dictated;
        (lines > 0).then(|| (lines, sum / lines))
    }

    /// The text is hidden for its first listening and can be asked for.
    pub fn line_hidden(&self) -> bool {
        !self.services.config.subtitles.dictation
            && !self.view.paused
            && self.first_listening().is_some()
    }

    /// The line shown is still to be written: nothing gives it away.
    pub(super) fn dictation_hides(&self) -> bool {
        if !(self.listening_on() && self.services.config.subtitles.dictation) {
            return false;
        }
        let c = &self.services.config.subtitles;
        if self.dictation.as_ref().is_some_and(|d| d.answer.is_none()) {
            return true;
        }
        let new_only = c.word_colors && c.auto_pause_new_only;
        let delay = self.subs.timeline().delay_ms;
        self.subs.shown(false).any(|s| {
            let answered = self
                .dictation
                .as_ref()
                .is_some_and(|d| d.answer.is_some() && d.span.1 == s.cue.end_ms + delay);
            !answered
                && can_be_written(&s.cue.plain_text)
                && !(new_only && self.words.new_words(&s.cue.plain_text) == Some(0))
        })
    }

    /// Playback left the line written: its panel goes with it.
    pub(super) fn dictation_left(&mut self, pos: i64) {
        const AROUND_MS: i64 = 1_000;
        let left = |d: &Dictation| pos > d.span.1 + STOP_SLACK_MS || pos < d.span.0 - AROUND_MS;
        if !self.listening.returning() && self.dictation.as_ref().is_some_and(left) {
            self.dictation = None;
        }
    }

    /// Compares the answer again: the words of one of the two were split.
    pub(super) fn compare_dictation(&mut self) {
        let Some(d) = &mut self.dictation else {
            return;
        };
        let before = d.result.as_ref().map(|r| r.score);
        let answer = d.answer.as_deref().and_then(|a| self.words.get(a));
        d.compare(self.words.get(&d.line), answer);
        if let (Some(before), Some(now)) = (before, d.result.as_ref().map(|r| r.score)) {
            let sum = &mut self.dictated.1;
            *sum = (*sum + u32::from(now)).saturating_sub(u32::from(before));
        }
    }

    /// The panel's buttons and choices (SUB-066, SUB-067).
    pub fn listen(&mut self, command: ListenCommand) {
        match command {
            ListenCommand::Again => self.listen_again(),
            ListenCommand::Reveal => {
                let delay = self.subs.timeline().delay_ms;
                let ends = self
                    .subs
                    .shown(false)
                    .map(|s| s.cue.end_ms + delay)
                    .collect();
                self.listening.reveal(ends);
            }
            ListenCommand::GoOn => {
                let _ = self.services.player.set_pause(false);
            }
            ListenCommand::Answer(text) => {
                let Some(d) = self.dictation.as_mut().filter(|d| d.answer.is_none()) else {
                    return;
                };
                let text: String = text
                    .chars()
                    .take(crate::dictation::MAX_ANSWER)
                    .collect::<String>()
                    .trim()
                    .to_string();
                d.answer = Some(text.clone());
                self.words.ask(&text);
                self.compare_dictation();
                if let Some(r) = self.dictation.as_ref().and_then(|d| d.result.as_ref()) {
                    self.dictated.0 += 1;
                    self.dictated.1 += u32::from(r.score);
                }
            }
            ListenCommand::Set(choice) => {
                use nikomiru_core::config::SubtitlesConfig;
                let c = &mut self.services.config.subtitles;
                let on = match choice {
                    ListenChoice::First(on) => {
                        c.listen_first = on;
                        on
                    }
                    ListenChoice::Repeats(n) => {
                        c.line_repeats = n.min(SubtitlesConfig::MAX_LINE_REPEATS);
                        n > 0
                    }
                    ListenChoice::Wait(n) => {
                        c.line_wait = n.min(SubtitlesConfig::MAX_LINE_WAIT);
                        n > 0
                    }
                    ListenChoice::Dictation(on) => {
                        c.dictation = on;
                        on
                    }
                };
                // they all happen at the pause
                c.auto_pause |= on;
                if !c.dictation {
                    self.dictation = None;
                }
                self.listening_saved();
            }
            ListenCommand::Stop => {
                self.services.config.subtitles.auto_pause = false;
                self.dictation = None;
                self.listening_saved();
            }
        }
    }

    fn listening_saved(&mut self) {
        if self.services.config_writable {
            self.config_save = Some(self.services.config.clone());
        }
        self.update_auto_pause();
    }

    /// The line that just ended once more, or the one playing.
    fn listen_again(&mut self) {
        let pos = self.position_ms();
        let ended = self
            .listening
            .line()
            .filter(|(_, end)| self.view.paused && (pos - end).abs() <= STOP_SLACK_MS);
        let delay = self.subs.timeline().delay_ms;
        let playing = self
            .subs
            .shown(false)
            .next()
            .map(|s| ((s.cue.start_ms + delay).max(0), s.cue.end_ms + delay));
        let Some((start, end)) = ended.or(playing) else {
            return;
        };
        self.end_replay();
        self.listening.again(start, end);
        self.auto_pause_end = Some(end);
        let p = &self.services.player;
        let sent = p
            .stop_at(Some(end as f64 / 1000.0))
            .and_then(|()| p.seek_absolute(start as f64 / 1000.0))
            .and_then(|()| p.set_pause(false));
        if let Err(e) = sent {
            tracing::warn!("the line again: {e}");
            self.listening = Default::default();
        }
    }
}
