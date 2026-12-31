// SPDX-License-Identifier: GPL-3.0-only

//! The interface as the app's event loop sees it: the session and its view,
//! both on the UI thread. What other threads produce (the player's events,
//! subtitle loads, lookups, imports, a second launch, signals, the test
//! harness) comes back as [`Inbound`] messages through the app's [`Waker`],
//! which also wakes the event loop (SPECIFICATION §5.3).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nikomiru_player::PlayerEvent;
use nikomiru_player::control::Stamped;

use crate::popup::{Rect, Reply};
use crate::session::{Services, Session, url_to_path};
use crate::shortcuts::{Action, Modifiers};
use crate::subtitles::{Loaded, Source};
use crate::view::{Dialog, FileDialog, View};

/// What came of asking to be the default video player (APP-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultPlayer {
    /// Nikomiru is the default player.
    Done,
    /// The system's settings are open: the user chooses there (Windows).
    ChooseInSettings,
    /// The user must choose in the desktop's settings (Flatpak).
    ByHand,
    /// The user chooses at the next video opened from another app (Android).
    AtNextVideo,
}

/// Work done on another thread, for the UI thread.
pub enum Inbound {
    /// Nikomiru asked to be the default video player (APP-004): done, or
    /// what is left to do, or why not.
    DefaultPlayer(Result<DefaultPlayer, String>),
    /// Exact owned primary contexts prepared for an explicit batch selection.
    BatchContexts(Result<nikomiru_library::sentences::Batch, String>),
    /// Complete read-only effective text previews.
    BatchPreviewed(Result<Vec<crate::batch_mining::Preview>, String>),
    /// One in-flight batch export's classified actual outcome.
    BatchMined(Result<crate::batch_mining::Outcome, crate::batch_mining::Failure>),
    /// A durable batch-journal barrier completed.
    BatchJournal(crate::batch_mining::JournalReply),
    /// Read-only exact-operation reconciliation.
    BatchReconciled {
        /// Original journal.
        batch: String,
        /// Persisted item metadata.
        item: Box<nikomiru_library::batches::Item>,
        /// Uniquely matched note, if any.
        result: Result<Option<u64>, String>,
    },
    /// An ordered local phrase operation completed.
    Phrases(crate::phrases::Answer),
    /// How far reading the speech is, in percent (SUB-062).
    SpeechProgress(u8),
    /// The speech read into subtitles, or why not.
    SpeechDone(Result<PathBuf, String>),
    /// A line translated (TRN-001): its stamp and result.
    LineTranslated(u64, Result<String, String>),
    /// A line explained (AIX-001).
    LineExplained(u64, Result<String, String>),
    /// A line shadowed (SHD-001).
    LineShadowed(u64, Result<crate::line_tools::Shadowed, String>),
    /// The frame to read saved (OCR-001): stamp, area and file.
    LineFrame(u64, [f32; 4], Result<PathBuf, String>),
    /// The text read from the frame.
    LineRead(u64, Result<String, String>),
    /// A check ended (UPD-001): a newer release, none, or why not.
    UpdateChecked(Result<Option<crate::updates::Available>, String>),
    /// How far the update download is.
    UpdateProgress(u64, Option<u64>),
    /// The update download ended.
    UpdateDownloaded(Result<PathBuf, String>),
    /// The update install ended.
    UpdateInstalled(Result<(), String>),
    /// The Anime4K pack job ended: installed or not, or why it failed.
    ShaderPack(Result<bool, String>),
    /// A podcast library job completed (POD-001…POD-004).
    Podcasts(crate::podcasts::Answer),
    /// A feed fetched: its epoch, address and result.
    PodcastFetched(u64, String, Result<nikomiru_online::podcast::Feed, String>),
    /// How far a download is: its serial, bytes and whole.
    PodcastProgress(u64, u64, Option<u64>),
    /// A download ended: its serial and result.
    PodcastDownloaded(u64, Result<crate::podcasts::Fetched, String>),
    /// An ordered annotation operation completed (RDR-001).
    Annotations(crate::reader_tools::Answer),
    /// A library text search ended (RDR-003): its epoch and result.
    Search(u64, Result<crate::reader_tools::Outcome, String>),
    /// An ordered cloze operation completed.
    Cloze(crate::cloze::Answer),
    /// A complete explicitly indexed owned-source batch, before its atomic commit.
    BankPrepared(Result<nikomiru_library::sentences::Batch, String>),
    /// An ordered sentence-bank query/write result.
    Bank(crate::sentence_bank::Answer),
    /// Cumulative graphic OCR text, stamped against source changes.
    SubtitleProgress {
        /// Load generation.
        generation: u64,
        /// Graphic source.
        source: Source,
        /// Partial text and work counts.
        progress: crate::subtitles::Progress,
    },
    /// One episode counted for a series-card analysis.
    SeriesWordCount {
        /// Stamped series analysis.
        request: crate::series_scores::Request,
        /// Episode uid.
        uid: String,
        /// Complete count, unavailable source or error.
        result: Result<Option<nikomiru_library::words::Counted>, String>,
    },
    /// Whole-book analysis, returned without opening the reader.
    BookCount {
        /// The stamped local source request.
        request: crate::book_scores::Request,
        /// Full count or analysis exclusion/error.
        result: Result<crate::book_scores::Outcome, String>,
    },
    /// Resolved web video, carrying the request generation (PLY-023).
    WebVideo {
        /// Request generation.
        generation: u64,
        /// Relays and subtitles, or the translated failure.
        result: Result<crate::web_video::Ready, String>,
    },
    /// A player event.
    Player(Stamped<PlayerEvent>),
    /// A media server's video is ready, or is not (SRV-008).
    ServerReady {
        /// Its uid.
        uid: String,
        /// The answer.
        result: Box<Result<crate::servers::ServerVideo, String>>,
    },
    /// An answer for the pages of media servers.
    Servers(Box<crate::servers::ServerAnswer>),
    /// An answer for the Backup page.
    Sync(Box<crate::sync::SyncAnswer>),
    /// A report of the hooker worker.
    Hooker(crate::hooker::HookerEvent),
    /// A report on fetching the reading model (MNG-004).
    Ocr(crate::ocr::OcrEvent),
    /// A part of a page was read (MNG-003).
    OcrRead(crate::ocr::Reading),
    /// A page of a manga read ahead (MNG-011).
    OcrPage(crate::ocr::PageReading),
    /// A pasted source was validated and saved.
    BookPasted(Result<(PathBuf, nikomiru_books::Book), String>),
    /// A book file was read (BOK-001).
    BookRead {
        /// The file.
        path: PathBuf,
        /// The book, or why not.
        read: crate::books::Read,
    },
    /// A subtitle load ended.
    Subtitles {
        /// The session's load generation.
        generation: u64,
        /// What was loaded.
        source: Source,
        /// The cues, or a message.
        result: Result<Loaded, String>,
        /// For the secondary subtitle (SUB-017).
        secondary: bool,
    },
    /// A lookup ended.
    Lookup {
        /// The popup's generation.
        generation: u64,
        /// The reply, or a message.
        result: Result<Reply, String>,
    },
    /// A frame of the progress bar (PLY-014).
    Thumbnail {
        /// Its file's generation.
        generation: u64,
        /// Its step.
        at_ms: i64,
        /// The image's bytes, or why not.
        result: Result<Vec<u8>, String>,
    },
    /// A subtitle text split into words (LKP-060).
    Words {
        /// The words' generation (the dictionaries').
        generation: u64,
        /// The text.
        text: String,
        /// Its words, or a message.
        result: Result<Vec<nikomiru_dict::segment::Word>, String>,
    },
    /// The words of an episode counted (KNW-008).
    WordCount {
        /// The count epoch (series, settings and dictionary changes).
        generation: u64,
        /// The episode.
        uid: String,
        /// Its words, none to count, or a message.
        result: Result<Option<nikomiru_library::words::Counted>, String>,
    },
    /// Progress of a dictionary import.
    ImportProgress {
        /// The import's generation.
        generation: u64,
        /// How far it is.
        progress: nikomiru_dict::import::Progress,
    },
    /// A dictionary import ended.
    ImportDone {
        /// The import's generation.
        generation: u64,
        /// The dictionary's title, or a message.
        result: Result<String, String>,
    },
    /// Opens a file or `file://` URL (command line, second launch: APP-001).
    Open(String),
    /// Brings the window forward (second launch).
    Activate,
    /// No file to open at start: the Library page (LIB-005).
    ShowLibrary,
    /// The file the user chose in a file dialog.
    Chosen {
        /// The dialog that was open.
        dialog: Dialog,
        /// The file.
        path: PathBuf,
    },
    /// The file dialog could not be opened (no desktop portal).
    DialogFailed,
    /// A file dropped on the window, where the app takes drops itself
    /// (Wayland): handled as [`Ui::dropped`].
    Dropped(PathBuf),
    /// A screenshot ended (PLY-011): the file written, or a message.
    Screenshot(Result<PathBuf, String>),
    /// Which entries of a popup have a card already (ANK-030).
    CardStates {
        /// The popup's generation.
        generation: u64,
        /// One per entry; `None` if Anki could not be asked.
        states: Option<Vec<bool>>,
    },
    /// A card was made, or not (ANK-030…ANK-039).
    Mined {
        /// The popup's generation.
        generation: u64,
        /// The entry.
        entry: usize,
        /// Its headword, for "Open last card" if the popup has closed.
        expression: String,
        /// Its reading.
        reading: String,
        /// The card, or why not.
        result: Result<crate::mining::Mined, crate::mining::MineFailure>,
    },
    /// Anki's browser opened, or not (ANK-038).
    Browsed(Result<(), String>),
    /// The last card deleted from Anki, or why not (ANK-054).
    Undone(u64, Result<(), String>),
    /// What Anki has, for the settings page (ANK-006).
    AnkiLists(Result<crate::mining::AnkiLists, String>),
    /// "Create Lapis deck" ended (ANK-011).
    LapisDone(Result<crate::mining::LapisMade, String>),
    /// The cards kept for later (ANK-044).
    Later(Vec<crate::mining::LaterCard>),
    /// The words known, read from Anki (KNW-005).
    KnownWords(crate::mining::KnownWords),
    /// What the setup worker tells (INS-002…INS-004).
    Setup(crate::setup::SetupEvent),
    /// They were sent, or some of them.
    LaterSent(crate::mining::LaterSent),
    /// `config.toml` was written, or not.
    ConfigSaved(Result<(), String>),
    /// What an online search found (MET-009).
    OnlineFound {
        /// The video it was for.
        generation: u64,
        /// The results, or why not.
        result: Result<crate::online::OnlineResults, String>,
    },
    /// A file downloaded for a video, from the page or automatically
    /// (MET-007): `None` when automatic subtitles found nothing that fits.
    OnlineDownloaded {
        /// The video it was for.
        generation: u64,
        /// For automatic subtitles.
        automatic: bool,
        /// The file kept, or why not.
        result: Result<Option<crate::online::Downloaded>, String>,
    },
    /// What the library worker answered (LIB-002…LIB-012).
    Library(crate::catalog::LibraryReply),
    /// The audio menu of an entry (AUD-004).
    WordAudioListed {
        /// The popup.
        level: usize,
        /// Its lookup.
        generation: u64,
        /// The entry.
        entry: usize,
        /// The audio found, or why not.
        result: Result<Vec<crate::word_audio::WordAudioItem>, String>,
    },
    /// A word played, or none was found.
    WordAudioPlayed(Result<bool, String>),
    /// AniSkip answered (PLY-025).
    SkipTimes {
        /// The video it is for.
        generation: u64,
        /// The openings and endings, or why not.
        result: Result<Vec<nikomiru_online::aniskip::SkipTime>, String>,
    },
    /// A card found, changed in part or restored (ANK-056).
    Card(u64, Result<crate::card_update::CardReply, String>),
    /// An alignment with the audio ended (SUB-018).
    Aligned {
        /// The subtitle load it was for.
        generation: u64,
        /// Asked automatically.
        automatic: bool,
        /// The offset found, or why not.
        result: Result<crate::subtitles::AlignAnswer, String>,
    },
    /// The options mpv refused when they were set now: name and reason.
    OptionsApplied(Vec<(String, String)>),
    /// A preset or an export was written, or not.
    FileWritten {
        /// Where.
        path: PathBuf,
        /// The preset's name, or `None` for an export.
        preset: Option<String>,
        /// How it went.
        result: Result<(), String>,
    },
    /// The desktop's light or dark preference, at start and when it changes
    /// (SET-003).
    SystemTheme(Option<bool>),
    /// What the metadata source found for a series (MET-001).
    Identified {
        /// The series.
        series: u64,
        /// The source, and what it found; or why not.
        result: Result<
            (
                nikomiru_online::metadata::Source,
                nikomiru_online::metadata::Identified,
            ),
            String,
        >,
    },
    /// The cover of a series identified.
    IdentityCover {
        /// The series.
        series: u64,
        /// The image's bytes, or why not.
        result: Result<Vec<u8>, String>,
    },
    /// A web page saved for the Books page, or why not (WEB-001).
    PageSaved(Result<std::path::PathBuf, String>),
    /// Saves the position and quits (a termination signal).
    Quit,
    /// A call of the GUI test harness, run on the UI thread.
    #[cfg(feature = "test-harness")]
    Harness(Box<dyn FnOnce(&mut Ui) + Send>),
}

/// What the system's back button did ([`Ui::back`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// Something was closed.
    Taken,
    /// It is to do what Esc does.
    AsEsc,
    /// Nothing to go back to: the app is left.
    Leave,
}

