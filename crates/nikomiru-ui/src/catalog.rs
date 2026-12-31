// SPDX-License-Identifier: GPL-3.0-only

//! The library from the player (LIB-002…LIB-012): the jobs the app's
//! `library` worker runs off the UI thread (scans, covers, the reads of the
//! home page, the user's edits) and the Library page.

use std::collections::BTreeMap;
use std::path::PathBuf;

use nikomiru_library::home::SeriesSummary;
use nikomiru_library::import::ImportReport;
use nikomiru_library::review::Settings;
use nikomiru_library::series_info::SeriesInfoRecord;
use nikomiru_library::stats::{DayTotal, Segment};
use nikomiru_library::{FolderRecord, Grouping, VideoRecord};

/// What the home page shows (LIB-005).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Home {
    /// "Continue watching": the episodes opened last, the latest first.
    pub continue_watching: Vec<(String, VideoRecord)>,
    /// The series, by name.
    pub series: Vec<SeriesSummary>,
    /// The imported folders, by path.
    pub folders: Vec<(String, FolderRecord)>,
    /// The titles of the media servers' videos (SRV-006), by uid.
    pub server_titles: std::collections::BTreeMap<String, String>,
    /// The videos opened on their own, the last first (VID-001).
    pub history: Vec<(String, VideoRecord)>,
}

impl Home {
    /// The title of a series on the page.
    pub fn series_title(&self, id: u64) -> Option<&str> {
        self.series
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.record.title.as_str())
    }
}

/// A snapshot of owned persistent analysis-cache disk usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct AnalysisCacheUsage {
    /// Complete files and interrupted write temporaries owned by count caches.
    pub files: usize,
    /// Actual file lengths; excludes unrelated cache material.
    pub bytes: u64,
}

/// What the statistics page shows (STA-005).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stats {
    /// Historical distinct unknown words, by media uid/title (KNW-018).
    pub encounters: Vec<(String, String, usize)>,
    /// The words looked up most, in all and in the last [`LOOKUP_DAYS`]
    /// days, with the name of the video or book of the latest lookup
    /// (KNW-063).
    pub lookups: Vec<(nikomiru_library::lookups::LookedUp, String)>,
    /// Count-cache usage, or unavailable metrics without hiding other statistics.
    pub analysis_cache: Option<AnalysisCacheUsage>,
    /// At most 1,000 latest historical words per listed episode (KNW-023).
    pub encounter_words: std::collections::BTreeMap<String, Vec<(String, String, i64)>>,
    /// The totals of each day studied, by day.
    pub days: Vec<DayTotal>,
    /// Time and characters by series (or file), the most studied first.
    pub series: Vec<(String, i64, u64)>,
    /// The latest sessions, with the name of their video.
    pub sessions: Vec<(u128, Segment, String)>,
    /// The review's statistics, once it holds a card or an answer (REV-008).
    pub review: Option<nikomiru_library::review_log::ReviewStats>,
    /// The words' statistics, once a status is set or Anki's words are
    /// read (KNW-010).
    pub words: Option<nikomiru_library::words::WordStats>,
}

/// The days of the lately looked up words (KNW-063).
pub const LOOKUP_DAYS: i64 = 30;

/// The words looked up most the page lists (KNW-063).
pub const LOOKUPS_SHOWN: usize = 100;

/// The sessions the page lists.
pub const SESSIONS_SHOWN: usize = 200;

/// A cover decoded off the UI thread.
#[derive(Clone, PartialEq, Eq)]
pub struct Cover {
    /// Width and height.
    pub size: [usize; 2],
    /// The pixels, RGBA.
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for Cover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cover").field("size", &self.size).finish()
    }
}

impl Cover {
    /// Decodes a JPEG or PNG cover.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        // the limits of the dictionaries' images: a cover may come from the
        // network (MET-001)
        let pixels = crate::popup_view::decode_image(bytes)
            .ok_or_else(|| "not an image Nikomiru reads, or too large".to_string())?;
        Ok(Self {
            size: pixels.size,
            rgba: pixels.rgba,
        })
    }
}

/// An edit of the library by the user (LIB-011, LIB-012).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryEdit {
    /// A series renamed.
    Rename(u64, String),
    /// A series deleted from the library; its files stay.
    Delete(u64),
    /// A series merged into another.
    Merge {
        /// The one merged.
        from: u64,
        /// The one it goes into.
        into: u64,
    },
    /// Episodes moved to another series.
    Move {
        /// The episodes.
        uids: Vec<String>,
        /// Where.
        to: u64,
    },
    /// Episodes split off into a new series.
    Split {
        /// The episodes.
        uids: Vec<String>,
        /// The new series' name.
        title: String,
    },
    /// Episodes removed from the library; their files stay.
    Remove(Vec<String>),
    /// Episodes marked watched, or unwatched, by hand (LIB-014).
    Watched {
        /// The episodes.
        uids: Vec<String>,
        /// Watched, or new again.
        watched: bool,
    },
    /// A study session deleted (STA-005).
    DeleteSession(u128),
    /// Clear one episode’s historical encounters, retaining its sync reset.
    ClearEncounters(String),
    /// Forget the lookups of a word: headword, reading (KNW-063).
    ForgetLookups(String, String),
    /// Delete owned persisted analysis counts, keeping current in-memory analyses.
    ClearAnalysisCache,
    /// What was found online of a series (MET-001), or `None` to forget it;
    /// its cover, already downloaded, becomes the series' own.
    Identify {
        /// The series.
        id: u64,
        /// What was found.
        info: Option<Box<SeriesInfoRecord>>,
        /// The cover image.
        cover: Option<Vec<u8>>,
    },
}

