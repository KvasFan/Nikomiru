// SPDX-License-Identifier: GPL-3.0-only

//! EPUB books read into clean text (BOK-001…BOK-003): the chapters of the
//! spine, each a list of paragraphs, their furigana apart from the text, as
//! the lookup needs it. A book is untrusted: its archive is read within
//! limits, and its scripts, styles and links are simply not read. A CBZ
//! comes out as a book of pages (MNG-001), a web page as a book of one
//! chapter (WEB-002).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod align;
pub mod analysis;
mod cbz;
pub mod documents;
mod epub;
mod markup;
/// Offline data-only Mokuro volumes and original text regions.
pub mod mokuro;
#[cfg(feature = "test-support")]
pub mod sample;
/// Bounded TXT, Markdown and durable pasted documents (BOK-011…BOK-014).
pub mod text;
pub mod vertical;
pub mod web;

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

/// Reads the book at `path`: a folder of pictures, a CBZ by its extension,
/// else an EPUB.
pub fn read(path: &Path) -> Result<Book, BookError> {
    if path.is_dir() {
        return cbz::read_folder(path);
    }
    let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase());
    match extension.as_deref() {
        Some("htmlz" | "docx" | "rtf" | "pdf") => {
            documents::read(path, &documents::Builtin, &nikomiru_core::Cancel::new())
        }
        Some("cbz" | "zip") => cbz::read(path),
        Some("mokuro") => mokuro::read(path),
        Some("html" | "htm" | "xhtml") => web::read(path),
        Some("txt" | "md" | "markdown" | "nikomiru-text") => text::read(path, None),
        _ => epub::read(path),
    }
}

/// Read with native legacy/PDF support, retaining ordinary EPUB/manga behaviour.
pub fn read_with_support(
    path: &Path,
    support: &dyn documents::Support,
    cancel: &nikomiru_core::Cancel,
) -> Result<Book, BookError> {
    analysis::check_cancel(cancel)?;
    if !path.is_dir()
        && path.extension().is_some_and(|e| {
            matches!(
                e.to_string_lossy().to_ascii_lowercase().as_str(),
                "htmlz" | "docx" | "rtf" | "pdf"
            )
        })
    {
        documents::read(path, support, cancel)
    } else {
        let book = read(path)?;
        analysis::check_cancel(cancel)?;
        Ok(book)
    }
}

/// Furigana: the bytes of the paragraph's text it goes over, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ruby {
    /// Its base.
    pub range: Range<usize>,
    /// Its reading.
    pub text: String,
}

/// A paragraph.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Paragraph {
    /// Its text, without furigana.
    pub text: String,
    /// Its furigana.
    pub ruby: Vec<Ruby>,
    /// It is a heading.
    pub heading: bool,
    /// It is a picture instead: its key in [`Book::images`] (BOK-010).
    pub image: Option<String>,
}

/// A file of the spine with text in it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Chapter {
    /// Its first heading, if it has one.
    pub title: Option<String>,
    /// Its paragraphs.
    pub paragraphs: Vec<Paragraph>,
}

/// A book.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Book {
    /// Content-derived identity for loose documents; legacy books retain their existing identity.
    pub identity: Option<String>,
    /// Its title.
    pub title: String,
    /// Its author.
    pub author: String,
    /// It reads from right to left: vertical, unless the user says otherwise
    /// (BOK-009).
    pub right_to_left: bool,
    /// It is made of pages: each chapter is one picture, and a position
    /// counts pages (MNG-001).
    pub manga: bool,
    /// Imported text regions by original manga page; absent for ordinary comics.
    pub manga_regions: BTreeMap<usize, mokuro::Page>,
    /// Its chapters, in reading order.
    pub chapters: Vec<Chapter>,
    /// The bytes of its pictures, by their place in the archive.
    pub images: BTreeMap<String, Vec<u8>>,
}

impl Book {
    /// Characters before chapter `chapter`, paragraph `paragraph`: the
    /// position kept for it, which does not change with the font.
    pub fn chars_before(&self, chapter: usize, paragraph: usize) -> u64 {
        if self.manga {
            return chapter.min(self.chapters.len()) as u64;
        }
        let count = |p: &Paragraph| p.text.chars().count() as u64;
        let earlier: u64 = self
            .chapters
            .iter()
            .take(chapter)
            .flat_map(|c| &c.paragraphs)
            .map(count)
            .sum();
        let here: u64 = self
            .chapters
            .get(chapter)
            .map(|c| c.paragraphs.iter().take(paragraph).map(count).sum())
            .unwrap_or(0);
        earlier + here
    }