impl std::fmt::Debug for Inbound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Inbound::Player(e) => return write!(f, "Player({:?})", e.value),
            Inbound::Subtitles { .. } => "Subtitles",
            Inbound::SubtitleProgress { .. } => "SubtitleProgress",
            Inbound::Lookup { .. } => "Lookup",
            Inbound::Words { .. } => "Words",
            Inbound::WordCount { .. } => "WordCount",
            Inbound::Thumbnail { .. } => "Thumbnail",
            Inbound::ImportProgress { .. } => "ImportProgress",
            Inbound::ImportDone { .. } => "ImportDone",
            Inbound::Open(_) => "Open",
            Inbound::WebVideo { .. } => "WebVideo",
            Inbound::Activate => "Activate",
            Inbound::ShowLibrary => "ShowLibrary",
            Inbound::Chosen { .. } => "Chosen",
            Inbound::DialogFailed => "DialogFailed",
            Inbound::Dropped(_) => "Dropped",
            Inbound::Screenshot(_) => "Screenshot",
            Inbound::CardStates { .. } => "CardStates",
            Inbound::Mined { .. } => "Mined",
            Inbound::Card(..) => "Card",
            Inbound::Browsed(_) => "Browsed",
            Inbound::Undone(..) => "Undone",
            Inbound::AnkiLists(_) => "AnkiLists",
            Inbound::LapisDone(_) => "LapisDone",
            Inbound::Later(_) => "Later",
            Inbound::Setup(_) => "Setup",
            Inbound::LaterSent(_) => "LaterSent",
            Inbound::ConfigSaved(_) => "ConfigSaved",
            Inbound::OnlineFound { .. } => "OnlineFound",
            Inbound::OnlineDownloaded { .. } => "OnlineDownloaded",
            Inbound::OptionsApplied(_) => "OptionsApplied",
            Inbound::Aligned { .. } => "Aligned",
            Inbound::FileWritten { .. } => "FileWritten",
            Inbound::KnownWords(_) => "KnownWords",
            Inbound::Library(_) => "Library",
            Inbound::WordAudioListed { .. } => "WordAudioListed",
            Inbound::WordAudioPlayed(_) => "WordAudioPlayed",
            Inbound::SystemTheme(_) => "SystemTheme",
            Inbound::Identified { .. } => "Identified",
            Inbound::IdentityCover { .. } => "IdentityCover",
            Inbound::PageSaved(_) => "PageSaved",
            Inbound::ServerReady { .. } => "ServerReady",
            Inbound::Servers(_) => "Servers",
            Inbound::Sync(_) => "Sync",
            Inbound::Hooker(_) => "Hooker",
            Inbound::Ocr(_) => "Ocr",
            Inbound::OcrRead(_) => "OcrRead",
            Inbound::OcrPage(_) => "OcrPage",
            Inbound::BookRead { .. } => "BookRead",
            Inbound::BookPasted(_) => "BookPasted",
            Inbound::Phrases(_) => "Phrases",
            Inbound::Annotations(_) => "Annotations",
            Inbound::Podcasts(_) => "Podcasts",
            Inbound::ShaderPack(_) => "ShaderPack",
            Inbound::DefaultPlayer(_) => "DefaultPlayer",
            Inbound::SkipTimes { .. } => "SkipTimes",
            Inbound::UpdateChecked(_) => "UpdateChecked",
            Inbound::SpeechProgress(_) => "SpeechProgress",
            Inbound::SpeechDone(_) => "SpeechDone",
            Inbound::LineTranslated(..) => "LineTranslated",
            Inbound::LineExplained(..) => "LineExplained",
            Inbound::LineShadowed(..) => "LineShadowed",
            Inbound::LineFrame(..) => "LineFrame",
            Inbound::LineRead(..) => "LineRead",
            Inbound::UpdateProgress(..) => "UpdateProgress",
            Inbound::UpdateDownloaded(_) => "UpdateDownloaded",
            Inbound::UpdateInstalled(_) => "UpdateInstalled",
            Inbound::PodcastFetched(..) => "PodcastFetched",
            Inbound::PodcastProgress(..) => "PodcastProgress",
            Inbound::PodcastDownloaded(..) => "PodcastDownloaded",
            Inbound::Search(..) => "Search",
            Inbound::Cloze(_) => "Cloze",
            Inbound::BatchContexts(_) => "BatchContexts",
            Inbound::BatchPreviewed(_) => "BatchPreviewed",
            Inbound::BatchMined(_) => "BatchMined",
            Inbound::BatchJournal(_) => "BatchJournal",
            Inbound::BatchReconciled { .. } => "BatchReconciled",
            Inbound::BankPrepared(_) => "BankPrepared",
            Inbound::Bank(_) => "Bank",
            Inbound::BookCount { .. } => "BookCount",
            Inbound::SeriesWordCount { .. } => "SeriesWordCount",
            Inbound::Quit => "Quit",
            #[cfg(feature = "test-harness")]
            Inbound::Harness(_) => "Harness",
        };
        f.write_str(name)
    }
}

/// Hands [`Inbound`] messages to the UI thread and wakes it: the app's event
/// loop proxy. Messages sent after the loop ended are dropped.
pub trait Waker: Send + Sync + 'static {
    /// Queues `message` for the UI thread.
    fn wake(&self, message: Inbound);
}

/// A key of the window.
#[derive(Debug, Clone, Copy)]
pub struct Key {
    /// The physical key, as a Linux evdev code (KEY-002).
    pub evdev: u32,
    /// The modifiers held.
    pub mods: Modifiers,
    /// Pressed or released.
    pub pressed: bool,
    /// An automatic repeat of a held key.
    pub repeat: bool,
}

/// What the window of the subtitle's sections asks (SUB-064).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionsCommand {
    /// Open or close it.
    Open(bool),
    /// Look for them in the audio.
    Find,
    /// A new one from the current line.
    Split,
    /// The offset of one, in milliseconds.
    Offset(usize, i64),
    /// One joined to the one before.
    Remove(usize),
    /// Play from its first line.
    GoTo(usize),
    /// Keep them in the library.
    Keep,
    /// The file's times again.
    Restore,
}

/// What a click or a drag in the view asks for. The view only reads the
/// session while it draws; the commands run after the frame.
#[derive(Debug, Clone)]
pub(crate) enum Command {
    BatchOpen,
    BatchClose,
    BatchNew,
    BatchAddLookup(usize, usize),
    BatchAddWords(u64, Vec<crate::words::ListedWord>),
    BatchAddExample(Box<nikomiru_library::sentences::Example>, String, String),
    BatchEdit {
        index: usize,
        context: Option<usize>,
        enabled: Option<bool>,
        audio: Option<bool>,
        image: Option<bool>,
    },
    BatchPreview,
    BatchStart,
    BatchCancel,
    BatchRetry(usize),
    BatchContinue,
    BatchReconcile(String, String),
    BatchDeleteJournal(String),
    BankOpen,
    BankClose,
    BankExamples(String, String),
    BankIndex(bool),
    BankImport,
    BankCancel,
    BankQuery(String, String),
    BankDelete(String),
    BankSource(Box<nikomiru_library::sentences::Example>),
    BankExport,

    ClozeOpen,
    ClozeClose,
    ClozePreview(String),
    ClozeCreate,
    ClozeEnrol(String),
    ClozeDelete(String),
    ClozeStart {
        ids: Vec<String>,
        mode: crate::cloze::Mode,
        scheduled: bool,
    },
    ClozeInput(String),
    ClozeSubmit,
    ClozeNext(nikomiru_library::review::Grade, bool),
    ClozeUndo,
    ClozeCancelRound,

    /// Download (`true`) or remove the Anime4K pack (THM-002).
    ShaderPack(bool),
    /// UPD-001…UPD-004
    UpdateCheck,
    UpdateDownload,
    UpdateInstall,
    UpdateChannel(String),
    /// A dictionary's sound clicked in a popup (DIC-038): its bytes and path.
    DictionarySound(std::sync::Arc<Vec<u8>>, String),
    /// KEY-008…KEY-010: the draft's overrides, to export or to compare with.
    ShortcutsExport(std::collections::BTreeMap<String, Vec<String>>),
    ShortcutsImport(std::collections::BTreeMap<String, Vec<String>>),
    ShortcutsPreviewClose,
    /// POD-001…POD-004
    PodcastsOpen,
    PodcastsClose,
    PodcastFetch(String),
    PodcastFetchCancel,
    PodcastRemove(String),
    PodcastDownload(String, String),
    PodcastDownloadCancel,
    PodcastDelete(String, String),
    PodcastImport(String, String),
    PodcastPlay(String, String),
    PodcastLink(String),
    /// RDR-001…RDR-004
    ReaderToolsOpen(crate::reader_tools::Tab),
    ReaderToolsClose,
    AnnotationNew(nikomiru_library::annotations::Kind),
    AnnotationScope(crate::reader_tools::Scope),
    AnnotationEdit(Option<nikomiru_library::annotations::Annotation>),
    AnnotationSave,
    AnnotationDelete(String),
    AnnotationGo(String),
    AnnotationExport(Vec<String>),
    AnnotationsThisBook(bool),
    SearchRun(String),
    SearchCancel,
    SearchGo(usize),
    BookMode(String),
    /// The size of a book's text, as a share of the usual one (RDR-005).
    BookZoom(f32),
    BookTurn(usize),
    BookSentence(bool),

