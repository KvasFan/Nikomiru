// SPDX-License-Identifier: GPL-3.0-only

//! The words looked up (KNW-063): when, and in which video or book, apart
//! from the words met (KNW-018) and the cards made. Each word, by its stored
//! key (LNG-002), has the times of its lookups, so that the histories of two
//! devices join without counting anything twice. An additive table: the
//! schema version stays as it is (ADR 0007 §26).

use std::collections::{BTreeMap, HashMap};

use redb::{ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};

use crate::db::{Library, LibraryError, db_err};
use crate::words::{language_key, split_language, word_key};

/// The lookups by the word's stored key.
pub(crate) const LOOKUPS: TableDefinition<&str, &[u8]> = TableDefinition::new("word_lookups");

/// The same word looked up again within this time is one lookup: a popup
/// closed and opened again, a pointer that wavers.
pub const AGAIN_MS: i64 = 30_000;

/// The latest lookups kept of a word.
pub const KEPT: usize = 500;

/// The lookups of a word.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lookups {
    /// When the user forgot the ones before (Unix ms); 0 for never.
    pub forgotten_at: i64,
    /// Each lookup's time (Unix ms) and the uid of its video or book, empty
    /// for none.
    pub times: BTreeMap<i64, String>,
}

impl Lookups {
    /// Joins the lookups of another device: neither order nor repetition
    /// changes the outcome, and what was forgotten stays so.
    pub fn merge(&mut self, other: &Self) {
        self.forgotten_at = self.forgotten_at.max(other.forgotten_at);
        for (at, uid) in &other.times {
            let ours = self.times.entry(*at).or_default();
            if *uid > *ours {
                ours.clone_from(uid);
            }
        }
        self.trim();
    }

    fn trim(&mut self) {
        let forgotten = self.forgotten_at;
        self.times.retain(|at, _| *at > forgotten);
        while self.times.len() > KEPT {
            self.times.pop_first();
        }
    }
}

/// A word looked up, for the statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookedUp {
    /// Its headword.
    pub expression: String,
    /// Its reading.
    pub reading: String,
    /// Its lookups.
    pub count: usize,
    /// Those since the day given.
    pub recent: usize,
    /// The latest one (Unix ms).
    pub last: i64,
    /// Where the latest one was: the uid of a video or book, or empty.
    pub media: String,
}

impl Library {
    /// Adds a lookup of a word of `language` in `media` at `at_ms`; false
    /// when it is the one just before again.
    pub fn record_lookup(
        &self,
        language: &str,
        expression: &str,
        reading: &str,
        media: &str,
        at_ms: i64,
    ) -> Result<bool, LibraryError> {
        if expression.trim().is_empty() {
            return Ok(false);
        }
        let key = language_key(language, &word_key(expression, reading));
        let tx = self.write()?;
        {
            let mut table = db_err!(tx.open_table(LOOKUPS))?;
            let mut word: Lookups = match db_err!(table.get(key.as_str()))? {
                Some(value) => postcard::from_bytes(value.value())?,
                None => Lookups::default(),
            };
            if word.times.keys().any(|t| (t - at_ms).abs() < AGAIN_MS) || at_ms <= word.forgotten_at
            {
                return Ok(false);
            }
            word.times.insert(at_ms, media.to_string());
            word.trim();
            db_err!(table.insert(key.as_str(), postcard::to_stdvec(&word)?.as_slice()))?;
        }
        db_err!(tx.commit())?;
        Ok(true)
    }

    /// Forgets the lookups of a word up to `at_ms`, here and, with the
    /// sync, on the other devices.
    pub fn forget_lookups(
        &self,
        language: &str,
        expression: &str,
        reading: &str,
        at_ms: i64,
    ) -> Result<(), LibraryError> {
        let key = language_key(language, &word_key(expression, reading));
        let tx = self.write()?;
        {
            let mut table = db_err!(tx.open_table(LOOKUPS))?;
            let mut word: Lookups = match db_err!(table.get(key.as_str()))? {
                Some(value) => postcard::from_bytes(value.value())?,
                None => Lookups::default(),
            };
            let last = word.times.last_key_value().map_or(0, |(at, _)| *at);
            word.forgotten_at = word.forgotten_at.max(at_ms).max(last);
            word.trim();
            db_err!(table.insert(key.as_str(), postcard::to_stdvec(&word)?.as_slice()))?;
        }
        db_err!(tx.commit())?;
        Ok(())
    }

    /// Every word's lookups, by stored key. A library without the table has
    /// none, and reading does not create it.
    pub fn word_lookups(&self) -> Result<HashMap<String, Lookups>, LibraryError> {
        self.read(|tx| match tx.open_table(LOOKUPS) {
            Ok(table) => {
                let mut out = HashMap::new();
                for row in db_err!(table.iter())? {
                    let (key, value) = db_err!(row)?;
                    out.insert(
                        key.value().to_string(),
                        postcard::from_bytes(value.value())?,
                    );
                }
                Ok(out)
            }
            Err(redb::TableError::TableDoesNotExist(_)) => Ok(HashMap::new()),
            Err(error) => Err(LibraryError::Db(error.into())),
        })
    }

