// SPDX-License-Identifier: GPL-3.0-only

//! Subtitles placed in sections (SUB-064), in a table of their own (§8
//! `subtitle_sections`): by the subtitle's own key, as the lines edited by
//! hand (SUB-063). The file itself is never written; a library without the
//! table has none.

use nikomiru_subs::sections::{Section, valid};
use redb::TableDefinition;

use crate::db::{Library, LibraryError, db_err};

/// By the subtitle's key.
pub(crate) const SUBTITLE_SECTIONS: TableDefinition<&str, &[u8]> =
    TableDefinition::new("subtitle_sections");

impl Library {
    /// The sections the subtitle of `key` is placed by; none: as in its file.
    pub fn subtitle_sections(&self, key: &str) -> Result<Vec<Section>, LibraryError> {
        let sections: Vec<Section> = self.read(|tx| match tx.open_table(SUBTITLE_SECTIONS) {
            Ok(t) => match db_err!(t.get(key))? {
                Some(v) => Ok(postcard::from_bytes(v.value())?),
                None => Ok(Vec::new()),
            },
            Err(redb::TableError::TableDoesNotExist(_)) => Ok(Vec::new()),
            Err(e) => Err(LibraryError::Db(e.into())),
        })?;
        Ok(if valid(&sections) {
            sections
        } else {
            Vec::new()
        })
    }

    /// Keeps the sections of a subtitle; with none, it is as in its file
    /// again. Sections that are not valid are refused with `false`.
    pub fn set_subtitle_sections(
        &self,
        key: &str,
        sections: &[Section],
    ) -> Result<bool, LibraryError> {
        if !valid(sections) {
            return Ok(false);
        }
        let tx = self.write()?;
        {
            let mut t = db_err!(tx.open_table(SUBTITLE_SECTIONS))?;
            if sections.is_empty() {
                db_err!(t.remove(key))?;
            } else {
                db_err!(t.insert(key, postcard::to_stdvec(sections)?.as_slice()))?;
            }
        }
        db_err!(tx.commit())?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-SUB-064
    #[test]
    fn sections_are_kept_by_subtitle() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(&dir.path().join("library.redb")).unwrap();
        assert!(lib.subtitle_sections("k").unwrap().is_empty(), "no table");
        let two = [
            Section {
                from_ms: 1_000,
                offset_ms: 500,
            },
            Section {
                from_ms: 60_000,
                offset_ms: 10_500,
            },
        ];
        assert!(lib.set_subtitle_sections("k", &two).unwrap());
        assert!(lib.set_subtitle_sections("other", &two[..1]).unwrap());
        assert_eq!(lib.subtitle_sections("k").unwrap(), two);
        // refused: out of order
        let bad = [two[1], two[0]];
        assert!(!lib.set_subtitle_sections("k", &bad).unwrap());
        assert_eq!(lib.subtitle_sections("k").unwrap(), two);
        // back as in the file
        assert!(lib.set_subtitle_sections("k", &[]).unwrap());
        assert!(lib.subtitle_sections("k").unwrap().is_empty());
        assert_eq!(lib.subtitle_sections("other").unwrap().len(), 1);
    }
}