    PhrasesOpen,
    PhraseNew(bool),
    PhraseSave,
    PhraseEdit(Option<nikomiru_library::phrases::Phrase>),
    PhraseDelete(String),
    PhraseSource(String),
    PhraseExport(Vec<String>),
    WebOpenDialog,
    WebOpen(String),
    Condense(crate::condense::Target, nikomiru_media::condense::Format),
    CondenseCancel,
    Action(Action),
    SeekTo(f64),
    SetVolume(f64),
    SelectAudio(i64),
    MouseMoved,
    /// A click on the video, outside every other element.
    VideoClicked,
    /// A click on the time in the control bar (PLY-020).
    TimeClicked,
    SelectSubtitles(String),
    ForceEncoding(String),
    GraphemeClicked {
        cue: usize,
        offset: usize,
        anchor: Rect,
    },
    GraphemeHovered {
        cue: usize,
        offset: usize,
        x: f64,
        y: f64,
        shift: bool,
        anchor: Rect,
    },
    SubtitleHover(bool),
    ListText {
        cue: usize,
        pos: usize,
        anchor: Rect,
    },
    ListTime(usize),
    /// A line of the main subtitle edited by hand, or back as in its file
    /// with `None` (SUB-063).
    LineEdit(usize, Option<crate::subtitles::LineEdit>),
    /// Exact current-subtitle word examples.
    Practice {
        version: u64,
        cue: usize,
        passes: u8,
    },
    PracticeCancel,
    PracticeSkip,
    PracticeRestart,
    PracticePause(u16),
    PracticeQueue {
        version: u64,
        indices: Vec<usize>,
        passes: u8,
    },
    VocabularyScope {
        version: u64,
        indices: Vec<usize>,
    },
    VocabularyScopeClear,
    PresetsImport,
    PresetsExport,
    SubtitleStudyPresetSave(nikomiru_core::config::SubtitleStudyPreset),
    SubtitleStudyPresetDelete(String),
    StudyPresetSave(nikomiru_core::config::StudyPreset),
    StudyPresetDelete(String),
    VocabularyExamples {
        expression: String,
        reading: String,
    },
    /// Leave the examples filter.
    SubtitleExamplesClear,
    /// Dictionary lookup from a study vocabulary row, without a cue context.
    VocabularyLookup {
        text: String,
        anchor: Rect,
    },
    /// The pointer is over this step of the progress bar (PLY-014).
    BarHover(i64),
    /// The rows of the subtitle list in view changed: their words are
    /// wanted (LKP-061).
    ListRows(Vec<usize>),
    /// Reader paragraphs stamped with their book/chapter (KNW-002).
    BookRows(String, usize, Vec<usize>),
    PopupLookup {
        level: usize,
        text: String,
        anchor: Rect,
    },
    PopupFocus(usize),
    PopupHover(bool),
    /// A popup's border was dragged to this size (POP-006).
    PopupResized {
        width: f64,
        height: f64,
    },
    /// Restore the configured dictionary size and placement.
    PopupReset,
    PopupReplay,
    PopupGoto,
    /// A web link in a popup (POP-011): opened by the system, never by egui.
    OpenExternal(String),
    /// Make Nikomiru the default video player (APP-004).
    DefaultPlayer,
    DictOpen,
    DictConfirm(bool),
    DictCancel,
    DictMove(String, i32),
    /// A dictionary dropped in a gap of its group (DIC-031).
    DictMoveTo(String, usize),
    DictSetEnabled(String, bool),
    DictDelete(String),
    DictRename(String, String),
    DictSetCollapse(String, String),
    /// The user's CSS of a dictionary, saved from its editor (DIC-035).
    DictSetUserCss(String, String),
    /// The card button of an entry (ANK-030).
    CardButton {
        level: usize,
        entry: usize,
    },
    /// "Read them from Anki now" (KNW-005).
    KnownFromAnki,
    /// "Import a word list…" and "Export the words…" (KNW-006).
    WordsImport,
    WordsExport,
    /// Export a complete analysed vocabulary snapshot.
    AnalysisWordsExport(Vec<crate::words::ListedWord>),
    /// Save selected/shown study counts as an importable frequency dictionary.
    ConcordanceExport {
        version: u64,
        rows: Vec<crate::words::ListedWord>,
    },
    VocabularyHtml {
        source: String,
        rows: Vec<crate::words::ListedWord>,
    },
    FrequencyExport {
        source: String,
        rows: Vec<crate::words::ListedWord>,
    },
    /// Save the full historical set of one episode.
    EncounterExport(String),
    /// A status chosen for the words ticked in the word list (KNW-009).
    RecallStart {
        source: String,
        rows: Vec<crate::words::ListedWord>,
    },
    RecallReveal,
    RecallSkip,
    RecallRate(bool),
    RecallClose,
    RecallHistoryOpen,
    RecallHistoryChange {
        record: bool,
        delete: Option<String>,
    },
    RecallHistoryRetry,
    RecallFocused(bool),
    RecallSave,
    RecallResults,
    RecallLoad,
    RecallRestart(u8),
    RecallCaptureHints,
    RecallRevealHint,
    RecallLookup(crate::popup::Rect),
    UndoWordStatuses,
    WordsStatus(Vec<(String, String)>, crate::words::WordStatus),
    /// A status chosen for the word of an entry (KNW-001).
    WordStatus {
        level: usize,
        entry: usize,
        status: crate::words::WordStatus,
    },
    /// Shift+click on it: the "Advanced mining" dialog (ANK-040).
    CardAdvanced {
        level: usize,
        entry: usize,
    },
    /// A change in that dialog (ANK-040, ANK-041).
    Advanced(crate::mining::AdvancedEdit),
    /// Apply a named mining profile, explicitly discarding the composer and its pins.
    MiningProfileApply(String),
    /// The Anki settings page opened.
    AnkiOpen,
    /// "Test the connection" with these settings (ANK-006).
    AnkiTest(nikomiru_core::config::AnkiConfig),
    /// "Create Lapis deck" with these settings (ANK-011).
    AnkiCreateLapis(nikomiru_core::config::AnkiConfig),
    /// Save these Anki settings.
    AnkiSave(nikomiru_core::config::AnkiConfig),
    /// "Send to Anki" of the cards kept for later (ANK-044).
    LaterSend,
    /// Remove the card kept for later with this id (ANK-044).
    LaterForget(String),
    /// `[review]` saved with the Anki settings, just before them (REV-003).
    ReviewSave(nikomiru_core::config::ReviewConfig),
    /// ♪ of an entry: its first audio (AUD-004).
    WordAudio {
        level: usize,
        entry: usize,
    },
    /// A right click on ♪: the audio menu of the entry.
    WordAudioMenu {
        level: usize,
        entry: usize,
    },
    /// An audio of the menu.
    WordAudioPlay(String),
    /// Save the word audio settings (AUD-001).
    WordAudioSave(Box<nikomiru_core::config::WordAudioConfig>),
    /// "Database…" on a row of the Word audio tab (AUD-003).
    AudioChooseDatabase(usize),
    /// The next episode now (LIB-009).
    NextNow,
    /// The next episode not now.
    NextCancel,
    /// The listening practice's panel and choices (SUB-066, SUB-067).
    Listen(crate::listening::ListenCommand),
    /// The minutes and characters to study each day (STA-006).
    StudyGoal(u32, u32),
    /// Skip the opening or ending playing (PLY-025).
    SkipNow,
    /// Back to the one skipped by itself.
    SkipBack,
    /// Openings and endings off, or on, for this video.
    SkipOff(bool),
    /// The Library page opened (LIB-005).
    LibraryOpen,
    /// "Add folder…": the folder dialog opens (LIB-002).
    LibraryAddFolder,
    /// "Hide" on the library's first steps (LIB-013).
    HideFirstSteps,
    /// "Export CSV…": the save dialog opens (STA-005).
    StatsExport,
    /// The Statistics tab shown: read again (STA-005, REV-008).
    StatsLoad,
    /// A job of the Review tab (REV-004).
    Review(crate::review::ReviewJob),
    /// "Show answer".
    ReviewReveal,
    /// The card's sentence played again.
    ReviewAudio,
    /// The card's word played.
    ReviewWord,
    /// The card's scene opened (ANK-052).
    ReviewScene,
    /// The last answer taken back.
    ReviewUndo,
    /// "Delete", pressed once or twice (REV-005).
    ReviewDelete,
    /// A series opened on it, or closed.
    LibrarySeries(Option<u64>),
    /// "Identify online" on a series (MET-001).
    LibraryIdentify(u64),
    /// "Identify by file (AniDB)" on a series (MET-006).
    LibraryIdentifyFile(u64),
    /// One of its results chosen, or none.
    LibraryIdentifyChoose(Option<usize>),
    /// What was found online of a series forgotten.
    LibraryForget(u64),
    /// A folder scanned again with a grouping (LIB-002, LIB-004).
    LibraryScan(PathBuf, nikomiru_library::Grouping),
    /// An edit of the library (LIB-011, LIB-012).
    LibraryEdit(crate::catalog::LibraryEdit),
    /// An episode played from the page.
    LibraryPlay(PathBuf),
    /// Keep a video link for later, with a name (VID-002).
    LinkKeep(String, String),
    /// Forget a kept link.
    LinkRemove(String),
    /// The Online subtitles page opened (MET-009).
    OnlineOpen,
    /// The Subtitle services tab of the settings opened (MET-011).
    ServicesOpen,
    /// The General, Subtitles, Lookup, Shortcuts, Advanced or About tab of
    /// the settings opened.
    SettingsOpen,
    /// Save the keys of a section from this draft (SET-001).
    SettingsSave(nikomiru_core::config::Section, Box<nikomiru_core::Config>),
    /// The shortcut editor waits for a key, or no longer (KEY-001).
    ShortcutCapture(bool),
    /// The Word audio tab of the settings opened (AUD-001).
    AudioOpen,
    /// A search from it.
    OnlineSearch {
        title: String,
        season: Option<u32>,
        episode: Option<u32>,
    },
    /// "Use" on one of its results.
    OnlineUse(usize),
    /// Save these online settings.
    /// The Word audio tab of the settings, for a first source (AUD-009).
    WordAudioSetup,
    /// The Books page opened.
    BooksOpen,
    BookAnalyse(String),
    /// Cancel a whole-book analysis.
    BookAnalysisCancel(String),
    /// Cancel a series analysis.
    SeriesAnalysisCancel(u64),
    /// Explicit comprehension analysis from a local series card.
    SeriesAnalyse(u64),
    /// Browse one completed episode’s vocabulary, or return to episodes.
    EpisodeWords(Option<String>),
    /// Cancel primary subtitle OCR and restore bitmap/off.
    GraphicReadCancel,
    /// Export current complete text subtitles as SRT.
    SubtitleExport,
    /// Export explicitly selected original subtitle cues.
    SubtitleRowsExport {
        version: u64,
        indices: Vec<usize>,
        format: crate::subtitle_export::ExportFormat,
    },
    /// Export a captured completed-analysis summary.
    StudyReport(crate::study_report::Scope),
    /// "Open" with a web page's address on the Books page (WEB-001).
    BookPage(String),
    /// Save and read a document explicitly entered in Books.
    BookPaste(crate::books::Paste),
    /// A book of the list.
    BookChoose(String),
    BookRemove(String),
    /// Goes to a chapter.
    BookChapter(usize),
    /// The book follows the audiobook playing, or stops (ABK-005).
    BookAlong(bool),
    /// The audiobook plays from the paragraph at the top of the page.
    BookListen,
    /// Vertical or horizontal writing.
    BookWriting(bool),
    /// The view reached a paragraph.
    BookAt(usize),
    BookClose,
    /// A part of a page was selected: left, top, width, height, as shares.
    /// Explicit imported text-region selection.
    MokuroSelect {
        page: usize,
        region: usize,
    },
    MangaRead {
        page: usize,
        area: [f32; 4],
        /// Where the box was drawn: the dictionary opens there once read.
        anchor: crate::popup::Rect,
    },
    /// A click on a Mokuro region's text, at byte `offset` (MNG-010).
    MokuroLookup {
        page: usize,
        region: usize,
        offset: usize,
        anchor: crate::popup::Rect,
    },
    /// Two pages side by side, or one.
    MangaDouble(bool),
    /// A manga's text written over its balloons, or not (MNG-012).
    MangaText(bool),
    /// Where a manga's dictionary opens, as shares of the window, or next
    /// to its word (MNG-014).
    MangaPopupAt(Option<[f32; 2]>),
    /// The reading model is to be fetched.
    OcrFetch,
    /// A click on a paragraph.
    BookClicked {
        paragraph: usize,
        offset: usize,
        anchor: Rect,
    },
    /// The Texthooker page opened.
    HookerOpen,
    HookerClose,
    HookerClear,
    HookerSave(Box<nikomiru_core::config::HookerConfig>),
    /// Text pasted on the page (HOK-003).
    HookerPaste(String),
    /// A click on a line.
    HookerClicked {
        line: usize,
        offset: usize,
        anchor: Rect,
    },
    /// The Backup tab opened.
    BackupOpen,
    /// New settings of the WebDAV folder.
    SyncSave(Box<nikomiru_core::config::SyncConfig>),
    SyncCheck,
    SyncNow,
    BackupOptions(crate::sync::Options),
    /// Asks where to write a backup.
    BackupMake,
    /// Asks for a backup to restore.
    BackupChoose,
    /// A backup made by itself, chosen to restore (BAK-011).
    BackupInspect(PathBuf),
    /// The backup chosen, confirmed.
    BackupRestore,
    BackupCancel,
    /// The Media servers tab opened.
    ServersOpen,
    /// A login to a Jellyfin (SRV-002).
    ServerJellyfin {
        url: String,
        user: String,
        password: String,
        allow_unencrypted: bool,
        /// Which (SRV-014, SRV-017).
        kind: crate::servers::PasswordServer,
    },
    /// A sign-in to Plex (SRV-003).
    ServerPlex,
    /// Stops the sign-in.
    ServerCancel,
    ServerRename(String, String),
    ServerRemove(String),
    /// Asks a server for its libraries, on the settings page.
    ServerCheck(String),
    /// The libraries shown of a server (SRV-006).
    ServerShowLibraries(String, Vec<String>),
    /// A server's tab opened.
    ServerShow(String),
    /// Goes to a place of the tab.
    ServerGo(Vec<crate::servers::Place>),
    ServerSearch(String),
    ServerMore,
    /// Asks for a cover: its item and where it is.
    ServerCover(String, String),
    /// Plays an item of the tab.
    ServerPlay(String),
    OnlineSave(
        Box<(
            nikomiru_core::config::OnlineConfig,
            nikomiru_core::config::NetworkConfig,
        )>,
    ),
    /// "Align with the audio" (SUB-018).
    AlignSubtitles,
    /// Some fields of a card made again (ANK-056).
    Card(crate::card_update::CardCommand),
    /// The sections of the subtitles (SUB-064).
    Sections(SectionsCommand),
    /// Read the speech into subtitles (SUB-062).
    SpeechGenerate,
    /// Stop reading the speech.
    SpeechCancel,
    /// Open or close the line tools (M121…M125).
    LineTools(bool),
    /// Translate the panel's line (TRN-001).
    LineTranslate,
    /// Explain the panel's line (AIX-001).
    LineExplain,
    /// Record the panel's line, or stop recording (SHD-001).
    LineShadow,
    /// Play the last recording.
    LinePlayRecording,
    /// Choose a part of the picture to read (OCR-001).
    LineRead,
    /// The part chosen, as shares of the picture.
    LineReadArea([f32; 4]),
    /// Choosing given up.
    LineReadCancel,
    /// A click on the panel's line: its byte and the clicked rectangle.
    LineClicked(usize, crate::popup::Rect),
    /// "Move the subtitles" on or off (SUB-027).
    MoveSubtitles,
    /// The setup assistant opened (INS-001).
    SetupOpen,
    /// It closed.
    SetupClose,
    /// An item of it ticked or not.
    SetupTick {
        /// The item.
        id: String,
        /// Ticked.
        on: bool,
    },
    /// "Install".
    SetupInstall,
    /// "Stop".
    SetupStop,
    /// Refresh optional tool inventory offline.
    SetupInspect,
    /// The main subtitle dropped at an edge and a distance from it, in
    /// pixels of a video 1080 px high (SUB-027).
    SubtitlesPlaced {
        /// At the top.
        top: bool,
        /// From the edge.
        margin: f64,
    },
    /// The secondary subtitle: a source key or `"off"` (SUB-017).
    SelectSecondary(String),
    /// The secondary subtitle's obscuring mode.
    SecondaryObscure(crate::subtitles::Obscure),
    /// The Player settings page opened (PLY-016, PLY-018).
    PlayerOpen,
    /// Apply this option set, and remember the preset it comes from.
    PlayerApply(Box<(nikomiru_player::settings::OptionSet, Option<String>)>),
    /// Show a saved preset in the preview.
    PlayerLoadPreset(String),
    /// "Import mpv.conf…": the file dialog opens.
    PlayerImport,
    /// Apply the preview.
    PlayerPreviewApply,
    /// Drop the preview.
    PlayerPreviewCancel,
    /// Save this set as a preset.
    PlayerSavePreset(String, Box<nikomiru_player::settings::OptionSet>),
    /// Export this set: the file dialog opens.
    PlayerExport(Box<nikomiru_player::settings::OptionSet>),
    /// "Locate the file" for a link whose video is missing (ANK-052).
    LinkLocate,
    /// The offer to locate it was declined.
    LinkDismiss,
    /// An item of an entry's card menu (ANK-030).
    CardMenu {
        level: usize,
        entry: usize,
        item: crate::mining::MenuItem,
    },
}

/// The interface: the session and its view.
pub struct Ui {
    pub(crate) session: Session,
    pub(crate) view: View,
    waker: Arc<dyn Waker>,
    quit: bool,
    /// Web links to open, taken by the app.
    external: Vec<String>,
    /// The user asked for the default player, taken by the app.
    default_player: bool,
    /// Points of an Alt+swipe not yet turned into an entry step.
    swipe: f32,
    /// Input for egui from the test harness, as the window would give it.
    injected: Vec<egui::Event>,
    /// The app's own file chooser, where the system has no dialog (D-16).
    chooser: Option<crate::view::file_chooser::FileChooser>,
}

/// A turn of the mouse wheel, in notches, or a swipe, in points: positive
/// away from the user.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wheel {
    /// Notches.
    Lines(f32),
    /// Points.
    Points(f32),
}

/// The points of swipe that make one step through the entries.
const SWIPE_STEP: f32 = 50.0;

/// Whether `url` is a web address, the only links a popup opens (POP-011).
pub fn is_web_address(url: &str) -> bool {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

impl std::fmt::Debug for Ui {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ui")
            .field("session", &self.session)
            .finish()
    }
}

impl Ui {
    /// Builds the session from `services` and gives `ctx` the system fonts and
    /// the style.
    pub fn new(ctx: &egui::Context, services: Services, waker: Arc<dyn Waker>) -> Self {
        crate::view::theme::install(ctx);
        let mut ui = Self {
            session: Session::new(services),
            view: View::default(),
            waker,
            quit: false,
            injected: Vec::new(),
            chooser: None,
            external: Vec::new(),
            default_player: false,
            swipe: 0.0,
        };
        #[cfg(feature = "test-harness")]
        crate::harness::install(ui.waker.clone());
        ui.pump();
        ui
    }

    /// Opens the setup assistant at the first start without dictionaries
    /// (INS-001).
    pub fn offer_setup(&mut self) {
        self.session.offer_setup();
        self.pump();
    }

    /// The video can be drawn: a file waiting for it opens now
    /// (SPECIFICATION §5.2.2 #3).
    pub fn renderer_ready(&mut self) {
        self.session.renderer_ready();
        self.pump();
    }

    /// The render context could not be created: no file can play.
    pub fn renderer_failed(&mut self, reason: &str) {
        self.session.view.error = Some(
            self.session
                .translator()
                .tr("error-video-output", &[("reason", reason.to_string())]),
        );
    }

