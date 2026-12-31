// SPDX-License-Identifier: GPL-3.0-only

//! The openings and endings of the video playing (PLY-025): from the names
//! of its chapters, else from AniSkip when the user turned it on. Without
//! either, nothing is ever skipped.

use std::time::Duration;

use nikomiru_library::skip_marks::{SkipPart, SkipRecord};
use nikomiru_player::player::Chapter;

/// A file this much longer or shorter than the one measured is another cut.
const LENGTH_TOLERANCE_MS: i64 = 5_000;
/// An opening or ending is at least and at most this long.
const LENGTH_MS: std::ops::RangeInclusive<i64> = 15_000..=240_000;
/// Playback enters a part in its first moments; further in, the user went
/// there.
const ENTRY_MS: i64 = 1_500;
/// The button stays this long without the pointer.
const BUTTON_MS: i64 = 10_000;
/// How long the way back is offered after a skip by itself.
const BACK_FOR: Duration = Duration::from_secs(8);

/// A part of the video that can be skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    /// The ending, rather than the opening.
    pub ending: bool,
    /// Its start, in milliseconds.
    pub start_ms: i64,
    /// Its end.
    pub end_ms: i64,
}

/// `Some(ending)` for a chapter named as an opening or an ending.
fn named(title: &str) -> Option<bool> {
    let lower = title.trim().to_lowercase();
    if lower.contains("オープニング") {
        return Some(false);
    }
    if lower.contains("エンディング") {
        return Some(true);
    }
    let mut words = lower
        .split(|c: char| !c.is_alphanumeric())
        .map(|w| w.trim_matches(|c: char| c.is_ascii_digit()))
        .filter(|w| !w.is_empty());
    let ending = match words.next()? {
        "op" | "opening" => false,
        "ed" | "ending" => true,
        _ => return None,
    };
    // "Opening Theme", "Ending Credits"; not "Opening the door"
    words
        .all(|w| {
            matches!(
                w,
                "theme" | "song" | "credits" | "credit" | "sequence" | "a" | "b" | "v"
            )
        })
        .then_some(ending)
}

/// The parts the chapters name, each up to the next chapter.
pub fn from_chapters(chapters: &[Chapter], duration_ms: i64) -> Vec<Mark> {
    let ms = |seconds: f64| (seconds * 1000.0).round() as i64;
    chapters
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let mark = Mark {
                ending: named(c.title.as_deref()?)?,
                start_ms: ms(c.time),
                end_ms: chapters.get(i + 1).map_or(duration_ms, |n| ms(n.time)),
            };
            LENGTH_MS
                .contains(&(mark.end_ms - mark.start_ms))
                .then_some(mark)
        })
        .collect()
}

/// The parts of an answer that fit a video this long: of each kind, those of
/// the file nearest in length.
pub fn from_answer(parts: &[SkipPart], duration_ms: i64) -> Vec<Mark> {
    let off = |p: &SkipPart| (p.length_ms - duration_ms).abs();
    [false, true]
        .into_iter()
        .filter_map(|ending| {
            parts
                .iter()
                .filter(|p| p.ending == ending && p.length_ms > 0)
                .filter(|p| off(p) <= LENGTH_TOLERANCE_MS)
                .filter(|p| LENGTH_MS.contains(&(p.end_ms - p.start_ms)))
                .filter(|p| p.start_ms >= 0 && p.start_ms < duration_ms)
                .min_by_key(|p| off(p))
                .map(|p| Mark {
                    ending,
                    start_ms: p.start_ms,
                    end_ms: p.end_ms.min(duration_ms),
                })
        })
        .collect()
}

/// The parts of the video playing, and what was done of them.
#[derive(Debug, Default)]
pub struct Skip {
    /// What the library keeps for the video.
    pub record: SkipRecord,
    /// The parts; the user may have turned them off for this video.
    pub marks: Vec<Mark>,
    /// The position before this one.
    last: Option<i64>,
    /// Skipped by itself already, by start: once each.
    done: Vec<i64>,
    /// The part just skipped by itself, and until when the way back is
    /// offered.
    back: Option<(Mark, Duration)>,
}

impl Skip {
    /// Finds the parts again, from the chapters or the answer.
    pub fn refresh(&mut self, chapters: &[Chapter], duration_ms: i64) {
        self.marks = from_chapters(chapters, duration_ms);
        for mark in from_answer(&self.record.parts, duration_ms) {
            if self.marks.iter().all(|m| m.ending != mark.ending) {
                self.marks.push(mark);
            }
        }
        self.marks.sort_by_key(|m| m.start_ms);
    }

    /// The part at `pos_ms`, unless they are off.
    pub fn at(&self, pos_ms: i64) -> Option<Mark> {
        (!self.record.off)
            .then(|| {
                self.marks
                    .iter()
                    .copied()
                    .find(|m| (m.start_ms..m.end_ms - 1_000).contains(&pos_ms))
            })
            .flatten()
    }

    /// The part to offer a button for: at its start, then with the controls.
    pub fn offered(&self, pos_ms: i64, controls: bool) -> Option<Mark> {
        self.at(pos_ms)
            .filter(|m| controls || pos_ms < m.start_ms + BUTTON_MS)
    }

