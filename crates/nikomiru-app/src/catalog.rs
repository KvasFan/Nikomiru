// SPDX-License-Identifier: GPL-3.0-only

//! The `library` worker (LIB-002…LIB-012): the scans of the imported
//! folders, the covers made with ffmpeg, the reads of the home page and the
//! user's edits, one at a time on a thread of their own, never on the UI
//! thread.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;

use nikomiru_library::import::ImportReport;
use nikomiru_library::review::Settings;
use nikomiru_library::{Grouping, Library, VideoRecord};
use nikomiru_media::process::Cancel;
use nikomiru_ui::catalog::{
    Cover, Home, LibraryEdit, LibraryService, SESSIONS_SHOWN, SeriesDetail, Stats,
};
use nikomiru_ui::i18n::Translator;
use nikomiru_ui::review::{CardRow, Review, ReviewJob};

/// How many videos "Continue watching" shows.
const CONTINUE: usize = 12;
/// The videos of the history shown (VID-001).
const HISTORY: usize = 200;

/// What the worker needs.
pub struct Parts {
    /// The library.
    pub library: Arc<Library>,
    /// `[paths] ffmpeg` of the settings, to find ffmpeg and ffprobe.
    pub ffmpeg: String,
    /// The cache, where the covers are kept.
    pub cache_dir: PathBuf,
    /// The interface strings, for the messages.
    pub translator: Translator,
    /// The clock, for the times of the scans and the review.
    pub clock: Arc<dyn nikomiru_core::Clock>,
    /// The media of the review's cards (REV-001).
    pub review_dir: PathBuf,
}

impl std::fmt::Debug for Parts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Parts")
            .field("cache_dir", &self.cache_dir)
            .finish_non_exhaustive()
    }
}

type Done<T> = Box<dyn FnOnce(Result<T, String>) + Send>;

enum Job {
    ConfigureFfmpeg(String),
    Home(Done<Home>),
    Episodes(u64, Done<SeriesDetail>),
    Import(PathBuf, Grouping, Done<ImportReport>),
    Edit(LibraryEdit, Done<()>),
    Cover(u64, Done<Cover>),
    Stats(Done<Stats>),
    ExportCsv(PathBuf, Done<PathBuf>),
    ExportEncounters(String, PathBuf, Done<PathBuf>),
    Review(ReviewJob, Settings, Done<Review>),
    SubtitleLine(nikomiru_ui::catalog::SubtitleLine, Done<bool>),
    SubtitleSections(nikomiru_ui::catalog::SubtitleSections, Done<bool>),
    Condense(
        Box<nikomiru_ui::condense::Request>,
        Done<nikomiru_ui::condense::Report>,
    ),
}

/// The service: the jobs go to the worker thread, in order.
pub struct Catalog {
    jobs: Option<mpsc::Sender<Job>>,
    worker: Option<JoinHandle<()>>,
    /// Set when Nikomiru closes: the jobs still queued are not run, and a
    /// running ffmpeg is stopped.
    closing: Arc<AtomicBool>,
    cancel: Cancel,
    unavailable: String,
    export_cancel: std::sync::Mutex<Option<Cancel>>,
}

impl std::fmt::Debug for Catalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Catalog").finish_non_exhaustive()
    }
}

