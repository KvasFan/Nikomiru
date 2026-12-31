// SPDX-License-Identifier: GPL-3.0-only

//! The session's side of what happens at the end of each line (SUB-065).

use super::{Obscure, STOP_SLACK_MS, Session};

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
        } else {
            self.listening
                .go_on_in(self.services.clock.monotonic(), wait);
        }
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
}