    /// A message from another thread. Returns whether the window needs a redraw.
    pub fn handle(&mut self, message: Inbound) -> bool {
        let redraw = match message {
            Inbound::Player(event) => self.session.on_event(event),
            Inbound::SubtitleProgress {
                generation,
                source,
                progress,
            } => {
                self.session
                    .subtitles_progress(generation, source, progress);
                true
            }
            Inbound::Subtitles {
                generation,
                source,
                result,
                secondary,
            } => {
                if secondary {
                    self.session.secondary_loaded(generation, source, result);
                } else {
                    self.session.subtitles_loaded(generation, source, result);
                }
                true
            }
            Inbound::Lookup { generation, result } => {
                self.session.lookup_done(generation, result);
                true
            }
            Inbound::Words {
                generation,
                text,
                result,
            } => {
                self.session.segmented(generation, text, result);
                true
            }
            Inbound::WordCount {
                generation,
                uid,
                result,
            } => {
                self.session.word_count_done(generation, uid, result);
                true
            }
            Inbound::Thumbnail {
                generation,
                at_ms,
                result,
            } => {
                self.session.thumbnail_done(generation, at_ms, result);
                true
            }
            Inbound::ImportProgress {
                generation,
                progress,
            } => {
                self.session.dict_progress(generation, progress);
                true
            }
            Inbound::ImportDone { generation, result } => {
                self.session.dict_finished(generation, result);
                true
            }
            Inbound::WebVideo { generation, result } => {
                self.session.web_video_ready(generation, result);
                true
            }
            Inbound::Open(target) => {
                if target
                    .get(..9)
                    .is_some_and(|s| s.eq_ignore_ascii_case("nikomiru:"))
                {
                    self.session.open_link(&target);
                } else {
                    self.session.open(&url_to_path(&target));
                }
                true
            }
            Inbound::ShowLibrary => {
                let mut out = Vec::new();
                self.view.open_library_page(&mut out);
                for c in out {
                    self.apply(c);
                }
                true
            }
            Inbound::Activate => {
                self.view.activate = true;
                true
            }
            Inbound::Screenshot(result) => {
                self.session.screenshot_done(result);
                true
            }
            Inbound::CardStates { generation, states } => {
                self.session.card_states(generation, states);
                true
            }
            Inbound::Card(serial, result) => {
                self.session.card_answer(serial, result);
                true
            }
            Inbound::Mined {
                generation,
                entry,
                expression,
                reading,
                result,
            } => {
                self.session
                    .mined(generation, entry, (expression, reading), result);
                true
            }
            Inbound::Browsed(result) => {
                self.session.browsed(result);
                true
            }
            Inbound::Undone(note_id, result) => {
                self.session.card_undone(note_id, result);
                true
            }
            Inbound::AnkiLists(result) => {
                self.session.anki_lists(result);
                true
            }
            Inbound::LapisDone(result) => {
                self.session.lapis_done(result);
                true
            }
            Inbound::Later(cards) => {
                self.session.later_listed(cards);
                true
            }
            Inbound::KnownWords(result) => {
                self.session.known_words_read(result);
                true
            }
            Inbound::Setup(event) => {
                self.session.setup_event(event);
                true
            }
            Inbound::LaterSent(sent) => {
                self.session.later_sent(sent);
                true
            }
            Inbound::ConfigSaved(result) => {
                self.session.config_saved(result);
                true
            }
            Inbound::OnlineFound { generation, result } => {
                self.session.online_found(generation, result);
                true
            }
            Inbound::OnlineDownloaded {
                generation,
                automatic,
                result,
            } => {
                self.session
                    .online_downloaded(generation, automatic, result);
                true
            }
            Inbound::SkipTimes { generation, result } => {
                self.session.skip_times(generation, result);
                true
            }
            Inbound::Aligned {
                generation,
                automatic,
                result,
            } => {
                self.session.aligned(generation, automatic, result);
                true
            }
            Inbound::OptionsApplied(refused) => {
                self.session.options_applied(refused);
                true
            }
            Inbound::FileWritten {
                path,
                preset,
                result,
            } => {
                self.session.file_written(path, preset, result);
                true
            }
            Inbound::Dropped(path) => {
                self.dropped(&path);
                true
            }
            Inbound::DialogFailed => {
                let text = self.session.translator().tr("error-file-dialog", &[]);
                self.view.toast(text);
                true
            }
            Inbound::Chosen { dialog, path } => {
                match dialog {
                    Dialog::Video => self.session.open(&path),
                    Dialog::Subtitles => self.session.open_subtitle_file(&path),
                    Dialog::Dictionary => self.session.dict_choose(path),
                    Dialog::Locate => self.session.located(&path),
                    Dialog::MpvImport => self.session.player_import(&path),
                    Dialog::MpvExport => self.session.player_export_to(&path),
                    Dialog::LibraryFolder => self
                        .session
                        .library_import(path, nikomiru_library::Grouping::BySeries),
                    Dialog::AudioDatabase => self.session.audio_database_chosen(&path),
                    Dialog::StatsExport => self.session.stats_export(path),
                    Dialog::CondensedFolder => self.session.condense_to(path),
                    Dialog::Book | Dialog::MangaFolder => self.session.book_add(path),
                    Dialog::Audiobook => self.session.open(&path),
                    Dialog::BackupSave => self.session.backup_to(path),
                    Dialog::BackupOpen => self.session.backup_chosen(path),
                    Dialog::WordsImport => self.session.words_import(&path),
                    Dialog::StudyReport => self.session.study_report_to(&path),
                    Dialog::SubtitleExport
                    | Dialog::SubtitleVtt
                    | Dialog::SubtitleBilingual
                    | Dialog::SubtitleBilingualSrt
                    | Dialog::SubtitleHtml => self.session.subtitle_export_to(&path),
                    Dialog::EncounterExport => self.session.history_export_to(path),
                    Dialog::AnalysisWordsExport => self.session.analysis_export_to(&path),
                    Dialog::RecallResults => self.session.recall_results_to(&path),
                    Dialog::RecallSave => self.session.recall_save_to(&path),
                    Dialog::RecallLoad => self.session.recall_load_from(&path),
                    Dialog::StudyPresetsImport => self.session.preset_import_from(&path),
                    Dialog::StudyPresetsExport => self.session.preset_export_to(&path),
                    Dialog::ConcordanceExport => self.session.concordance_export_to(&path),
                    Dialog::PhrasesExport => self.session.phrases_export_to(&path),
                    Dialog::AnnotationsExport => self.session.annotations_export_to(&path),
                    Dialog::ShortcutsExport => self.session.shortcuts_export_to(&path),
                    Dialog::ShortcutsImport => self.session.shortcuts_import_from(&path),
                    Dialog::PodcastTranscript => {
                        if let Some((feed, episode)) = self.session.podcasts.importing.take() {
                            self.session.podcasts_request(crate::podcasts::Job::Import {
                                feed,
                                episode,
                                path,
                            });
                        }
                    }
                    Dialog::SentencesImport => self.session.bank_import(path),
                    Dialog::SentencesExport => self.session.bank_export_to(&path),
                    Dialog::VocabularyHtml => self.session.vocabulary_html_to(&path),
                    Dialog::FrequencyExport => self.session.frequency_export_to(&path),
                    Dialog::WordsExport => self.session.words_export(&path),
                }
                true
            }
            Inbound::Library(reply) => {
                self.session.library_reply(reply);
                true
            }
            Inbound::WordAudioListed {
                level,
                generation,
                entry,
                result,
            } => {
                self.session
                    .word_audio_listed(level, generation, entry, result);
                true
            }
            Inbound::WordAudioPlayed(result) => {
                self.session.word_audio_played(result);
                true
            }
            Inbound::SystemTheme(dark) => {
                self.session.system_dark = dark;
                true
            }
            Inbound::Identified { series, result } => {
                self.session.identified(series, result);
                self.pump();
                true
            }
            Inbound::IdentityCover { series, result } => {
                self.session.identity_cover(series, result);
                self.pump();
                true
            }
            Inbound::PageSaved(result) => {
                self.session.page_saved(result);
                self.pump();
                true
            }
            Inbound::ServerReady { uid, result } => {
                self.session.server_ready(&uid, *result);
                true
            }
            Inbound::Ocr(event) => {
                self.session.ocr_event(event);
                true
            }
            Inbound::OcrRead(reading) => {
                self.session.manga_recognized(reading);
                true
            }
            Inbound::OcrPage(reading) => {
                self.session.manga_page_read(reading);
                true
            }
            Inbound::SeriesWordCount {
                request,
                uid,
                result,
            } => {
                self.session.library_page.scores.done(request, &uid, result);
                true
            }
            Inbound::BookCount { request, result } => {
                self.session.book_count_done(&request, result);
                true
            }
            Inbound::BankPrepared(result) => {
                self.session.bank_prepared(result);
                true
            }
            Inbound::Bank(answer) => {
                self.session.bank_done(answer);
                true
            }
            Inbound::BatchContexts(result) => {
                self.session.batch_contexts(result);
                true
            }
            Inbound::BatchPreviewed(result) => {
                self.session.batch_previewed(result);
                true
            }
            Inbound::BatchMined(result) => {
                self.session.batch_mined(result);
                true
            }
            Inbound::BatchJournal(reply) => {
                self.session.batch_journal_done(reply);
                true
            }
            Inbound::BatchReconciled {
                batch,
                item,
                result,
            } => {
                self.session.batch_reconciled(batch, *item, result);
                true
            }
            Inbound::Cloze(answer) => {
                self.session.cloze_done(answer);
                true
            }
            Inbound::Phrases(answer) => {
                self.session.phrases_done(answer);
                true
            }
            Inbound::UpdateChecked(result) => {
                self.session.update_checked(result);
                true
            }
            Inbound::SpeechProgress(percent) => {
                self.session.speech_progress(percent);
                true
            }
            Inbound::SpeechDone(result) => {
                self.session.speech_done(result);
                true
            }
            Inbound::LineTranslated(serial, result) => {
                self.session.line_translated(serial, result);
                true
            }
            Inbound::LineExplained(serial, result) => {
                self.session.line_explained(serial, result);
                true
            }
            Inbound::LineShadowed(serial, result) => {
                self.session.line_shadowed(serial, result);
                true
            }
            Inbound::LineFrame(serial, area, result) => {
                let waker = self.waker.clone();
                self.session.line_frame(serial, area, result, &waker);
                true
            }
            Inbound::LineRead(serial, result) => {
                self.session.line_read_done(serial, result);
                true
            }
            Inbound::UpdateProgress(done, total) => {
                self.session.update_progress(done, total);
                true
            }
            Inbound::UpdateDownloaded(result) => {
                self.session.update_downloaded(result);
                true
            }
            Inbound::UpdateInstalled(result) => {
                self.session.update_installed(result);
                true
            }
            Inbound::DefaultPlayer(result) => {
                self.session.default_player_done(result);
                true
            }
            Inbound::ShaderPack(result) => {
                self.session.shader_pack_done(result);
                true
            }
            Inbound::Podcasts(answer) => {
                self.session.podcasts_done(answer);
                true
            }
            Inbound::PodcastFetched(epoch, url, result) => {
                self.session.podcast_fetched(epoch, url, result);
                true
            }
            Inbound::PodcastProgress(serial, done, total) => {
                self.session.podcast_progress(serial, done, total);
                true
            }
            Inbound::PodcastDownloaded(serial, result) => {
                self.session.podcast_downloaded(serial, result);
                true
            }
            Inbound::Annotations(answer) => {
                self.session.annotations_done(answer);
                true
            }
            Inbound::Search(epoch, result) => {
                self.session.search_done(epoch, result);
                true
            }
            Inbound::BookPasted(result) => {
                self.session.book_pasted(result);
                true
            }
            Inbound::BookRead { path, read } => {
                self.session.book_read(path, read);
                true
            }
            Inbound::Hooker(event) => {
                self.session.hooker_event(event);
                true
            }
            Inbound::Sync(answer) => {
                self.session.sync_answer(*answer);
                true
            }
            Inbound::Servers(answer) => {
                self.session.server_answer(*answer);
                true
            }
            Inbound::Quit => {
                self.quit();
                true
            }
            #[cfg(feature = "test-harness")]
            Inbound::Harness(call) => {
                call(self);
                true
            }
        };
        self.pump();
        redraw
    }

    fn effect(&mut self, effect: crate::session::UiEffect) {
        if let crate::session::UiEffect::SubtitleStudy(action) = effect {
            if self.view.sub_list_open
                && !self.view.library_page_open
                && !self.view.books_page_open
                && !self.view.hooker_page_open
                && !self.view.servers_page_open
                && !self.view.backup_page_open
                && !self.session.setup_page.open
                && !self.session.popups_covered
                && !self.session.popups.is_open()
                && let Some(command) = self.view.list.study_action(&self.session, action)
            {
                self.apply(command);
            }
        } else {
            self.view.effect(effect);
        }
    }

    /// A key of the window (KEY-002). `text_focus`: a text field has the
    /// keyboard (KEY-004). Returns whether a shortcut took the key: then egui
    /// must not see it (it would move the focus with Tab or arrows, or press the
    /// focused button with Space).
    pub fn key(&mut self, key: Key, text_focus: bool) -> bool {
        // the app's own file chooser is over everything: Esc closes it
        if key.evdev == 1 && !text_focus && self.chooser.is_some() {
            if key.pressed {
                self.chooser = None;
            }
            return true;
        }
        self.cover_popups();
        // Reader navigation precedes player shortcuts, which otherwise take
        // the arrows for seeking before the page can see them.
        if key.pressed
            && !text_focus
            && !key.mods.ctrl
            && !key.mods.alt
            && !key.mods.shift
            && self.view.books_page_open
            && !self.session.popups_covered
            && !self.session.popups.is_open()
            && let Some(mode) = self.session.book_turning()
            && let Some(forward) = match key.evdev {
                109 => Some(true),
                104 => Some(false),
                105 => Some(mode == "rtl"),
                106 => Some(mode != "rtl"),
                57 if mode == "rtl" => Some(true),
                _ => None,
            }
        {
            if mode == "sentence" {
                self.apply(Command::BookSentence(forward));
                self.pump();
            } else {
                self.view.books.turn = Some(forward);
            }
            return true;
        }
        let (effect, taken) =
            self.session
                .key(key.evdev, key.mods, key.pressed, key.repeat, text_focus);
        if key.pressed {
            self.effect(effect);
        }
        self.pump();
        taken
    }

    /// The mouse wheel at `pointer` (window points). Alt+wheel over a popup
    /// moves through its entries, one notch a step (POP-014); returns whether
    /// it did, and then egui must not scroll.
    pub fn wheel(&mut self, pointer: Option<egui::Pos2>, delta: Wheel, alt: bool) -> bool {
        let over = pointer.is_some_and(|p| self.view.popups.rects.iter().any(|r| r.contains(p)));
        if !alt || !over || !self.session.popups.is_open() {
            self.swipe = 0.0;
            return false;
        }
        let steps = match delta {
            Wheel::Lines(lines) if lines != 0.0 => -lines.signum() as i64,
            Wheel::Lines(_) => 0,
            Wheel::Points(points) => {
                self.swipe += points;
                let steps = (self.swipe / SWIPE_STEP).trunc();
                self.swipe -= steps * SWIPE_STEP;
                -steps as i64
            }
        };
        if steps != 0 {
            self.session.popup_entry(steps.signum());
            self.pump();
        }
        true
    }

    /// Whether a page or a dialog covers the video: its controls take the
    /// keys no shortcut took (NFR-A11Y-01).
    pub fn page_open(&self) -> bool {
        self.session.popups_covered
    }

    /// Input for egui that the test harness made, for the next frame.
    pub fn take_injected(&mut self) -> Vec<egui::Event> {
        std::mem::take(&mut self.injected)
    }

    /// Queues input for egui (the test harness).
    #[cfg(feature = "test-harness")]
    pub(crate) fn inject(&mut self, event: egui::Event) {
        self.injected.push(event);
    }

    /// Whether the user asked to make Nikomiru the default video player since
    /// the last call (APP-004): the app does it.
    pub fn take_default_player(&mut self) -> bool {
        std::mem::take(&mut self.default_player)
    }

    /// The web links the user clicked since the last call: the app opens them
    /// with the system's browser.
    pub fn take_external(&mut self) -> Vec<String> {
        self.external.extend(self.session.take_external_links());
        std::mem::take(&mut self.external)
    }

    /// The window lost the keyboard: the release of a held key will not come.
    pub fn focus_lost(&mut self) {
        self.session.release_translation_peek();
        self.session.release_hold();
        self.pump();
    }

    /// A file dropped on the window (LIB-001, DIC-001); only the first file of
    /// a drop counts. A zip is a dictionary; a subtitle file goes with the open
    /// video; anything else is a video.
    pub fn dropped(&mut self, path: &Path) {
        if is_web_address(&path.to_string_lossy()) {
            self.session.open(path);
            self.pump();
            return;
        }

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        match extension.as_deref() {
            Some("zip") => {
                // the page reads the list when it opens: `choose` needs the rows
                if !self.view.dict_page_open {
                    self.view.dict_page_open = true;
                    self.session.dict_refresh();
                }
                self.session.dict_choose(path.to_path_buf());
            }
            Some("srt" | "ass" | "ssa" | "vtt" | "lrc" | "idx" | "sub")
                if self.session.view.loaded =>
            {
                self.session.open_subtitle_file(path);
            }
            Some(extension) if is_book(extension) => self.read(path),
            _ => self.session.open(path),
        }
        self.pump();
    }

    /// Opens a book or a manga given from outside in the reader, over the
    /// video if there is one, which waits (BOK-001, PORT-006).
    fn read(&mut self, path: &Path) {
        self.session.backgrounded();
        // the video stays paused, so nothing is left to do
        self.session.popups.playback_changed_by_user();
        let _ = self.session.popups.close_all();
        let mut commands = Vec::new();
        self.view.open_books_page(&mut commands);
        // closing it leads to its shelf
        self.view.books.from_library = Some(crate::view::library_page::Shelf::of(
            &path.to_string_lossy(),
        ));
        self.view.books.settle = 3;
        for command in commands {
            self.apply(command);
        }
        self.session.book_add(path.to_path_buf());
    }

    /// Time-based work: the control bar, hover popups, the screensaver.
    /// Returns whether the window needs a redraw.
    pub fn tick(&mut self) -> bool {
        self.cover_popups();
        let before = (
            self.session.controls_visible(),
            self.session.popups.stack().len(),
        );
        self.session.tick();
        self.pump();
        before
            != (
                self.session.controls_visible(),
                self.session.popups.stack().len(),
            )
    }

