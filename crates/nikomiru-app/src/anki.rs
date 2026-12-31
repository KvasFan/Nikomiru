// SPDX-License-Identifier: GPL-3.0-only

//! The `anki` worker ([ADR 0007]): AnkiConnect requests one at a time on a
//! thread of their own — the duplicate checks of the popup (ANK-030), the
//! mining of a card (ANK-031…ANK-039), "Open in Anki" (ANK-038). A card is
//! the popup entry composed again from the dictionaries, the frame saved at
//! the click and the sentence audio made in parallel, the media uploaded, then
//! `addNote` or the overwrite of the last card.
//!
//! [ADR 0007]: ../../../docs/adr/0007-mining-to-anki.md

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use nikomiru_anki::compose::{self, DictionaryFields, SceneFields, Source};
use nikomiru_anki::link::{self, SourceLink};
use nikomiru_anki::{AnkiError, Client, DuplicateScope, Note, lapis};
use nikomiru_core::config::AnkiConfig;
use nikomiru_core::{Cancel, Clock, Localized};
use nikomiru_dict::css::Sheet;
use nikomiru_dict::lookup::Options;
use nikomiru_library::review::{Memory, ReviewCard};
use nikomiru_library::{DictionaryManager, Library, MinedCard};
use nikomiru_media::clip::{self, AudioClip};
use nikomiru_media::process::run;
use nikomiru_media::tools::{AudioFormat, ImageFormat, Search, Tools, probe};
use nikomiru_ui::i18n::Translator;
use nikomiru_ui::mining::{
    AnkiLists, AnkiService, BrowseTarget, CardAction, CheckRequest, FrameChoice, LapisMade,
    LaterCard, LaterSent, MineFailure, MineRequest, Mined, PendingFrame,
};

use crate::later::{self, Prepared, Record};

/// The pause of the duplicate checks after a transport error (ANK-030).
pub const CHECK_PAUSE: Duration = Duration::from_secs(30);

/// How long the player may take to save the frame of a card.
pub const FRAME_TIMEOUT: Duration = Duration::from_secs(10);

/// The age from which a file in the media folder is left from an attempt cut
/// short (ADR 0007 §20): no attempt lasts as long.
pub const STALE_MEDIA: Duration = Duration::from_secs(600);

/// What the worker needs.
pub struct Parts {
    /// `[anki]` of the settings.
    pub config: AnkiConfig,
    /// `[paths] ffmpeg` of the settings (EXT-001).
    pub ffmpeg: String,
    /// The interface strings, for the messages.
    pub translator: Translator,
    /// The dictionaries, to compose the cards.
    pub dictionaries: Option<Arc<DictionaryManager>>,
    /// Headword groups of a lookup, as the popup asks (the entry indexes
    /// must match): the settings change it (SET-002).
    pub max_results: Arc<AtomicUsize>,
    /// Where the media are made (`$XDG_CACHE_HOME/nikomiru/mining`), the
    /// frames of the clicks among them.
    pub cache_dir: PathBuf,
    /// The library, for `mined_cards` and the review's cards (REV-001).
    pub library: Option<Arc<Library>>,
    /// Where the review's cards keep their media
    /// (`$XDG_DATA_HOME/nikomiru/review`, REV-001).
    pub review_dir: PathBuf,
    /// Where the cards kept for later wait (`$XDG_DATA_HOME/nikomiru/later`,
    /// ANK-044).
    pub later_dir: PathBuf,
    /// Time, for the pause of the checks and the records.
    pub clock: Arc<dyn Clock>,
}

impl std::fmt::Debug for Parts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Parts")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

use nikomiru_ui::card_update::{CardDone, CardJob};

type Checked = Box<dyn FnOnce(Option<Vec<bool>>) + Send>;
type MineDone = Box<dyn FnOnce(Result<Mined, MineFailure>) + Send>;
type Browsed = Box<dyn FnOnce(Result<(), String>) + Send>;
type Listed = Box<dyn FnOnce(Result<AnkiLists, String>) + Send>;
type LapisDone = Box<dyn FnOnce(Result<LapisMade, String>) + Send>;
type LaterListed = Box<dyn FnOnce(Vec<LaterCard>) + Send>;
type KnownDone = Box<dyn FnOnce(nikomiru_ui::mining::KnownWords) + Send>;
type LaterDone = Box<dyn FnOnce(LaterSent) + Send>;
/// Renders the field values for a list of note fields.
type Render<'a> = dyn Fn(&[String]) -> Result<Vec<(String, String)>, compose::FieldsError> + 'a;

enum Job {
    BatchPreview(
        Vec<(String, MineRequest)>,
        Box<dyn FnOnce(Result<Vec<nikomiru_ui::batch_mining::Preview>, String>) + Send>,
    ),
    BatchMine(
        Box<nikomiru_ui::batch_mining::Ticket>,
        Box<
            dyn FnOnce(
                    Result<nikomiru_ui::batch_mining::Outcome, nikomiru_ui::batch_mining::Failure>,
                ) + Send,
        >,
    ),
    BatchReconcile(String, Box<dyn FnOnce(Result<Option<u64>, String>) + Send>),
    ConfigureFfmpeg(String),
    Check(CheckRequest, Checked),
    Mine(Box<MineRequest>, Option<PendingFrame>, MineDone),
    Browse(BrowseTarget, Browsed),
    Undo(u64, Browsed),
    Card(CardJob, CardDone),
    Refresh(Box<AnkiConfig>, Listed),
    CreateLapis(Box<AnkiConfig>, LapisDone),
    Configure(Box<AnkiConfig>),
    Later(LaterListed),
    SendLater(LaterDone),
    ForgetLater(String, LaterListed),
    KnownWords(Vec<String>, String, KnownDone),
}

/// The service: the jobs go to the worker thread, in order.
pub struct Anki {
    jobs: Option<mpsc::Sender<Job>>,
    worker: Option<JoinHandle<()>>,
    /// Set when Nikomiru closes: the jobs still queued are not run.
    closing: Arc<AtomicBool>,
    unavailable: String,
}

impl std::fmt::Debug for Anki {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Anki").finish_non_exhaustive()
    }
}

