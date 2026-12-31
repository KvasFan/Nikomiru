// SPDX-License-Identifier: GPL-3.0-only

//! Some fields of a card made again from the line playing (ANK-056).
use super::*;
use crate::card_update::{
    CardCommand, CardDialog, CardJob, CardReply, CardTarget, CardUpdate, Part,
};
use crate::mining::{CardAction, FrameChoice, MineRequest};

impl Session {
    /// What the dialog asks.
    pub fn card_command(&mut self, command: CardCommand) {
        if command == CardCommand::Open {
            return self.card_open();
        }
        let count = self.subs.timeline().cues().len();
        let Some(d) = self.card_dialog.as_mut() else {
            return;
        };
        // while Anki writes, nothing else changes
        if d.busy && !matches!(command, CardCommand::Close) {
            return;
        }
        match command {
            CardCommand::Open => {}
            CardCommand::Target(target) => {
                d.target = target;
                self.card_find();
            }
            CardCommand::Part(part, on) => {
                d.parts.retain(|p| *p != part);
                if on {
                    d.parts.push(part);
                }
            }
            CardCommand::Append(on) => d.append = on,
            CardCommand::Previous(true) if d.cues.0 > 0 => {
                d.cues.0 -= 1;
                self.card_lines();
            }
            CardCommand::Previous(false) if d.cues.0 < d.reference => {
                d.cues.0 += 1;
                self.card_lines();
            }
            CardCommand::Next(true) if d.cues.1 + 1 < count => {
                d.cues.1 += 1;
                self.card_lines();
            }
            CardCommand::Next(false) if d.cues.1 > d.reference => {
                d.cues.1 -= 1;
                self.card_lines();
            }
            CardCommand::Previous(_) | CardCommand::Next(_) => {}
            CardCommand::Apply => self.card_apply(),
            CardCommand::Undo => {
                if let Some(change) = d.change.clone() {
                    d.error = None;
                    d.status = None;
                    self.card_ask(CardJob::Undo(Box::new(change)));
                }
            }
            CardCommand::Close => self.card_close(),
        }
    }

    fn card_close(&mut self) {
        let Some(d) = self.card_dialog.take() else {
            return;
        };
        self.card_change = d.change;
        if d.resume {
            let _ = self.services.player.set_pause(false);
        }
    }

    /// The dialog for the line playing: the video stops, and the last card
    /// made is looked for.
    fn card_open(&mut self) {
        if self.card_dialog.is_some() {
            return;
        }
        if self.services.config.anki.to_review() {
            self.toasts.push(self.tr("card-update-review", &[]));
            return;
        }
        let Some((cue, request)) = self.card_request() else {
            self.toasts.push(self.tr("card-update-no-line", &[]));
            return;
        };
        let frame = (request.frame == FrameChoice::Click)
            .then(|| self.ask_frame())
            .flatten();
        self.close_all_popups();
        let resume = self.view.loaded && !self.view.paused;
        if resume {
            let _ = self.services.player.set_pause(true);
        }
        let last = self.last_card.as_ref().map(|l| l.note_id);
        self.card_dialog = Some(CardDialog {
            last,
            target: last.map_or(CardTarget::Selected, CardTarget::Last),
            found: None,
            busy: false,
            error: None,
            parts: Vec::new(),
            append: false,
            cues: (cue, cue),
            reference: cue,
            more: (false, false),
            request,
            frame,
            change: self.card_change.take(),
            status: None,
            serial: 0,
            resume,
        });
        self.card_lines();
        self.card_find();
    }

    /// The scene of the reference line, as a card's.
    fn card_request(&self) -> Option<(usize, MineRequest)> {
        if !self.view.loaded {
            return None;
        }
        let current = self.current.as_ref()?;
        let cue = self.reference_cue()?;
        let (audio_input, audio_stream) = self.audio_source(&current.path);
        Some((
            cue,
            MineRequest {
                composition: Default::default(),
                query: String::new(),
                entry: 0,
                expression: String::new(),
                reading: String::new(),
                matched: String::new(),
                sentence: String::new(),
                offset: None,
                video: current.path.clone(),
                audio_input,
                audio_stream,
                clip: None,
                position_ms: (self.view.time_pos * 1000.0) as i64,
                uid: current.uid.clone(),
                title: String::new(),
                action: CardAction::Add,
                frame: if is_audio(&current.path) {
                    FrameChoice::None
                } else {
                    FrameChoice::Click
                },
                picture: None,
                audio: true,
            },
        ))
    }