    /// How soon [`Ui::tick`] must run again.
    pub fn tick_interval(&self) -> Duration {
        Duration::from_millis(250)
    }

    /// Draws a frame into `ui` (the whole window).
    pub fn frame(&mut self, ui: &mut egui::Ui) {
        self.cover_popups();
        self.session
            .guided_input_priority(ui.ctx().egui_wants_keyboard_input());
        let commands = self.view.frame(ui, &self.session);
        for command in commands {
            self.apply(command);
        }
        if let Some(chooser) = &mut self.chooser {
            use crate::view::file_chooser::Choice;
            match chooser.show(ui.ctx(), self.session.translator()) {
                Choice::Open => {}
                Choice::Cancelled => self.chooser = None,
                Choice::Chosen(path) => {
                    let dialog = chooser.dialog.dialog;
                    self.chooser = None;
                    self.handle(Inbound::Chosen { dialog, path });
                }
            }
        }
        self.pump();
        // PLY-015: the next frame is drawn for the picture
        if self.session.capture_pending() {
            ui.ctx().request_repaint();
        }
    }

    /// The part of the window to read now that the frame is drawn, in pixels
    /// from its top-left corner: x, y, width and height (PLY-015).
    pub fn take_capture(&mut self) -> Option<[i32; 4]> {
        let (at, size) = self.view.capture.take()?;
        Some([
            at.x.round() as i32,
            at.y.round() as i32,
            size.x.round() as i32,
            size.y.round() as i32,
        ])
    }

    /// What [`Ui::take_capture`] read.
    pub fn captured(&mut self, pixels: crate::screenshot::Pixels) {
        let waker = self.waker.clone();
        self.session.start_capture(
            pixels,
            Box::new(move |result| waker.wake(Inbound::Screenshot(result))),
        );
    }

    /// The frame just drawn is on screen (after the swap). The test harness's
    /// `popup-rendered` milestone is stamped here (T-PERF-06).
    pub fn presented(&mut self) {
        for level in self.view.take_presented_popups() {
            self.session.popup_rendered(level);
        }
        self.pump();
    }

    /// A file dialog to open, if the user asked for one: the app opens it (XDG
    /// portal) and sends the choice back as [`Inbound::Chosen`].
    pub fn take_file_dialog(&mut self) -> Option<FileDialog> {
        self.view
            .dialog
            .take()
            .map(|d| FileDialog::new(d, &self.session))
    }

    /// The full screen asked for since the last call, for a system whose
    /// window library has none (Android, PORT-006).
    pub fn take_fullscreen(&mut self) -> Option<bool> {
        self.view.fullscreen_asked.take()
    }

    /// The system's back button (Android, PORT-006), one step at a time: the
    /// page on top, then the series or the shelf of the library, then the
    /// video or the page under it, as Esc does; [`Back::Leave`] from the
    /// first page with no video under it.
    pub fn back(&mut self) -> Back {
        if self.chooser.take().is_some() {
            return Back::Taken;
        }
        if self.view.web_url_open {
            self.view.web_url_open = false;
            return Back::Taken;
        }
        if self.session.popups.is_open() && !self.session.popups_covered {
            return Back::AsEsc;
        }
        if self.view.settings_open() {
            self.view.close_settings();
            return Back::Taken;
        }
        // over the video, its panels first
        let over_video = self.video_shown()
            && !self.view.books_page_open
            && !self.view.hooker_page_open
            && !self.session.popups_covered;
        if over_video && self.session.line_tools.open {
            self.session.line_tools_toggle(false);
            self.pump();
            return Back::Taken;
        }
        if over_video && self.view.sub_list_open {
            self.view.sub_list_open = false;
            return Back::Taken;
        }
        if !self.view.library_page_open || self.view.recall_covered(&self.session) {
            return Back::AsEsc;
        }
        if self.session.library_page.series.is_some() {
            self.run(Command::LibrarySeries(None));
            return Back::Taken;
        }
        if self.view.library.show_first_shelf() {
            return Back::Taken;
        }
        if self.session.view.loaded {
            Back::AsEsc
        } else {
            Back::Leave
        }
    }

    /// Closes the pages over the video for a file another app opens (Android,
    /// PORT-006): it is what the user asked for last.
    pub fn make_room(&mut self) {
        self.chooser = None;
        self.view.close_settings();
        if self.session.setup_page.open {
            self.session.setup_close();
        }
        self.pump();
    }

    /// Whether the frame just drawn is bright at the window's edges, where
    /// Android's icons are to be dark (PORT-006); asked once a frame.
    pub fn bright_edges(&self) -> bool {
        crate::view::dict_page::take_bright_edges()
    }

    /// Whether a video is open and shown.
    pub fn video_shown(&self) -> bool {
        self.session.view.loaded && !self.view.library_page_open
    }

    /// The interface's scale in the settings, 1 for 100 % (SET-005).
    pub fn scale(&self) -> f32 {
        f32::from(self.session.look().scale) / 100.0
    }

    /// Draws the edits of the focused text field over the page, for systems
    /// whose keyboard has no Ctrl (PORT-006); where its buttons are.
    pub fn edit_bar(&self, ctx: &egui::Context) -> crate::Buttons {
        crate::view::edit_bar::show(ctx, self.session.translator())
    }

    /// The app is out of sight (Android, PORT-006): the video waits, and the
    /// position is saved, as the system may end the app without a word.
    pub fn backgrounded(&mut self) {
        self.session.backgrounded();
        self.pump();
    }

    /// Opens the app's own file chooser for `dialog`, in its folder or else
    /// `start`, where the system has no file dialog (Android, D-16); the
    /// choice comes back as [`Inbound::Chosen`] does.
    pub fn choose_in_app(&mut self, dialog: FileDialog, start: std::path::PathBuf) {
        self.chooser = Some(crate::view::file_chooser::FileChooser::new(dialog, start));
    }

    /// Whether the app's own file chooser is open.
    pub fn choosing(&self) -> bool {
        self.chooser.is_some()
    }

    /// Saves the position; the app then leaves its event loop.
    pub fn quit(&mut self) {
        self.session.quitting();
        self.session.flush_position();
        self.quit = true;
        #[cfg(feature = "test-harness")]
        crate::harness::uninstall();
    }

    /// The app must leave its event loop.
    pub fn wants_quit(&self) -> bool {
        self.quit
    }

    /// Runs one command, as a click of the view would.
    pub(crate) fn run(&mut self, command: Command) {
        self.apply(command);
        self.pump();
    }

    /// Tells the session whether a settings page covers the popups.
    fn cover_popups(&mut self) {
        self.session.recall_covered = self.view.recall_covered(&self.session);
        self.session.popups_covered = self.session.batch.open
            || self.session.reader.open
            || self.session.podcasts.open
            || self.session.bank.open
            || self.session.clozes.open
            || (self.view.phrases_open && !self.session.study_popup_open())
            || self.view.recall_history_open
            || self.view.web_url_open
            || self.view.dict_page_open
            || self.view.anki_page_open
            || self.view.online_page_open
            || self.view.player_page_open
            || self.view.services_page_open
            || self.view.audio_page_open
            || self.view.prefs_open.is_some()
            || (self.view.library_page_open && !self.session.study_popup_open())
            || self.session.advanced_card().is_some()
            || self.session.card_dialog.is_some();
    }