impl Drop for Catalog {
    /// The job on the worker ends; the queued ones are dropped.
    fn drop(&mut self) {
        self.closing.store(true, Ordering::SeqCst);
        self.cancel.cancel();
        if let Ok(cancel) = self.export_cancel.lock()
            && let Some(cancel) = &*cancel
        {
            cancel.cancel();
        }
        drop(self.jobs.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

struct Worker {
    parts: Parts,
    /// ffmpeg and ffprobe, looked for at the first cover.
    tools: Option<Result<(PathBuf, PathBuf), String>>,
    cancel: Cancel,
}

impl Worker {
    fn now(&self) -> i64 {
        self.parts
            .clock
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }

    fn message(&self, e: &nikomiru_library::LibraryError) -> String {
        self.parts.translator.error(e)
    }

    fn home(&self) -> Result<Home, String> {
        let lib = &self.parts.library;
        let e = |e| self.message(&e);
        let continue_watching = lib.continue_watching(CONTINUE).map_err(e)?;
        let history = lib.history(HISTORY).map_err(e)?;
        let server_titles = continue_watching
            .iter()
            .chain(&history)
            .filter_map(|(uid, _)| {
                let item = lib.server_item(uid).ok().flatten()?;
                let title = if item.series.is_empty() {
                    item.title
                } else {
                    format!("{} — {}", item.series, item.title)
                };
                Some((uid.clone(), title))
            })
            .collect();
        Ok(Home {
            continue_watching,
            server_titles,
            series: lib.series_list().map_err(e)?,
            folders: lib.folders().map_err(e)?,
            history,
        })
    }

    fn import(&self, root: &Path, grouping: Grouping) -> Result<ImportReport, String> {
        if !root.is_dir() {
            return Err(self
                .parts
                .translator
                .tr("library-no-folder", &[("path", root.display().to_string())]));
        }
        let root = nikomiru_core::fs::canonical(root).unwrap_or_else(|_| root.to_path_buf());
        let root = root.as_path();
        let files = nikomiru_library::scan::video_files(root);
        tracing::info!("{}: {} videos", root.display(), files.len());
        self.parts
            .library
            .import(root, grouping, &files, self.now())
            .map_err(|e| self.message(&e))
    }

    fn edit(&self, edit: LibraryEdit) -> Result<(), String> {
        let lib = &self.parts.library;
        if matches!(edit, LibraryEdit::ClearAnalysisCache) {
            return crate::analysis_cache::clear(
                &self.parts.cache_dir.join("episode-scores/counts-v1"),
            )
            .map_err(|e| e.to_string());
        }
        let result = match edit {
            LibraryEdit::ClearAnalysisCache => unreachable!("handled before library edits"),
            LibraryEdit::Rename(id, title) => lib.rename_series(id, &title),
            LibraryEdit::Delete(id) => lib.delete_series(id),
            LibraryEdit::Merge { from, into } => lib.merge_series(from, into),
            LibraryEdit::Move { uids, to } => uids.iter().try_for_each(|u| lib.move_episode(u, to)),
            LibraryEdit::Split { uids, title } => {
                lib.split_series(&uids, &title, self.now()).map(drop)
            }
            LibraryEdit::Remove(uids) => uids.iter().try_for_each(|u| lib.remove_video(u)),
            LibraryEdit::Watched { uids, watched } => lib.set_watched(&uids, watched, self.now()),
            LibraryEdit::ForgetLookups(expression, reading) => {
                lib.forget_lookups(&lib.active_language(), &expression, &reading, self.now())
            }
            LibraryEdit::ClearEncounters(uid) => lib.clear_encounters(&uid, self.now()),
            LibraryEdit::DeleteSession(id) => lib.delete_segment(id),
            LibraryEdit::Identify { id, info, cover } => {
                if let Some(bytes) = cover {
                    self.keep_cover(id, &bytes);
                }
                lib.set_series_info(id, info.as_deref())
            }
        };
        result.map_err(|e| self.message(&e))
    }

    fn tools(&mut self) -> Result<(PathBuf, PathBuf), String> {
        let setting = self.parts.ffmpeg.clone();
        let translator = &self.parts.translator;
        self.tools
            .get_or_insert_with(|| {
                nikomiru_media::tools::probe(&nikomiru_media::tools::Search::from_env(&setting))
                    .map(|t| (t.ffmpeg, t.ffprobe))
                    .map_err(|e| translator.error(&e))
            })
            .clone()
    }

    /// STA-005: the totals by day and by series, the latest sessions.
    fn stats(&self) -> Result<Stats, String> {
        let lib = &self.parts.library;
        let e = |e| self.message(&e);
        let videos: std::collections::BTreeMap<String, VideoRecord> =
            lib.videos().map_err(e)?.into_iter().collect();
        let sessions = lib
            .segments()
            .map_err(e)?
            .into_iter()
            .take(SESSIONS_SHOWN)
            .map(|(id, s)| {
                let name = videos
                    .get(&s.media)
                    .and_then(|v| Path::new(&v.path).file_stem())
                    .map_or_else(|| s.media.clone(), |n| n.to_string_lossy().into_owned());
                (id, s, name)
            })
            .collect();
        let offset = self.parts.clock.utc_offset(self.parts.clock.now());
        let review = lib.review_stats(self.now(), offset).map_err(e)?;
        let used = review.new + review.learning + review.young + review.mature > 0
            || review.days.iter().any(|n| *n > 0);
        let today = nikomiru_library::review::day_of(self.now(), offset);
        let words = lib
            .word_stats_in(&lib.active_language(), today, offset)
            .map_err(e)?;
        let encounters: Vec<_> = lib
            .encounter_stats(SESSIONS_SHOWN)
            .map_err(e)?
            .into_iter()
            .map(|(uid, count, _)| {
                let title = videos
                    .get(&uid)
                    .and_then(|v| Path::new(&v.path).file_stem())
                    .map_or_else(|| uid.clone(), |name| name.to_string_lossy().into_owned());
                (uid, title, count)
            })
            .collect();
        // KNW-063
        let since = self.now() - nikomiru_ui::catalog::LOOKUP_DAYS * 86_400_000;
        let books = lib.books().map_err(e)?;
        let lookups = lib
            .most_looked_up(
                &lib.active_language(),
                since,
                nikomiru_ui::catalog::LOOKUPS_SHOWN,
            )
            .map_err(e)?
            .into_iter()
            .map(|word| {
                let name = videos
                    .get(&word.media)
                    .and_then(|v| Path::new(&v.path).file_stem())
                    .map(|n| n.to_string_lossy().into_owned())
                    .or_else(|| {
                        let book = books.iter().find(|(uid, _)| *uid == word.media);
                        book.map(|(_, b)| b.title.clone())
                    })
                    .unwrap_or_default();
                (word, name)
            })
            .collect();
        let history = lib.word_encounters().map_err(e)?;
        let encounter_words = encounters
            .iter()
            .filter_map(|(uid, _, _)| {
                let words = history.get(uid)?;
                Some((uid.clone(), crate::encounter_details::rows(words)))
            })
            .collect();
        Ok(Stats {
            analysis_cache: crate::analysis_cache::usage(
                &self.parts.cache_dir.join("episode-scores/counts-v1"),
            )
            .ok(),
            lookups,
            encounter_words,
            encounters,
            days: lib.day_totals().map_err(e)?,
            series: lib.series_totals().map_err(e)?,
            sessions,
            review: used.then_some(review),
            words: words.any().then_some(words),
        })
    }

    fn export_encounters(&self, uid: &str, path: &Path) -> Result<PathBuf, String> {
        let words = self
            .parts
            .library
            .encounters_for(uid)
            .map_err(|e| self.message(&e))?;
        let text = nikomiru_ui::word_export::encounters_tsv(&words)
            .map_err(|key| self.parts.translator.tr(key, &[]))?;
        if self.cancel.is_cancelled() {
            return Err("cancelled".into());
        }
        nikomiru_core::fs::write_atomic(path, text.as_bytes(), 0o600).map_err(|e| e.to_string())?;
        Ok(path.into())
    }

    /// STA-005: the sessions as CSV, at `path`.
    fn export_csv(&self, path: &Path) -> Result<PathBuf, String> {
        let csv = self
            .parts
            .library
            .sessions_csv()
            .map_err(|e| self.message(&e))?;
        std::fs::write(path, csv).map_err(|e| {
            self.parts.translator.tr(
                "player-write-error",
                &[
                    ("path", path.display().to_string()),
                    ("reason", e.to_string()),
                ],
            )
        })?;
        Ok(path.to_path_buf())
    }

    /// REV-004, REV-005: `job`, then the review as it is.
    fn review(&self, job: ReviewJob, settings: &Settings) -> Result<Review, String> {
        let lib = &self.parts.library;
        let e = |e| self.message(&e);
        let now = self.now();
        let offset = self.parts.clock.utc_offset(self.parts.clock.now());
        let mut first = None;
        match job {
            ReviewJob::Load => {}
            ReviewJob::Answer(id, grade) => {
                lib.answer_review_card(id, grade, now, offset, settings)
                    .map_err(e)?;
            }
            ReviewJob::Undo(id, memory) => {
                lib.restore_review_memory(id, &memory).map_err(e)?;
                first = Some(id);
            }
            ReviewJob::Delete(id) => {
                if let Some(card) = lib.delete_review_card(id).map_err(e)? {
                    crate::anki::forget_files(lib, &self.parts.review_dir, &card);
                }
            }
            ReviewJob::Reset(id) => {
                lib.reset_review_card(id, now).map_err(e)?;
            }
        }
        let language = lib.active_language();
        let list = lib
            .review_cards_in(&language)
            .map_err(e)?
            .into_iter()
            .map(|(id, c)| CardRow {
                id,
                expression: c.expression,
                reading: c.reading,
                sentence: c.sentence,
                memory: c.memory,
            })
            .collect();
        let mut queue = lib
            .review_queue_in(&language, now, offset, settings)
            .map_err(e)?;
        // the card taken back is shown again at once
        if let Some(i) = first.and_then(|id| queue.cards.iter().position(|(c, _)| *c == id)) {
            let card = queue.cards.remove(i);
            queue.cards.insert(0, card);
        }
        let shown = queue.cards.first().map(|(_, c)| c);
        let picture = shown
            .and_then(|c| c.picture.as_ref())
            .and_then(|name| std::fs::read(self.parts.review_dir.join(name)).ok())
            .and_then(|bytes| {
                Cover::decode(&bytes)
                    .inspect_err(|e| tracing::info!("review picture: {e}"))
                    .ok()
            });
        let audio = shown
            .and_then(|c| c.audio.as_ref())
            .map(|name| self.parts.review_dir.join(name))
            .filter(|path| path.is_file());
        Ok(Review {
            queue,
            picture,
            audio,
            list,
        })
    }

    /// The episodes of a series and what is known of it online.
    fn series(&self, id: u64) -> Result<SeriesDetail, String> {
        let lib = &self.parts.library;
        Ok(SeriesDetail {
            episodes: lib.episodes(id).map_err(|e| self.message(&e))?,
            info: lib.series_info(id).map_err(|e| self.message(&e))?,
        })
    }

    /// A cover downloaded for series `id` (MET-001) becomes its own, if it
    /// is an image.
    fn keep_cover(&self, id: u64, bytes: &[u8]) {
        if let Err(e) = Cover::decode(bytes) {
            tracing::info!("the cover of series {id} is not an image: {e}");
            return;
        }
        let path =
            nikomiru_media::cover::path(&self.parts.cache_dir, &format!("online-series-{id}"));
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, bytes));
        match written {
            Ok(()) => {
                if let Err(e) = self.parts.library.set_cover(id, &path.to_string_lossy()) {
                    tracing::warn!("cover of series {id}: {e}");
                }
            }
            Err(e) => tracing::warn!("{}: {e}", path.display()),
        }
    }

    /// LIB-005: the cover kept, or the frame of the first episode.
    fn cover(&mut self, series: u64) -> Result<Cover, String> {
        let lib = Arc::clone(&self.parts.library);
        let e = |e| self.message(&e);
        let record = lib.series(series).map_err(e)?.unwrap_or_default();
        let kept = record.cover.map(PathBuf::from).filter(|p| p.is_file());
        let path = match kept {
            Some(path) => path,
            None => {
                let Some((uid, first)) = lib.episodes(series).map_err(e)?.into_iter().next() else {
                    return Err(format!("series {series} has no episode"));
                };
                let path = nikomiru_media::cover::path(&self.parts.cache_dir, &uid);
                let (ffmpeg, ffprobe) = self.tools()?;
                nikomiru_media::cover::make(
                    &ffmpeg,
                    &ffprobe,
                    Path::new(&first.path),
                    &path,
                    &self.cancel,
                )
                .map_err(|e| self.parts.translator.error(&e))?;
                lib.set_cover(series, &path.to_string_lossy())
                    .map_err(|e| self.message(&e))?;
                path
            }
        };
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        Cover::decode(&bytes)
    }
}

impl Catalog {
    /// Starts the worker.
    pub fn start(parts: Parts) -> Self {
        let unavailable = parts.translator.tr("error-library-unavailable", &[]);
        let closing = Arc::new(AtomicBool::new(false));
        let cancel = Cancel::new();
        let (jobs, rx) = mpsc::channel::<Job>();
        let stop = Arc::clone(&closing);
        let worker_cancel = cancel.clone();
        let spawned = std::thread::Builder::new()
            .name("nikomiru-library".into())
            .spawn(move || {
                let mut worker = Worker {
                    parts,
                    tools: None,
                    cancel: worker_cancel,
                };
                for job in rx {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    match job {
                        Job::Condense(request, done) => {
                            let result = worker.tools().and_then(|(ffmpeg, ffprobe)| {
                                crate::condense::run(
                                    &worker.parts.library,
                                    &request,
                                    &ffmpeg,
                                    &ffprobe,
                                    &worker.parts.cache_dir,
                                    &worker.parts.translator,
                                )
                            });
                            done(result);
                        }
                        Job::ConfigureFfmpeg(path) => {
                            worker.parts.ffmpeg = path;
                            worker.tools = None;
                        }
                        Job::Home(done) => done(worker.home()),
                        Job::Episodes(id, done) => done(worker.series(id)),
                        Job::Import(root, grouping, done) => done(worker.import(&root, grouping)),
                        Job::Edit(edit, done) => done(worker.edit(edit)),
                        Job::Cover(id, done) => done(worker.cover(id)),
                        Job::Stats(done) => done(worker.stats()),
                        Job::ExportEncounters(uid, path, done) => {
                            done(worker.export_encounters(&uid, &path))
                        }
                        Job::ExportCsv(path, done) => done(worker.export_csv(&path)),
                        Job::Review(job, settings, done) => done(worker.review(job, &settings)),
                        Job::SubtitleLine(line, done) => done(
                            worker
                                .parts
                                .library
                                .set_subtitle_edit(&line.key, line.order, line.edit)
                                .map_err(|e| worker.message(&e)),
                        ),
                        Job::SubtitleSections(job, done) => done(
                            worker
                                .parts
                                .library
                                .set_subtitle_sections(&job.key, &job.sections)
                                .map_err(|e| worker.message(&e)),
                        ),
                    }
                }
            });
        let (jobs, worker) = match spawned {
            Ok(worker) => (Some(jobs), Some(worker)),
            Err(e) => {
                tracing::error!("cannot start the library thread: {e}");
                (None, None)
            }
        };
        Self {
            jobs,
            worker,
            closing,
            cancel,
            unavailable,
            export_cancel: std::sync::Mutex::new(None),
        }
    }