    /// The words of `language` looked up most, then most lately; `recent`
    /// counts the lookups from `since_ms`. The first `limit` by either count.
    pub fn most_looked_up(
        &self,
        language: &str,
        since_ms: i64,
        limit: usize,
    ) -> Result<Vec<LookedUp>, LibraryError> {
        let language = if language.is_empty() {
            crate::words::LEGACY_LANGUAGE
        } else {
            language
        };
        let mut rows: Vec<LookedUp> = self
            .word_lookups()?
            .into_iter()
            .filter_map(|(key, word)| {
                let (lang, plain) = split_language(&key);
                let (last, media) = word.times.last_key_value()?;
                let (expression, reading) = plain.split_once('\n').unwrap_or((plain, ""));
                (lang == language).then(|| LookedUp {
                    expression: expression.to_string(),
                    reading: reading.to_string(),
                    count: word.times.len(),
                    recent: word.times.range(since_ms..).count(),
                    last: *last,
                    media: media.clone(),
                })
            })
            .collect();
        let order = |a: &LookedUp, b: &LookedUp| {
            (b.last, &a.expression, &a.reading).cmp(&(a.last, &b.expression, &b.reading))
        };
        rows.sort_by(|a, b| b.recent.cmp(&a.recent).then_with(|| order(a, b)));
        let lately: std::collections::HashSet<(String, String)> = rows
            .iter()
            .take(limit)
            .filter(|r| r.recent > 0)
            .map(|r| (r.expression.clone(), r.reading.clone()))
            .collect();
        rows.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| order(a, b)));
        let mut at = 0;
        rows.retain(|r| {
            at += 1;
            at <= limit || lately.contains(&(r.expression.clone(), r.reading.clone()))
        });
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> (tempfile::TempDir, Library) {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(&dir.path().join("library.redb")).unwrap();
        (dir, lib)
    }

    // T-KNW-063: a word's lookups are counted apart, a popup opened again is
    // the same one, languages stay separate, and reading makes no table
    #[test]
    fn lookups_are_counted_once_each() {
        let (_dir, lib) = library();
        assert!(lib.word_lookups().unwrap().is_empty());
        let add = |lang: &str, w: &str, r: &str, at: i64| {
            lib.record_lookup(lang, w, r, "video/a", at).unwrap()
        };
        assert!(add("ja", "猫", "ねこ", 100_000));
        assert!(!add("ja", "猫", "ねこ", 110_000), "the same popup again");
        assert!(add("ja", "猫", "ねこ", 200_000));
        assert!(add("ja", "犬", "いぬ", 300_000));
        assert!(add("en", "cat", "", 400_000));
        assert!(!add("ja", " ", "", 500_000));
        let top = lib.most_looked_up("ja", 250_000, 10).unwrap();
        let row = |r: &LookedUp| (r.expression.clone(), r.count, r.recent, r.last);
        assert_eq!(row(&top[0]), ("猫".into(), 2, 0, 200_000));
        assert_eq!(row(&top[1]), ("犬".into(), 1, 1, 300_000));
        assert_eq!(top.len(), 2);
        // the most looked up lately is there too when the list is short
        let short = lib.most_looked_up("ja", 250_000, 1).unwrap();
        assert_eq!(short.len(), 2);
        assert_eq!(
            lib.most_looked_up("en", 0, 10).unwrap()[0].expression,
            "cat"
        );
        lib.forget_lookups("ja", "猫", "ねこ", 250_000).unwrap();
        assert_eq!(lib.most_looked_up("ja", 0, 10).unwrap().len(), 1);
        assert!(add("ja", "猫", "ねこ", 600_000), "counted anew");
    }

    // T-KNW-063: two devices' histories join in any order, any number of
    // times, and what was forgotten on one is forgotten on both
    #[test]
    fn histories_join_without_counting_twice() {
        let of = |forgotten_at, times: &[(i64, &str)]| Lookups {
            forgotten_at,
            times: times.iter().map(|(t, u)| (*t, (*u).to_string())).collect(),
        };
        let a = of(0, &[(10, "a"), (20, "")]);
        let b = of(15, &[(20, "b"), (30, "b")]);
        let join = |x: &Lookups, y: &Lookups| {
            let mut out = x.clone();
            out.merge(y);
            out
        };
        assert_eq!(join(&a, &b), join(&b, &a));
        assert_eq!(join(&join(&a, &b), &b), join(&a, &b));
        assert_eq!(join(&a, &b), of(15, &[(20, "b"), (30, "b")]));
        let many = Lookups {
            forgotten_at: 0,
            times: (1..=2 * KEPT as i64).map(|t| (t, String::new())).collect(),
        };
        let kept = join(&a, &many);
        assert_eq!(kept.times.len(), KEPT);
        assert_eq!(*kept.times.first_key_value().unwrap().0, KEPT as i64 + 1);
    }
}