    pub(crate) fn apply(&mut self, command: Command) {
        self.cover_popups();
        let s = &mut self.session;
        // anything but the pointer passing by keeps playback at the line's
        // end (SUB-065)
        if !matches!(
            command,
            Command::MouseMoved
                | Command::SubtitleHover(_)
                | Command::PopupHover(_)
                | Command::GraphemeHovered { .. }
        ) {
            s.listening_touched();
        }
        match command {
            Command::BatchOpen => s.batch_open(),
            Command::BatchClose => s.batch.open = false,
            Command::BatchNew => s.batch_new(),
            Command::BatchAddLookup(level, entry) => s.batch_add_lookup(level, entry),
            Command::BatchAddWords(version, rows) => s.batch_add_words(version, &rows),
            Command::BatchAddExample(example, e, r) => s.batch_add_example(*example, e, r),
            Command::BatchEdit {
                index,
                context,
                enabled,
                audio,
                image,
            } => s.batch_edit(index, context, enabled, audio, image),
            Command::BatchPreview => s.batch_preview(),
            Command::BatchStart => s.batch_start(),
            Command::BatchCancel => s.batch_cancel(),
            Command::BatchRetry(index) => s.batch_retry(index),
            Command::BatchContinue => s.batch_continue(),
            Command::BatchReconcile(batch, operation) => s.batch_reconcile(batch, operation),
            Command::BatchDeleteJournal(id) => s.batch_delete_journal(id),
            Command::BankOpen => {
                s.clozes.open = false;
                s.bank_open();
            }
            Command::BankClose => s.bank.open = false,
            Command::BankExamples(e, r) => {
                self.view.bank_expression = e.clone();
                self.view.bank_reading = r.clone();
                s.bank_examples(e, r);
            }
            Command::BankIndex(book) => s.bank_index(book),
            Command::BankImport => self.view.dialog = Some(Dialog::SentencesImport),
            Command::BankCancel => s.bank_cancel(),
            Command::BankQuery(e, r) => s.bank_query(e, r),
            Command::BankDelete(key) => s.bank_delete(key),
            Command::BankSource(example) => {
                if let Some(book) = s.bank_source(*example) {
                    s.bank.open = false;
                    if book {
                        self.view.close_library_page();
                        self.view.books_page_open = true;
                    }
                }
            }
            Command::BankExport => {
                if s.bank_export_prepare() {
                    self.view.dialog = Some(Dialog::SentencesExport);
                }
            }
            Command::ClozeOpen => {
                s.bank.open = false;
                s.cloze_open();
            }
            Command::ClozeClose => {
                s.clozes.open = false;
                s.clozes.round = None;
            }
            Command::ClozePreview(id) => s.cloze_preview(&id),
            Command::ClozeCreate => {
                if let Some(p) = s.clozes.preview.clone() {
                    s.cloze_request(crate::cloze::Job::Create(Box::new(p)));
                }
            }
            Command::ClozeEnrol(id) => {
                if let Some(row) = s.clozes.items.iter().find(|r| r.phrase.id == id).cloned() {
                    s.cloze_request(crate::cloze::Job::Enrol(Box::new(row)));
                }
            }
            Command::ClozeDelete(id) => s.cloze_request(crate::cloze::Job::Delete(id)),
            Command::ClozeStart {
                ids,
                mode,
                scheduled,
            } => s.cloze_start(&ids, mode, scheduled),
            Command::ClozeInput(input) => {
                if !s.clozes.busy
                    && let Some(round) = &mut s.clozes.round
                    && round.feedback.is_none()
                    && input.len() <= 4096
                {
                    round.input = input;
                }
            }
            Command::ClozeSubmit => {
                if !s.clozes.busy
                    && let Some(round) = &mut s.clozes.round
                {
                    round.submit();
                }
            }
            Command::ClozeNext(grade, skip) => s.cloze_next(grade, skip),
            Command::ClozeUndo => s.cloze_undo(),
            Command::ClozeCancelRound => {
                s.clozes.round = None;
                s.clozes.preview = None;
            }
            Command::DictionarySound(bytes, path) => s.dictionary_sound(&bytes, &path),
            Command::ShaderPack(install) => s.shader_pack(install),
            Command::UpdateCheck => s.update_check(),
            Command::UpdateDownload => s.update_download(),
            Command::UpdateInstall => s.update_install(),
            Command::UpdateChannel(channel) => s.update_channel(&channel),
            Command::ShortcutsExport(overrides) => {
                s.shortcut_export = Some(crate::shortcut_maps::export(&overrides));
                self.view.dialog = Some(Dialog::ShortcutsExport);
            }
            Command::ShortcutsImport(overrides) => {
                s.shortcut_base = Some(overrides);
                self.view.dialog = Some(Dialog::ShortcutsImport);
            }
            Command::ShortcutsPreviewClose => s.shortcut_preview = None,
            Command::PodcastsOpen => {
                s.podcasts_open();
                self.view.close_library_page();
            }
            Command::PodcastsClose => s.podcasts.open = false,
            Command::PodcastFetch(url) => s.podcast_fetch(&url),
            Command::PodcastFetchCancel => s.podcast_fetch_cancel(),
            Command::PodcastRemove(id) => {
                s.podcasts_request(crate::podcasts::Job::Remove(id));
            }
            Command::PodcastDownload(feed, episode) => s.podcast_download(&feed, &episode),
            Command::PodcastDownloadCancel => s.podcast_download_cancel(),
            Command::PodcastDelete(feed, episode) => {
                s.podcasts_request(crate::podcasts::Job::DeleteDownload { feed, episode });
            }
            Command::PodcastImport(feed, episode) => {
                s.podcasts.importing = Some((feed, episode));
                self.view.dialog = Some(Dialog::PodcastTranscript);
            }
            Command::PodcastPlay(feed, episode) => {
                s.podcast_play(&feed, &episode);
            }
            Command::PodcastLink(url) => s.podcast_link(&url),
            Command::ReaderToolsOpen(tab) => s.reader_tools_open(tab),
            Command::ReaderToolsClose => {
                s.reader.open = false;
                s.reader.editor = None;
            }
            Command::AnnotationNew(kind) => s.annotation_new(kind),
            Command::AnnotationScope(scope) => s.annotation_scope(scope),
            Command::AnnotationEdit(a) => {
                if a.is_none() {
                    s.reader_discard_draft();
                } else {
                    s.reader.editor = a;
                }
            }
            Command::AnnotationSave => s.annotation_save(),
            Command::AnnotationDelete(id) => {
                s.annotations_request(crate::reader_tools::Job::Delete(id));
            }
            Command::AnnotationGo(id) => {
                if s.annotation_go(&id) {
                    s.reader.open = false;
                    self.view.close_library_page();
                    self.view.books_page_open = true;
                }
            }
            Command::AnnotationExport(ids) => {
                if s.annotations_export_prepare(&ids) {
                    self.view.dialog = Some(Dialog::AnnotationsExport);
                }
            }
            Command::AnnotationsThisBook(on) => s.reader.this_book = on,
            Command::SearchRun(query) => s.search_run(&query),
            Command::SearchCancel => s.search_cancel(),
            Command::SearchGo(index) => {
                if s.search_go(index) {
                    s.reader.open = false;
                    self.view.close_library_page();
                    self.view.books_page_open = true;
                }
            }
            Command::BookMode(mode) => s.book_set_mode(&mode),
            Command::BookZoom(zoom) => s.book_zoom_set(zoom),
            Command::BookTurn(paragraph) => s.book_turn(paragraph),
            Command::BookSentence(forward) => s.book_sentence(forward),
            Command::PhrasesOpen => {
                self.view.phrases_open = true;
                s.phrases_request(crate::phrases::Job::List);
            }
            Command::PhraseNew(capture) => s.phrase_new(capture),
            Command::PhraseEdit(p) => s.phrases.editor = p,
            Command::PhraseSave => {
                if let Some(mut p) = s.phrases.editor.clone() {
                    p.changed_ms = s.phrase_now().max(p.created_ms);
                    s.phrases_request(crate::phrases::Job::Save(p));
                }
            }
            Command::PhraseDelete(id) => s.phrases_request(crate::phrases::Job::Delete(id)),
            Command::PhraseSource(id) => {
                if let Some(book) = s.phrase_source(&id) {
                    self.view.phrases_open = false;
                    if book {
                        self.view.close_library_page();
                        self.view.books_page_open = true;
                    }
                }
            }
            Command::PhraseExport(ids) => {
                if s.phrases_export_prepare(&ids) {
                    self.view.dialog = Some(Dialog::PhrasesExport);
                }
            }
            Command::Action(action) => {
                let effect = s.action(action);
                self.effect(effect);
            }
            Command::SeekTo(seconds) => s.seek_to(seconds),
            Command::SetVolume(volume) => s.set_volume(volume),
            Command::SelectAudio(id) => s.select_audio(id),
            Command::MouseMoved => s.mouse_moved(),
            Command::TimeClicked => s.toggle_time_remaining(),
            Command::VideoClicked => {
                if s.popups.is_open() {
                    s.close_all_popups();
                } else if s.view.loaded {
                    let effect = s.action(Action::PlayPause);
                    self.effect(effect);
                }
            }
            Command::SelectSubtitles(key) => s.select_subtitles(&key),
            Command::ForceEncoding(encoding) => s.force_encoding(&encoding),
            Command::GraphemeClicked {
                cue,
                offset,
                anchor,
            } => s.select_grapheme(cue, offset, anchor),
            Command::GraphemeHovered {
                cue,
                offset,
                x,
                y,
                shift,
                anchor,
            } => s.grapheme_hovered(cue, offset, x, y, shift, anchor),
            Command::SubtitleHover(inside) => s.subtitle_hover(inside),
            Command::ListText { cue, pos, anchor } => s.select_in_list(cue, pos, anchor),
            Command::ListTime(cue) => s.seek_to_cue(cue),
            Command::LineEdit(cue, edit) => s.edit_line(cue, edit),
            Command::VocabularyExamples {
                expression,
                reading,
            } => {
                s.subtitle_examples_for(&expression, &reading);
                self.view.sub_list_open = true;
            }
            Command::SubtitleExamplesClear => s.subtitle_examples_clear(),
            Command::Practice {
                version,
                cue,
                passes,
            } => s.practice_start(version, cue, passes),
            Command::PracticeQueue {
                version,
                indices,
                passes,
            } => s.practice_queue_start(version, &indices, passes),
            Command::PracticePause(ms) => s.set_practice_pause_ms(ms),
            Command::PracticeSkip => s.practice_skip(),
            Command::PracticeRestart => s.practice_restart(),
            Command::PracticeCancel => s.practice_cancel(),
            Command::VocabularyScope { version, indices } => {
                s.vocabulary_scope_capture(version, &indices)
            }
            Command::VocabularyScopeClear => s.vocabulary_scope_clear(),
            Command::PresetsImport => self.view.dialog = Some(Dialog::StudyPresetsImport),
            Command::PresetsExport => {
                if s.preset_export_prepare() {
                    self.view.dialog = Some(Dialog::StudyPresetsExport);
                }
            }
            Command::SubtitleStudyPresetSave(preset) => {
                s.subtitle_study_preset_change(Some(preset), None)
            }
            Command::SubtitleStudyPresetDelete(name) => {
                s.subtitle_study_preset_change(None, Some(name))
            }
            Command::StudyPresetSave(preset) => s.study_preset_change(Some(preset), None),
            Command::StudyPresetDelete(name) => s.study_preset_change(None, Some(name)),
            Command::VocabularyLookup { text, anchor } => s.vocabulary_lookup(&text, anchor),
            Command::BarHover(at_ms) => s.bar_hover(at_ms),
            Command::ListRows(cues) => s.list_rows(&cues),
            Command::BookRows(uid, chapter, paragraphs) => s.book_rows(&uid, chapter, &paragraphs),
            Command::PopupLookup {
                level,
                text,
                anchor,
            } => s.popup_lookup(level, &text, anchor),
            Command::PopupFocus(level) => s.popup_focus(level),
            Command::PopupHover(inside) => s.popup_hover(inside),
            Command::PopupResized { width, height } => s.popup_resized(width, height),
            Command::PopupReset => s.popup_reset(),
            Command::PopupReplay => s.popup_replay(),
            Command::PopupGoto => s.popup_goto(),
            Command::OpenExternal(url) => {
                if is_web_address(&url) {
                    self.external.push(url);
                }
            }
            Command::DefaultPlayer => self.default_player = true,
            Command::DictOpen => s.dict_refresh(),
            Command::DictConfirm(update) => s.dict_confirm(update),
            Command::DictCancel => s.dict_cancel(),
            Command::DictMove(id, delta) => s.dict_move(&id, delta),
            Command::DictMoveTo(id, to) => s.dict_move_to(&id, to),
            Command::DictSetEnabled(id, on) => s.dict_set_enabled(&id, on),
            Command::DictDelete(id) => s.dict_delete(&id),
            Command::DictRename(id, name) => s.dict_rename(&id, &name),
            Command::DictSetCollapse(id, state) => s.dict_set_collapse(&id, &state),
            Command::DictSetUserCss(id, css) => s.dict_set_user_css(&id, &css),
            Command::CardButton { level, entry } => s.card_button(level, entry),
            Command::CardAdvanced { level, entry } => s.card_advanced(level, entry),
            Command::WordStatus {
                level,
                entry,
                status,
            } => s.popup_word_status(level, entry, status),
            Command::RecallStart { source, rows } => s.recall_start(&source, &rows),
            Command::RecallReveal => s.recall_reveal(),
            Command::RecallRate(good) => s.recall_rate(good),
            Command::RecallSkip => s.recall_skip(),
            Command::RecallLookup(anchor) => s.recall_lookup(anchor),
            Command::RecallCaptureHints => s.recall_capture_hints(),
            Command::RecallRevealHint => s.recall_reveal_hint(),
            Command::RecallRestart(order) => s.recall_restart(order, None),
            Command::RecallResults => {
                if s.recall_results_prepare() {
                    self.view.dialog = Some(Dialog::RecallResults);
                }
            }
            Command::RecallSave => {
                if s.recall_save_prepare() {
                    self.view.dialog = Some(Dialog::RecallSave);
                }
            }
            Command::RecallLoad => self.view.dialog = Some(Dialog::RecallLoad),
            Command::RecallFocused(skipped) => s.recall_focused(skipped),
            Command::RecallHistoryOpen => self.view.recall_history_open = true,
            Command::RecallHistoryChange { record, delete } => {
                s.recall_history_change(record, delete)
            }
            Command::RecallHistoryRetry => s.recall_history_retry(),
            Command::RecallClose => s.recall_close(),
            Command::UndoWordStatuses => s.undo_word_statuses(),
            Command::WordsStatus(words, status) => s.set_word_statuses(words, status),
            Command::Advanced(edit) => s.advanced_edit(edit),
            Command::MiningProfileApply(name) => s.mining_profile_apply(&name),
            Command::LinkLocate => self.view.dialog = Some(Dialog::Locate),
            Command::AnkiOpen => s.anki_open(),
            Command::AnkiTest(config) => s.anki_test(config),
            Command::LaterSend => s.send_later(),
            Command::LaterForget(id) => s.forget_later(id),
            Command::AnkiCreateLapis(config) => s.anki_create_lapis(config),
            Command::ReviewSave(config) => s.config_mut_review(config),
            Command::AnkiSave(config) => s.anki_save(config),
            Command::LinkDismiss => s.dismiss_missing_link(),
            Command::AlignSubtitles => s.align_subtitles(false),
            Command::Sections(command) => s.sections_command(command),
            Command::Card(command) => s.card_command(command),
            Command::SpeechGenerate => s.speech_generate(),
            Command::SpeechCancel => s.speech_cancel(),
            Command::LineTools(open) => s.line_tools_toggle(open),
            Command::LineTranslate => s.line_translate(false),
            Command::LineExplain => s.line_explain(false),
            Command::LineShadow => s.line_shadow(false),
            Command::LinePlayRecording => s.line_play_recording(),
            Command::LineRead => s.line_read(),
            Command::LineReadArea(area) => s.line_read_area(area),
            Command::LineReadCancel => s.line_read_cancel(),
            Command::LineClicked(offset, anchor) => s.line_clicked(offset, anchor),
            Command::MoveSubtitles => s.toggle_moving_subtitles(),
            Command::SetupOpen => s.setup_open(),
            Command::SetupClose => s.setup_close(),
            Command::SetupTick { id, on } => s.setup_tick(&id, on),
            Command::SetupInstall => s.setup_install(),
            Command::SetupInspect => s.setup_inspect(),
            Command::SetupStop => s.setup_stop(),
            Command::SubtitlesPlaced { top, margin } => s.subtitles_placed(top, margin),
            Command::SelectSecondary(key) => s.select_secondary(&key),
            Command::SecondaryObscure(mode) => s.set_secondary_obscure(mode),
            Command::PlayerOpen => s.player_open(),
            Command::PlayerApply(settings) => {
                let (set, preset) = *settings;
                s.player_apply(set, preset);
            }
            Command::PlayerLoadPreset(name) => s.player_load_preset(&name),
            Command::PlayerImport => self.view.dialog = Some(Dialog::MpvImport),
            Command::PlayerPreviewApply => s.player_preview_apply(),
            Command::PlayerPreviewCancel => s.player_preview_cancel(),
            Command::PlayerSavePreset(name, set) => s.player_save_preset(&name, *set),
            Command::PlayerExport(set) => {
                s.player_export(*set);
                self.view.dialog = Some(Dialog::MpvExport);
            }
            Command::OnlineOpen => s.online_open(),
            Command::WordAudio { level, entry } => s.word_audio(level, entry),
            Command::WordAudioMenu { level, entry } => s.word_audio_menu(level, entry),
            Command::WordAudioPlay(url) => s.word_audio_play(url),
            Command::WordAudioSave(config) => s.word_audio_save(*config),
            Command::AudioChooseDatabase(row) => {
                s.audio_choose_database(row);
                self.view.dialog = Some(Dialog::AudioDatabase);
            }
            Command::NextNow => s.play_next(),
            Command::NextCancel => s.cancel_next(),
            Command::Listen(command) => s.listen(command),
            Command::StudyGoal(minutes, characters) => s.set_study_goal(minutes, characters),
            Command::SkipNow => s.skip_now(),
            Command::SkipBack => s.skip_back(),
            Command::SkipOff(off) => s.skip_off(off),
            Command::LibraryOpen => s.library_open(),
            Command::LibraryAddFolder => self.view.dialog = Some(Dialog::LibraryFolder),
            Command::HideFirstSteps => self.session.hide_first_steps(),
            Command::WebOpenDialog => {
                self.view.web_url_open = true;
                self.view.web_url_focus = true;
            }
            Command::WebOpen(page) => {
                self.view.web_url_open = false;
                if is_web_address(page.trim()) {
                    s.open(Path::new(page.trim()));
                } else {
                    self.view.toast(s.translator().tr("webvideo-invalid", &[]));
                }
            }
            Command::Condense(target, format) => {
                if s.condense_choose(target, format) {
                    self.view.dialog = Some(Dialog::CondensedFolder);
                }
            }
            Command::CondenseCancel => s.condense_cancel(),
            Command::StatsExport => self.view.dialog = Some(Dialog::StatsExport),
            // KNW-005, KNW-006
            Command::KnownFromAnki => s.known_from_anki(true),
            Command::WordsImport => self.view.dialog = Some(Dialog::WordsImport),
            Command::EncounterExport(uid) => {
                if s.history_export_prepare(&uid) {
                    self.view.dialog = Some(Dialog::EncounterExport);
                }
            }
            Command::ConcordanceExport { version, rows } => {
                if s.concordance_export_prepare(version, &rows) {
                    self.view.dialog = Some(Dialog::ConcordanceExport);
                }
            }
            Command::VocabularyHtml { source, rows } => {
                if s.vocabulary_html_prepare(&source, &rows) {
                    self.view.dialog = Some(Dialog::VocabularyHtml);
                }
            }
            Command::FrequencyExport { source, rows } => {
                if s.frequency_export_prepare(&source, &rows) {
                    self.view.dialog = Some(Dialog::FrequencyExport);
                }
            }
            Command::AnalysisWordsExport(rows) => {
                if s.analysis_export_prepare(&rows) {
                    self.view.dialog = Some(Dialog::AnalysisWordsExport);
                }
            }
            Command::WordsExport => self.view.dialog = Some(Dialog::WordsExport),
            Command::StatsLoad => s.stats_load(),
            Command::Review(job) => s.review(job),
            Command::ReviewReveal => s.review_reveal(),
            Command::ReviewAudio => s.review_audio(),
            Command::ReviewWord => s.review_word(),
            Command::ReviewScene => {
                if s.review_scene() {
                    self.view.close_library_page();
                }
            }
            Command::ReviewUndo => s.review_undo(),
            Command::ReviewDelete => s.review_delete(),
            Command::LibrarySeries(id) => s.library_series(id),
            Command::LibraryIdentify(id) => s.library_identify(id),
            Command::LibraryIdentifyFile(id) => s.library_identify_file(id),
            Command::LibraryIdentifyChoose(index) => s.library_identify_choose(index),
            Command::LibraryForget(id) => s.library_forget(id),
            Command::LibraryScan(root, grouping) => s.library_import(root, grouping),
            Command::LibraryEdit(edit) => s.library_edit(edit),
            Command::LibraryPlay(path) => s.library_play(&path),
            Command::LinkKeep(url, title) => s.link_keep(&url, &title),
            Command::LinkRemove(url) => s.link_remove(&url),
            Command::ServicesOpen => s.services_open(),
            Command::SettingsOpen => s.settings_open(),
            Command::SettingsSave(section, draft) => s.settings_save(section, &draft),
            Command::ShortcutCapture(on) => s.shortcut_capture(on),
            Command::AudioOpen => s.audio_status = None,
            Command::OnlineSearch {
                title,
                season,
                episode,
            } => s.online_search(title, season, episode),
            Command::OnlineUse(index) => s.online_use(index),
            Command::WordAudioSetup => {
                let mut out = Vec::new();
                self.view
                    .open_settings(crate::view::settings::SettingsTab::Audio, &mut out);
                for command in out {
                    self.run(command);
                }
            }
            Command::BooksOpen => s.books_open(),
            Command::BookAnalysisCancel(uid) => s.book_analysis_cancel(&uid),
            Command::SeriesAnalysisCancel(id) => s.series_analysis_cancel(id),
            Command::BookAnalyse(uid) => s.book_analyse(&uid),
            Command::StudyReport(scope) => {
                if s.study_report_prepare(scope) {
                    self.view.dialog = Some(Dialog::StudyReport);
                }
            }
            Command::SubtitleRowsExport {
                version,
                indices,
                format,
            } => {
                if s.subtitle_selected_prepare(version, &indices, format) {
                    self.view.dialog = Some(match format {
                        crate::subtitle_export::ExportFormat::Html => {
                            crate::view::Dialog::SubtitleHtml
                        }
                        crate::subtitle_export::ExportFormat::BilingualSrt => {
                            Dialog::SubtitleBilingualSrt
                        }
                        crate::subtitle_export::ExportFormat::Srt => Dialog::SubtitleExport,
                        crate::subtitle_export::ExportFormat::Vtt => Dialog::SubtitleVtt,
                        crate::subtitle_export::ExportFormat::Bilingual => {
                            Dialog::SubtitleBilingual
                        }
                    });
                }
            }
            Command::SubtitleExport => {
                if s.subtitle_export_prepare() {
                    self.view.dialog = Some(Dialog::SubtitleExport);
                }
            }
            Command::GraphicReadCancel => s.graphic_read_cancel(),
            Command::EpisodeWords(uid) => s.episode_words(uid),
            Command::SeriesAnalyse(id) => s.series_analyse(id),
            Command::BookChoose(uid) => s.book_choose(&uid),
            Command::BookPage(address) => s.book_page(&address),
            Command::BookPaste(paste) => s.book_paste(paste),
            Command::BookRemove(uid) => s.book_remove(&uid),
            Command::BookChapter(chapter) => s.book_chapter(chapter),
            Command::BookAlong(on) => s.book_along(on),
            Command::BookListen => s.book_listen(),
            Command::BookWriting(vertical) => s.book_writing(vertical),
            Command::BookAt(paragraph) => s.book_at(paragraph),
            Command::BookClose => s.book_close(),
            Command::MokuroSelect { page, region } => s.mokuro_select(page, region),
            Command::MangaRead { page, area, anchor } => s.manga_read(page, area, anchor),
            Command::MokuroLookup {
                page,
                region,
                offset,
                anchor,
            } => s.mokuro_lookup(page, region, offset, anchor),
            Command::MangaDouble(double) => s.manga_double(double),
            Command::MangaText(shown) => s.manga_text_set(shown),
            Command::MangaPopupAt(at) => s.manga_popup_set(at),
            Command::OcrFetch => s.ocr_fetch(),
            Command::BookClicked {
                paragraph,
                offset,
                anchor,
            } => s.book_clicked(paragraph, offset, anchor),
            Command::HookerOpen => s.hooker_open(),
            Command::HookerClose => s.hooker_close(),
            Command::HookerClear => s.hooker_page.lines.clear(),
            Command::HookerSave(hooker) => s.hooker_save(*hooker),
            Command::HookerPaste(text) => {
                if let Some(line) = nikomiru_online::hooker::clean(&text) {
                    s.hooker_page.push(line);
                }
            }
            Command::HookerClicked {
                line,
                offset,
                anchor,
            } => s.hooker_clicked(line, offset, anchor),
            Command::BackupOpen => s.backup_open(),
            Command::SyncSave(sync) => s.sync_save(*sync),
            Command::SyncCheck => s.sync_check(),
            Command::SyncNow => s.sync_now(),
            Command::BackupOptions(options) => s.backup_page.options = options,
            Command::BackupMake => self.view.dialog = Some(Dialog::BackupSave),
            Command::BackupChoose => self.view.dialog = Some(Dialog::BackupOpen),
            Command::BackupInspect(path) => s.backup_chosen(path),
            Command::BackupRestore => s.backup_restore(),
            Command::BackupCancel => s.backup_page.chosen = None,
            Command::ServersOpen => self.session.servers_open(),
            Command::ServerJellyfin {
                url,
                user,
                password,
                allow_unencrypted,
                kind,
            } => self
                .session
                .server_jellyfin(url, user, password, allow_unencrypted, kind),
            Command::ServerPlex => self.session.server_plex(),
            Command::ServerCancel => self.session.server_cancel(),
            Command::ServerRename(id, name) => self.session.server_rename(&id, name),
            Command::ServerRemove(id) => self.session.server_remove(&id),
            Command::ServerCheck(id) | Command::ServerShow(id) => self.session.server_show(id),
            Command::ServerShowLibraries(id, list) => self.session.server_libraries(&id, list),
            Command::ServerGo(path) => self.session.server_go(path),
            Command::ServerSearch(query) => self.session.server_search(query),
            Command::ServerMore => self.session.server_more(),
            Command::ServerCover(item, cover) => self.session.server_cover(item, cover),
            Command::ServerPlay(item) => self.session.server_play(&item),
            Command::OnlineSave(settings) => {
                let (online, network) = *settings;
                s.online_save(online, network);
            }
            Command::CardMenu { level, entry, item } => s.card_menu(level, entry, item),
        }
    }