    fn send(&self, job: Job) {
        let refused = match &self.jobs {
            Some(jobs) => jobs.send(job).err().map(|e| e.0),
            None => Some(job),
        };
        let no = self.unavailable.clone();
        match refused {
            Some(Job::Condense(_, done)) => done(Err(no)),
            Some(Job::ConfigureFfmpeg(_)) => {}
            Some(Job::Home(done)) => done(Err(no)),
            Some(Job::Episodes(_, done)) => done(Err(no)),
            Some(Job::Import(_, _, done)) => done(Err(no)),
            Some(Job::Edit(_, done)) => done(Err(no)),
            Some(Job::Cover(_, done)) => done(Err(no)),
            Some(Job::Stats(done)) => done(Err(no)),
            Some(Job::ExportEncounters(_, _, done)) => done(Err(no)),
            Some(Job::ExportCsv(_, done)) => done(Err(no)),
            Some(Job::Review(_, _, done)) => done(Err(no)),
            Some(Job::SubtitleLine(_, done)) => done(Err(no)),
            Some(Job::SubtitleSections(_, done)) => done(Err(no)),
            None => {}
        }
    }
}

impl LibraryService for Catalog {
    fn configure_ffmpeg(&self, path: String) {
        self.send(Job::ConfigureFfmpeg(path));
    }

