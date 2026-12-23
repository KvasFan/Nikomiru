// SPDX-License-Identifier: GPL-3.0-only

//! Books from the interface (SPECIFICATION §6.16): their list, the book open,
//! and reading a file off the interface's thread.

use std::path::PathBuf;

use nikomiru_books::Book;
use nikomiru_library::books::BookRecord;

use crate::i18n::Translator;

/// The book open.
#[derive(Debug)]
pub struct OpenBook {
    /// Its uid.
    pub uid: String,
    /// The book.
    pub book: Book,
    /// The chapter shown.
    pub chapter: usize,
    /// The paragraph at the top of the page.
    pub paragraph: usize,
    /// The view must go to that paragraph (on opening, or a new chapter).
    pub jump: bool,
    /// When reading started (monotonic ms), and how far along.
    pub started: (i64, u64),
    /// The sentence of the paragraph shown in sentence focus (RDR-004).
    pub sentence: usize,
}

/// The smallest and largest size of a book's text, as a share of the usual
/// one (RDR-005).
pub const TEXT_ZOOM: std::ops::RangeInclusive<f32> = 0.6..=2.5;

/// A text size kept or asked for, within [`TEXT_ZOOM`], in steps of 5 %;
/// none, or one that is not a number, is the usual size.
pub fn text_zoom(zoom: Option<f32>) -> f32 {
    let zoom = zoom.filter(|z| z.is_finite()).unwrap_or(1.0);
    let zoom = zoom.clamp(*TEXT_ZOOM.start(), *TEXT_ZOOM.end());
    (zoom * 20.0).round() / 20.0
}

/// The Books page.
#[derive(Debug, Default)]
pub struct BooksPage {
    /// Whole-book scores requested from the list (KNW-016).
    pub scores: crate::book_scores::Scores,
    /// The current text chapter's score and words (KNW-014/015).
    pub study: crate::reader_words::Study,
    /// The books.
    pub list: Vec<(String, BookRecord)>,
    /// The book open.
    pub open: Option<OpenBook>,
    /// The word looked up: its paragraph and bytes (BOK-006).
    pub highlight: Option<(usize, std::ops::Range<usize>)>,
    /// The text an annotation or a search result led to: its paragraph and
    /// bytes (RDR-002, RDR-003).
    pub found: Option<(usize, std::ops::Range<usize>)>,
    /// A book is being read.
    pub busy: bool,
    /// The page's message, and whether it is good news.
    pub status: Option<(String, bool)>,
    /// Where reading a manga stands (MNG-003).
    pub ocr: crate::ocr::OcrState,
    /// The book follows the audiobook playing (ABK-005).
    pub along: Option<ReadAlong>,
}

/// A book read along with the audiobook playing (ABK-005).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadAlong {
    /// The book's uid.
    pub book: String,
    /// Where each line of the audiobook is in it, by the line's index.
    pub places: Vec<Option<(usize, usize)>>,
    /// The paragraph of the line heard last: chapter and paragraph.
    pub heard: Option<(usize, usize)>,
}

/// What reading a file came to.
pub type Read = Result<Book, String>;

/// Reads `path` on a thread of its own; `done` gets the book, or why not.
pub fn start_read(
    mut path: PathBuf,
    translator: Translator,
    support: std::sync::Arc<dyn nikomiru_books::documents::Support>,
    done: Box<dyn FnOnce(PathBuf, Read) + Send>,
) {
    let spawned = std::thread::Builder::new()
        .name("book".into())
        .spawn(move || {
            // Retain a directory's trailing separator in the stored source
            // path. Shelves can then recognise it without filesystem I/O,
            // even when its name contains dots or looks like a book file.
            if path.is_dir() {
                path.push("");
            }
            let read =
                nikomiru_books::read_with_support(&path, &*support, &nikomiru_core::Cancel::new())
                    .map_err(|e| translator.error(&e));
            done(path, read);
        });
    if let Err(e) = spawned {
        tracing::error!("cannot start the book thread: {e}");
    }
}

/// A pasted document captured by the explicit editor submission.
#[derive(Debug, Clone)]
pub struct Paste {
    /// Display title, bounded by the document reader.
    pub title: String,
    /// Original text; never rendered as executable HTML.
    pub text: String,
    /// Explicit plain-text or Markdown interpretation.
    pub format: nikomiru_books::text::Format,
}
/// A validated, retained source or translated failure.
pub type Pasted = Result<(PathBuf, Book), String>;

