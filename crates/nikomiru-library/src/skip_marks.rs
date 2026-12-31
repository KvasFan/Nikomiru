// SPDX-License-Identifier: GPL-3.0-only

//! The openings and endings of a video (PLY-025), in a table of their own
//! (§8 `skip_marks`): what AniSkip answered, so that it is not asked at each
//! opening, and whether the user turned them off for this video.

use redb::TableDefinition;
use serde::{Deserialize, Serialize};

use crate::db::{Library, LibraryError, db_err};

/// By video.
const SKIP_MARKS: TableDefinition<&str, &[u8]> = TableDefinition::new("skip_marks");

/// An answer with something in it is good for this long, in milliseconds.
const KNOWN_FOR: i64 = 30 * 86_400_000;
/// An empty one: someone may measure the episode in the next days.
const NOTHING_FOR: i64 = 3 * 86_400_000;

/// A part of the video.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkipPart {
    /// The ending, rather than the opening.
    pub ending: bool,
    /// Its start, in milliseconds.
    pub start_ms: i64,
    /// Its end.
    pub end_ms: i64,
    /// The length of the file it was measured in.
    pub length_ms: i64,
}

/// What is kept for a video.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SkipRecord {
    /// Nothing is skipped in this video.
    pub off: bool,
    /// The question the answer is of: the series, season and episode.
    pub question: String,
    /// When it was asked (Unix ms); 0: never.
    pub asked_at: i64,
    /// The answer.
    pub parts: Vec<SkipPart>,
}

impl SkipRecord {
    /// Whether the answer still holds for `question` at `now`.
    pub fn answers(&self, question: &str, now: i64) -> bool {
        let good = if self.parts.is_empty() {
            NOTHING_FOR
        } else {
            KNOWN_FOR
        };
        self.asked_at > 0
            && self.question == question
            && (0..good).contains(&(now.saturating_sub(self.asked_at)))
    }
}

impl Library {
    /// What is kept for the video `uid`.
    pub fn skip_marks(&self, uid: &str) -> Result<SkipRecord, LibraryError> {
        self.read(|tx| match tx.open_table(SKIP_MARKS) {
            Ok(t) => match db_err!(t.get(uid))? {
                Some(v) => Ok(postcard::from_bytes(v.value())?),
                None => Ok(SkipRecord::default()),
            },
            Err(redb::TableError::TableDoesNotExist(_)) => Ok(SkipRecord::default()),
            Err(e) => Err(LibraryError::Db(e.into())),
        })
    }

    /// Keeps `record` for the video `uid`.
    pub fn set_skip_marks(&self, uid: &str, record: &SkipRecord) -> Result<(), LibraryError> {
        let tx = self.write()?;
        {
            let mut t = db_err!(tx.open_table(SKIP_MARKS))?;
            if *record == SkipRecord::default() {
                db_err!(t.remove(uid))?;
            } else {
                db_err!(t.insert(uid, postcard::to_stdvec(record)?.as_slice()))?;
            }
        }
        db_err!(tx.commit())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-PLY-025
    #[test]
    fn an_answer_is_kept_for_its_question_and_its_time() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(&dir.path().join("library.redb")).unwrap();
        assert_eq!(lib.skip_marks("v").unwrap(), SkipRecord::default());
        let day = 86_400_000;
        let mut record = SkipRecord {
            question: "1/1/2".into(),
            asked_at: day,
            ..SkipRecord::default()
        };
        lib.set_skip_marks("v", &record).unwrap();
        assert_eq!(lib.skip_marks("v").unwrap(), record);
        assert!(record.answers("1/1/2", 2 * day));
        assert!(!record.answers("1/1/3", 2 * day), "another episode");
        assert!(!record.answers("1/1/2", 5 * day), "nothing: asked again");
        record.parts.push(SkipPart {
            ending: false,
            start_ms: 0,
            end_ms: 90_000,
            length_ms: 1_420_000,
        });
        assert!(record.answers("1/1/2", 5 * day));
        assert!(!record.answers("1/1/2", 40 * day));
        assert!(!SkipRecord::default().answers("", day));
        lib.set_skip_marks("v", &SkipRecord::default()).unwrap();
        assert_eq!(lib.skip_marks("v").unwrap(), SkipRecord::default());
    }
}