/// A series opened: its episodes in order, and what is known of it online.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeriesDetail {
    /// The episodes.
    pub episodes: Episodes,
    /// What AniList or Jikan said of it (MET-001).
    pub info: Option<SeriesInfoRecord>,
}

/// A series being identified online (MET-001, MET-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identify {
    /// The series.
    pub series: u64,
    /// The source asked.
    pub source: Option<nikomiru_online::metadata::Source>,
    /// What to choose from, when no result has exactly its title.
    pub choices: Vec<nikomiru_online::metadata::SeriesInfo>,
    /// A request is running.
    pub busy: bool,
}

type Done<T> = Box<dyn FnOnce(Result<T, String>) + Send>;

/// The library worker (the app's `library` thread).
pub trait LibraryService: Send {
    /// Apply an explicitly configured/installed FFmpeg to subsequent jobs.
    fn configure_ffmpeg(&self, _path: String) {}
    /// Export condensed episode audio off the UI thread (AUD-010).
    fn condense(&self, request: crate::condense::Request, done: Done<crate::condense::Report>);
    /// The home page.
    fn home(&self, done: Done<Home>);
    /// The episodes of a series, in order, and what is known of it online.
    fn episodes(&self, series: u64, done: Done<SeriesDetail>);
    /// Imports `root`, or scans it again, with `grouping`.
    fn import(&self, root: PathBuf, grouping: Grouping, done: Done<ImportReport>);
    /// Applies an edit.
    fn edit(&self, edit: LibraryEdit, done: Done<()>);
    /// The cover of `series`: the one kept, or the frame of its first
    /// episode, made and kept.
    fn cover(&self, series: u64, done: Done<Cover>);
    /// The statistics (STA-005).
    fn stats(&self, done: Done<Stats>);
    /// The sessions as CSV, written to `path` (STA-005).
    fn export_csv(&self, path: PathBuf, done: Done<PathBuf>);
    /// Export the full historical word set of one episode on the library worker.
    fn export_encounters(&self, uid: String, path: PathBuf, done: Done<PathBuf>) {
        let _ = (uid, path);
        done(Err("library unavailable".into()));
    }
    /// Does `job` in the review, then reads it again (REV-004).
    fn review(
        &self,
        job: crate::review::ReviewJob,
        settings: Settings,
        done: Done<crate::review::Review>,
    );
    /// Keeps a subtitle line edited by hand, or forgets its edit (SUB-063);
    /// `false` when the edit is refused.
    fn subtitle_line(&self, line: SubtitleLine, done: Done<bool>) {
        let _ = line;
        done(Err("library unavailable".into()));
    }
    /// Keeps the sections a subtitle is placed by, or forgets them when
    /// there are none (SUB-064); `false` when they are refused.
    fn subtitle_sections(&self, job: SubtitleSections, done: Done<bool>) {
        let _ = job;
        done(Err("library unavailable".into()));
    }
}

/// The sections a subtitle is placed by (SUB-064); none: as in its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleSections {
    /// The subtitle's key.
    pub key: String,
    /// The sections.
    pub sections: Vec<nikomiru_subs::sections::Section>,
}

/// A subtitle line edited by hand, or back as in its file (SUB-063).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleLine {
    /// The subtitle's key.
    pub key: String,
    /// The line's place in the file.
    pub order: u32,
    /// The line as edited; `None`: as in the file again.
    pub edit: Option<crate::subtitles::LineEdit>,
}

/// No library (it could not be opened): every job fails with the reason.
#[derive(Debug, Default)]
pub struct NoLibrary(pub String);

impl LibraryService for NoLibrary {
    fn condense(&self, _: crate::condense::Request, done: Done<crate::condense::Report>) {
        done(Err(self.0.clone()));
    }
    fn home(&self, done: Done<Home>) {
        done(Err(self.0.clone()));
    }

    fn episodes(&self, _: u64, done: Done<SeriesDetail>) {
        done(Err(self.0.clone()));
    }

    fn import(&self, _: PathBuf, _: Grouping, done: Done<ImportReport>) {
        done(Err(self.0.clone()));
    }

    fn edit(&self, _: LibraryEdit, done: Done<()>) {
        done(Err(self.0.clone()));
    }

    fn cover(&self, _: u64, done: Done<Cover>) {
        done(Err(self.0.clone()));
    }

    fn stats(&self, done: Done<Stats>) {
        done(Err(self.0.clone()));
    }

