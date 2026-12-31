// SPDX-License-Identifier: GPL-3.0-only

//! The worker's side of a card changed in part (ANK-056): the note is read
//! again before each write, which happens only when it is still as it was
//! shown, and only the fields asked for are sent.

use nikomiru_anki::AnkiError;
use nikomiru_anki::client::NoteInfo;
use nikomiru_anki::{compose, lapis, link};
use nikomiru_ui::card_update::{
    CardChange, CardField, CardFound, CardJob, CardReply, CardTarget, CardUpdate, Part,
};
use nikomiru_ui::mining::PendingFrame;

use super::{Media, Worker, may_have_changed, rollback, sentence_audio};

/// An Anki search that finds nothing: the browser leaves the note it shows,
/// whose editor would write the old fields back.
const NOTHING: &str = "nid:0";

fn field<'a>(note: &'a NoteInfo, name: &str) -> Option<&'a str> {
    note.fields
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
}

impl Worker {
    pub(super) fn card(&mut self, job: CardJob) -> Result<CardReply, String> {
        match job {
            CardJob::Find(target) => self.card_find(target).map(CardReply::Found),
            CardJob::Update(update, frame) => {
                self.card_update(&update, frame).map(CardReply::Changed)
            }
            CardJob::Undo(change) => self.card_undo(&change).map(|()| CardReply::Undone),
        }
    }

    fn told(&self, id: &str, args: &[(&str, String)]) -> String {
        self.parts.translator.tr(id, args)
    }

    fn card_note(&self, id: u64) -> Result<NoteInfo, String> {
        let client = self.client().map_err(|e| self.message(&e))?;
        self.heard(client.notes_info(&[id]))
            .map_err(|e| self.message(&e))?
            .into_iter()
            .next()
            .flatten()
            .ok_or_else(|| self.told("error-mining-note-gone", &[]))
    }

    /// The note and its fields that can be made again, by the mapping of its
    /// own note type.
    fn card_find(&mut self, target: CardTarget) -> Result<CardFound, String> {
        let id = match target {
            CardTarget::Last(id) => id,
            CardTarget::Selected => {
                let client = self.client().map_err(|e| self.message(&e))?;
                let selected = match self.heard(client.gui_selected_notes()) {
                    Ok(ids) => ids,
                    Err(AnkiError::Unsupported(_)) => {
                        return Err(self.told("card-update-no-browser", &[]));
                    }
                    Err(e) => return Err(self.message(&e)),
                };
                match selected.as_slice() {
                    [one] => *one,
                    [] => return Err(self.told("card-update-select", &[])),
                    many => {
                        return Err(
                            self.told("card-update-many", &[("count", many.len().to_string())])
                        );
                    }
                }
            }
        };
        let note = self.card_note(id)?;
        let names: Vec<String> = note.fields.iter().map(|(n, _)| n.clone()).collect();
        let mine = self
            .parts
            .config
            .field_mapping
            .get(&note.model)
            .cloned()
            .unwrap_or_default();
        let mapping = if mine.is_empty() {
            lapis::with_defaults(&note.model, &names, &mine)
        } else {
            mine
        };
        let fields: Vec<CardField> = note
            .fields
            .iter()
            .filter_map(|(name, value)| {
                Some(CardField {
                    part: Part::of_template(mapping.get(name)?)?,
                    name: name.clone(),
                    value: value.clone(),
                })
            })
            .collect();
        if fields.is_empty() {
            return Err(self.told("card-update-no-fields", &[("name", note.model)]));
        }
        let word = note
            .fields
            .first()
            .map(|(_, v)| nikomiru_anki::html::text(v))
            .unwrap_or_default();
        Ok(CardFound {
            lapis: lapis::is_lapis(&note.model, &names),
            note_id: note.id,
            model: note.model,
            word,
            fields,
        })
    }

    /// Writes `fields` of note `id`, when each still holds what `before`
    /// says: name, before, after. `Err((message, changed))`: the note may
    /// have changed when `changed`.
    fn card_write(
        &self,
        id: u64,
        fields: &[(String, String, String)],
    ) -> Result<(), (String, bool)> {
        let as_was = |e: AnkiError| (self.message(&e), false);
        let client = self.client().map_err(as_was)?;
        // the note open in Anki's browser: its editor would undo the change
        let shown = client
            .gui_selected_notes()
            .is_ok_and(|ids| ids.contains(&id))
            && client.gui_browse(NOTHING).is_ok();
        let show_again = || {
            if shown && let Err(e) = client.gui_browse(&format!("nid:{id}")) {
                tracing::warn!("showing note {id} again: {e}");
            }
        };
        let write = || {
            let note = self.card_note(id).map_err(|m| (m, false))?;
            if fields
                .iter()
                .any(|(name, before, _)| field(&note, name) != Some(before.as_str()))
            {
                return Err((self.told("card-update-changed", &[]), false));
            }
            let values: Vec<(String, String)> = fields
                .iter()
                .map(|(name, _, after)| (name.clone(), after.clone()))
                .collect();
            if let Err(e) = self.heard(client.update_note_fields(id, &values))
                && !may_have_changed(&e)
            {
                return Err(as_was(e));
            }
            // what Anki has now, whether it answered or not
            let unknown = || (self.told("card-update-unknown", &[]), true);
            let note = self.card_note(id).map_err(|_| unknown())?;
            let holds = |pick: fn(&(String, String, String)) -> &String| {
                fields
                    .iter()
                    .all(|f| field(&note, &f.0).map(str::trim) == Some(pick(f).trim()))
            };
            if holds(|f| &f.2) {
                Ok(())
            } else if holds(|f| &f.1) {
                Err((self.told("card-update-not-written", &[]), false))
            } else {
                Err(unknown())
            }
        };
        let done = write();
        show_again();
        done
    }