impl Drop for Anki {
    /// The worker may hold the library: it ends before the process does,
    /// after the job it is on; the queued ones are dropped, so the window
    /// does not wait for them.
    fn drop(&mut self) {
        self.closing.store(true, Ordering::SeqCst);
        drop(self.jobs.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Anki {
    /// Starts the worker.
    pub fn start(parts: Parts) -> Self {
        let unavailable = parts.translator.tr("error-anki-unavailable", &[]);
        let closing = Arc::new(AtomicBool::new(false));
        let (jobs, rx) = mpsc::channel::<Job>();
        let stop = Arc::clone(&closing);
        let spawned = std::thread::Builder::new()
            .name("nikomiru-anki".into())
            .spawn(move || {
                sweep(&parts.cache_dir);
                let mut worker = Worker::new(parts);
                for job in rx {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    match job {
                        Job::BatchPreview(requests, done) => done(worker.batch_preview(requests)),
                        Job::BatchMine(ticket, done) => done(worker.batch_mine(*ticket)),
                        Job::BatchReconcile(operation, done) => {
                            done(worker.batch_reconcile(&operation))
                        }
                        Job::Check(request, done) => done(worker.check(&request)),
                        Job::Mine(request, frame, done) => done(worker.mine(&request, frame)),
                        Job::Browse(target, done) => done(worker.browse(&target)),
                        Job::Undo(id, done) => done(worker.undo(id)),
                        Job::Card(job, done) => done(worker.card(job)),
                        Job::Refresh(config, done) => done(worker.refresh(&config)),
                        Job::CreateLapis(config, done) => done(worker.create_lapis(&config)),
                        Job::ConfigureFfmpeg(path) => {
                            worker.parts.ffmpeg = path;
                            worker.tools = None;
                        }
                        Job::Configure(config) => worker.configure(*config),
                        Job::Later(done) => done(worker.later()),
                        Job::SendLater(done) => done(worker.send_later()),
                        Job::ForgetLater(id, done) => done(worker.forget_later(&id)),
                        Job::KnownWords(decks, field, done) => {
                            done(worker.known_words(&decks, &field));
                        }
                    }
                }
            });
        let (jobs, worker) = match spawned {
            Ok(worker) => (Some(jobs), Some(worker)),
            Err(e) => {
                tracing::error!("cannot start the Anki thread: {e}");
                (None, None)
            }
        };
        Self {
            jobs,
            worker,
            closing,
            unavailable,
        }
    }

    fn send(&self, job: Job) -> Option<Job> {
        match &self.jobs {
            Some(jobs) => jobs.send(job).err().map(|e| e.0),
            None => Some(job),
        }
    }

    fn refuse(&self, job: Job) {
        match job {
            Job::Check(_, done) => done(None),
            Job::BatchPreview(_, done) => done(Err(self.unavailable.clone())),
            Job::BatchMine(_, done) => done(Err(nikomiru_ui::batch_mining::Failure {
                message: self.unavailable.clone(),
                uncertain: false,
            })),
            Job::BatchReconcile(_, done) => done(Err(self.unavailable.clone())),
            Job::Mine(_, _, done) => done(Err(MineFailure {
                message: self.unavailable.clone(),
                duplicate: false,
            })),
            Job::Browse(_, done) | Job::Undo(_, done) => done(Err(self.unavailable.clone())),
            Job::Refresh(_, done) => done(Err(self.unavailable.clone())),
            Job::Card(_, done) => done(Err(self.unavailable.clone())),
            Job::CreateLapis(_, done) => done(Err(self.unavailable.clone())),
            Job::Configure(_) | Job::ConfigureFfmpeg(_) => {}
            Job::Later(done) | Job::ForgetLater(_, done) => done(Vec::new()),
            Job::KnownWords(_, _, done) => done(Err(self.unavailable.clone())),
            Job::SendLater(done) => done(LaterSent {
                first_problem: Some(self.unavailable.clone()),
                ..LaterSent::default()
            }),
        }
    }
}

impl AnkiService for Anki {
    fn batch_preview(
        &self,
        requests: Vec<(String, MineRequest)>,
        done: Box<dyn FnOnce(Result<Vec<nikomiru_ui::batch_mining::Preview>, String>) + Send>,
    ) {
        if let Some(job) = self.send(Job::BatchPreview(requests, done)) {
            self.refuse(job);
        }
    }
    fn batch_mine(
        &self,
        ticket: nikomiru_ui::batch_mining::Ticket,
        done: Box<
            dyn FnOnce(
                    Result<nikomiru_ui::batch_mining::Outcome, nikomiru_ui::batch_mining::Failure>,
                ) + Send,
        >,
    ) {
        if let Some(job) = self.send(Job::BatchMine(Box::new(ticket), done)) {
            self.refuse(job);
        }
    }
    fn batch_reconcile(
        &self,
        operation: String,
        done: Box<dyn FnOnce(Result<Option<u64>, String>) + Send>,
    ) {
        if let Some(job) = self.send(Job::BatchReconcile(operation, done)) {
            self.refuse(job);
        }
    }

    fn configure_ffmpeg(&self, path: String) {
        let _ = self.send(Job::ConfigureFfmpeg(path));
    }

    fn check(&self, request: CheckRequest, done: Checked) {
        if let Some(job) = self.send(Job::Check(request, done)) {
            self.refuse(job);
        }
    }

    fn mine(&self, request: MineRequest, frame: Option<PendingFrame>, done: MineDone) {
        if let Some(job) = self.send(Job::Mine(Box::new(request), frame, done)) {
            self.refuse(job);
        }
    }

    fn browse(&self, target: BrowseTarget, done: Browsed) {
        if let Some(job) = self.send(Job::Browse(target, done)) {
            self.refuse(job);
        }
    }

    fn undo(&self, note_id: u64, done: Browsed) {
        if let Some(job) = self.send(Job::Undo(note_id, done)) {
            self.refuse(job);
        }
    }

    fn card(&self, job: CardJob, done: CardDone) {
        if let Some(job) = self.send(Job::Card(job, done)) {
            self.refuse(job);
        }
    }

    fn refresh(&self, config: AnkiConfig, done: Listed) {
        if let Some(job) = self.send(Job::Refresh(Box::new(config), done)) {
            self.refuse(job);
        }
    }

    fn create_lapis(&self, config: AnkiConfig, done: LapisDone) {
        if let Some(job) = self.send(Job::CreateLapis(Box::new(config), done)) {
            self.refuse(job);
        }
    }

    fn configure(&self, config: AnkiConfig) {
        let _ = self.send(Job::Configure(Box::new(config)));
    }

    fn later(&self, done: LaterListed) {
        if let Some(job) = self.send(Job::Later(done)) {
            self.refuse(job);
        }
    }

    fn send_later(&self, done: LaterDone) {
        if let Some(job) = self.send(Job::SendLater(done)) {
            self.refuse(job);
        }
    }

    fn forget_later(&self, id: String, done: LaterListed) {
        if let Some(job) = self.send(Job::ForgetLater(id, done)) {
            self.refuse(job);
        }
    }

    fn known_words(&self, decks: Vec<String>, field: String, done: KnownDone) {
        if let Some(job) = self.send(Job::KnownWords(decks, field, done)) {
            self.refuse(job);
        }
    }
}

/// A media file of a card: the name it is sent under and its bytes.
type Media = (String, Vec<u8>);

struct Worker {
    parts: Parts,
    client: Result<Client, AnkiError>,
    /// The checks are paused until then, after a transport error (ANK-030).
    paused_until: Cell<Option<Duration>>,
    /// The fields of the note type, once asked.
    note_fields: Option<Vec<String>>,
    tools: Option<Tools>,
    /// Set only around one batch operation; never inherited by ordinary mining.
    batch_operation: Option<String>,
    /// Records an uncertain mutation without changing the ordinary miner's public result type.
    batch_unknown: bool,
    /// Frozen preview guards, checked again before committing generated media.
    batch_guard: Option<nikomiru_ui::batch_mining::Ticket>,
    /// Extra in-process guard against retrying a lost mutation response.
    batch_unresolved: std::collections::HashSet<String>,
}

impl Worker {
    fn new(parts: Parts) -> Self {
        let client = Client::new(&parts.config.url, &parts.config.api_key);
        if let Err(e) = &client {
            tracing::warn!("Anki: {e}");
        }
        Self {
            parts,
            client,
            paused_until: Cell::new(None),
            note_fields: None,
            tools: None,
            batch_operation: None,
            batch_unknown: false,
            batch_guard: None,
            batch_unresolved: Default::default(),
        }
    }

    fn message(&self, e: &dyn Localized) -> String {
        self.parts.translator.error(e)
    }

    fn fail(&self, e: &AnkiError) -> MineFailure {
        MineFailure {
            message: self.message(e),
            duplicate: matches!(e, AnkiError::Duplicate),
        }
    }

    fn fail_with(&self, id: &str, args: &[(&str, String)]) -> MineFailure {
        MineFailure {
            message: self.parts.translator.tr(id, args),
            duplicate: false,
        }
    }

    fn client(&self) -> Result<&Client, AnkiError> {
        self.client.as_ref().map_err(Clone::clone)
    }

    fn scope(&self) -> DuplicateScope {
        if self.parts.config.duplicate_scope == "collection" {
            DuplicateScope::Collection
        } else {
            DuplicateScope::Deck
        }
    }

    /// The note type's fields, asked once (ANK-026).
    fn note_fields(&mut self) -> Result<Vec<String>, AnkiError> {
        if let Some(fields) = &self.note_fields {
            return Ok(fields.clone());
        }
        let fields = self
            .client()?
            .model_field_names(&self.parts.config.note_type);
        let fields = self.heard(fields)?;
        self.note_fields = Some(fields.clone());
        Ok(fields)
    }

    /// The field templates of the note type (ANK-020), with the Lapis defaults
    /// when the user has none (ANK-012).
    fn mapping(&self, fields: &[String]) -> Vec<(String, String)> {
        let note_type = &self.parts.config.note_type;
        let mine = self
            .parts
            .config
            .field_mapping
            .get(note_type)
            .cloned()
            .unwrap_or_default();
        let mapping = if mine.is_empty() {
            lapis::with_defaults(note_type, fields, &BTreeMap::new())
        } else {
            mine
        };
        mapping.into_iter().collect()
    }

    /// The first field of a word, as the duplicate check compares it: its
    /// template with what the headword gives, the rest empty.
    fn first_field(
        &mut self,
        expression: &str,
        reading: &str,
    ) -> Result<Option<(String, String)>, AnkiError> {
        let fields = self.note_fields()?;
        let Some(first) = fields.first().cloned() else {
            return Ok(None);
        };
        let template = self
            .mapping(&fields)
            .into_iter()
            .find(|(f, _)| *f == first)
            .map(|(_, t)| t)
            .unwrap_or_default();
        let value = compose::render(&template, &|name| match name {
            "expression" => nikomiru_anki::html::escape(expression),
            "reading" => nikomiru_anki::html::escape(reading),
            "furigana-plain" => compose::furigana_plain(expression, reading),
            _ => String::new(),
        });
        Ok(Some((first, value)))
    }

    /// Notes how a request to Anki ended, for the pause of the checks
    /// (ANK-030, ADR 0007 §22): an error that left Anki unanswered starts it,
    /// any answer ends it.
    fn heard<T>(&self, result: Result<T, AnkiError>) -> Result<T, AnkiError> {
        let unanswered = result
            .as_ref()
            .err()
            .is_some_and(|e| e.is_transport() || matches!(e, AnkiError::CommitUnknown { .. }));
        self.paused_until
            .set(unanswered.then(|| self.parts.clock.monotonic() + CHECK_PAUSE));
        result
    }

    /// [`Worker::heard`] for a request of the settings, if it went to the
    /// AnkiConnect the worker uses.
    fn heard_from<T>(&self, client: &Client, result: Result<T, AnkiError>) -> Result<T, AnkiError> {
        if self.client.as_ref().is_ok_and(|c| c.url() == client.url()) {
            self.heard(result)
        } else {
            result
        }
    }

    /// The duplicate check of a popup (ANK-030).
    fn check(&mut self, request: &CheckRequest) -> Option<Vec<bool>> {
        if self.parts.config.to_review() {
            let library = self.parts.library.as_ref()?;
            return library
                .review_has(&request.entries)
                .inspect_err(|e| tracing::warn!("review: {e}"))
                .ok();
        }
        let loopback = self.client.as_ref().is_ok_and(Client::is_loopback);
        if !loopback {
            return None;
        }
        if self
            .paused_until
            .get()
            .is_some_and(|until| self.parts.clock.monotonic() < until)
        {
            return None;
        }
        let mut notes = Vec::new();
        for (expression, reading) in &request.entries {
            match self.first_field(expression, reading) {
                Ok(Some(first)) => notes.push(Note {
                    deck: self.parts.config.deck.clone(),
                    model: self.parts.config.note_type.clone(),
                    fields: vec![first],
                    tags: Vec::new(),
                    scope: self.scope(),
                }),
                Ok(None) => return None,
                Err(e) => {
                    tracing::info!("Anki check: {e}");
                    return None;
                }
            }
        }
        let found = self.client().map(|c| c.duplicates(&notes));
        match found.and_then(|found| self.heard(found)) {
            Ok(found) => Some(found),
            Err(e) => {
                tracing::info!("Anki check: {e}");
                None
            }
        }
    }

    /// The dictionary placeholders of the entry, from the dictionaries again.
    fn dictionary_fields(&self, r: &MineRequest) -> Result<DictionaryFields, MineFailure> {
        let manager = self
            .parts
            .dictionaries
            .as_ref()
            .ok_or_else(|| self.fail_with("error-dict-unavailable", &[]))?;
        let lookup = manager.lookup().map_err(|e| MineFailure {
            message: self.message(&e),
            duplicate: false,
        })?;
        let entries = lookup
            .lookup(
                &r.query,
                Options {
                    max_results: self.parts.max_results.load(Ordering::Relaxed),
                },
            )
            .map_err(|e| MineFailure {
                message: self.message(&e),
                duplicate: false,
            })?;
        let entry = entries
            .get(r.entry)
            .filter(|e| e.expression == r.expression && e.reading == r.reading)
            .ok_or_else(|| self.fail_with("error-mining-dictionaries-changed", &[]))?;
        let selected = r
            .composition
            .senses
            .as_ref()
            .map(|ids| {
                compose::selected_senses(entry, ids)
                    .ok_or_else(|| self.fail_with("composer-senses-stale", &[]))
            })
            .transpose()?;
        let entry = selected.as_ref().unwrap_or(entry);
        let records = manager.list().unwrap_or_default();
        let sheets: Vec<Sheet> = lookup
            .dictionaries()
            .iter()
            .map(|d| {
                let user = records
                    .iter()
                    .find(|(id, _)| *id == d.id)
                    .map(|(_, rec)| rec.user_css.as_str())
                    .unwrap_or_default();
                Sheet::parse(&format!("{}\n{user}", d.store.info().styles))
            })
            .collect();
        let sources: Vec<Source<'_>> = lookup
            .dictionaries()
            .iter()
            .zip(&sheets)
            .map(|(d, sheet)| Source {
                title: &d.store.info().index.title,
                name: &d.name,
                sheet,
            })
            .collect();
        let dicts = lookup.dictionaries();
        Ok(compose::dictionary_fields(
            entry,
            &sources,
            &mut |i, path| {
                dicts
                    .get(i)
                    .and_then(|d| d.store.media(path).ok().flatten())
            },
        ))
    }

    fn tools(&mut self) -> Option<&Tools> {
        if self.tools.is_none() {
            match probe(&Search::from_env(&self.parts.ffmpeg)) {
                Ok(tools) => self.tools = Some(tools),
                Err(e) => tracing::warn!("ffmpeg for cards: {e}"),
            }
        }
        self.tools.as_ref()
    }

    /// Makes the card's picture (ANK-034, ANK-040, ANK-042): the sentence as
    /// an animated picture, when that is the format and there is a sentence;
    /// else the frame of the click, whose PNG goes with `frame`; the frame at
    /// a time of the video, taken with ffmpeg; or none.
    fn image(
        &self,
        tools: &Tools,
        r: &MineRequest,
        frame: Option<PendingFrame>,
        stem: &str,
        still: bool,
    ) -> Result<Option<Media>, String> {
        if r.frame == FrameChoice::None && r.picture.is_none() {
            return Ok(None);
        }
        let preferred =
            ImageFormat::from_config(&self.parts.config.image_format).unwrap_or(ImageFormat::Jpeg);
        let format = tools
            .image_format(preferred)
            .ok_or_else(|| "ffmpeg has no image encoder".to_string())?;
        if let Some(bytes) = &r.picture {
            // the part of a manga's page, in the format of the other cards
            let made = self.parts.cache_dir.join(format!("{stem}-page.jpg"));
            std::fs::write(&made, bytes).map_err(|e| e.to_string())?;
            let media = self.encode(tools, &made, format.still(), stem);
            let _ = std::fs::remove_file(&made);
            return media.map(Some);
        }
        if format.is_animated()
            && !still
            && let Some(clip) = r.clip
        {
            // the click's frame is not needed: dropping it removes its file
            drop(frame);
            return self.animate(tools, r, clip, format, stem).map(Some);
        }
        let format = format.still();
        match r.frame {
            FrameChoice::None => Ok(None),
            FrameChoice::Click => {
                let mut frame = frame.ok_or_else(|| "the player was not asked".to_string())?;
                match frame.written(FRAME_TIMEOUT) {
                    Ok(png) => self.encode(tools, png, format, stem).map(Some),
                    // mpv 0.41 cannot read back a frame the GPU decoded: the
                    // same moment, from the file (ANK-034)
                    Err(e) => {
                        tracing::info!("the player's frame: {e}; ffmpeg instead");
                        self.frame_at(tools, r, r.position_ms, format, stem)
                    }
                }
            }
            FrameChoice::At(ms) => self.frame_at(tools, r, ms, format, stem),
        }
    }

    /// The frame at `ms` of the video, taken with ffmpeg, as the card's picture.
    fn frame_at(
        &self,
        tools: &Tools,
        r: &MineRequest,
        ms: i64,
        format: ImageFormat,
        stem: &str,
    ) -> Result<Option<Media>, String> {
        let png = self.parts.cache_dir.join(format!("{stem}-frame.png"));
        let job = clip::frame_job(&tools.ffmpeg, &r.video, ms, &png);
        let made = run(&job, &Cancel::new())
            .map_err(|e| e.to_string())
            .and_then(|_| self.encode(tools, &png, format, stem));
        let _ = std::fs::remove_file(&png);
        made.map(Some)
    }

    /// The PNG `png` as the card's picture, in `format` and the size of the
    /// settings.
    fn encode(
        &self,
        tools: &Tools,
        png: &Path,
        format: ImageFormat,
        stem: &str,
    ) -> Result<Media, String> {
        let ext = clip::image_extension(format);
        let out = self.parts.cache_dir.join(format!("{stem}.{ext}"));
        let job = clip::image_job(
            &tools.ffmpeg,
            png,
            &out,
            format,
            self.parts.config.image_quality_level,
        );
        read_output(&job, &out, ext)
    }

    /// The sentence `clip` of the video as an animated picture (ANK-042).
    fn animate(
        &self,
        tools: &Tools,
        r: &MineRequest,
        clip: (i64, i64),
        format: ImageFormat,
        stem: &str,
    ) -> Result<Media, String> {
        let ext = clip::image_extension(format);
        let out = self.parts.cache_dir.join(format!("{stem}.{ext}"));
        let level = self.parts.config.image_quality_level;
        let job = if format == ImageFormat::WebmVideo {
            // without Opus, or with the sound left out, a silent video
            let sound = r
                .audio_stream
                .filter(|_| r.audio && tools.has_encoder("libopus"))
                .map(|stream| (r.audio_input.as_path(), stream));
            clip::video_job(&tools.ffmpeg, &r.video, sound, clip, &out, level)
        } else {
            clip::animated_job(&tools.ffmpeg, &r.video, clip, &out, format, level)
        };
        read_output(&job, &out, ext)
    }

    /// Makes, or overwrites, a card (ANK-031…ANK-039).
    fn mine(&mut self, r: &MineRequest, frame: Option<PendingFrame>) -> Result<Mined, MineFailure> {
        if !nikomiru_core::mining_profiles::valid_fields(&r.composition.fields) {
            return Err(self.fail_with("composer-fields-invalid", &[]));
        }
        if !r.composition.fields.is_empty() {
            if self.parts.config.to_review() {
                return Err(self.fail_with("composer-fields-invalid", &[]));
            }
            let fields = if self.parts.config.later() {
                if lapis::is_lapis(&self.parts.config.note_type, &[]) {
                    lapis::FIELDS.iter().map(|s| s.to_string()).collect()
                } else {
                    self.parts
                        .config
                        .field_mapping
                        .get(&self.parts.config.note_type)
                        .map(|m| m.keys().cloned().collect())
                        .unwrap_or_default()
                }
            } else {
                self.note_fields = None;
                self.note_fields().map_err(|e| self.fail(&e))?
            };
            if r.composition.fields.keys().any(|f| !fields.contains(f))
                || fields.first().is_some_and(|first| {
                    r.composition
                        .fields
                        .get(first)
                        .is_some_and(|s| s.trim().is_empty())
                })
            {
                return Err(self.fail_with("composer-fields-invalid", &[]));
            }
        }
        if self.parts.config.to_review() {
            return self.mine_for_review(r, frame);
        }
        let prepared = self.prepare(r, frame)?;
        // ANK-044: a new card waits; an overwrite needs Anki now
        if self.parts.config.later() && !matches!(r.action, CardAction::Overwrite(_)) {
            return self.keep(&prepared, r.action == CardAction::AddAnyway);
        }
        self.deliver(&prepared, r.action)
    }

    /// A card made from its request, nothing sent yet: the dictionaries'
    /// fields, the sentence audio and the picture in parallel (ANK-035), the
    /// link.
    fn prepare(
        &mut self,
        r: &MineRequest,
        frame: Option<PendingFrame>,
    ) -> Result<Prepared, MineFailure> {
        let dict = self.dictionary_fields(r)?;
        if let Err(e) = std::fs::create_dir_all(&self.parts.cache_dir) {
            return Err(self.fail_with("error-mining-media", &[("reason", e.to_string())]));
        }
        let tools = self
            .tools()
            .cloned()
            .ok_or_else(|| self.fail_with("error-mining-media", &[("reason", "ffmpeg".into())]))?;
        let stem = link::new_source_id();
        // audio and image in parallel (ANK-035)
        let (config, cache_dir) = (&self.parts.config, &self.parts.cache_dir);
        let (audio, image) = std::thread::scope(|s| {
            let audio = r.clip.filter(|_| r.audio).map(|clip| {
                let (tools, stem) = (&tools, &stem);
                s.spawn(move || sentence_audio(tools, config, cache_dir, r, clip, stem))
            });
            let image = self.image(&tools, r, frame, &stem, false);
            let audio = audio.map(|a| a.join().unwrap_or_else(|_| Err("audio thread".into())));
            (audio, image)
        });
        let audio = match audio {
            Some(Ok(audio)) => Some(audio),
            Some(Err(reason)) => {
                tracing::warn!("sentence audio: {reason}");
                return Err(self.fail_with("error-mining-no-audio", &[]));
            }
            None => None,
        };
        let image = image.unwrap_or_else(|reason| {
            tracing::warn!("card image: {reason}");
            None
        });
        let (start_ms, end_ms) = r.clip.unwrap_or((r.position_ms, r.position_ms));
        let source_id = self
            .batch_operation
            .clone()
            .unwrap_or_else(link::new_source_id);
        let link = r.uid.as_ref().map(|uid| SourceLink {
            uid: uid.clone(),
            episode: 0,
            start_ms: u32::try_from(start_ms.max(0)).unwrap_or(u32::MAX),
            end_ms: u32::try_from(end_ms.max(0)).unwrap_or(u32::MAX),
            source_id: source_id.clone(),
        });
        let sentence = compose::sentence(&r.sentence, r.offset, &r.matched);
        // the media's placeholders are filled when they are sent: Anki may
        // rename them (ANK-036)
        let scene = SceneFields {
            sentence: sentence.clone(),
            cue_sentence: sentence,
            sentence_audio: String::new(),
            card_image: String::new(),
            audio: String::new(),
            document_title: nikomiru_anki::html::escape(&r.title),
            // without the library there is no link: the title, as in Fushi
            source_link: link.as_ref().map_or_else(
                || nikomiru_anki::html::escape(&r.title),
                |l| l.to_html(&r.title),
            ),
            clip_timestamp: if r.clip.is_some() {
                compose::clip_timestamp(start_ms, end_ms)
            } else {
                String::new()
            },
        };
        self.batch_check_guard()?;
        Ok(Prepared {
            field_overrides: r.composition.fields.clone(),
            values: compose::values(&dict, &scene),
            media: dict.media,
            audio,
            image,
            record: {
                let mut record = Record::of(r, &source_id, (start_ms, end_ms));
                record.batch_operation = self.batch_operation.clone();
                record
            },
        })
    }

    /// Keeps a card for later (ANK-044).
    fn keep(&self, prepared: &Prepared, anyway: bool) -> Result<Mined, MineFailure> {
        let now = self.parts.clock.now();
        later::keep(&self.parts.later_dir, prepared, anyway, now)
            .map_err(|e| self.fail_with("error-later-keep", &[("reason", e.to_string())]))?;
        Ok(Mined {
            note_id: 0,
            deck: self.parts.config.deck.clone(),
            overwritten: false,
            kept: Some(later::list(&self.parts.later_dir).len()),
        })
    }

    /// Sends a card to Anki: its fields filled with the media's names as
    /// Anki stored them, the media uploaded, then `addNote` or the overwrite
    /// of the last card (ANK-026, ANK-036, ANK-037).
    fn deliver(&mut self, p: &Prepared, action: CardAction) -> Result<Mined, MineFailure> {
        if !p.field_overrides.is_empty() {
            self.note_fields = None;
        }
        let fields = self.note_fields().map_err(|e| self.fail(&e))?;
        let mapping = self.mapping(&fields);
        let keep_empty = matches!(action, CardAction::Overwrite(_));
        // a Lapis-like note reads some fields through `text:` in its scripts
        let lapis_like = lapis::is_lapis(&self.parts.config.note_type, &fields);
        let render = |audio: Option<&str>, image: Option<&str>, fields: &[String]| {
            let value = |name: &str| match name {
                "sentence-audio" => audio.map(|a| format!("[sound:{a}]")).unwrap_or_default(),
                "card-image" => image.map(compose::card_image).unwrap_or_default(),
                other => p.values.get(other).cloned().unwrap_or_default(),
            };
            compose::fields_overridden(fields, &mapping, &value, keep_empty, &p.field_overrides)
                .map(|values| {
                    if lapis_like {
                        compose::lapis_safe(values)
                    } else {
                        values
                    }
                })
        };
        // the fields must hold before anything goes to Anki (ANK-026)
        render(
            p.audio.as_ref().map(|a| a.0.as_str()),
            p.image.as_ref().map(|i| i.0.as_str()),
            &fields,
        )
        .map_err(|e| self.fields_failure(&e))?;

        // the media: which are new, then the upload (ANK-036)
        let mut media: Vec<Media> = p.media.clone();
        media.extend(p.audio.clone());
        media.extend(p.image.clone());
        let client = self.client().map_err(|e| self.fail(&e))?;
        let names: Vec<String> = media.iter().map(|(n, _)| n.clone()).collect();
        let existed = self
            .heard(client.media_exist(&names))
            .map_err(|e| self.fail(&e))?;
        let mut stored: Vec<(String, String, bool)> = Vec::new();
        for ((name, bytes), existed) in media.iter().zip(existed) {
            match self.heard(client.store_media(name, bytes)) {
                Ok(actual) => stored.push((name.clone(), actual, !existed)),
                Err(e) => {
                    rollback(client, &stored);
                    return Err(self.fail(&e));
                }
            }
        }
        let actual = |name: &str| {
            stored
                .iter()
                .find(|(n, _, _)| n == name)
                .map_or_else(|| name.to_string(), |(_, a, _)| a.clone())
        };
        let audio_name = p.audio.as_ref().map(|a| actual(&a.0));
        let image_name = p.image.as_ref().map(|i| actual(&i.0));
        // ANK-027
        let series = p.record.uid.as_deref().and_then(|uid| {
            self.parts
                .library
                .as_ref()?
                .series_title_of_video(uid)
                .inspect_err(|e| tracing::warn!("library: {e}"))
                .ok()
                .flatten()
        });
        let mut tags = compose::tags(&self.parts.config.tags, series.as_deref());
        if let Some(operation) = &p.record.batch_operation {
            tags.push(batch::operation_tag(operation));
        }
        if let Err(failure) = self.batch_check_guard() {
            rollback(client, &stored);
            return Err(failure);
        }
        let outcome = match action {
            CardAction::Add | CardAction::AddAnyway => {
                match render(audio_name.as_deref(), image_name.as_deref(), &fields) {
                    Ok(values) => {
                        let note = Note {
                            deck: self.parts.config.deck.clone(),
                            model: self.parts.config.note_type.clone(),
                            fields: renamed(values, &stored),
                            tags,
                            scope: self.scope(),
                        };
                        let added =
                            self.heard(client.add_note(&note, action == CardAction::AddAnyway));
                        // the client knows when the note may exist (ANK-003)
                        added.map(|id| (id, false)).map_err(|e| match e {
                            AnkiError::CommitUnknown { .. } => NoteError::Unknown(self.fail(&e)),
                            _ => NoteError::Unchanged(self.fail(&e)),
                        })
                    }
                    Err(e) => Err(NoteError::Unchanged(self.fields_failure(&e))),
                }
            }
            CardAction::Overwrite(id) => self.overwrite(
                client,
                id,
                &|f| {
                    render(audio_name.as_deref(), image_name.as_deref(), f)
                        .map(|v| renamed(v, &stored))
                },
                &tags,
            ),
        };
        let (note_id, overwritten) = match outcome {
            Ok(done) => done,
            Err(NoteError::Unchanged(failure)) => {
                rollback(client, &stored);
                return Err(failure);
            }
            // the note may exist, or have changed: its media stay (ANK-003)
            Err(NoteError::Unknown(failure)) => {
                self.batch_unknown = true;
                return Err(failure);
            }
        };
        self.record(note_id, &p.record);
        Ok(Mined {
            note_id,
            deck: self.parts.config.deck.clone(),
            overwritten,
            kept: None,
        })
    }

    /// The cards kept for later (ANK-044).
    fn later(&self) -> Vec<LaterCard> {
        later::list(&self.parts.later_dir)
    }

    /// Removes a card kept for later (ANK-044).
    fn forget_later(&self, id: &str) -> Vec<LaterCard> {
        if let Err(e) = later::forget(&self.parts.later_dir, id) {
            tracing::warn!("cards for later: {e}");
        }
        self.later()
    }

    /// Sends the cards kept for later in the order they were made (ANK-044):
    /// a card sent leaves the folder, one refused stays with the reason; when
    /// Anki cannot be reached, the rest are not tried.
    fn send_later(&mut self) -> LaterSent {
        let dir = self.parts.later_dir.clone();
        let mut sent = LaterSent::default();
        for card in later::list(&dir) {
            if card.damaged {
                continue;
            }
            let already_uncertain = later::uncertain(&dir, &card.id).unwrap_or(true);
            self.batch_unknown = false;
            let outcome = later::load(&dir, &card.id)
                .map_err(|reason| self.fail_with("error-later-damaged", &[("reason", reason)]))
                .and_then(|(prepared, anyway)| {
                    if let Some(operation) = &prepared.record.batch_operation {
                        match self
                            .batch_reconcile(operation)
                            .map_err(|message| MineFailure {
                                message,
                                duplicate: false,
                            })? {
                            Some(id) => {
                                self.record(id, &prepared.record);
                                return Ok(Mined {
                                    note_id: id,
                                    deck: self.parts.config.deck.clone(),
                                    overwritten: false,
                                    kept: None,
                                });
                            }
                            None if already_uncertain => {
                                return Err(self.fail_with("batch-unknown", &[]));
                            }
                            None => {}
                        }
                    }

                    let action = if anyway {
                        CardAction::AddAnyway
                    } else {
                        CardAction::Add
                    };
                    self.deliver(&prepared, action)
                });
            match outcome {
                Ok(_) => {
                    sent.sent += 1;
                    if let Err(e) = later::forget(&dir, &card.id) {
                        tracing::warn!("cards for later: {e}");
                    }
                }
                Err(failure) => {
                    sent.failed += 1;
                    if let Err(e) = later::note_problem_outcome(
                        &dir,
                        &card.id,
                        &failure.message,
                        self.batch_unknown || already_uncertain,
                    ) {
                        tracing::warn!("cards for later: {e}");
                    }
                    sent.first_problem.get_or_insert(failure.message);
                    // Anki is not there: the next cards would wait for it too
                    if self
                        .paused_until
                        .get()
                        .is_some_and(|until| until > self.parts.clock.monotonic())
                    {
                        break;
                    }
                }
            }
        }
        sent.cards = self.later();
        sent
    }

    fn media_failure(&self, e: &dyn std::fmt::Display) -> MineFailure {
        self.fail_with("error-mining-media", &[("reason", e.to_string())])
    }

    /// Makes, or overwrites, a card of Nikomiru's own review (REV-001): the
    /// same sentence audio, a still picture, the meanings as text; its media
    /// in the review folder, named by their content.
    fn mine_for_review(
        &mut self,
        r: &MineRequest,
        frame: Option<PendingFrame>,
    ) -> Result<Mined, MineFailure> {
        let library = self
            .parts
            .library
            .clone()
            .ok_or_else(|| self.fail_with("error-review-no-library", &[]))?;
        let dict = self.dictionary_fields(r)?;
        std::fs::create_dir_all(&self.parts.cache_dir).map_err(|e| self.media_failure(&e))?;
        std::fs::create_dir_all(&self.parts.review_dir).map_err(|e| self.media_failure(&e))?;
        let tools = self
            .tools()
            .cloned()
            .ok_or_else(|| self.fail_with("error-mining-media", &[("reason", "ffmpeg".into())]))?;
        let stem = link::new_source_id();
        let (config, cache_dir) = (&self.parts.config, &self.parts.cache_dir);
        let (audio, image) = std::thread::scope(|s| {
            let audio = r.clip.filter(|_| r.audio).map(|clip| {
                let (tools, stem) = (&tools, &stem);
                s.spawn(move || sentence_audio(tools, config, cache_dir, r, clip, stem))
            });
            // egui shows still pictures only
            let image = self.image(&tools, r, frame, &stem, true);
            let audio = audio.map(|a| a.join().unwrap_or_else(|_| Err("audio thread".into())));
            (audio, image)
        });
        let audio = match audio {
            Some(Ok(audio)) => Some(audio),
            Some(Err(reason)) => {
                tracing::warn!("sentence audio: {reason}");
                return Err(self.fail_with("error-mining-no-audio", &[]));
            }
            None => None,
        };
        let image = image.unwrap_or_else(|reason| {
            tracing::warn!("card image: {reason}");
            None
        });
        let mut written = Vec::new();
        for (name, bytes) in audio.iter().chain(&image) {
            let path = self.parts.review_dir.join(name);
            if !path.exists() {
                std::fs::write(&path, bytes).map_err(|e| self.media_failure(&e))?;
                written.push(path);
            }
        }
        let (start_ms, end_ms) = r.clip.unwrap_or((r.position_ms, r.position_ms));
        let clamp = |ms: i64| u32::try_from(ms.max(0)).unwrap_or(u32::MAX);
        let word = (!r.matched.is_empty())
            .then(|| {
                r.offset
                    .filter(|&o| {
                        r.sentence
                            .get(o..)
                            .is_some_and(|t| t.starts_with(&r.matched))
                    })
                    .or_else(|| r.sentence.find(&r.matched))
            })
            .flatten()
            .and_then(|o| {
                Some((
                    u32::try_from(o).ok()?,
                    u32::try_from(o + r.matched.len()).ok()?,
                ))
            });
        let created_at = self
            .parts
            .clock
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        let card = ReviewCard {
            expression: r.expression.clone(),
            reading: r.reading.clone(),
            sentence: r.sentence.clone(),
            word,
            glossaries: dict
                .glossaries
                .iter()
                .map(|(_, name, html)| (name.clone(), nikomiru_anki::html::text(html)))
                .filter(|(_, text)| !text.is_empty())
                .collect(),
            audio: audio.map(|a| a.0),
            picture: image.map(|i| i.0),
            video_uid: r.uid.clone().unwrap_or_default(),
            title: r.title.clone(),
            start_ms: clamp(start_ms),
            end_ms: clamp(end_ms),
            created_at,
            memory: Memory::default(),
        };
        self.batch_check_guard()?;
        let saved = match r.action {
            CardAction::Overwrite(id) => library
                .replace_review_card(id, &card)
                .map(|before| before.map(|before| (id, Some(before)))),
            CardAction::Add | CardAction::AddAnyway => library
                .add_review_card_in(&library.active_language(), &card)
                .map(|id| Some((id, None))),
        };
        let (id, replaced) = match saved {
            Ok(Some(done)) => done,
            Ok(None) => return Err(self.fail_with("error-mining-note-gone", &[])),
            Err(e) => {
                for path in written {
                    let _ = std::fs::remove_file(path);
                }
                return Err(MineFailure {
                    message: self.message(&e),
                    duplicate: false,
                });
            }
        };
        if let Some(before) = replaced {
            forget_files(&library, &self.parts.review_dir, &before);
        }
        let record = Record::of(r, &link::new_source_id(), (start_ms, end_ms));
        self.record(id, &record);
        Ok(Mined {
            note_id: id,
            deck: self.parts.translator.tr("review-deck", &[]),
            overwritten: matches!(r.action, CardAction::Overwrite(_)),
            kept: None,
        })
    }

    fn fields_failure(&self, e: &compose::FieldsError) -> MineFailure {
        match e {
            compose::FieldsError::EmptyFirstField => self.fail(&AnkiError::EmptyNote),
            compose::FieldsError::NoMappedField => self.fail_with("error-mining-mapping", &[]),
        }
    }

    /// Overwrites the last card (ANK-037): every field of the note, then its
    /// tags, then a check that the first field was written. Once
    /// `updateNoteFields` may have reached Anki, a failure leaves the outcome
    /// unknown.
    fn overwrite(
        &self,
        client: &Client,
        id: u64,
        render: &Render<'_>,
        tags: &[String],
    ) -> Result<(u64, bool), NoteError> {
        let unchanged = |e: AnkiError| NoteError::Unchanged(self.fail(&e));
        let note = self
            .heard(client.notes_info(&[id]))
            .map_err(unchanged)?
            .into_iter()
            .next()
            .flatten()
            .ok_or_else(|| NoteError::Unchanged(self.fail_with("error-mining-note-gone", &[])))?;
        if note.model != self.parts.config.note_type {
            return Err(NoteError::Unchanged(self.fail_with(
                "error-mining-other-note-type",
                &[("name", note.model)],
            )));
        }
        let names: Vec<String> = note.fields.iter().map(|(n, _)| n.clone()).collect();
        let values = render(&names).map_err(|e| NoteError::Unchanged(self.fields_failure(&e)))?;
        let unknown = |e: AnkiError| {
            tracing::warn!("overwriting note {id}: {e}");
            NoteError::Unknown(self.fail_with("error-mining-overwrite-unknown", &[]))
        };
        self.heard(client.update_note_fields(id, &values))
            .map_err(|e| {
                if may_have_changed(&e) {
                    unknown(e)
                } else {
                    unchanged(e)
                }
            })?;
        // the fields are written from here
        self.heard(client.add_tags(&[id], tags)).map_err(unknown)?;
        let after = self
            .heard(client.notes_info(&[id]))
            .map_err(unknown)?
            .into_iter()
            .next()
            .flatten();
        let first_written = match (after, values.first()) {
            (Some(after), Some((name, value))) => after
                .fields
                .iter()
                .any(|(n, v)| n == name && v.trim() == value.trim()),
            _ => false,
        };
        if !first_written {
            // Anki's editor may write the old fields back, or keep some new
            // ones: the media stay
            return Err(NoteError::Unknown(
                self.fail_with("error-mining-overwrite-lost", &[]),
            ));
        }
        Ok((id, true))
    }

    /// The `mined_cards` record (ANK-039).
    fn record(&self, note_id: u64, r: &Record) {
        let Some(library) = &self.parts.library else {
            return;
        };
        let created_at = self
            .parts
            .clock
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        let card = MinedCard {
            expression: r.expression.clone(),
            reading: r.reading.clone(),
            sentence: r.sentence.clone(),
            video_uid: r.uid.clone().unwrap_or_default(),
            start_ms: u32::try_from(r.start_ms.max(0)).unwrap_or(u32::MAX),
            end_ms: u32::try_from(r.end_ms.max(0)).unwrap_or(u32::MAX),
            source_id: r.source_id.clone(),
            created_at,
        };
        if let Err(e) = library.put_mined_card(note_id, &card) {
            tracing::warn!("mined_cards: {e}");
        }
    }

    /// The words of the cards of `decks` (KNW-005), with the settings'
    /// address.
    fn known_words(&mut self, decks: &[String], field: &str) -> nikomiru_ui::mining::KnownWords {
        let client = self.client().map_err(|e| self.message(&e))?;
        client
            .known_words(decks, field)
            .map_err(|e| self.message(&e))
    }

    /// The connection test of the settings (ANK-006), with their address.
    fn refresh(&mut self, config: &AnkiConfig) -> Result<AnkiLists, String> {
        let client = Client::new(&config.url, &config.api_key).map_err(|e| self.message(&e))?;
        let state = lapis::refresh(&client, &config.note_type);
        let state = self
            .heard_from(&client, state)
            .map_err(|e| self.message(&e))?;
        Ok(AnkiLists {
            version: state.version,
            decks: state.decks,
            models: state.models,
            deck: config.deck.clone(),
            model: config.note_type.clone(),
            fields: state.fields,
        })
    }

    /// "Create Lapis deck" (ANK-011), with the settings' address.
    fn create_lapis(&mut self, config: &AnkiConfig) -> Result<LapisMade, String> {
        let client = Client::new(&config.url, &config.api_key).map_err(|e| self.message(&e))?;
        let made = lapis::create(&client);
        let made = self
            .heard_from(&client, made)
            .map_err(|e| self.message(&e))?;
        Ok(LapisMade {
            created: made.setup == lapis::Setup::Created,
            deck: made.deck,
            note_type: made.note_type,
        })
    }

    /// New settings: a new client, the note type's fields asked again, the
    /// pause of the checks lifted.
    fn configure(&mut self, config: AnkiConfig) {
        self.client = Client::new(&config.url, &config.api_key);
        self.parts.config = config;
        self.note_fields = None;
        self.paused_until.set(None);
    }

    /// "Open in Anki" (ANK-038).
    /// Deletes the last card from Anki, then its record (ANK-054). A
    /// failure leaves both: the card may still be there.
    fn undo(&mut self, note_id: u64) -> Result<(), String> {
        let client = self.client().map_err(|e| self.message(&e))?;
        self.heard(client.delete_notes(&[note_id]))
            .map_err(|e| self.message(&e))?;
        if let Some(library) = &self.parts.library
            && let Err(e) = library.delete_mined_card(note_id)
        {
            tracing::warn!("mined_cards: {e}");
        }
        Ok(())
    }

    fn browse(&mut self, target: &BrowseTarget) -> Result<(), String> {
        if self.parts.config.to_review() {
            return Err(self.parts.translator.tr("review-in-library", &[]));
        }
        let query = match target {
            BrowseTarget::Note(id) => format!("nid:{id}"),
            BrowseTarget::Word {
                expression,
                reading,
            } => {
                let first = self
                    .first_field(expression, reading)
                    .map_err(|e| self.message(&e))?
                    .ok_or_else(|| self.parts.translator.tr("error-mining-not-found", &[]))?;
                let client = self.client().map_err(|e| self.message(&e))?;
                let models = self
                    .heard(client.model_names_and_ids())
                    .map_err(|e| self.message(&e))?;
                let value = first.1.replace('\\', "\\\\").replace('"', "\\\"");
                let dupes: Vec<String> = models
                    .iter()
                    .map(|(_, id)| format!("\"dupe:{id},{value}\""))
                    .collect();
                let mut query = format!("({})", dupes.join(" OR "));
                if self.scope() == DuplicateScope::Deck {
                    query.push(' ');
                    query.push_str(&nikomiru_anki::client::deck_query(&self.parts.config.deck));
                }
                let ids = self
                    .heard(client.find_notes(&query))
                    .map_err(|e| self.message(&e))?;
                if ids.is_empty() {
                    return Err(self.parts.translator.tr("error-mining-not-found", &[]));
                }
                let ids: Vec<String> = ids.iter().map(u64::to_string).collect();
                format!("nid:{}", ids.join(","))
            }
        };
        let client = self.client().map_err(|e| self.message(&e))?;
        self.heard(client.gui_browse(&query))
            .map_err(|e| self.message(&e))
    }
}

/// Why a note was not made or overwritten.
enum NoteError {
    /// Anki has it as it was: the new media are deleted again (ANK-036).
    Unchanged(MineFailure),
    /// It may exist, or have changed: its media stay (ANK-003).
    Unknown(MineFailure),
}

/// Whether an idempotent request that failed with `e` may still have been
/// carried out: it may have reached Anki, and no answer of AnkiConnect says
/// otherwise.
fn may_have_changed(e: &AnkiError) -> bool {
    matches!(
        e,
        AnkiError::Timeout { .. }
            | AnkiError::Http { .. }
            | AnkiError::Protocol { .. }
            | AnkiError::CommitUnknown { .. }
    )
}

/// The field values with the names Anki gave the media, where it changed
/// one.
fn renamed(
    values: Vec<(String, String)>,
    stored: &[(String, String, bool)],
) -> Vec<(String, String)> {
    values
        .into_iter()
        .map(|(field, mut value)| {
            for (asked, actual, _) in stored {
                if asked != actual {
                    value = value.replace(asked.as_str(), actual);
                }
            }
            (field, value)
        })
        .collect()
}

/// Deletes the media this attempt added (ANK-036); the ones that were there
/// before stay.
fn rollback(client: &Client, stored: &[(String, String, bool)]) {
    for (_, actual, new) in stored {
        if *new && let Err(e) = client.delete_media(actual) {
            tracing::warn!("deleting {actual}: {e}");
        }
    }
}

/// Removes the files of `card` that no card of the review keeps any more
/// (REV-005).
pub fn forget_files(library: &Library, review_dir: &Path, card: &ReviewCard) {
    let kept = match library.review_files() {
        Ok(kept) => kept,
        Err(e) => {
            tracing::warn!("review: {e}");
            return;
        }
    };
    for name in card.files() {
        if !kept.contains(name)
            && let Err(e) = std::fs::remove_file(review_dir.join(name))
            && e.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!("review: {name}: {e}");
        }
    }
}

/// Removes what attempts cut short left in the media folder (ADR 0007 §20):
/// the files older than any attempt lasts. Newer ones may be another
/// window's.
fn sweep(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().is_ok_and(|age| age > STALE_MEDIA));
        if stale
            && entry.file_type().is_ok_and(|t| t.is_file())
            && let Err(e) = std::fs::remove_file(entry.path())
        {
            tracing::warn!("{}: {e}", entry.path().display());
        }
    }
}