    /// The video is at `pos_ms`: the part playback has just entered, if any.
    /// Not one the user went to, forwards or back.
    pub fn moved(&mut self, pos_ms: i64) -> Option<Mark> {
        let last = self.last.replace(pos_ms);
        self.at(pos_ms).filter(|m| {
            pos_ms < m.start_ms + ENTRY_MS
                && last.is_none_or(|l| l <= m.start_ms && pos_ms - l < ENTRY_MS)
        })
    }

    /// Whether to skip `mark` by itself, entered now: once.
    pub fn take(&mut self, mark: Mark, now: Duration) -> Option<Mark> {
        if self.done.contains(&mark.start_ms) {
            return None;
        }
        self.done.push(mark.start_ms);
        self.back = Some((mark, now + BACK_FOR));
        Some(mark)
    }

    /// The part just skipped by itself, while it can be gone back to.
    pub fn back(&self, now: Duration) -> Option<Mark> {
        self.back.filter(|(_, until)| now < *until).map(|(m, _)| m)
    }

    /// The way back is no longer offered.
    pub fn forget_back(&mut self) -> Option<Mark> {
        self.back.take().map(|(m, _)| m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chapter(time: f64, title: &str) -> Chapter {
        Chapter {
            time,
            title: (!title.is_empty()).then(|| title.into()),
        }
    }

    // T-PLY-025
    #[test]
    fn chapters_name_the_opening_and_the_ending() {
        for (title, kind) in [
            ("OP", Some(false)),
            ("Opening", Some(false)),
            ("OP1", Some(false)),
            ("Opening Theme", Some(false)),
            ("オープニング", Some(false)),
            ("ED", Some(true)),
            ("Ending Credits", Some(true)),
            ("ED 02", Some(true)),
            ("エンディング", Some(true)),
            ("Opening the door", None),
            ("Intro", None),
            ("Part A", None),
            ("Edward", None),
            ("Operation", None),
            ("", None),
        ] {
            assert_eq!(named(title), kind, "{title}");
        }
        let list = [
            chapter(0.0, "Prologue"),
            chapter(60.0, "OP"),
            chapter(150.0, "Part A"),
            chapter(1_300.0, "ED"),
        ];
        let mark = |ending, start_ms, end_ms| Mark {
            ending,
            start_ms,
            end_ms,
        };
        assert_eq!(
            from_chapters(&list, 1_390_000),
            [
                mark(false, 60_000, 150_000),
                mark(true, 1_300_000, 1_390_000)
            ]
        );
        // a chapter as long as the episode is not an opening
        assert!(from_chapters(&[chapter(0.0, "Opening")], 1_390_000).is_empty());
    }

    fn part(ending: bool, start_ms: i64, length_ms: i64) -> SkipPart {
        SkipPart {
            ending,
            start_ms,
            end_ms: start_ms + 90_000,
            length_ms,
        }
    }

    // T-PLY-025
    #[test]
    fn only_an_answer_for_a_file_of_this_length_counts() {
        let parts = [
            part(false, 10_000, 1_424_000),
            part(false, 20_000, 1_421_000),
            part(true, 1_300_000, 1_560_000),
        ];
        let found = from_answer(&parts, 1_420_000);
        assert_eq!(found.len(), 1, "another cut's ending: {found:?}");
        assert_eq!(found[0].start_ms, 20_000, "the nearest");
        assert!(from_answer(&parts, 1_430_000).is_empty());
        assert!(from_answer(&[], 1_420_000).is_empty());
    }

    // T-PLY-025
    #[test]
    fn skipped_by_itself_once_and_not_where_the_user_went() {
        let t = Duration::from_secs;
        let mut s = Skip::default();
        assert!(s.moved(0).is_none(), "nothing known");
        s.record.parts = vec![part(false, 60_000, 1_420_000)];
        s.refresh(&[], 1_420_000);
        assert!(s.moved(80_000).is_none(), "in the middle");
        assert!(s.moved(60_500).is_none(), "gone back to its start");
        assert!(s.moved(59_900).is_none());
        assert!(s.offered(65_000, false).is_some());
        assert!(s.offered(80_000, false).is_none());
        assert!(s.offered(80_000, true).is_some());
        let mark = s.moved(60_100).unwrap();
        assert_eq!(s.take(mark, t(1)), Some(mark));
        assert_eq!(mark.end_ms, 150_000);
        assert_eq!(s.back(t(5)), Some(mark));
        assert_eq!(s.back(t(9)), None);
        assert!(s.moved(59_990).is_none());
        let again = s.moved(60_010).unwrap();
        assert!(s.take(again, t(20)).is_none(), "once: it plays");
        assert!(s.at(60_100).is_some(), "the button stays");
        // off for this video
        s.record.off = true;
        assert!(s.at(60_100).is_none());
        // the chapters win over the answer
        let mut s = Skip::default();
        s.record.parts = vec![part(false, 60_000, 1_420_000)];
        s.refresh(&[chapter(30.0, "OP"), chapter(120.0, "Part A")], 1_420_000);
        assert_eq!(s.marks.len(), 1);
        assert_eq!(s.marks[0].start_ms, 30_000);
    }
}