    fn condense(
        &self,
        request: nikomiru_ui::condense::Request,
        done: Done<nikomiru_ui::condense::Report>,
    ) {
        if let Ok(mut cancel) = self.export_cancel.lock() {
            *cancel = Some(request.cancel.clone());
        }
        self.send(Job::Condense(Box::new(request), done));
    }

    fn home(&self, done: Done<Home>) {
        self.send(Job::Home(done));
    }

    fn episodes(&self, series: u64, done: Done<SeriesDetail>) {
        self.send(Job::Episodes(series, done));
    }

    fn import(&self, root: PathBuf, grouping: Grouping, done: Done<ImportReport>) {
        self.send(Job::Import(root, grouping, done));
    }

    fn edit(&self, edit: LibraryEdit, done: Done<()>) {
        self.send(Job::Edit(edit, done));
    }

    fn cover(&self, series: u64, done: Done<Cover>) {
        self.send(Job::Cover(series, done));
    }

    fn stats(&self, done: Done<Stats>) {
        self.send(Job::Stats(done));
    }

    fn export_encounters(&self, uid: String, path: PathBuf, done: Done<PathBuf>) {
        self.send(Job::ExportEncounters(uid, path, done));
    }

    fn export_csv(&self, path: PathBuf, done: Done<PathBuf>) {
        self.send(Job::ExportCsv(path, done));
    }

    fn subtitle_line(&self, line: nikomiru_ui::catalog::SubtitleLine, done: Done<bool>) {
        self.send(Job::SubtitleLine(line, done));
    }

    fn subtitle_sections(&self, job: nikomiru_ui::catalog::SubtitleSections, done: Done<bool>) {
        self.send(Job::SubtitleSections(job, done));
    }

    fn review(&self, job: ReviewJob, settings: Settings, done: Done<Review>) {
        self.send(Job::Review(job, settings, done));
    }
}