    fn export_csv(&self, _: PathBuf, done: Done<PathBuf>) {
        done(Err(self.0.clone()));
    }

    fn review(&self, _: crate::review::ReviewJob, _: Settings, done: Done<crate::review::Review>) {
        done(Err(self.0.clone()));
    }
}

/// A job for the library worker, taken from the session by the UI layer.
#[derive(Debug, Clone)]
pub enum LibraryJob {
    /// Export condensed episode audio.
    Condense(Box<crate::condense::Request>),
    /// Read the home page.
    Home,
    /// Read the episodes of a series.
    Episodes(u64),
    /// Read episodes for an explicit card analysis, without opening it.
    SeriesAnalysis(crate::series_scores::Request),
    /// Import or scan a folder.
    Import(PathBuf, Grouping),
    /// Apply an edit.
    Edit(LibraryEdit),
    /// Make or read the cover of a series.
    Cover(u64),
    /// Read the statistics.
    Stats,
    /// Write the sessions as CSV.
    ExportCsv(PathBuf),
    /// Export one episode’s full historical encounters.
    ExportEncounters(String, PathBuf),
    /// A job of the review (REV-004).
    Review(crate::review::ReviewJob, Settings),
    /// A subtitle line edited, or back as in its file (SUB-063).
    SubtitleLine(SubtitleLine),
    /// The sections of a subtitle (SUB-064).
    SubtitleSections(SubtitleSections),
}

/// What the library worker answers, back on the UI thread.
#[derive(Debug)]
pub enum LibraryReply {
    /// Condensed files and per-episode failures.
    Condensed(Result<crate::condense::Report, String>),
    /// The home page.
    Home(Result<Home, String>),
    /// The episodes of a series, and what is known of it online.
    Episodes(u64, Result<SeriesDetail, String>),
    /// Episode list for the stamped card analysis.
    SeriesAnalysis(crate::series_scores::Request, Result<SeriesDetail, String>),
    /// A folder imported or scanned.
    Imported(Result<ImportReport, String>),
    /// An edit applied.
    Edited(Result<(), String>),
    /// The cover of a series.
    Cover(u64, Result<Cover, String>),
    /// The statistics.
    Stats(Result<Box<Stats>, String>),
    /// Full history written, or its failure.
    HistoryExported(Result<PathBuf, String>),
    /// The CSV written, or not.
    Exported(Result<PathBuf, String>),
    /// The review after a job.
    Review(Result<crate::review::Review, String>),
    /// A subtitle line kept, refused (`false`) or not (SUB-063); `restored`
    /// when it went back to the file's.
    SubtitleLine {
        /// Back as in the file.
        restored: bool,
        /// What the library did.
        result: Result<bool, String>,
    },
    /// The sections of a subtitle kept, refused (`false`) or not (SUB-064).
    SubtitleSections(SubtitleSections, Result<bool, String>),
}

/// Episodes by uid, in order.
pub type Episodes = Vec<(String, VideoRecord)>;

/// A selected episode's complete vocabulary, rescored with shared word statuses.
#[derive(Debug)]
pub struct EpisodeVocabulary {
    /// The media identity, separate from whichever episode may be playing.
    pub uid: String,
    /// Local episode title for the browser.
    pub title: String,
    /// Current vocabulary rows, not subtitle text.
    pub words: std::sync::Arc<Vec<crate::words::ListedWord>>,
    pub(crate) epoch: u64,
    pub(crate) revision: u64,
}

/// The Library page in the session.
#[derive(Debug, Default)]
pub struct LibraryPage {
    /// Explicit series-card analyses (KNW-017).
    pub scores: crate::series_scores::Scores,
    /// Selected pre-playback vocabulary from a complete episode count.
    pub episode_words: Option<EpisodeVocabulary>,
    /// The home page, once read.
    pub home: Option<Home>,
    /// The series open, and its episodes once read.
    pub series: Option<(u64, Option<Episodes>)>,
    /// The covers decoded, by series.
    pub covers: BTreeMap<u64, Cover>,
    /// The covers asked for, made or not.
    pub covers_asked: Vec<u64>,
    /// A scan or an edit is running.
    pub busy: bool,
    /// The last message, and whether it is good news.
    pub status: Option<(String, bool)>,
    /// The statistics, once read (STA-005).
    pub stats: Option<Stats>,
    /// What is known online of the series open (MET-001).
    pub series_info: Option<SeriesInfoRecord>,
    /// The series being identified online.
    pub identify: Option<Identify>,
    /// The Review tab (REV-004).
    pub review: crate::review::ReviewPage,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbaImage::new(width, height)
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    // a cover may come from the network (MET-001): it is decoded within limits
    #[test]
    fn covers_are_decoded_within_limits() {
        let cover = Cover::decode(&png(320, 180)).unwrap();
        assert_eq!(cover.size, [320, 180]);
        assert_eq!(cover.rgba.len(), 320 * 180 * 4);
        // wider than any screen: refused, not allocated
        assert!(Cover::decode(&png(9000, 1)).is_err());
        assert!(Cover::decode(b"<html>not an image</html>").is_err());
    }
}
