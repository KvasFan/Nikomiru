// SPDX-License-Identifier: GPL-3.0-only

//! The subtitles placed in sections (SUB-064): found from the audio, changed
//! by hand, tried at once and kept only when the user says so.
use super::*;
use crate::catalog::{LibraryJob, SubtitleSections};
use crate::ui::SectionsCommand;
use nikomiru_subs::sections::{MAX_SECTIONS, Section, SectionsResult, section_of};

impl Session {
    /// What the sections window asks.
    pub fn sections_command(&mut self, command: SectionsCommand) {
        match command {
            SectionsCommand::Open(open) => self.sections_open = open && self.sections_ready(),
            SectionsCommand::Find => self.align_sections(),
            SectionsCommand::Split => self.split_sections(),
            SectionsCommand::Offset(i, offset_ms) => self.change_sections(|list| {
                if let Some(s) = list.get_mut(i) {
                    s.offset_ms = offset_ms;
                }
            }),
            SectionsCommand::Remove(i) => self.change_sections(|list| {
                if list.len() > 1 && i < list.len() {
                    list.remove(i);
                }
            }),
            SectionsCommand::GoTo(i) => self.go_to_section(i),
            SectionsCommand::Keep => self.keep_sections(),
            SectionsCommand::Restore => self.restore_times(),
        }
    }

    /// Whether the subtitles shown can be placed in sections: all their
    /// lines are there.
    pub fn sections_ready(&self) -> bool {
        !self.subs.incomplete && !self.subs.timeline().cues().is_empty()
    }

    /// The sections the window lists: the subtitles' own, or the whole file
    /// with the present offset.
    pub fn sections_shown(&self) -> Vec<Section> {
        if !self.subs.sections().is_empty() {
            return self.subs.sections().to_vec();
        }
        let timeline = self.subs.timeline();
        timeline
            .cues()
            .first()
            .map(|c| Section {
                from_ms: c.start_ms,
                offset_ms: timeline.delay_ms,
            })
            .into_iter()
            .collect()
    }

    fn align_sections(&mut self) {
        if !self.sections_ready() || self.sections_busy {
            return;
        }
        self.sections_open = true;
        self.sections_busy = self.push_align(false, true);
    }

    /// The answer of the search: the sections are tried at once, the
    /// original times one button away.
    pub(super) fn sections_found(&mut self, result: SectionsResult) {
        self.sections_busy = false;
        match result {
            SectionsResult::Found(sections, confidence) => {
                tracing::info!("in sections, {confidence:.2}: {sections:?}");
                let count = sections.len();
                if self.subs.set_sections(sections) {
                    self.sections_changed();
                    self.toasts.push(self.tr(
                        "toast-sub-sections",
                        &[
                            ("count", count.to_string()),
                            ("confidence", percent(confidence)),
                        ],
                    ));
                }
            }
            SectionsResult::Unsure(a) => {
                tracing::info!("no sections, unsure: {a:?}");
                self.toasts.push(self.tr("toast-sub-sections-unsure", &[]));
            }
            SectionsResult::NoData => {
                self.toasts.push(self.tr("toast-sub-align-none", &[]));
            }
        }
    }

    fn change_sections(&mut self, change: impl FnOnce(&mut Vec<Section>)) {
        if !self.sections_ready() {
            return;
        }
        let shown = self.sections_shown();
        let mut list = shown.clone();
        change(&mut list);
        if list != shown && !list.is_empty() && self.subs.set_sections(list) {
            self.sections_changed();
        }
    }