/// Makes the sentence audio (ANK-033): its Anki name and bytes.
/// Runs `job`, then reads and removes its output `out`: a card's media.
fn read_output(job: &nikomiru_media::process::Job, out: &Path, ext: &str) -> Result<Media, String> {
    run(job, &Cancel::new()).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(out).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(out);
    let bytes = bytes?;
    Ok((nikomiru_anki::media::name(&bytes, ext), bytes))
}

fn sentence_audio(
    tools: &Tools,
    config: &AnkiConfig,
    cache_dir: &Path,
    r: &MineRequest,
    (start, end): (i64, i64),
    stem: &str,
) -> Result<Media, String> {
    let stream = r.audio_stream.ok_or_else(|| "no audio track".to_string())?;
    if end <= start.max(0) {
        return Err("the clip is empty".to_string());
    }
    let preferred = AudioFormat::from_config(&config.audio_format).unwrap_or(AudioFormat::AacM4a);
    let format = tools
        .audio_format(preferred)
        .ok_or_else(|| "ffmpeg has no audio encoder".to_string())?;
    let ext = clip::audio_extension(format);
    let out = cache_dir.join(format!("{stem}.{ext}"));
    let job = AudioClip {
        input: r.audio_input.clone(),
        stream: Some(stream),
        start_ms: start,
        end_ms: end,
        format,
        quality: config.audio_quality_level,
    }
    .job(&tools.ffmpeg, &out);
    run(&job, &Cancel::new()).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&out).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&out);
    let bytes = bytes?;
    if bytes.is_empty() {
        return Err("empty audio".to_string());
    }
    Ok((nikomiru_anki::media::name(&bytes, ext), bytes))
}

#[path = "batch_worker.rs"]
mod batch;
#[path = "card_update.rs"]
mod card_update;