/// Validate, atomically save and parse a pasted source off the UI thread.
pub fn start_paste(
    dir: PathBuf,
    paste: Paste,
    translator: Translator,
    done: Box<dyn FnOnce(Pasted) + Send>,
) -> Result<(), String> {
    let errors = translator.clone();
    std::thread::Builder::new()
        .name("paste-book".into())
        .spawn(move || {
            done(
                nikomiru_books::text::save(&dir, &paste.title, &paste.text, paste.format)
                    .map_err(|e| translator.error(&e)),
            );
        })
        .map(|_| ())
        .map_err(|e| errors.tr("error-book-io", &[("reason", e.to_string())]))
}

/// The share of a book read, in percent.
pub fn percent(record: &BookRecord) -> u64 {
    (record.read_chars * 100)
        .checked_div(record.chars)
        .unwrap_or(0)
        .min(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-MNG-001, T-BOK-004: dotted folder names still read as scans and
    // retain their directory source when stored and reopened.
    #[test]
    fn scan_folders_keep_their_source_kind_and_pages() {
        let dir = tempfile::tempdir().unwrap();
        let lib_path = dir.path().join("library.redb");
        for name in ["Volume.01", "Scans.pdf"] {
            let folder = dir.path().join(name);
            std::fs::create_dir_all(folder.join("chapter2")).unwrap();
            for page in ["p10.png", "p2.png", "chapter2/p1.png"] {
                std::fs::write(folder.join(page), b"scan").unwrap();
            }
            let (tx, rx) = std::sync::mpsc::channel();
            start_read(
                folder.clone(),
                Translator::new("en"),
                std::sync::Arc::new(nikomiru_books::documents::Builtin),
                Box::new(move |path, result| {
                    tx.send((path, result)).unwrap();
                }),
            );
            let (path, result) = rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
            let book = result.unwrap();
            assert!(book.manga);
            assert_eq!(book.title, name);
            assert_eq!(book.chars(), 3);
            assert_eq!(
                book.chapters[0].paragraphs[0].image.as_deref(),
                Some("chapter2/p1.png")
            );
            assert_eq!(
                book.chapters[1].paragraphs[0].image.as_deref(),
                Some("p2.png")
            );
            assert!(path.to_string_lossy().ends_with(std::path::MAIN_SEPARATOR));
            let uid = nikomiru_library::books::book_uid(&book.title, "", book.chars());
            let lib = nikomiru_library::Library::open(&lib_path).unwrap();
            lib.put_book(
                &uid,
                &BookRecord {
                    path: path.to_string_lossy().into_owned(),
                    title: book.title,
                    chars: 3,
                    chapter: 1,
                    read_chars: 1,
                    ..Default::default()
                },
            )
            .unwrap();
            drop(lib);
            let lib = nikomiru_library::Library::open(&lib_path).unwrap();
            let saved = lib.book(&uid).unwrap().unwrap();
            assert_eq!(saved.chapter, 1);
            assert_eq!(saved.read_chars, 1);
            assert!(saved.path.ends_with(std::path::MAIN_SEPARATOR));
            assert!(
                nikomiru_books::read(PathBuf::from(saved.path).as_path())
                    .unwrap()
                    .manga
            );
        }
    }

    // T-BOK-005
    #[test]
    fn the_share_read() {
        let record = |read_chars, chars| BookRecord {
            read_chars,
            chars,
            ..BookRecord::default()
        };
        assert_eq!(percent(&record(1, 4)), 25);
        assert_eq!(percent(&record(0, 0)), 0);
        assert_eq!(percent(&record(9, 4)), 100);
    }

    // T-RDR-005: the text's size kept within its range, in steps of 5 %
    #[test]
    fn the_text_zoom_kept() {
        assert_eq!(text_zoom(None), 1.0);
        assert_eq!(text_zoom(Some(f32::NAN)), 1.0);
        assert_eq!(text_zoom(Some(1.2189)), 1.2);
        assert_eq!(text_zoom(Some(0.1)), 0.6);
        assert_eq!(text_zoom(Some(9.0)), 2.5);
    }
}