    /// The sentence and the clip of the lines the dialog has.
    fn card_lines(&mut self) {
        let Some((first, last)) = self.card_dialog.as_ref().map(|d| d.cues) else {
            return;
        };
        let cues = self.subs.timeline().cues();
        let count = cues.len();
        let lines: Vec<&str> = cues
            .get(first..=last)
            .unwrap_or_default()
            .iter()
            .map(|c| c.plain_text.as_str())
            .collect();
        let sentence = lines.join("\n");
        let clip = self.clip_of(first, last);
        if let Some(d) = self.card_dialog.as_mut() {
            d.request.sentence = sentence;
            d.request.clip = clip;
            d.more = (first > 0, last + 1 < count);
        }
    }

    fn card_ask(&mut self, job: CardJob) {
        self.card_serial += 1;
        if let Some(d) = self.card_dialog.as_mut() {
            d.busy = true;
            d.serial = self.card_serial;
            self.anki_jobs
                .push(crate::mining::AnkiJob::Card(self.card_serial, job));
        }
    }

    fn card_find(&mut self) {
        let Some(d) = self.card_dialog.as_mut() else {
            return;
        };
        d.found = None;
        d.error = None;
        d.status = None;
        let target = d.target;
        self.card_ask(CardJob::Find(target));
    }

    fn card_apply(&mut self) {
        let Some(d) = self.card_dialog.as_mut() else {
            return;
        };
        let chosen = d.chosen();
        let Some(mut card) = d.found.clone().filter(|_| !chosen.is_empty()) else {
            return;
        };
        card.fields.retain(|f| chosen.contains(&f.part));
        let mut request = d.request.clone();
        request.audio = chosen.contains(&Part::Audio);
        // the frame of the opening serves once; then the same moment of the
        // file
        let frame = if chosen.contains(&Part::Picture) {
            let frame = d.frame.take();
            if frame.is_none() {
                request.frame = FrameChoice::At(request.position_ms);
            }
            frame
        } else {
            request.frame = FrameChoice::None;
            None
        };
        d.error = None;
        d.status = None;
        let update = CardUpdate {
            card,
            append: d.append,
            request,
        };
        self.card_ask(CardJob::Update(Box::new(update), frame));
    }

    /// Anki's answer.
    pub fn card_answer(&mut self, serial: u64, result: Result<CardReply, String>) {
        let undone = self.tr("card-update-undone", &[]);
        let changed = match &result {
            Ok(CardReply::Changed(c)) => self.tr("card-update-done", &[("word", c.word.clone())]),
            _ => String::new(),
        };
        let Some(d) = self.card_dialog.as_mut().filter(|d| d.serial == serial) else {
            // closed meanwhile: what was done is told, and can be undone
            match result {
                Ok(CardReply::Changed(change)) => {
                    self.card_change = Some(change);
                    self.toasts.push(changed);
                }
                Ok(CardReply::Undone) => {
                    self.card_change = None;
                    self.toasts.push(undone);
                }
                Ok(CardReply::Found(_)) => {}
                Err(message) => self.toasts.push(message),
            }
            return;
        };
        d.busy = false;
        let status = match result {
            Ok(CardReply::Found(found)) => {
                d.found = Some(found);
                return;
            }
            Ok(CardReply::Changed(change)) => {
                d.change = Some(change);
                changed
            }
            Ok(CardReply::Undone) => {
                d.change = None;
                undone
            }
            Err(message) => {
                d.error = Some(message);
                return;
            }
        };
        // the note as it is now, for another change
        self.card_find();
        if let Some(d) = self.card_dialog.as_mut() {
            d.parts.clear();
            d.status = Some(status);
        }
    }
}