    /// Every character.
    pub fn chars(&self) -> u64 {
        self.chars_before(self.chapters.len(), 0)
    }
}

/// Why a book cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BookError {
    /// Reading the file.
    #[error("{0}")]
    Io(String),
    /// It is not an EPUB, or it is damaged.
    #[error("not an EPUB: {0}")]
    NotEpub(String),
    /// Past the limits of an archive.
    #[error("the EPUB is too large")]
    TooLarge,
    /// It has no text: a book of pictures.
    #[error("the EPUB has no text")]
    NoText,
    /// It is not a CBZ, or it is damaged.
    #[error("not a CBZ: {0}")]
    NotCbz(String),
    /// An archive with no pictures.
    #[error("the CBZ has no pages")]
    NoPages,
    /// A page that is not UTF-8: it comes through the app, which decodes it
    /// (WEB-001).
    #[error("the page is not UTF-8")]
    NotPage,
    /// Invalid UTF-8, controls, title or managed document format/version.
    #[error("invalid text document")]
    InvalidText,
    /// Malformed or unsupported inert document structure/encoding.
    #[error("invalid document")]
    InvalidDocument,
    /// Native PDF text extraction is unavailable.
    #[error("PDF text extraction is unavailable")]
    PdfUnavailable,
    /// The selected native document helper failed.
    #[error("document helper: {0}")]
    DocumentTool(String),
    /// An unsupported, unsafe or inconsistent Mokuro volume.
    #[error("invalid Mokuro volume")]
    InvalidMokuro,
}

impl nikomiru_core::Localized for BookError {
    fn message_id(&self) -> &'static str {
        match self {
            Self::Io(_) => "error-book-io",
            Self::NotEpub(_) => "error-book-format",
            Self::TooLarge => "error-book-too-large",
            Self::NoText => "error-book-no-text",
            Self::NotCbz(_) => "error-book-cbz",
            Self::NoPages => "error-book-no-pages",
            Self::NotPage => "error-book-not-page",
            Self::InvalidText => "error-book-invalid-text",
            Self::InvalidMokuro => "error-book-mokuro",
            Self::InvalidDocument => "error-book-document",
            Self::PdfUnavailable => "error-book-pdf-helper",
            Self::DocumentTool(_) => "error-book-document-tool",
        }
    }

    fn message_args(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Io(reason)
            | Self::NotEpub(reason)
            | Self::NotCbz(reason)
            | Self::DocumentTool(reason) => {
                vec![("reason", reason.clone())]
            }
            Self::TooLarge
            | Self::NoText
            | Self::NoPages
            | Self::NotPage
            | Self::InvalidText
            | Self::InvalidMokuro
            | Self::InvalidDocument
            | Self::PdfUnavailable => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-ERR-001
    #[test]
    fn every_error_has_its_message() {
        let errors = [
            BookError::Io("r".into()),
            BookError::NotEpub("r".into()),
            BookError::TooLarge,
            BookError::NoText,
            BookError::NotCbz("r".into()),
            BookError::NoPages,
            BookError::NotPage,
            BookError::InvalidText,
            BookError::InvalidMokuro,
        ];
        let refs: Vec<&dyn nikomiru_core::Localized> = errors
            .iter()
            .map(|e| e as &dyn nikomiru_core::Localized)
            .collect();
        let i18n = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
        let problems = nikomiru_core::error::message_problems(&i18n, &refs);
        assert!(problems.is_empty(), "{problems:#?}");
    }

    // T-BOK-005
    #[test]
    fn a_position_counts_characters() {
        let paragraph = |text: &str| Paragraph {
            text: text.into(),
            ..Paragraph::default()
        };
        let book = Book {
            chapters: vec![
                Chapter {
                    title: None,
                    paragraphs: vec![paragraph("一二"), paragraph("三")],
                },
                Chapter {
                    title: None,
                    paragraphs: vec![paragraph("四五六")],
                },
            ],
            ..Book::default()
        };
        assert_eq!(book.chars_before(0, 1), 2);
        assert_eq!(book.chars_before(1, 0), 3);
        assert_eq!(book.chars(), 6);
    }
}