    /// A new section from the current line (or the last one shown).
    fn split_sections(&mut self) {
        let pos = (self.view.time_pos * 1000.0) as i64;
        let timeline = self.subs.timeline();
        let from = timeline
            .active(pos)
            .first()
            .copied()
            // a jump to a line stops a moment before it
            .or_else(|| {
                let soon = pos + nikomiru_subs::timeline::LEAD_IN_MS + 20;
                timeline.active(soon).first().copied()
            })
            .or_else(|| timeline.list_position(pos))
            .and_then(|i| self.subs.file_cues().get(i))
            .map(|c| c.start_ms);
        let Some(from_ms) = from else {
            return;
        };
        self.change_sections(|list| {
            let Some(i) = section_of(list, from_ms) else {
                return;
            };
            if list[i].from_ms < from_ms && list.len() < MAX_SECTIONS {
                let offset_ms = list[i].offset_ms;
                list.insert(i + 1, Section { from_ms, offset_ms });
            }
        });
    }

    /// Plays from the first line of section `i`.
    fn go_to_section(&mut self, i: usize) {
        let Some(from) = self.sections_shown().get(i).map(|s| s.from_ms) else {
            return;
        };
        let cue = self.subs.file_cues().partition_point(|c| c.start_ms < from);
        if cue < self.subs.timeline().cues().len() {
            self.seek_to_cue(cue);
        }
    }

    /// Keeps the sections in the library, for this subtitle.
    fn keep_sections(&mut self) {
        if self.subs.sections().is_empty() {
            return;
        }
        let Some(key) = self.subs.edit_key.clone() else {
            // read from pictures: nothing to know it by the next time
            self.toasts.push(self.tr("toast-sub-sections-session", &[]));
            return;
        };
        let sections = self.subs.sections().to_vec();
        self.library_jobs
            .push(LibraryJob::SubtitleSections(SubtitleSections {
                key,
                sections,
            }));
    }

    /// The file's times and the offset before; nothing stays in the library.
    fn restore_times(&mut self) {
        if self.subs.sections().is_empty() {
            return;
        }
        self.subs.set_sections(Vec::new());
        self.sections_changed();
        if let Some(key) = self.subs.edit_key.clone() {
            self.library_jobs
                .push(LibraryJob::SubtitleSections(SubtitleSections {
                    key,
                    sections: Vec::new(),
                }));
        }
    }

    /// The library's answer.
    pub(super) fn sections_saved(&mut self, job: &SubtitleSections, result: Result<bool, String>) {
        match result {
            Ok(true) if job.sections.is_empty() => {}
            Ok(true) => {
                // kept already when only the offset was moved
                let trying = self.subs.trying_sections();
                self.subs.sections_kept(&job.key, &job.sections);
                if trying && !self.subs.trying_sections() {
                    self.toasts.push(self.tr("toast-sub-sections-kept", &[]));
                }
            }
            Ok(false) => self.toasts.push(self.tr("toast-sub-sections-refused", &[])),
            Err(e) => self.toasts.push(e),
        }
    }

    /// The offset moved by hand while in sections (SUB-011): it goes into
    /// them, and stays with them when they were kept.
    pub(super) fn fold_delay_in_sections(&mut self) -> bool {
        if self.subs.sections().is_empty() {
            return false;
        }
        let kept = !self.subs.trying_sections();
        self.subs.fold_delay();
        if kept
            && self.subs.trying_sections()
            && let Some(key) = self.subs.edit_key.clone()
        {
            let sections = self.subs.sections().to_vec();
            self.subs.sections_kept(&key, &sections);
            self.library_jobs
                .push(LibraryJob::SubtitleSections(SubtitleSections {
                    key,
                    sections,
                }));
        }
        true
    }

    /// The cues moved: everything that follows their times.
    pub(super) fn sections_changed(&mut self) {
        self.end_replay();
        self.subs.update((self.view.time_pos * 1000.0) as i64);
        self.update_secondary();
        self.sub_list_version += 1;
        self.update_auto_pause();
    }

    /// Times only being tried do not leave the player: they are kept, or the
    /// original ones are back, before an export.
    pub(super) fn exports_wait_for_sections(&mut self) -> bool {
        let trying = self.subs.trying_sections();
        if trying {
            self.sections_open = true;
            self.toasts.push(self.tr("toast-sub-sections-export", &[]));
        }
        trying
    }
}

fn percent(c: f64) -> String {
    format!("{:.0}", (c * 100.0).max(0.0))
}