    fn card_update(
        &mut self,
        update: &CardUpdate,
        frame: Option<PendingFrame>,
    ) -> Result<CardChange, String> {
        let r = &update.request;
        let card = &update.card;
        let wants = |part: Part| card.fields.iter().any(|f| f.part == part);
        let reason = |e: String| self.told("error-mining-media", &[("reason", e)]);
        std::fs::create_dir_all(&self.parts.cache_dir).map_err(|e| reason(e.to_string()))?;
        let failed_tools = self.told("error-mining-media", &[("reason", "ffmpeg".into())]);
        let tools = self.tools().cloned().ok_or(failed_tools)?;
        let stem = link::new_source_id();
        let mut audio: Option<Media> = None;
        if wants(Part::Audio) {
            let clip = r
                .clip
                .ok_or_else(|| self.told("error-mining-no-audio", &[]))?;
            let made = sentence_audio(
                &tools,
                &self.parts.config,
                &self.parts.cache_dir,
                r,
                clip,
                &stem,
            );
            audio = Some(made.map_err(|e| {
                tracing::warn!("sentence audio: {e}");
                self.told("error-mining-no-audio", &[])
            })?);
        }
        let mut picture: Option<Media> = None;
        if wants(Part::Picture) {
            let made = self
                .image(&tools, r, frame, &stem, false)
                .map_err(|e| self.told("error-mining-media", &[("reason", e)]))?;
            picture =
                Some(made.ok_or_else(|| {
                    self.told("error-mining-media", &[("reason", String::new())])
                })?);
        }

        let client = self.client().map_err(|e| self.message(&e))?;
        let media: Vec<&Media> = audio.iter().chain(picture.iter()).collect();
        let names: Vec<String> = media.iter().map(|(n, _)| n.clone()).collect();
        let existed = self
            .heard(client.media_exist(&names))
            .map_err(|e| self.message(&e))?;
        let mut stored: Vec<(String, String, bool)> = Vec::new();
        for ((name, bytes), existed) in media.iter().zip(existed) {
            match self.heard(client.store_media(name, bytes)) {
                Ok(actual) => stored.push((name.clone(), actual, !existed)),
                Err(e) => {
                    rollback(client, &stored);
                    return Err(self.message(&e));
                }
            }
        }
        // as Anki named it (ANK-036)
        let actual = |m: &Option<Media>| {
            let name = &m.as_ref()?.0;
            stored.iter().find(|s| s.0 == *name).map(|s| s.1.clone())
        };
        let fields: Vec<(String, String, String)> = card
            .fields
            .iter()
            .map(|f| {
                let new = match f.part {
                    Part::Audio => actual(&audio)
                        .map(|a| format!("[sound:{a}]"))
                        .unwrap_or_default(),
                    Part::Picture => actual(&picture)
                        .map(|p| compose::card_image(&p))
                        .unwrap_or_default(),
                    // the card's word in bold where the line has it (ANK-024)
                    Part::Sentence => compose::sentence(&r.sentence, None, card.word.trim()),
                };
                let new = if card.lapis {
                    compose::lapis_safe(vec![(f.name.clone(), new)])
                        .pop()
                        .map(|(_, v)| v)
                        .unwrap_or_default()
                } else {
                    new
                };
                let after = if update.append && !f.value.trim().is_empty() {
                    format!("{}<br>{new}", f.value)
                } else {
                    new
                };
                (f.name.clone(), f.value.clone(), after)
            })
            .collect();
        if let Err((message, changed)) = self.card_write(card.note_id, &fields) {
            if !changed {
                rollback(client, &stored);
            }
            return Err(message);
        }
        Ok(CardChange {
            note_id: card.note_id,
            word: card.word.clone(),
            fields,
            media: stored
                .into_iter()
                .filter(|(_, _, new)| *new)
                .map(|(_, actual, _)| actual)
                .collect(),
        })
    }

    /// The fields as they were before `change`, when nobody changed them
    /// since; then its media go.
    fn card_undo(&self, change: &CardChange) -> Result<(), String> {
        let back: Vec<(String, String, String)> = change
            .fields
            .iter()
            .map(|(name, before, after)| (name.clone(), after.clone(), before.clone()))
            .collect();
        self.card_write(change.note_id, &back)
            .map_err(|(message, _)| message)?;
        let client = self.client().map_err(|e| self.message(&e))?;
        for name in &change.media {
            if let Err(e) = client.delete_media(name) {
                tracing::warn!("deleting {name}: {e}");
            }
        }
        Ok(())
    }
}
