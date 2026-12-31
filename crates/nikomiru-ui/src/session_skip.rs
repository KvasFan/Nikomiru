// SPDX-License-Identifier: GPL-3.0-only

//! Skipping the opening and the ending (PLY-025): the button, by itself
//! when the user chose so, and off for one video.
use super::*;
use crate::skip::Mark;
use nikomiru_library::skip_marks::{SkipPart, SkipRecord};
use nikomiru_online::aniskip::{SkipKind, SkipQuery, SkipTime};
use nikomiru_online::metadata::SeriesInfo;

impl Session {
    /// Another video: what is kept for it.
    pub(super) fn skip_reset(&mut self) {
        self.skip = crate::skip::Skip::default();
        let (Some(uid), Some(lib)) = (
            self.current.as_ref().and_then(|c| c.uid.as_deref()),
            self.services.library.as_ref(),
        ) else {
            return;
        };
        self.skip.record = lib
            .skip_marks(uid)
            .inspect_err(|e| tracing::warn!("library: {e}"))
            .unwrap_or_default();
    }

    /// The chapters or the length became known.
    pub(super) fn skip_refresh(&mut self) {
        let duration_ms = (self.view.duration * 1000.0) as i64;
        self.skip.refresh(&self.view.chapters, duration_ms);
    }

    fn unix_ms(&self) -> i64 {
        self.services
            .clock
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }

    /// Asks AniSkip for the episode playing: only when the user turned it
    /// on, the series is identified (MET-001) and the chapters do not tell.
    pub(super) fn ask_skip_times(&mut self) {
        if !self.view.loaded
            || self.view.duration <= 0.0
            || !self.services.config.online.aniskip
            || self.services.config.player.skip_marks == "off"
            || self.skip.record.off
            || [false, true]
                .iter()
                .all(|e| self.skip.marks.iter().any(|m| m.ending == *e))
        {
            return;
        }
        let Some(query) = self.skip_query() else {
            return;
        };
        let question = question(&query);
        if self.skip.record.answers(&question, self.unix_ms())
            || self.skip_asked == Some(self.online_generation)
        {
            return;
        }
        self.skip_asked = Some(self.online_generation);
        self.online_jobs.push(crate::online::OnlineJob::SkipTimes {
            generation: self.online_generation,
            query: Box::new(query),
        });
    }

    fn skip_query(&self) -> Option<SkipQuery> {
        let uid = self.current.as_ref()?.uid.as_ref()?;
        let lib = self.services.library.as_ref()?;
        let video = lib.video(uid).ok()??;
        let info = lib.series_info(video.series?).ok()??;
        Some(SkipQuery {
            series: SeriesInfo {
                anilist_id: info.anilist_id,
                mal_id: info.mal_id,
                romaji: info.romaji,
                english: info.english,
                native: info.native,
                episodes: info.episodes,
                ..SeriesInfo::default()
            },
            season: video.season.unwrap_or(1),
            episode: video.episode?,
        })
    }

    /// AniSkip's answer, kept for this video. A failure is not told: the
    /// video plays as it would.
    pub fn skip_times(&mut self, generation: u64, result: Result<Vec<SkipTime>, String>) {
        if generation != self.online_generation {
            return;
        }
        let times = match result {
            Ok(times) => times,
            Err(e) => {
                tracing::warn!("AniSkip: {e}");
                return;
            }
        };
        tracing::info!("AniSkip: {} parts", times.len());
        let Some(query) = self.skip_query() else {
            return;
        };
        self.skip.record = SkipRecord {
            off: self.skip.record.off,
            question: question(&query),
            asked_at: self.unix_ms(),
            parts: times
                .iter()
                .map(|t| SkipPart {
                    ending: t.kind == SkipKind::Ending,
                    start_ms: t.start_ms,
                    end_ms: t.end_ms,
                    length_ms: t.length_ms,
                })
                .collect(),
        };
        self.save_skip();
        self.skip_refresh();
    }

    fn save_skip(&self) {
        let (Some(w), Some(uid)) = (
            self.writer.as_ref(),
            self.current.as_ref().and_then(|c| c.uid.clone()),
        ) else {
            return;
        };
        let record = self.skip.record.clone();
        w.run(move |lib| {
            if let Err(e) = lib.set_skip_marks(&uid, &record) {
                tracing::warn!("library: {e}");
            }
        });
    }

    pub(super) fn position_ms(&self) -> i64 {
        (self.view.time_pos * 1000.0).round() as i64
    }

    /// The part the button skips now, if it is shown.
    pub fn skip_offered(&self) -> Option<Mark> {
        if self.services.config.player.skip_marks == "off" || !self.view.loaded {
            return None;
        }
        self.skip
            .offered(self.position_ms(), self.controls_visible())
    }

    /// The part just skipped by itself, while the way back is offered.
    pub fn skip_back_offered(&self) -> Option<Mark> {
        self.skip.back(self.services.clock.monotonic())
    }

    /// The end of the part at the position (the button).
    pub fn skip_now(&mut self) {
        if let Some(mark) = self.skip.at(self.position_ms()) {
            self.skip_to_end(mark);
        }
    }

    /// Back to the start of the part skipped by itself: it plays this time.
    pub fn skip_back(&mut self) {
        if let Some(mark) = self.skip.forget_back() {
            self.seek_to(mark.start_ms as f64 / 1000.0);
        }
    }

    fn skip_to_end(&mut self, mark: Mark) {
        // at the end of the file: a moment before it, so that it ends as
        // it always does
        let last = ((self.view.duration - 0.5) * 1000.0) as i64;
        self.seek_to(mark.end_ms.min(last) as f64 / 1000.0);
    }

    /// Whether a video like this one can have parts to turn off or on.
    pub fn skip_known(&self) -> bool {
        self.services.config.player.skip_marks != "off" && !self.skip.marks.is_empty()
    }

    /// Off, or on again, for this video.
    pub fn skip_off(&mut self, off: bool) {
        self.skip.record.off = off;
        self.skip.forget_back();
        self.save_skip();
        if !off {
            self.ask_skip_times();
        }
    }

    /// By itself, when the user chose so: as playback enters a part, once.
    pub(super) fn skip_by_itself(&mut self) {
        let Some(mark) = self.skip.moved(self.position_ms()) else {
            return;
        };
        if self.services.config.player.skip_marks != "auto"
            || !self.view.loaded
            || self.view.paused
            || self.replaying
            || self.practice.is_some()
            || self.popups.is_open()
        {
            return;
        }
        let now = self.services.clock.monotonic();
        if let Some(mark) = self.skip.take(mark, now) {
            self.skip_to_end(mark);
        }
    }
}

/// What tells an answer of one episode from another's.
fn question(q: &SkipQuery) -> String {
    format!(
        "{}/{}/{}/{}",
        q.series.mal_id.unwrap_or(0),
        q.series.anilist_id.unwrap_or(0),
        q.season,
        q.episode
    )
}