    /// Starts the jobs the session queued, with replies that come back as
    /// [`Inbound`] messages, and hands on its toasts and milestones.
    fn pump(&mut self) {
        if let Some((request, cancel)) = self.session.take_bank_prepare() {
            let waker = self.waker.clone();
            self.session.start_bank_prepare(
                request,
                cancel,
                Box::new(move |result| waker.wake(Inbound::BankPrepared(result))),
            );
        }
        for job in self.session.take_bank_jobs() {
            let waker = self.waker.clone();
            self.session.start_bank_job(
                job,
                Box::new(move |answer| waker.wake(Inbound::Bank(answer))),
            );
        }
        if let Some(job) = self.session.take_cloze_job() {
            let waker = self.waker.clone();
            self.session.start_cloze_job(
                job,
                Box::new(move |answer| waker.wake(Inbound::Cloze(answer))),
            );
        }
        self.session.start_update_jobs(&self.waker);
        self.session.start_line_jobs(&self.waker);
        if let Some(install) = self.session.take_shader_job() {
            let waker = self.waker.clone();
            self.session.start_shader_job(
                install,
                Box::new(move |result| waker.wake(Inbound::ShaderPack(result))),
            );
        }
        for job in self.session.take_podcast_jobs() {
            let waker = self.waker.clone();
            self.session.start_podcast_job(
                job,
                Box::new(move |answer| waker.wake(Inbound::Podcasts(answer))),
            );
        }
        if let Some(request) = self.session.take_podcast_fetch() {
            let waker = self.waker.clone();
            self.session.start_podcast_fetch(
                request,
                Box::new(move |epoch, url, result| {
                    waker.wake(Inbound::PodcastFetched(epoch, url, result));
                }),
            );
        }
        if let Some(request) = self.session.take_podcast_download() {
            let (progress, done) = (self.waker.clone(), self.waker.clone());
            self.session.start_podcast_download(
                request,
                Box::new(move |serial, bytes, total| {
                    progress.wake(Inbound::PodcastProgress(serial, bytes, total));
                }),
                Box::new(move |serial, result| {
                    done.wake(Inbound::PodcastDownloaded(serial, result))
                }),
            );
        }
        if let Some(job) = self.session.take_annotation_job() {
            let waker = self.waker.clone();
            self.session.start_annotation_job(
                job,
                Box::new(move |answer| waker.wake(Inbound::Annotations(answer))),
            );
        }
        if let Some((request, cancel)) = self.session.take_search_request() {
            let waker = self.waker.clone();
            self.session.start_search(
                request,
                cancel,
                Box::new(move |epoch, result| waker.wake(Inbound::Search(epoch, result))),
            );
        }
        if let Some(job) = self.session.take_phrase_job() {
            let waker = self.waker.clone();
            self.session.start_phrase_job(
                job,
                Box::new(move |answer| waker.wake(Inbound::Phrases(answer))),
            );
        }
        for (generation, request) in self.session.take_subtitle_loads() {
            let waker = self.waker.clone();
            let source = request.source.clone();
            let secondary = request.secondary;
            let progress_waker = self.waker.clone();
            let progress_source = source.clone();
            self.session.start_subtitle_load(
                request,
                Box::new(move |progress| {
                    if !secondary {
                        progress_waker.wake(Inbound::SubtitleProgress {
                            generation,
                            source: progress_source.clone(),
                            progress,
                        });
                    }
                }),
                Box::new(move |result| {
                    waker.wake(Inbound::Subtitles {
                        generation,
                        source,
                        result,
                        secondary,
                    });
                }),
            );
        }
        for job in self.session.take_anki_jobs() {
            let waker = self.waker.clone();
            match job {
                crate::mining::AnkiJob::Check {
                    generation,
                    request,
                } => self.session.anki().check(
                    request,
                    Box::new(move |states| waker.wake(Inbound::CardStates { generation, states })),
                ),
                crate::mining::AnkiJob::Mine {
                    generation,
                    entry,
                    request,
                    frame,
                } => {
                    let (expression, reading) =
                        (request.expression.clone(), request.reading.clone());
                    self.session.anki().mine(
                        *request,
                        frame,
                        Box::new(move |result| {
                            waker.wake(Inbound::Mined {
                                generation,
                                entry,
                                expression,
                                reading,
                                result,
                            });
                        }),
                    );
                }
                crate::mining::AnkiJob::Browse(target) => self
                    .session
                    .anki()
                    .browse(target, Box::new(move |r| waker.wake(Inbound::Browsed(r)))),
                crate::mining::AnkiJob::Undo(id) => self
                    .session
                    .anki()
                    .undo(id, Box::new(move |r| waker.wake(Inbound::Undone(id, r)))),
                crate::mining::AnkiJob::Card(serial, job) => self
                    .session
                    .anki()
                    .card(job, Box::new(move |r| waker.wake(Inbound::Card(serial, r)))),
                crate::mining::AnkiJob::Refresh(config) => self
                    .session
                    .anki()
                    .refresh(config, Box::new(move |r| waker.wake(Inbound::AnkiLists(r)))),
                crate::mining::AnkiJob::CreateLapis(config) => self
                    .session
                    .anki()
                    .create_lapis(config, Box::new(move |r| waker.wake(Inbound::LapisDone(r)))),
                crate::mining::AnkiJob::Configure(config) => self.session.anki().configure(config),
                crate::mining::AnkiJob::Later => self
                    .session
                    .anki()
                    .later(Box::new(move |cards| waker.wake(Inbound::Later(cards)))),
                crate::mining::AnkiJob::SendLater => self
                    .session
                    .anki()
                    .send_later(Box::new(move |sent| waker.wake(Inbound::LaterSent(sent)))),
                crate::mining::AnkiJob::KnownWords(decks, field) => {
                    self.session.anki().known_words(
                        decks,
                        field,
                        Box::new(move |r| waker.wake(Inbound::KnownWords(r))),
                    )
                }
                crate::mining::AnkiJob::ForgetLater(id) => self
                    .session
                    .anki()
                    .forget_later(id, Box::new(move |cards| waker.wake(Inbound::Later(cards)))),
            }
        }
        for job in self.session.take_setup_jobs() {
            match job {
                crate::setup::SetupJob::Install(plan) => {
                    let waker = self.waker.clone();
                    self.session.setup_service().install(
                        plan,
                        Box::new(move |event| waker.wake(Inbound::Setup(event))),
                    );
                }
                crate::setup::SetupJob::Inspect(paths) => {
                    let waker = self.waker.clone();
                    self.session.setup_service().inspect(
                        paths,
                        Box::new(move |event| waker.wake(Inbound::Setup(event))),
                    );
                }
                crate::setup::SetupJob::Stop => self.session.setup_service().stop(),
            }
        }
        for (generation, automatic, request) in self.session.take_align_jobs() {
            let waker = self.waker.clone();
            self.session.start_align(
                request,
                Box::new(move |result| {
                    waker.wake(Inbound::Aligned {
                        generation,
                        automatic,
                        result,
                    });
                }),
            );
        }
        for job in self.session.take_word_audio_jobs() {
            use crate::word_audio::WordAudioJob;
            let waker = self.waker.clone();
            let audio = self.session.word_audio_service();
            match job {
                WordAudioJob::Play { term, reading } => audio.play(
                    term,
                    reading,
                    Box::new(move |r| waker.wake(Inbound::WordAudioPlayed(r))),
                ),
                WordAudioJob::List {
                    level,
                    generation,
                    entry,
                    term,
                    reading,
                } => audio.list(
                    term,
                    reading,
                    Box::new(move |result| {
                        waker.wake(Inbound::WordAudioListed {
                            level,
                            generation,
                            entry,
                            result,
                        });
                    }),
                ),
                WordAudioJob::PlayUrl(url) => audio.play_url(
                    url,
                    Box::new(move |r| waker.wake(Inbound::WordAudioPlayed(r.map(|()| true)))),
                ),
                WordAudioJob::PlayFile(path) => audio.play_file(
                    path,
                    Box::new(move |r| waker.wake(Inbound::WordAudioPlayed(r.map(|()| true)))),
                ),
                WordAudioJob::Configure(settings) => {
                    let (config, proxy) = *settings;
                    audio.configure(config, proxy);
                }
            }
        }
        for job in self.session.take_library_jobs() {
            use crate::catalog::{LibraryJob, LibraryReply};
            let waker = self.waker.clone();
            let reply = move |r: LibraryReply| waker.wake(Inbound::Library(r));
            let catalog = self.session.catalog();
            match job {
                LibraryJob::Condense(request) => catalog.condense(
                    *request,
                    Box::new(move |r| reply(LibraryReply::Condensed(r))),
                ),
                LibraryJob::Home => catalog.home(Box::new(move |r| reply(LibraryReply::Home(r)))),
                LibraryJob::SeriesAnalysis(request) => catalog.episodes(
                    request.series,
                    Box::new(move |r| reply(LibraryReply::SeriesAnalysis(request, r))),
                ),
                LibraryJob::Episodes(id) => {
                    catalog.episodes(id, Box::new(move |r| reply(LibraryReply::Episodes(id, r))))
                }
                LibraryJob::Import(root, grouping) => catalog.import(
                    root,
                    grouping,
                    Box::new(move |r| reply(LibraryReply::Imported(r))),
                ),
                LibraryJob::Edit(edit) => {
                    catalog.edit(edit, Box::new(move |r| reply(LibraryReply::Edited(r))));
                }
                LibraryJob::Cover(id) => {
                    catalog.cover(id, Box::new(move |r| reply(LibraryReply::Cover(id, r))));
                }
                LibraryJob::Stats => {
                    // the statuses just set are counted (KNW-010): the
                    // writes queued before are done first, as for an export
                    self.session.wait_writes();
                    let catalog = self.session.catalog();
                    catalog.stats(Box::new(move |r| {
                        reply(LibraryReply::Stats(r.map(Box::new)))
                    }))
                }
                LibraryJob::ExportEncounters(uid, path) => {
                    catalog.export_encounters(
                        uid,
                        path,
                        Box::new(move |r| reply(LibraryReply::HistoryExported(r))),
                    );
                }
                LibraryJob::ExportCsv(path) => {
                    catalog.export_csv(path, Box::new(move |r| reply(LibraryReply::Exported(r))));
                }
                LibraryJob::Review(job, settings) => catalog.review(
                    job,
                    settings,
                    Box::new(move |r| reply(LibraryReply::Review(r))),
                ),
                LibraryJob::SubtitleLine(line) => {
                    let restored = line.edit.is_none();
                    catalog.subtitle_line(
                        line,
                        Box::new(move |result| {
                            reply(LibraryReply::SubtitleLine { restored, result })
                        }),
                    );
                }
                LibraryJob::SubtitleSections(job) => {
                    let asked = job.clone();
                    catalog.subtitle_sections(
                        job,
                        Box::new(move |result| {
                            reply(LibraryReply::SubtitleSections(asked, result))
                        }),
                    );
                }
            }
        }
        for request in self.session.take_web_jobs() {
            let generation = request.generation;
            let waker = self.waker.clone();
            self.session.start_web_video(
                request,
                Box::new(move |result| waker.wake(Inbound::WebVideo { generation, result })),
            );
        }
        for paste in self.session.take_book_pastes() {
            let waker = self.waker.clone();
            if let Err(error) = crate::books::start_paste(
                self.session.text_dir(),
                paste,
                self.session.translator_clone(),
                Box::new(move |result| waker.wake(Inbound::BookPasted(result))),
            ) {
                self.session.book_pasted(Err(error));
            }
        }
        for path in self.session.take_book_reads() {
            let waker = self.waker.clone();
            crate::books::start_read(
                path,
                self.session.translator_clone(),
                self.session.book_support(),
                Box::new(move |path, read| waker.wake(Inbound::BookRead { path, read })),
            );
        }
        if let Some(job) = self.session.take_ocr_job() {
            let waker = self.waker.clone();
            self.session.ocr().read(
                job,
                self.session.translator_clone(),
                Box::new(move |reading| waker.wake(Inbound::OcrRead(reading))),
            );
        }
        if let Some(pages) = self.session.take_ocr_pages() {
            let waker = self.waker.clone();
            self.session.ocr().prepare(
                pages,
                std::sync::Arc::new(move |reading| waker.wake(Inbound::OcrPage(reading))),
            );
        }
        if self.session.take_ocr_fetch() {
            let waker = self.waker.clone();
            self.session.ocr().install(
                self.session.proxy(),
                self.session.translator_clone(),
                Box::new(move |event| waker.wake(Inbound::Ocr(event))),
            );
        }
        match self.session.take_hooker_run() {
            Some(true) => {
                let waker = self.waker.clone();
                let config = self.session.hooker_config().clone();
                self.session.hooker().start(
                    config,
                    Box::new(move |event| waker.wake(Inbound::Hooker(event))),
                );
            }
            Some(false) => self.session.hooker().stop(),
            None => {}
        }
        for job in self.session.take_sync_jobs() {
            use crate::sync::{SyncAnswer, SyncJob};
            let waker = self.waker.clone();
            let send = move |answer: SyncAnswer| waker.wake(Inbound::Sync(Box::new(answer)));
            let sync = self.session.sync();
            match job {
                SyncJob::Check => sync.check(Box::new(move |r| send(SyncAnswer::Checked(r)))),
                SyncJob::Now => sync.sync(Box::new(move |r| send(SyncAnswer::Synced(r)))),
                SyncJob::Backup(path, config, options) => sync.backup(
                    path,
                    config,
                    options,
                    Box::new(move |r| send(SyncAnswer::BackedUp(r))),
                ),
                SyncJob::Inspect(path) => {
                    let chosen = path.clone();
                    sync.inspect(
                        path,
                        Box::new(move |r| send(SyncAnswer::Inspected(chosen, r))),
                    );
                }
                SyncJob::Restore(path, config) => sync.restore(
                    path,
                    config,
                    Box::new(move |r| send(SyncAnswer::Restored(r))),
                ),
                SyncJob::Automatic => {
                    sync.automatic_backups(Box::new(move |r| send(SyncAnswer::Automatic(r))));
                }
            }
        }
        for job in self.session.take_server_jobs() {
            let reply = |waker: &Arc<dyn Waker>| {
                let waker = waker.clone();
                move |answer: crate::servers::ServerAnswer| {
                    waker.wake(Inbound::Servers(Box::new(answer)));
                }
            };
            let waker = self.waker.clone();
            let send = reply(&self.waker);
            let servers = self.session.servers();
            match job {
                crate::servers::ServerJob::Prepare(uid) => {
                    let id = uid.clone();
                    servers.prepare(
                        uid,
                        Box::new(move |result| {
                            waker.wake(Inbound::ServerReady {
                                uid: id,
                                result: Box::new(result),
                            });
                        }),
                    );
                }
                crate::servers::ServerJob::Jellyfin {
                    kind,
                    url,
                    user,
                    password,
                    allow_unencrypted,
                } => {
                    let done: crate::servers::Done<nikomiru_core::config::ServerConfig> =
                        Box::new(move |r| {
                            send(crate::servers::ServerAnswer::Added(r.map(|s| vec![s])))
                        });
                    match kind {
                        crate::servers::PasswordServer::Emby => {
                            servers.emby_login(url, user, password, allow_unencrypted, done);
                        }
                        crate::servers::PasswordServer::Audiobookshelf => servers
                            .audiobookshelf_login(url, user, password, allow_unencrypted, done),
                        crate::servers::PasswordServer::Kavita => {
                            servers.kavita_login(url, user, password, allow_unencrypted, done);
                        }
                        crate::servers::PasswordServer::Jellyfin => {
                            servers.jellyfin_login(url, user, password, allow_unencrypted, done);
                        }
                    }
                }
                crate::servers::ServerJob::Pages(uid) => servers.pages(
                    uid,
                    Box::new(move |r| send(crate::servers::ServerAnswer::Pages(r))),
                ),
                crate::servers::ServerJob::Plex => {
                    let sent = reply(&self.waker);
                    servers.plex_login(
                        Box::new(move |r| sent(crate::servers::ServerAnswer::SignIn(r))),
                        Box::new(move |r| send(crate::servers::ServerAnswer::Added(r))),
                    );
                }
                crate::servers::ServerJob::Libraries(server) => {
                    let id = server.clone();
                    servers.libraries(
                        server,
                        Box::new(move |r| send(crate::servers::ServerAnswer::Libraries(id, r))),
                    );
                }
                crate::servers::ServerJob::List {
                    server,
                    parent,
                    start,
                    kind,
                } => {
                    let key = parent.clone();
                    servers.children(
                        server,
                        parent,
                        start,
                        kind,
                        Box::new(move |r| send(crate::servers::ServerAnswer::Listed(key, r))),
                    );
                }
                crate::servers::ServerJob::Search {
                    server,
                    library,
                    query,
                    start,
                } => {
                    let key = query.clone();
                    servers.search(
                        server,
                        library,
                        query,
                        start,
                        Box::new(move |r| send(crate::servers::ServerAnswer::Listed(key, r))),
                    );
                }
                crate::servers::ServerJob::Cover {
                    server,
                    item,
                    cover,
                } => servers.cover(
                    server,
                    cover,
                    Box::new(move |r| send(crate::servers::ServerAnswer::Cover(item, r))),
                ),
            }
        }
        for job in self.session.take_online_jobs() {
            let waker = self.waker.clone();
            let online = self.session.online();
            match job {
                crate::online::OnlineJob::Search { generation, query } => online.search(
                    query,
                    Box::new(move |result| {
                        waker.wake(Inbound::OnlineFound { generation, result });
                    }),
                ),
                crate::online::OnlineJob::Download {
                    generation,
                    query,
                    candidate,
                } => online.download(
                    query,
                    *candidate,
                    Box::new(move |result| {
                        waker.wake(Inbound::OnlineDownloaded {
                            generation,
                            automatic: false,
                            result: result.map(Some),
                        });
                    }),
                ),
                crate::online::OnlineJob::Automatic { generation, query } => online.automatic(
                    query,
                    Box::new(move |result| {
                        waker.wake(Inbound::OnlineDownloaded {
                            generation,
                            automatic: true,
                            result,
                        });
                    }),
                ),
                crate::online::OnlineJob::Configure(settings) => {
                    let (o, n) = *settings;
                    online.configure(o, n);
                }
                crate::online::OnlineJob::Identify { series, title } => online.identify(
                    title,
                    Box::new(move |result| waker.wake(Inbound::Identified { series, result })),
                ),
                crate::online::OnlineJob::IdentifyFile { series, files } => online.identify_file(
                    files,
                    Box::new(move |result| waker.wake(Inbound::Identified { series, result })),
                ),
                crate::online::OnlineJob::Cover { series, url } => online.cover(
                    url,
                    Box::new(move |result| waker.wake(Inbound::IdentityCover { series, result })),
                ),
                crate::online::OnlineJob::SkipTimes { generation, query } => online.skip_times(
                    *query,
                    Box::new(move |result| waker.wake(Inbound::SkipTimes { generation, result })),
                ),
                crate::online::OnlineJob::Page(source) => online.page(
                    source,
                    Box::new(move |result| waker.wake(Inbound::PageSaved(result))),
                ),
            }
        }
        let writes = self.session.take_file_writes();
        let replies = self.session.take_option_replies();
        if !writes.is_empty() || !replies.is_empty() {
            let waker = self.waker.clone();
            let translator = self.session.translator().clone();
            // files and mpv's answers wait for others: never on the UI thread
            let spawned = std::thread::Builder::new()
                .name("player-settings".into())
                .spawn(move || {
                    let refused: Vec<(String, String)> = replies
                        .into_iter()
                        .filter_map(|(key, reply)| {
                            match reply.recv_timeout(std::time::Duration::from_secs(10)) {
                                Ok(Err(e)) => Some((key, e.to_string())),
                                _ => None,
                            }
                        })
                        .collect();
                    if !refused.is_empty() {
                        waker.wake(Inbound::OptionsApplied(refused));
                    }
                    for w in writes {
                        let result = w
                            .path
                            .parent()
                            .map_or(Ok(()), std::fs::create_dir_all)
                            .and_then(|()| {
                                nikomiru_core::fs::write_atomic(&w.path, w.text.as_bytes(), w.mode)
                            })
                            .map_err(|e| {
                                translator.tr(
                                    "player-write-error",
                                    &[
                                        ("path", w.path.display().to_string()),
                                        ("reason", e.to_string()),
                                    ],
                                )
                            });
                        waker.wake(Inbound::FileWritten {
                            path: w.path,
                            preset: w.preset,
                            result,
                        });
                    }
                });
            if let Err(e) = spawned {
                tracing::error!("cannot start the player settings thread: {e}");
            }
        }
        if let Some((config, file)) = self.session.take_config_save() {
            let waker = self.waker.clone();
            let translator = self.session.translator().clone();
            let secrets = self.session.secrets();
            // an atomic write waits for the disk: never on the UI thread
            let spawned = std::thread::Builder::new()
                .name("config-save".into())
                .spawn(move || {
                    let (to_write, kept) = secrets.before_save(&config);
                    let result = to_write
                        .save(&file)
                        .map_err(|e| {
                            tracing::warn!("saving the settings: {e}");
                            translator.error(&e)
                        })
                        .and_then(|()| {
                            if let Err(e) = secrets.after_save(&config) {
                                tracing::warn!("the keyring: {e}");
                            }
                            kept.map_err(|reason| {
                                tracing::warn!("the keyring: {reason}");
                                translator.tr("error-keyring-kept", &[("reason", reason)])
                            })
                        });
                    waker.wake(Inbound::ConfigSaved(result));
                });
            if let Err(e) = spawned {
                tracing::error!("cannot start the settings thread: {e}");
            }
        }
        for name in self.session.take_screenshots() {
            let waker = self.waker.clone();
            self.session.start_screenshot(
                name,
                Box::new(move |result| waker.wake(Inbound::Screenshot(result))),
            );
        }
        for (generation, text) in self.session.take_lookups() {
            let waker = self.waker.clone();
            self.session.start_lookup(
                text,
                Box::new(move |result| waker.wake(Inbound::Lookup { generation, result })),
            );
        }
        if let Some((generation, video, at_ms)) = self.session.take_thumbnail() {
            let waker = self.waker.clone();
            self.session.start_thumbnail(
                video,
                at_ms,
                Box::new(move |result| {
                    waker.wake(Inbound::Thumbnail {
                        generation,
                        at_ms,
                        result,
                    });
                }),
            );
        }
        for (generation, text) in self.session.take_segmentations() {
            let waker = self.waker.clone();
            let asked = text.clone();
            self.session.start_segment(
                text,
                Box::new(move |result| {
                    waker.wake(Inbound::Words {
                        generation,
                        text: asked,
                        result,
                    });
                }),
            );
        }
        for (uid, request) in self.session.take_word_counts() {
            let waker = self.waker.clone();
            let generation = request.epoch;
            self.session.start_word_count(
                request,
                Box::new(move |result| {
                    waker.wake(Inbound::WordCount {
                        generation,
                        uid,
                        result,
                    });
                }),
            );
        }
        if let Some((analysis, uid, request)) = self.session.take_series_word_count() {
            let waker = self.waker.clone();
            self.session.start_series_word_count(
                analysis,
                request,
                Box::new(move |result| {
                    waker.wake(Inbound::SeriesWordCount {
                        request: analysis,
                        uid,
                        result,
                    });
                }),
            );
        }
        for request in self.session.take_book_counts() {
            let waker = self.waker.clone();
            let asked = request.clone();
            self.session.start_book_count(
                request,
                Box::new(move |result| {
                    waker.wake(Inbound::BookCount {
                        request: asked,
                        result,
                    });
                }),
            );
        }
        for import in self.session.take_dict_imports() {
            let generation = import.generation;
            let (progress, done) = (self.waker.clone(), self.waker.clone());
            self.session.start_dict_import(
                import,
                Box::new(move |p| {
                    progress.wake(Inbound::ImportProgress {
                        generation,
                        progress: p,
                    });
                }),
                Box::new(move |result| done.wake(Inbound::ImportDone { generation, result })),
            );
        }
        if let Some((request, cancel)) = self.session.take_batch_prepare() {
            let waker = self.waker.clone();
            self.session.start_bank_prepare(
                request,
                cancel,
                Box::new(move |result| waker.wake(Inbound::BatchContexts(result))),
            );
        }
        for job in self.session.take_batch_journals() {
            let waker = self.waker.clone();
            self.session.start_batch_journal(
                job,
                Box::new(move |reply| waker.wake(Inbound::BatchJournal(reply))),
            );
        }
        for job in self.session.take_batch_service() {
            let waker = self.waker.clone();
            match job {
                crate::batch_mining::ServiceJob::Preview(requests) => {
                    self.session.anki().batch_preview(
                        requests,
                        Box::new(move |result| waker.wake(Inbound::BatchPreviewed(result))),
                    )
                }
                crate::batch_mining::ServiceJob::Mine(ticket) => self.session.anki().batch_mine(
                    *ticket,
                    Box::new(move |result| waker.wake(Inbound::BatchMined(result))),
                ),
                crate::batch_mining::ServiceJob::Reconcile { batch, item } => {
                    let original = *item.clone();
                    self.session.anki().batch_reconcile(
                        item.operation,
                        Box::new(move |result| {
                            waker.wake(Inbound::BatchReconciled {
                                batch,
                                item: Box::new(original),
                                result,
                            })
                        }),
                    );
                }
            }
        }
        if let Some(last) = self.session.toasts.drain(..).next_back() {
            self.view.toast(last);
        }
        let events = std::mem::take(&mut self.session.events);
        #[cfg(feature = "test-harness")]
        for event in events {
            crate::harness::push(event);
        }
        #[cfg(not(feature = "test-harness"))]
        drop(events);
    }
}

/// Whether files with this extension, in lower case, are for the reader.
fn is_book(extension: &str) -> bool {
    matches!(
        extension,
        "epub"
            | "cbz"
            | "mokuro"
            | "htmlz"
            | "html"
            | "htm"
            | "xhtml"
            | "txt"
            | "md"
            | "markdown"
            | "rtf"
            | "docx"
            | "pdf"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-PORT-009
    #[test]
    fn books_go_to_the_reader() {
        for book in ["epub", "cbz", "pdf", "txt"] {
            assert!(is_book(book), "{book}");
        }
        for other in ["mkv", "zip", "srt", "mp3", ""] {
            assert!(!is_book(other), "{other}");
        }
    }

    // T-POP-011
    #[test]
    fn only_web_addresses_are_opened() {
        for good in [
            "http://example.org",
            "https://example.org/x?y",
            "HTTPS://EXAMPLE.ORG",
        ] {
            assert!(is_web_address(good), "{good}");
        }
        for bad in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "ftp://example.org",
            "httpx://example.org",
            " https://example.org",
            "",
            "食べる",
        ] {
            assert!(!is_web_address(bad), "{bad}");
        }
    }
}
