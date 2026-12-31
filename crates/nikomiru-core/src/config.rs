// SPDX-License-Identifier: GPL-3.0-only

//! `config.toml` (SPECIFICATION §5.4, §9). Unknown keys are kept as they are and
//! written back, so a file from a newer version or edited by hand loses nothing;
//! a value of the wrong kind takes its default and is reported (SET-001).
//! Saving changes only the values that changed: the comments, the order and
//! the layout of a file edited by hand stay. Writes are atomic and the file
//! is readable only by the user (0600).

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Errors while reading or writing the configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file exists but could not be read.
    #[error("reading {path}: {source}")]
    Read {
        /// The configuration file.
        path: PathBuf,
        /// The I/O error.
        source: std::io::Error,
    },
    /// The file could not be written.
    #[error("writing {path}: {source}")]
    Write {
        /// The configuration file.
        path: PathBuf,
        /// The I/O error.
        source: std::io::Error,
    },
    /// The file is not valid TOML or has values of the wrong type. Only the
    /// parser's message and the line are kept: the parser's own text quotes the
    /// line, which may hold an API key (PRV-002).
    #[error("{path}, line {line}: {message}")]
    Parse {
        /// The configuration file.
        path: PathBuf,
        /// 1-based line of the error (0 if unknown).
        line: usize,
        /// The parser's message, without the quoted line.
        message: String,
    },
    /// The configuration could not be serialized (should not happen).
    #[error("serializing the configuration: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// The whole configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `[general]`.
    pub general: General,
    /// `[player]`.
    pub player: PlayerConfig,
    /// `[subtitles]`.
    pub subtitles: SubtitlesConfig,
    /// `[lookup]`.
    pub lookup: LookupConfig,
    /// `[popup]`.
    pub popup: PopupConfig,
    /// `[anki]`.
    pub anki: AnkiConfig,
    /// `[paths]`.
    pub paths: PathsConfig,
    /// `[network]` (SET-007).
    pub network: NetworkConfig,
    /// `[online]` (ADR 0008).
    pub online: OnlineConfig,
    /// `[word_audio]` (AUD-001…AUD-008).
    pub word_audio: WordAudioConfig,
    /// `[shortcuts]`: action → keys, only for the bindings changed by the user
    /// (KEY-001). The defaults live in the UI.
    pub shortcuts: BTreeMap<String, Vec<String>>,
    /// `[sync]`: WebDAV (BAK-004).
    pub sync: SyncConfig,
    /// `[hooker]`: the text of games (HOK-001).
    pub hooker: HookerConfig,
    /// `[books]` (BOK-009).
    pub books: BooksConfig,
    /// `[review]`: Nikomiru's own review of cards (REV-003).
    pub review: ReviewConfig,
    /// What to study each day.
    pub statistics: StatisticsConfig,
    /// `[[servers]]`: the media servers added (SRV-001).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<ServerConfig>,
    /// `[updates]`: the release channel (UPD-001).
    pub updates: UpdatesConfig,
    /// `[speech]`: whisper.cpp's model and the microphone (SUB-062, SHD-001).
    pub speech: SpeechConfig,
    /// `[videos]`: the links kept for later (VID-002).
    #[serde(skip_serializing_if = "VideosConfig::is_empty")]
    pub videos: VideosConfig,
    /// `[languages.<code>]`: the study-language profiles (LNG-001).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub languages: BTreeMap<String, LanguageProfile>,
    /// Sections this version does not know, kept as they are.
    #[serde(flatten)]
    pub other: toml::Table,
}

/// The study languages: those with transform tables (LNG-001).
pub const STUDY_LANGUAGES: &[&str] = &[
    "ar", "de", "el", "en", "eo", "es", "eu", "fr", "ga", "grc", "ja", "ka", "ko", "la", "sga",
    "sq", "tl", "yi",
];

/// `[languages.<code>]`: how a study language is read (LNG-001).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanguageProfile {
    /// The dictionaries used, by id; empty: automatic.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dictionaries: Vec<String>,
    /// `dictionary` (longest match) or `words` (whole words).
    pub segmentation: String,
    /// Readings are drawn over the words.
    pub readings: bool,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for LanguageProfile {
    fn default() -> Self {
        Self {
            dictionaries: Vec::new(),
            segmentation: "dictionary".into(),
            readings: true,
            other: toml::Table::new(),
        }
    }
}

impl LanguageProfile {
    /// Profiles at most.
    pub const MAX_PROFILES: usize = 32;
    /// Dictionaries named by a profile at most.
    pub const MAX_DICTIONARIES: usize = 256;

    fn bounded(mut self) -> Self {
        if !matches!(self.segmentation.as_str(), "dictionary" | "words") {
            self.segmentation = "dictionary".into();
        }
        self.dictionaries
            .retain(|id| !id.is_empty() && id.len() <= 128 && !id.chars().any(char::is_control));
        self.dictionaries.truncate(Self::MAX_DICTIONARIES);
        let mut seen = std::collections::HashSet::new();
        self.dictionaries.retain(|id| seen.insert(id.clone()));
        self
    }
}

impl Config {
    /// The active study language's profile (LNG-001): its own, or the
    /// defaults.
    pub fn language_profile(&self) -> LanguageProfile {
        self.languages
            .get(&self.general.study_language)
            .cloned()
            .unwrap_or_default()
    }
}

/// `[general]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `"system"`, `"en"`, `"it"`, `"ja"`
    pub ui_language: String,
    /// `"light"`, `"dark"` or `"system"` (SET-003).
    pub theme: String,
    /// The accent color, `#rrggbb` (SET-003).
    pub accent: String,
    /// A named palette (THM-001): empty for the default, `oled` or
    /// `high-contrast`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub palette: String,
    /// The interface scale in percent (SET-005), on top of the display's.
    pub ui_scale: u16,
    /// Language being studied (BCP 47), e.g. `"ja"`.
    pub study_language: String,
    /// The library shows its first steps until they are done or hidden
    /// (LIB-013).
    pub first_steps: bool,
    /// The setup assistant opened once by itself (INS-001).
    pub setup_offered: bool,
    /// Keys and passwords live in the system keyring, not in this file
    /// (MET-005).
    pub keyring: bool,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl General {
    /// The interface scales offered, in percent (SET-005).
    pub const SCALES: RangeInclusive<u16> = 75..=200;
    /// The default accent: GNOME's blue (SET-009).
    pub const ACCENT: &str = "#3584e4";
    /// The default accent before 2.10.0: a file that still has it never
    /// chose it, and takes the new one.
    pub const OLD_ACCENT: &str = "#6aa0ff";

    /// The accent as red, green and blue; `None` if it is not `#rrggbb`.
    pub fn accent_rgb(&self) -> Option<[u8; 3]> {
        parse_rgb(&self.accent)
    }
}

/// `#rrggbb` as red, green and blue.
pub fn parse_rgb(text: &str) -> Option<[u8; 3]> {
    match parse_rgba(text)? {
        [r, g, b, 0xff] if text.len() == 7 => Some([r, g, b]),
        _ => None,
    }
}

/// `#rrggbb` or `#rrggbbaa` as red, green, blue and opacity (opaque without
/// `aa`).
pub fn parse_rgba(text: &str) -> Option<[u8; 4]> {
    let hex = text.strip_prefix('#')?;
    if !matches!(hex.len(), 6 | 8) || !hex.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let alpha = if hex.len() == 8 { byte(6)? } else { 0xff };
    Some([byte(0)?, byte(2)?, byte(4)?, alpha])
}

/// `#rrggbbaa`, the text of a colour with its opacity.
pub fn rgba_text([r, g, b, a]: [u8; 4]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}

/// A tab of the settings page whose keys can go back to their defaults
/// together (SET-006).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// Language, theme, accent, scale; the seek step, the next episode and
    /// the picture's fit.
    General,
    /// `[subtitles]`.
    Subtitles,
    /// `[lookup]` and `[popup]`.
    Lookup,
    /// The word audio's playing; its sources stay.
    WordAudio,
    /// `[anki]` but the key of AnkiConnect.
    Anki,
    /// The subtitle services and the proxy; their keys and login stay.
    Services,
    /// `[shortcuts]`.
    Shortcuts,
    /// `[paths]`.
    Advanced,
}

/// `[player]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    /// mpv `hwdec` (PLY-006): `auto-safe`, `auto-copy-safe` or `no`.
    pub hwdec: String,
    /// `"default"` or `"high-quality"` (PLY-006).
    pub quality_profile: String,
    /// Seek step in seconds, 1–30 (PLY-001).
    pub seek_seconds: u8,
    /// Start the next episode at the end (LIB-009).
    pub auto_next: bool,
    /// Raw mpv options, `key=value` per line, applied last (PLY-006, PLY-017).
    pub raw_mpv_options: String,
    /// Last loaded or saved preset, `mpv/<name>.conf` (PLY-016).
    pub mpv_preset: String,
    /// mpv options set from the UI or loaded from a preset (PLY-016, PLY-018).
    pub mpv_options: BTreeMap<String, String>,
    /// The control bar shows the time left rather than the time played
    /// (PLY-020).
    pub time_remaining: bool,
    /// `"contain"`, `"cover"` or `"stretch"` (PLY-021).
    pub fit: String,
    /// Speed between subtitle lines (PLY-022): 0 off, or 2–4×.
    pub gap_speed: u8,
    /// Openings and endings (PLY-025): `"button"` to skip them, `"auto"`, or
    /// `"off"`.
    pub skip_marks: String,
    /// A shader preset (THM-003): empty for none, `anime4k-fast` or
    /// `anime4k-quality`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub shader_preset: String,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

/// Persistent subtitle study filters without source/selection identities (SUB-052).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubtitleStudyPreset {
    /// Source, shortest, longest or shortest-text display order.
    pub order: u8,
    /// Match the whole normalised caption rather than contained search terms.
    pub exact: bool,
    /// Neighbouring cues around exact examples, zero through two.
    pub context: u8,
    /// Unique display name, at most 64 bytes.
    pub name: String,
    /// Search input, at most 4096 bytes.
    pub query: String,
    /// All, new-word or plus-one line choice.
    pub filter: u8,
    /// Optional effective start bound.
    pub from: Option<i64>,
    /// Optional effective end bound.
    pub to: Option<i64>,
    /// Minimum characters per second.
    pub min_speed: Option<u32>,
    /// Maximum characters per second.
    pub max_speed: Option<u32>,
    /// Minimum milliseconds.
    pub min_duration: Option<u64>,
    /// Maximum milliseconds.
    pub max_duration: Option<u64>,
    /// Minimum non-whitespace scalars.
    pub min_text: Option<u32>,
    /// Maximum non-whitespace scalars.
    pub max_text: Option<u32>,
    /// Keep the first repeated caption only.
    pub unique: bool,
    /// Any, single-line or multiline captions.
    pub shape: u8,
}
impl SubtitleStudyPreset {
    /// Reject invalid names, queries and choice indices.
    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name == self.name.trim()
            && self.name.len() <= 64
            && !self.name.chars().any(char::is_control)
            && self.query.len() <= 4096
            && self.order < 4
            && self.context <= 2
            && self.filter < 3
            && self.shape < 3
    }
}

/// `[subtitles]` (SUB-008, SUB-010, SUB-014, SUB-021…023, LKP-051, LKP-052,
/// LKP-061, KNW-002, KNW-004).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubtitlesConfig {
    /// Explicit named subtitle study snapshots, at most sixteen.
    pub study_presets: Vec<SubtitleStudyPreset>,
    /// Languages of the subtitles chosen automatically, in order (SUB-008).
    pub preferred_languages: Vec<String>,
    /// Font size in pixels for a video 1080 px high (SUB-010).
    pub font_size: f64,
    /// The font family, installed on the system; empty: the interface's
    /// (SUB-024).
    pub font: String,
    /// Use the colours, fonts and positions of ASS files (SUB-010).
    pub respect_ass_styles: bool,
    /// `"none"`, `"blur"` or `"hidden"` (SUB-014).
    pub obscure: String,
    /// The same for the secondary subtitle (SUB-017).
    pub secondary_obscure: String,
    /// Where the secondary subtitle goes: `"top"` of the video, or `"bottom"`
    /// above the main one (SUB-017).
    pub secondary_position: String,
    /// Readings over the kanji of the subtitles, from the dictionaries
    /// (LKP-051).
    pub furigana: bool,
    /// Underline the words already made into cards (LKP-061).
    pub mark_mined: bool,
    /// Colour the words by what the learner knows of them, mark the lines
    /// with one new word, and offer the statuses in the popup (KNW-002).
    pub word_colors: bool,
    /// Readings only over the words not known (KNW-004).
    pub furigana_unknown_only: bool,
    /// The Anki decks whose cards say which words are known (KNW-005).
    pub known_decks: Vec<String>,
    /// The field of those cards that holds the word (KNW-005).
    pub known_field: String,
    /// The readings' size, in percent of the text (LKP-052).
    pub furigana_size: u8,
    /// The text's colour, `#rrggbb` (SUB-021).
    pub text_color: String,
    /// Bold text (SUB-021).
    pub bold: bool,
    /// The outline's colour, `#rrggbb[aa]` (SUB-021).
    pub outline_color: String,
    /// The outline's width in pixels of a video 1080 px high, 0 for none
    /// (SUB-021).
    pub outline_width: f64,
    /// The soft shadow's colour, `#rrggbb[aa]` (SUB-021).
    pub shadow_color: String,
    /// The box behind each cue, `#rrggbb[aa]` (SUB-021).
    pub box_color: String,
    /// The distance from the edge, in pixels of a video 1080 px high
    /// (SUB-021).
    pub margin: f64,
    /// `"bottom"` or `"top"`: the edge the main subtitle stacks from
    /// (SUB-021).
    pub position: String,
    /// The pointer over an obscured subtitle reveals it (SUB-022).
    pub reveal_on_hover: bool,
    /// Playback pauses at the end of each line (SUB-026).
    pub auto_pause: bool,
    /// While the words are coloured, how the main subtitle looks on a line
    /// with no new word: `"none"`, `"blur"` or `"hidden"` (KNW-011).
    pub known_lines: String,
    /// While the words are coloured, the pause at the end of each line
    /// stops only after lines with a new word (KNW-012).
    pub auto_pause_new_only: bool,
    /// How many times each line is played again before the pause at its
    /// end (SUB-065).
    pub line_repeats: u8,
    /// The text of a line comes only once it was listened to (SUB-065).
    pub listen_first: bool,
    /// The seconds after which playback goes on by itself from the pause at
    /// a line's end, 0 for never (SUB-065).
    pub line_wait: u8,
    /// The user writes each line heard before seeing it (SUB-067).
    pub dictation: bool,
    /// A line over each word of the subtitles in the colour of its pitch
    /// accent (LKP-062).
    pub pitch_colors: bool,
    /// A PGS or VobSub track chosen by itself is read as text when the
    /// reading model is there (SUB-028, SUB-029).
    pub read_graphic: bool,
    /// The subtitle list's text, in points (SUB-023).
    pub list_text_size: f32,
    /// The subtitle list's width, in points (SUB-023).
    pub list_width: f32,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl SubtitlesConfig {
    /// The readings' sizes offered, in percent (LKP-052).
    pub const FURIGANA_SIZES: RangeInclusive<u8> = 30..=80;
    /// The outline's widths offered (SUB-021).
    pub const OUTLINE_WIDTHS: RangeInclusive<f64> = 0.0..=8.0;
    /// The distances from the edge offered (SUB-021).
    pub const MARGINS: RangeInclusive<f64> = 0.0..=400.0;
    /// The most times a line is played again (SUB-065).
    pub const MAX_LINE_REPEATS: u8 = 5;
    /// The longest wait at a line's end, in seconds (SUB-065).
    pub const MAX_LINE_WAIT: u8 = 10;
    /// The list's text sizes offered (SUB-023).
    pub const LIST_TEXT_SIZES: RangeInclusive<f32> = 12.0..=28.0;
    /// The list's widths offered (SUB-023).
    pub const LIST_WIDTHS: RangeInclusive<f32> = 280.0..=900.0;

    /// The values out of range or not valid back to their defaults.
    fn bounded(self) -> Self {
        let d = Self::default();
        let mut c = self;
        let mut names = std::collections::HashSet::new();
        c.study_presets
            .retain(|p| p.valid() && names.insert(p.name.clone()));
        c.study_presets.truncate(16);

        if !(8.0..=200.0).contains(&c.font_size) {
            c.font_size = d.font_size;
        }
        c.line_repeats = c.line_repeats.min(Self::MAX_LINE_REPEATS);
        c.line_wait = c.line_wait.min(Self::MAX_LINE_WAIT);
        if !Self::FURIGANA_SIZES.contains(&c.furigana_size) {
            c.furigana_size = d.furigana_size;
        }
        if !Self::OUTLINE_WIDTHS.contains(&c.outline_width) {
            c.outline_width = d.outline_width;
        }
        if !Self::MARGINS.contains(&c.margin) {
            c.margin = d.margin;
        }
        if !Self::LIST_TEXT_SIZES.contains(&c.list_text_size) {
            c.list_text_size = d.list_text_size;
        }
        if !Self::LIST_WIDTHS.contains(&c.list_width) {
            c.list_width = d.list_width;
        }
        if parse_rgb(&c.text_color).is_none() {
            c.text_color = d.text_color;
        }
        for (value, default) in [
            (&mut c.outline_color, d.outline_color),
            (&mut c.shadow_color, d.shadow_color),
            (&mut c.box_color, d.box_color),
        ] {
            if parse_rgba(value).is_none() {
                *value = default;
            }
        }
        if !["bottom", "top"].contains(&c.position.as_str()) {
            c.position = d.position;
        }
        // a name, not a path or a pattern of fontconfig
        c.font = c.font.trim().to_string();
        if c.font.chars().any(char::is_control) || c.font.len() > 200 {
            c.font = d.font;
        }
        c
    }
}

impl Default for SubtitlesConfig {
    fn default() -> Self {
        Self {
            study_presets: Vec::new(),
            preferred_languages: vec!["ja".into(), "jpn".into()],
            font_size: 36.0,
            font: String::new(),
            respect_ass_styles: false,
            obscure: "none".into(),
            secondary_obscure: "none".into(),
            secondary_position: "top".into(),
            furigana: false,
            mark_mined: true,
            word_colors: false,
            furigana_unknown_only: false,
            known_decks: Vec::new(),
            known_field: "Expression".into(),
            furigana_size: 50,
            text_color: "#ffffff".into(),
            bold: false,
            outline_color: "#00000099".into(),
            outline_width: 1.5,
            shadow_color: "#00000050".into(),
            box_color: "#00000000".into(),
            margin: 75.0,
            position: "bottom".into(),
            reveal_on_hover: true,
            auto_pause: false,
            known_lines: "none".into(),
            auto_pause_new_only: false,
            line_repeats: 0,
            listen_first: false,
            line_wait: 0,
            dictation: false,
            pitch_colors: false,
            read_graphic: true,
            list_text_size: 16.0,
            list_width: 420.0,
            other: toml::Table::new(),
        }
    }
}

/// A bounded, named vocabulary filter snapshot (KNW-041).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StudyPreset {
    /// Optional occurrence coverage percentage, 1 through 100.
    pub coverage_target: Option<u8>,
    /// Any, distinct nonempty reading, or no distinct reading.
    pub reading_filter: u8,
    /// Inclusive non-whitespace scalar minimum length.
    pub min_length: usize,
    /// Optional inclusive scalar maximum length.
    pub max_length: Option<usize>,
    /// Any script, kanji, kana or Latin presence.
    pub script: u8,
    /// Unique display name.
    pub name: String,
    /// Normalised search input.
    pub query: String,
    /// Keep only new or learning words.
    pub new_only: bool,
    /// Match complete fields.
    pub exact: bool,
    /// Unknown, learning, known or ignored index.
    pub status: Option<u8>,
    /// Any, with or without card index.
    pub card: u8,
    /// Frequency descending, ascending, expression or reading index.
    pub order: u8,
    /// Inclusive minimum occurrence count.
    pub min_count: usize,
    /// Optional inclusive maximum occurrence count.
    pub max_count: Option<usize>,
}

impl StudyPreset {
    /// Reject invalid snapshots instead of silently changing their meaning.
    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name == self.name.trim()
            && self.name.len() <= 64
            && !self.name.chars().any(char::is_control)
            && self.query.len() <= 4096
            && self.status.is_none_or(|s| s < 4)
            && self.coverage_target.is_none_or(|p| (1..=100).contains(&p))
            && self.reading_filter < 3
            && self.script < 4
            && self.card < 3
            && self.order < 4
    }
}

/// Explicit aggregate recall summary; contains no captured words (KNW-062).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecallSummary {
    /// Canonical unique round identity, retained by portable resume files.
    pub id: String,
    /// Bounded display title.
    pub source: String,
    /// Local recording date and time, YYYY-MM-DD HH:MM.
    pub recorded: String,
    /// Number of unique captured words.
    pub cards: usize,
    /// Cards last rated Good.
    pub good: usize,
    /// Total Again votes.
    pub again: usize,
    /// Cards last skipped.
    pub skipped: usize,
    /// Total self-rated attempts.
    pub attempts: usize,
}
impl RecallSummary {
    /// Validate aggregate bounds before accepting a local history item.
    pub fn valid(&self) -> bool {
        let id = self.id.as_bytes();
        let uuid = id.len() == 36
            && id.iter().enumerate().all(|(i, c)| {
                if [8, 13, 18, 23].contains(&i) {
                    *c == b'-'
                } else {
                    c.is_ascii_digit() || (b'a'..=b'f').contains(c)
                }
            });
        let date = self.recorded.as_bytes();
        let date_valid = date.len() == 16
            && date.iter().enumerate().all(|(i, c)| match i {
                4 | 7 => *c == b'-',
                10 => *c == b' ',
                13 => *c == b':',
                _ => c.is_ascii_digit(),
            });
        uuid && date_valid
            && self.source.chars().count() <= 256
            && !self.source.chars().any(char::is_control)
            && (1..=1000).contains(&self.cards)
            && self.good <= self.cards
            && self.skipped <= self.cards - self.good
            && self.attempts <= self.cards * 3
            && self.again <= self.attempts
            && self.good <= self.attempts
    }
}

/// `[lookup]` (LKP-035, POP-003).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LookupConfig {
    /// Optional pause-transition lookup: `off`, `unknown` or independent `kanji` (GDL-001).
    pub pause_lookup: String,
    /// Latest one hundred explicitly recorded recall summaries.
    pub recall_history: Vec<RecallSummary>,
    /// Explicit named study filters, at most sixteen.
    pub study_presets: Vec<StudyPreset>,
    /// Headword groups in a popup (LKP-035), 1–50.
    pub max_results: usize,
    /// Look words up on hover without holding Shift (POP-003).
    pub hover_without_modifier: bool,
    /// Close a popup opened on hover, and resume, when the pointer leaves
    /// the subtitles and the popup (POP-003).
    pub resume_on_leave: bool,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for LookupConfig {
    fn default() -> Self {
        Self {
            pause_lookup: "off".into(),
            max_results: 10,
            recall_history: Vec::new(),
            study_presets: Vec::new(),
            hover_without_modifier: false,
            resume_on_leave: true,
            other: toml::Table::new(),
        }
    }
}

/// `[popup]` (POP-006): the largest dictionary popup, in points. A popup is
/// this wide and as tall as its content up to this height; the window can make
/// it smaller.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PopupConfig {
    /// Width, within [`PopupConfig::WIDTHS`].
    pub max_width: f64,
    /// Height, within [`PopupConfig::HEIGHTS`].
    pub max_height: f64,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl PopupConfig {
    /// The widths a popup can have: narrower, a glossary line holds a few
    /// words; no screen is wider.
    pub const WIDTHS: RangeInclusive<f64> = 240.0..=4096.0;
    /// The heights a popup can have: lower, it shows less than a headword
    /// and its first line.
    pub const HEIGHTS: RangeInclusive<f64> = 120.0..=4096.0;

    /// A size brought within [`Self::WIDTHS`] and [`Self::HEIGHTS`]; a
    /// value that is not a number takes the default.
    pub fn bounded(width: f64, height: f64) -> (f64, f64) {
        let defaults = Self::default();
        let fit = |value: f64, range: &RangeInclusive<f64>, default: f64| {
            if value.is_finite() {
                value.clamp(*range.start(), *range.end())
            } else {
                default
            }
        };
        (
            fit(width, &Self::WIDTHS, defaults.max_width),
            fit(height, &Self::HEIGHTS, defaults.max_height),
        )
    }
}

impl Default for PopupConfig {
    fn default() -> Self {
        Self {
            max_width: 560.0,
            max_height: 500.0,
            other: toml::Table::new(),
        }
    }
}

/// `[anki]` (SPECIFICATION §9, ANK-001…ANK-036).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnkiConfig {
    /// Where cards go: `"anki"`; `"anki-later"`, kept on this computer and
    /// sent to Anki when the user asks (ANK-044); or `"nikomiru"`, Nikomiru's
    /// own review (REV-001).
    pub destination: String,
    /// AnkiConnect's address (ANK-001).
    pub url: String,
    /// AnkiConnect's API key; empty: none. Never logged (PRV-002).
    pub api_key: String,
    /// The deck cards go to.
    pub deck: String,
    /// The note type of the cards.
    pub note_type: String,
    /// `"deck"` or `"collection"` (ANK-030).
    pub duplicate_scope: String,
    /// Audio before the cue, 0–1000 ms (ANK-032).
    pub audio_pad_head_ms: u32,
    /// Audio after the cue, 0–1000 ms (ANK-032).
    pub audio_pad_tail_ms: u32,
    /// `"aac-m4a"`, `"opus-ogg"` or `"mp3"` (ANK-033).
    pub audio_format: String,
    /// 0 = mono 64k, 1 = stereo 128k, 2 = stereo 192k (ANK-033).
    pub audio_quality_level: u8,
    /// `"jpeg"` or `"webp"` (ANK-034); `"webp-animated"` or
    /// `"avif-animated"`: the sentence as an animated picture (ANK-042);
    /// `"webm"`: as a video with its sound (ANK-043).
    pub image_format: String,
    /// 0–3: long side 720, 1000, 2000 px or the original (ANK-034).
    pub image_quality_level: u8,
    /// The user's tags (ANK-027).
    pub tags: Vec<String>,
    /// Note type → field → template (ANK-020). A Lapis-like note type without
    /// a mapping gets the defaults of ANK-012.
    pub field_mapping: BTreeMap<String, BTreeMap<String, String>>,
    /// Named credential-free mining snapshots (MCP-001).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<crate::mining_profiles::MiningProfile>,
    /// Last explicitly applied profile; edited values may differ from its snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_profile: Option<String>,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl AnkiConfig {
    /// Cards go to Nikomiru's own review, not to Anki (REV-001).
    pub fn to_review(&self) -> bool {
        self.destination == "nikomiru"
    }

    /// New cards are kept for later instead of sent to Anki (ANK-044).
    pub fn later(&self) -> bool {
        self.destination == "anki-later"
    }

    /// The audio pads' upper limit (ANK-032).
    pub const MAX_PAD_MS: u32 = 1000;

    fn bounded(mut self) -> Self {
        let defaults = Self::default();
        let mut names = std::collections::HashSet::new();
        self.profiles
            .retain(|p| p.valid() && names.insert(p.name.clone()));
        self.profiles.truncate(16);
        if self
            .active_profile
            .as_ref()
            .is_some_and(|n| !self.profiles.iter().any(|p| &p.name == n))
        {
            self.active_profile = None;
        }
        self.audio_pad_head_ms = self.audio_pad_head_ms.min(Self::MAX_PAD_MS);
        self.audio_pad_tail_ms = self.audio_pad_tail_ms.min(Self::MAX_PAD_MS);
        self.audio_quality_level = self.audio_quality_level.min(2);
        self.image_quality_level = self.image_quality_level.min(3);
        if !matches!(
            self.destination.as_str(),
            "anki" | "anki-later" | "nikomiru"
        ) {
            self.destination = defaults.destination.clone();
        }
        if !matches!(self.duplicate_scope.as_str(), "deck" | "collection") {
            self.duplicate_scope = defaults.duplicate_scope;
        }
        if !matches!(self.audio_format.as_str(), "aac-m4a" | "opus-ogg" | "mp3") {
            self.audio_format = defaults.audio_format;
        }
        if !matches!(
            self.image_format.as_str(),
            "jpeg" | "webp" | "webp-animated" | "avif-animated" | "webm"
        ) {
            self.image_format = defaults.image_format;
        }
        self
    }
}

/// `[network]` (SET-007).
#[derive(Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NetworkConfig {
    /// The proxy of the online services (`http://host:port`, `socks5://…`);
    /// empty: none. The environment's proxy variables are never used.
    pub proxy: String,
    /// This installation's id for media servers (SRV-002, SRV-003): made when
    /// the first one is added.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub device_id: String,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

/// `[books]`: how books are read.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BooksConfig {
    /// Vertical writing, or horizontal; absent: as each book says (BOK-009).
    pub vertical: Option<bool>,
    /// Manga show two pages side by side (MNG-002).
    pub double_pages: bool,
    /// Horizontal reading mode: `scroll` (also when empty), `pages` or
    /// `sentence` (RDR-004).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mode: String,
    /// The size of a book's text, as a share of the usual one, set with
    /// Ctrl and the wheel (RDR-005); absent: 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_zoom: Option<f32>,
    /// A manga's text read or imported is written over its balloons
    /// (MNG-012); absent: yes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manga_text: Option<bool>,
    /// How many manga pages are read ahead after those shown (MNG-013);
    /// absent: [`BooksConfig::OCR_AHEAD_DEFAULT`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_ahead: Option<u32>,
    /// The memory the text of the pages read may take, in MiB (MNG-013);
    /// absent: [`BooksConfig::OCR_MEMORY_DEFAULT`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ocr_memory_mb: Option<u32>,
    /// Where a manga's dictionary opens once moved: its top left corner as
    /// shares of the window (MNG-014); absent: next to the word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manga_popup: Option<[f32; 2]>,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl BooksConfig {
    /// The pages read ahead, at least and at most (MNG-013).
    pub const OCR_AHEAD: std::ops::RangeInclusive<u32> = 1..=200;
    /// The pages read ahead when not set.
    pub const OCR_AHEAD_DEFAULT: u32 = 3;
    /// The memory for the pages read, in MiB, at least and at most.
    pub const OCR_MEMORY: std::ops::RangeInclusive<u32> = 1..=1024;
    /// The memory for the pages read when not set.
    pub const OCR_MEMORY_DEFAULT: u32 = 32;

    /// How many pages are read ahead after those shown.
    pub fn ocr_ahead(&self) -> u32 {
        self.ocr_ahead
            .unwrap_or(Self::OCR_AHEAD_DEFAULT)
            .clamp(*Self::OCR_AHEAD.start(), *Self::OCR_AHEAD.end())
    }

    /// The memory the pages read may take, in bytes.
    pub fn ocr_memory_bytes(&self) -> usize {
        let mib = self
            .ocr_memory_mb
            .unwrap_or(Self::OCR_MEMORY_DEFAULT)
            .clamp(*Self::OCR_MEMORY.start(), *Self::OCR_MEMORY.end());
        (mib as usize) << 20
    }
}

/// `[statistics]`: what to study each day (STA-006).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StatisticsConfig {
    /// Minutes a day, 0 for no goal.
    pub goal_minutes: u32,
    /// Characters a day, 0 for no goal.
    pub goal_characters: u32,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl StatisticsConfig {
    /// The most minutes of a day's goal.
    pub const MAX_MINUTES: u32 = 1_440;
    /// The most characters of a day's goal.
    pub const MAX_CHARACTERS: u32 = 1_000_000;

    fn bounded(mut self) -> Self {
        self.goal_minutes = self.goal_minutes.min(Self::MAX_MINUTES);
        self.goal_characters = self.goal_characters.min(Self::MAX_CHARACTERS);
        self
    }
}

/// `[review]`: the schedule of Nikomiru's own review (REV-003).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReviewConfig {
    /// The share of cards to remember when they come back, 0.70–0.97.
    pub retention: f64,
    /// New cards a day, 0–9999.
    pub new_per_day: u32,
    /// The longest interval, 1–36500 days.
    pub max_interval_days: u32,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for ReviewConfig {
    fn default() -> Self {
        Self {
            retention: 0.9,
            new_per_day: 20,
            max_interval_days: 36_500,
            other: toml::Table::new(),
        }
    }
}

impl ReviewConfig {
    /// The retentions allowed.
    pub const RETENTION: std::ops::RangeInclusive<f64> = 0.7..=0.97;

    fn bounded(mut self) -> Self {
        if !Self::RETENTION.contains(&self.retention) {
            self.retention = Self::default().retention;
        }
        self.new_per_day = self.new_per_day.min(9999);
        self.max_interval_days = self.max_interval_days.clamp(1, 36_500);
        self
    }
}

/// `[hooker]`: where the text of games comes from (HOK-001, HOK-003).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HookerConfig {
    /// The hooker's WebSocket, on this computer.
    pub url: String,
    /// Watch the clipboard too.
    pub clipboard: bool,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for HookerConfig {
    fn default() -> Self {
        Self {
            url: "ws://127.0.0.1:6677".into(),
            clipboard: false,
            other: toml::Table::new(),
        }
    }
}

/// `[updates]` (UPD-001): Nikomiru looks for updates only when asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatesConfig {
    /// `stable` or `beta`.
    pub channel: String,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for UpdatesConfig {
    fn default() -> Self {
        Self {
            channel: "stable".into(),
            other: toml::Table::new(),
        }
    }
}

/// A video link kept for later (VID-002).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLink {
    /// The page's address.
    pub url: String,
    /// A name the user gave it; empty: the address.
    pub title: String,
    /// When it was kept (Unix ms).
    pub added_at: i64,
}

/// `[videos]` (VID-002).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideosConfig {
    /// The links kept, the last kept first; at most [`VideosConfig::MAX_LINKS`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<SavedLink>,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl VideosConfig {
    /// The most links kept.
    pub const MAX_LINKS: usize = 500;

    fn is_empty(&self) -> bool {
        self.links.is_empty() && self.other.is_empty()
    }

    /// Keeps `url` first, with `title`: once, the same address moving up.
    pub fn keep(&mut self, url: &str, title: &str, now: i64) {
        let url = url.trim();
        if url.is_empty() {
            return;
        }
        let title = match title.trim() {
            "" => self
                .links
                .iter()
                .find(|l| l.url == url)
                .map(|l| l.title.clone())
                .unwrap_or_default(),
            t => t.to_string(),
        };
        self.links.retain(|l| l.url != url);
        self.links.insert(
            0,
            SavedLink {
                url: url.into(),
                title,
                added_at: now,
            },
        );
        self.links.truncate(Self::MAX_LINKS);
    }
}

/// `[speech]` (SUB-062, SHD-001): reading speech on this computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpeechConfig {
    /// A ggml model for whisper.cpp; empty: the one the setup assistant
    /// installed (INS-008).
    pub model: String,
    /// The spoken language (`ja`), or `auto`.
    pub language: String,
    /// Threads; 0: half the processor's cores.
    pub threads: u32,
    /// The microphone, as ffmpeg's `<input format>:<device>`
    /// (`pulse:default`); empty: the system's usual one.
    pub microphone: String,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for SpeechConfig {
    fn default() -> Self {
        Self {
            model: String::new(),
            language: "ja".into(),
            threads: 0,
            microphone: String::new(),
            other: toml::Table::new(),
        }
    }
}

/// How often a backup is made by itself (BAK-011).
pub const BACKUP_EVERY: [&str; 3] = ["off", "daily", "weekly"];
/// How many backups made by themselves are kept (BAK-011).
pub const BACKUPS_KEPT: std::ops::RangeInclusive<u32> = 1..=30;

/// `[sync]`: the WebDAV folder (BAK-004), its passphrase (BAK-012), and the
/// backups made by themselves (BAK-011).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncConfig {
    /// The folder's address; empty: no sync.
    pub url: String,
    /// The user.
    pub user: String,
    /// The password (MET-005).
    pub password: String,
    /// Plain HTTP allowed outside the user's own networks (SRV-005).
    pub allow_unencrypted: bool,
    /// Sync at start and close (BAK-009).
    pub automatic: bool,
    /// The passphrase the files on the server are encrypted with; empty:
    /// not encrypted (BAK-012, MET-005).
    pub passphrase: String,
    /// A backup made by itself: `off`, `daily` or `weekly` (BAK-011).
    pub backup_every: String,
    /// How many of those are kept (BAK-011).
    pub backups_kept: u32,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            url: String::new(),
            user: String::new(),
            password: String::new(),
            allow_unencrypted: false,
            automatic: false,
            passphrase: String::new(),
            backup_every: "weekly".into(),
            backups_kept: 4,
            other: toml::Table::new(),
        }
    }
}

impl SyncConfig {
    /// The days between backups made by themselves; `None`: off, or a
    /// value this version does not know (BAK-011).
    pub fn backup_days(&self) -> Option<i64> {
        match self.backup_every.as_str() {
            "daily" => Some(1),
            "weekly" => Some(7),
            _ => None,
        }
    }

    /// How many to keep, within [`BACKUPS_KEPT`].
    pub fn backups_kept(&self) -> usize {
        self.backups_kept
            .clamp(*BACKUPS_KEPT.start(), *BACKUPS_KEPT.end()) as usize
    }
}

impl std::fmt::Debug for SyncConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // never the password (MET-005, PRV-002)
        f.debug_struct("SyncConfig")
            .field("url", &without_userinfo(&self.url))
            .field("user", &self.user)
            .field("automatic", &self.automatic)
            .finish_non_exhaustive()
    }
}

/// A media server (SRV-001).
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// Random, for the uids of its videos (SRV-007).
    pub id: String,
    /// `jellyfin` or `plex`.
    pub kind: String,
    /// The name shown.
    pub name: String,
    /// Its address; for Plex, the ones the account gave, the one to try first
    /// in front.
    pub url: String,
    /// The other addresses of a Plex server.
    pub other_urls: Vec<String>,
    /// Its token (MET-005).
    pub token: String,
    /// The user's id on Jellyfin.
    pub user_id: String,
    /// The libraries shown; empty: all (SRV-006).
    pub libraries: Vec<String>,
    /// Plain HTTP allowed outside the user's own networks (SRV-005).
    pub allow_unencrypted: bool,
}

impl std::fmt::Debug for ServerConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // never the token (SRV-004)
        f.debug_struct("ServerConfig")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("url", &without_userinfo(&self.url))
            .field("libraries", &self.libraries)
            .field("allow_unencrypted", &self.allow_unencrypted)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for NetworkConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkConfig")
            .field("proxy", &without_userinfo(&self.proxy))
            .finish_non_exhaustive()
    }
}

/// Jimaku's address (MET-003).
pub const JIMAKU_URL: &str = "https://jimaku.cc/api";

/// OpenSubtitles' address (MET-004).
pub const OPENSUBTITLES_URL: &str = "https://api.opensubtitles.com/api/v1";

/// AniList's address (MET-001).
pub const ANILIST_URL: &str = "https://graphql.anilist.co";

/// Jikan's address (MET-002).
pub const JIKAN_URL: &str = "https://api.jikan.moe/v4";

/// AniSkip's address (PLY-025).
pub const ANISKIP_URL: &str = "https://api.aniskip.com/v2";

/// The real plex.tv (SRV-003).
pub const PLEX_TV_URL: &str = "https://plex.tv/";

fn is_plex_tv_url(url: &str) -> bool {
    url == PLEX_TV_URL
}

fn is_anilist_url(url: &str) -> bool {
    url == ANILIST_URL
}

fn is_aniskip_url(url: &str) -> bool {
    url == ANISKIP_URL
}

fn is_jikan_url(url: &str) -> bool {
    url == JIKAN_URL
}

fn is_jimaku_url(url: &str) -> bool {
    url == JIMAKU_URL
}

fn is_opensubtitles_url(url: &str) -> bool {
    url == OPENSUBTITLES_URL
}

/// `[word_audio]` (AUD-001…AUD-008).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WordAudioConfig {
    /// Play the first entry's audio when a popup opens (AUD-006).
    pub autoplay: bool,
    /// The volume of the word audio, 0–100 (AUD-005).
    pub volume: u8,
    /// The sources, in the order they are asked (AUD-001); none by default:
    /// no third-party address is built in (AUD-007).
    pub sources: Vec<AudioSourceConfig>,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for WordAudioConfig {
    fn default() -> Self {
        Self {
            autoplay: true,
            volume: 100,
            sources: Vec::new(),
            other: toml::Table::new(),
        }
    }
}

/// A word audio source: a URL template (AUD-002), or the path of a
/// database of the Local Audio Server (AUD-003).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioSourceConfig {
    /// Its name, shown in the menu.
    pub name: String,
    /// The address, with `{term}` and `{reading}`; or the database's path
    /// (`/…` or `file://…`).
    pub url: String,
    /// Asked, or not.
    #[serde(default = "yes")]
    pub enabled: bool,
    /// For a database, its sub-sources in the order preferred (AUD-003);
    /// empty: `nhk16`, `forvo`, `jpod`, then the others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub priority: Vec<String>,
}

impl AudioSourceConfig {
    /// The database's path, when the source is one (AUD-003).
    pub fn database(&self) -> Option<&str> {
        let url = self.url.trim();
        url.strip_prefix("file://")
            .or_else(|| url.starts_with('/').then_some(url))
    }
}

fn yes() -> bool {
    true
}

/// `[online]` (ADR 0008, MET-005).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnlineConfig {
    /// The subtitle services used, in the order preferred (MET-011):
    /// `jimaku`, `opensubtitles`; one left out is not used.
    pub providers: Vec<String>,
    /// Search and load subtitles when a video has none in the preferred
    /// language (MET-007).
    pub auto_subtitles: bool,
    /// Ask AniSkip for the openings and endings of the episode opened
    /// (PLY-025).
    pub aniskip: bool,
    /// Jimaku's API key.
    pub jimaku_api_key: String,
    /// OpenSubtitles' consumer API key.
    pub opensubtitles_api_key: String,
    /// OpenSubtitles user name, for the download quota.
    pub opensubtitles_username: String,
    /// OpenSubtitles password.
    pub opensubtitles_password: String,
    /// Jimaku's address, another one for the tests.
    #[serde(skip_serializing_if = "is_jimaku_url")]
    pub jimaku_url: String,
    /// OpenSubtitles' address, another one for the tests.
    #[serde(skip_serializing_if = "is_opensubtitles_url")]
    pub opensubtitles_url: String,
    /// Where the metadata of a series come from (MET-001, MET-002):
    /// `anilist` or `jikan`.
    pub metadata: String,
    /// AniList's address, another one for the tests.
    #[serde(skip_serializing_if = "is_anilist_url")]
    pub anilist_url: String,
    /// Jikan's address, another one for the tests.
    #[serde(skip_serializing_if = "is_jikan_url")]
    pub jikan_url: String,
    /// AniSkip's address, another one for the tests.
    #[serde(skip_serializing_if = "is_aniskip_url")]
    pub aniskip_url: String,
    /// Another plex.tv, for the tests (SRV-003).
    #[serde(skip_serializing_if = "is_plex_tv_url")]
    pub plex_tv_url: String,
    /// AniDB user name, for identifying files (MET-006).
    pub anidb_user: String,
    /// AniDB password.
    pub anidb_password: String,
    /// A client the user registered at AniDB, instead of Nikomiru's own;
    /// empty: Nikomiru's.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub anidb_client: String,
    /// That client's version.
    #[serde(skip_serializing_if = "is_zero")]
    pub anidb_client_version: u32,
    /// AniDB's UDP API (`host:port`), another one for the tests.
    #[serde(skip_serializing_if = "is_anidb_address")]
    pub anidb_address: String,
    /// The user's DeepL API key, for translating a line (TRN-001).
    pub deepl_key: String,
    /// Another DeepL address, for the tests; empty: the key's own (Free or Pro).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub deepl_address: String,
    /// The user's Anthropic API key, for explaining a line (AIX-001).
    pub claude_key: String,
    /// The Claude model; empty: Nikomiru's choice.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub claude_model: String,
    /// Another Anthropic API address, for the tests; empty: Anthropic's.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub claude_address: String,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for OnlineConfig {
    fn default() -> Self {
        Self {
            providers: vec!["jimaku".into(), "opensubtitles".into()],
            auto_subtitles: false,
            aniskip: false,
            jimaku_api_key: String::new(),
            opensubtitles_api_key: String::new(),
            opensubtitles_username: String::new(),
            opensubtitles_password: String::new(),
            jimaku_url: JIMAKU_URL.into(),
            opensubtitles_url: OPENSUBTITLES_URL.into(),
            metadata: "anilist".into(),
            anilist_url: ANILIST_URL.into(),
            jikan_url: JIKAN_URL.into(),
            aniskip_url: ANISKIP_URL.into(),
            plex_tv_url: PLEX_TV_URL.into(),
            anidb_user: String::new(),
            anidb_password: String::new(),
            anidb_client: String::new(),
            anidb_client_version: 0,
            anidb_address: ANIDB_ADDRESS.into(),
            deepl_key: String::new(),
            deepl_address: String::new(),
            claude_key: String::new(),
            claude_model: String::new(),
            claude_address: String::new(),
            other: toml::Table::new(),
        }
    }
}

/// AniDB's UDP API (MET-006).
pub const ANIDB_ADDRESS: &str = "api.anidb.net:9000";

fn is_anidb_address(address: &str) -> bool {
    address == ANIDB_ADDRESS
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl std::fmt::Debug for OnlineConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // never a key or the password (MET-005, PRV-002)
        let set = |s: &str| if s.is_empty() { "" } else { "…" };
        f.debug_struct("OnlineConfig")
            .field("providers", &self.providers)
            .field("auto_subtitles", &self.auto_subtitles)
            .field("aniskip", &self.aniskip)
            .field("jimaku_api_key", &set(&self.jimaku_api_key))
            .field("opensubtitles_api_key", &set(&self.opensubtitles_api_key))
            .field("opensubtitles_username", &self.opensubtitles_username)
            .field("opensubtitles_password", &set(&self.opensubtitles_password))
            .field("metadata", &self.metadata)
            .field("anidb_user", &self.anidb_user)
            .field("anidb_password", &set(&self.anidb_password))
            .field("deepl_key", &set(&self.deepl_key))
            .field("claude_key", &set(&self.claude_key))
            .field("claude_model", &self.claude_model)
            .finish_non_exhaustive()
    }
}

/// `url` without the user name and password it may hold, for messages and
/// logs (PRV-002): all before its last `@` after the scheme goes, whether it
/// parses or not.
pub fn without_userinfo(url: &str) -> String {
    let authority = url.find("://").map_or(0, |i| i + 3);
    match url[authority..].rfind('@') {
        Some(at) => format!("{}{}", &url[..authority], &url[authority + at + 1..]),
        None => url.to_string(),
    }
}

impl std::fmt::Debug for AnkiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // never the API key or a password in the address (PRV-002)
        f.debug_struct("AnkiConfig")
            .field("url", &without_userinfo(&self.url))
            .field("api_key", &if self.api_key.is_empty() { "" } else { "…" })
            .field("deck", &self.deck)
            .field("note_type", &self.note_type)
            .field("duplicate_scope", &self.duplicate_scope)
            .finish_non_exhaustive()
    }
}

impl Default for AnkiConfig {
    fn default() -> Self {
        Self {
            destination: "anki".into(),
            // Android has no AnkiConnect: AnkiDroid's collection, answered in
            // the app (ANK-055)
            url: if cfg!(target_os = "android") {
                "ankidroid://".into()
            } else {
                "http://127.0.0.1:8765".into()
            },
            api_key: String::new(),
            deck: "Lapis".into(),
            note_type: "Lapis".into(),
            duplicate_scope: "deck".into(),
            audio_pad_head_ms: 120,
            audio_pad_tail_ms: 200,
            audio_format: "aac-m4a".into(),
            audio_quality_level: 0,
            image_format: "jpeg".into(),
            image_quality_level: 1,
            tags: Vec::new(),
            field_mapping: BTreeMap::new(),
            profiles: Vec::new(),
            active_profile: None,
            other: toml::Table::new(),
        }
    }
}

/// `[paths]`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathsConfig {
    /// Optional Poppler pdftotext executable/directory; empty uses NIKOMIRU_PDFTOTEXT, then PATH.
    pub pdftotext: String,
    /// The yt-dlp executable, or its folder; empty selects NIKOMIRU_YT_DLP,
    /// then PATH. Looked up only for an explicit web-video open (PLY-023).
    pub yt_dlp: String,
    /// Optional Deno executable/folder for yt-dlp bundled JavaScript challenges.
    pub deno: String,
    /// whisper.cpp's `whisper-cli`, or its folder; empty: the one the setup
    /// assistant installed, then `PATH` (SUB-062).
    pub whisper: String,
    /// The ffmpeg executable, or its folder; empty = `NIKOMIRU_FFMPEG`, then
    /// `PATH` (EXT-001). ffprobe is looked for next to it.
    pub ffmpeg: String,
    /// Keys this version does not know.
    #[serde(flatten)]
    pub other: toml::Table,
}

impl Default for General {
    fn default() -> Self {
        Self {
            ui_language: "system".into(),
            theme: "system".into(),
            accent: Self::ACCENT.into(),
            palette: String::new(),
            ui_scale: 100,
            first_steps: true,
            setup_offered: false,
            keyring: false,
            study_language: "ja".into(),
            other: toml::Table::new(),
        }
    }
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            hwdec: "auto-safe".into(),
            quality_profile: "default".into(),
            seek_seconds: 3,
            auto_next: true,
            raw_mpv_options: String::new(),
            mpv_preset: String::new(),
            mpv_options: BTreeMap::new(),
            time_remaining: false,
            fit: "contain".into(),
            gap_speed: 0,
            skip_marks: "button".into(),
            shader_preset: String::new(),
            other: toml::Table::new(),
        }
    }
}

impl PlayerConfig {
    /// The picture's fits (PLY-021).
    pub const FITS: [&str; 3] = ["contain", "cover", "stretch"];
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: General::default(),
            player: PlayerConfig::default(),
            subtitles: SubtitlesConfig::default(),
            lookup: LookupConfig::default(),
            popup: PopupConfig::default(),
            anki: AnkiConfig::default(),
            paths: PathsConfig::default(),
            network: NetworkConfig::default(),
            online: OnlineConfig::default(),
            word_audio: WordAudioConfig::default(),
            shortcuts: BTreeMap::new(),
            sync: SyncConfig::default(),
            hooker: HookerConfig::default(),
            books: BooksConfig::default(),
            review: ReviewConfig::default(),
            statistics: StatisticsConfig::default(),
            servers: Vec::new(),
            languages: BTreeMap::new(),
            updates: UpdatesConfig::default(),
            speech: SpeechConfig::default(),
            videos: VideosConfig::default(),
            other: toml::Table::new(),
        }
    }
}

impl Config {
    /// Parses a configuration and brings out-of-range values back into range;
    /// a value of the wrong kind is an error.
    pub fn from_toml(text: &str) -> Result<Self, toml::de::Error> {
        Ok(toml::from_str::<Config>(text)?.bounded())
    }

    /// Parses a configuration; a value of the wrong kind takes its default
    /// and its dotted name is returned (SET-001). Only a file that is not
    /// TOML is an error.
    pub fn parse(text: &str) -> Result<(Self, Vec<String>), toml::de::Error> {
        let mut table: toml::Table = toml::from_str(text)?;
        let mut invalid = Vec::new();
        let fits = |section: &str, value: toml::Value| {
            let mut t = toml::Table::new();
            t.insert(section.to_string(), value);
            Config::deserialize(t).is_ok()
        };
        let sections: Vec<String> = table.keys().cloned().collect();
        for section in sections {
            let Some(value) = table.get_mut(&section) else {
                continue;
            };
            if fits(&section, value.clone()) {
                continue;
            }
            // a section of known keys: only the keys that do not fit go
            if let toml::Value::Table(keys) = value {
                let names: Vec<String> = keys.keys().cloned().collect();
                for name in names {
                    let mut one = toml::Table::new();
                    if let Some(v) = keys.get(&name) {
                        one.insert(name.clone(), v.clone());
                    }
                    if !fits(&section, toml::Value::Table(one)) {
                        keys.remove(&name);
                        invalid.push(format!("{section}.{name}"));
                    }
                }
                if fits(&section, value.clone()) {
                    continue;
                }
            }
            table.remove(&section);
            invalid.push(section);
        }
        let config = Config::deserialize(table)?.bounded();
        Ok((config, invalid))
    }

    /// Out-of-range values brought back into range.
    fn bounded(self) -> Self {
        let mut c = self;
        c.general.ui_scale = c
            .general
            .ui_scale
            .clamp(*General::SCALES.start(), *General::SCALES.end());
        if c.general.accent_rgb().is_none()
            || c.general.accent.eq_ignore_ascii_case(General::OLD_ACCENT)
        {
            c.general.accent = General::ACCENT.into();
        }
        c.player.seek_seconds = c.player.seek_seconds.clamp(1, 30);
        // ANK-055: Android has no Anki desktop; the desktop's address, which
        // 2.180.0 saved there, is AnkiDroid's collection (an AnkiConnect
        // app on the phone answers on `localhost` as well)
        if cfg!(target_os = "android") && c.anki.url == "http://127.0.0.1:8765" {
            c.anki.url = "ankidroid://".into();
        }
        // UPD-001
        if !matches!(c.updates.channel.as_str(), "stable" | "beta") {
            c.updates.channel = "stable".into();
        }
        // THM-001, THM-003
        if !matches!(c.general.palette.as_str(), "" | "oled" | "high-contrast") {
            c.general.palette = String::new();
        }
        if !matches!(
            c.player.shader_preset.as_str(),
            "" | "anime4k-fast" | "anime4k-quality"
        ) {
            c.player.shader_preset = String::new();
        }
        // LNG-001
        if !STUDY_LANGUAGES.contains(&c.general.study_language.as_str()) {
            c.general.study_language = "ja".into();
        }
        c.languages = std::mem::take(&mut c.languages)
            .into_iter()
            .filter(|(code, _)| STUDY_LANGUAGES.contains(&code.as_str()))
            .take(LanguageProfile::MAX_PROFILES)
            .map(|(code, p)| (code, p.bounded()))
            .collect();
        if !(2..=4).contains(&c.player.gap_speed) {
            c.player.gap_speed = 0;
        }
        if !matches!(c.player.skip_marks.as_str(), "off" | "button" | "auto") {
            c.player.skip_marks = "button".into();
        }
        c.lookup.max_results = c.lookup.max_results.clamp(1, 50);
        if !matches!(c.lookup.pause_lookup.as_str(), "off" | "unknown" | "kanji") {
            c.lookup.pause_lookup = "off".into();
        }
        if !matches!(c.books.mode.as_str(), "" | "scroll" | "pages" | "sentence") {
            c.books.mode = String::new();
        }
        let mut names = std::collections::HashSet::new();
        c.lookup
            .study_presets
            .retain(|p| p.valid() && names.insert(p.name.clone()));
        c.lookup.study_presets.truncate(16);
        let mut ids = std::collections::HashSet::new();
        c.lookup.recall_history.reverse();
        c.lookup
            .recall_history
            .retain(|p| p.valid() && ids.insert(p.id.clone()));
        c.lookup.recall_history.truncate(100);
        c.lookup.recall_history.reverse();
        c.subtitles = c.subtitles.bounded();
        if !PlayerConfig::FITS.contains(&c.player.fit.as_str()) {
            c.player.fit = PlayerConfig::default().fit;
        }
        (c.popup.max_width, c.popup.max_height) =
            PopupConfig::bounded(c.popup.max_width, c.popup.max_height);
        c.anki = c.anki.bounded();
        c.review = c.review.bounded();
        c.statistics = c.statistics.bounded();
        c
    }

    /// Reads `path`, with the dotted names of the values that took their
    /// default ([`Self::parse`]); a missing file gives the defaults.
    pub fn load(path: &Path) -> Result<(Self, Vec<String>), ConfigError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).map_err(|e| ConfigError::Parse {
                path: path.to_path_buf(),
                line: e.span().map_or(0, |s| {
                    text[..s.start.min(text.len())].lines().count().max(1)
                }),
                message: mask_quoted(e.message().trim()),
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((Self::default(), Vec::new())),
            Err(source) => Err(ConfigError::Read {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Writes `path` atomically with permissions 0600. What is there already
    /// keeps its comments and layout: only the values that changed are
    /// written over, the keys gone are removed, the new ones added.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        let fresh = toml::to_string_pretty(self)?;
        let old = std::fs::read_to_string(path).ok();
        let text = match old.as_deref().map(str::parse::<toml_edit::DocumentMut>) {
            Some(Ok(mut doc)) => match fresh.parse::<toml_edit::DocumentMut>() {
                Ok(new) => {
                    merge(doc.as_table_mut(), new.as_table());
                    doc.to_string()
                }
                Err(_) => fresh,
            },
            // nothing there, or not TOML: the settings as they are
            _ => fresh,
        };
        crate::fs::write_atomic(path, text.as_bytes(), 0o600).map_err(|source| ConfigError::Write {
            path: path.to_path_buf(),
            source,
        })
    }

    /// These settings with the TOML `text` laid over them, table by table:
    /// a key `text` has takes its value, the others stay.
    pub fn laid_over(&self, text: &str) -> Result<Self, String> {
        fn lay(base: &mut toml::Table, top: toml::Table) {
            for (key, value) in top {
                match (base.get_mut(&key), value) {
                    (Some(toml::Value::Table(b)), toml::Value::Table(t)) => lay(b, t),
                    (_, value) => {
                        base.insert(key, value);
                    }
                }
            }
        }
        let mut base = toml::Table::try_from(self).map_err(|e| e.to_string())?;
        let top: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        lay(&mut base, top);
        let text = toml::to_string(&base).map_err(|e| e.to_string())?;
        Self::from_toml(&text).map_err(|e| e.to_string())
    }

    /// Takes the keys of `section` from `from`, the others staying: what a
    /// tab of the settings saves.
    pub fn copy_section(&mut self, section: Section, from: &Config) {
        match section {
            Section::General => {
                self.general = from.general.clone();
                self.languages = from.languages.clone();
                self.player.seek_seconds = from.player.seek_seconds;
                self.player.auto_next = from.player.auto_next;
                self.player.fit = from.player.fit.clone();
                self.player.gap_speed = from.player.gap_speed;
                self.player.skip_marks = from.player.skip_marks.clone();
                self.player.shader_preset = from.player.shader_preset.clone();
            }
            Section::Subtitles => self.subtitles = from.subtitles.clone(),
            Section::Lookup => {
                self.lookup = from.lookup.clone();
                self.popup = from.popup.clone();
            }
            Section::WordAudio => self.word_audio = from.word_audio.clone(),
            Section::Anki => self.anki = from.anki.clone(),
            Section::Services => {
                self.online = from.online.clone();
                self.network = from.network.clone();
            }
            Section::Shortcuts => self.shortcuts = from.shortcuts.clone(),
            Section::Advanced => {
                self.paths = from.paths.clone();
                self.speech = from.speech.clone();
            }
        }
    }

    /// Puts the keys of `section` back to their defaults (SET-006). The
    /// other keys stay, and so do the keys this version does not know, the
    /// keys and passwords of the services, and the word audio's sources:
    /// what the user has, not how Nikomiru behaves.
    pub fn reset(&mut self, section: Section) {
        let d = Config::default();
        match section {
            Section::General => {
                let other = std::mem::take(&mut self.general.other);
                let study = std::mem::take(&mut self.general.study_language);
                self.general = General {
                    study_language: study,
                    keyring: self.general.keyring,
                    other,
                    ..d.general
                };
                self.player.seek_seconds = d.player.seek_seconds;
                self.player.auto_next = d.player.auto_next;
                self.player.fit = d.player.fit;
                self.player.gap_speed = d.player.gap_speed;
                self.player.skip_marks = d.player.skip_marks;
                self.player.shader_preset = d.player.shader_preset;
                self.books.ocr_ahead = d.books.ocr_ahead;
                self.books.ocr_memory_mb = d.books.ocr_memory_mb;
            }
            Section::Subtitles => {
                let other = std::mem::take(&mut self.subtitles.other);
                self.subtitles = SubtitlesConfig {
                    other,
                    ..d.subtitles
                };
            }
            Section::Lookup => {
                let other = std::mem::take(&mut self.lookup.other);
                self.lookup = LookupConfig { other, ..d.lookup };
                let other = std::mem::take(&mut self.popup.other);
                self.popup = PopupConfig { other, ..d.popup };
            }
            Section::WordAudio => {
                self.word_audio.autoplay = d.word_audio.autoplay;
                self.word_audio.volume = d.word_audio.volume;
            }
            Section::Anki => {
                let other = std::mem::take(&mut self.anki.other);
                let api_key = std::mem::take(&mut self.anki.api_key);
                self.anki = AnkiConfig {
                    api_key,
                    other,
                    ..d.anki
                };
            }
            Section::Services => {
                self.online.metadata = d.online.metadata;
                self.online.providers = d.online.providers;
                self.online.auto_subtitles = d.online.auto_subtitles;
                self.online.aniskip = d.online.aniskip;
                self.network.proxy = d.network.proxy;
            }
            Section::Shortcuts => self.shortcuts.clear(),
            Section::Advanced => {
                let other = std::mem::take(&mut self.paths.other);
                self.paths = PathsConfig { other, ..d.paths };
                let other = std::mem::take(&mut self.speech.other);
                self.speech = SpeechConfig { other, ..d.speech };
            }
        }
    }

    /// These settings as the text of a `config.toml` (BAK-001).
    pub fn to_text(&self) -> Result<String, ConfigError> {
        Ok(toml::to_string_pretty(self)?)
    }

    /// Every key, password and token, with a name that stays the same from
    /// one start to the next (MET-005).
    pub fn secrets_mut(&mut self) -> Vec<(String, &mut String)> {
        let mut out = vec![
            ("anki.api_key".to_string(), &mut self.anki.api_key),
            (
                "online.jimaku_api_key".to_string(),
                &mut self.online.jimaku_api_key,
            ),
            (
                "online.opensubtitles_api_key".to_string(),
                &mut self.online.opensubtitles_api_key,
            ),
            (
                "online.opensubtitles_password".to_string(),
                &mut self.online.opensubtitles_password,
            ),
            (
                "online.anidb_password".to_string(),
                &mut self.online.anidb_password,
            ),
            ("online.deepl_key".to_string(), &mut self.online.deepl_key),
            ("online.claude_key".to_string(), &mut self.online.claude_key),
            ("sync.password".to_string(), &mut self.sync.password),
            ("sync.passphrase".to_string(), &mut self.sync.passphrase),
        ];
        out.extend(
            self.servers
                .iter_mut()
                .map(|s| (format!("servers.{}.token", s.id), &mut s.token)),
        );
        out
    }

    /// The names and values of [`Self::secrets_mut`].
    pub fn secrets(&self) -> Vec<(String, String)> {
        let mut own = self.clone();
        own.secrets_mut()
            .into_iter()
            .map(|(name, value)| (name, value.clone()))
            .collect()
    }

    /// These settings with every key, password and token blank, for a backup
    /// (BAK-002) and for the file when the keyring holds them (MET-005).
    pub fn without_secrets(&self) -> Self {
        let mut out = self.clone();
        for (_, value) in out.secrets_mut() {
            value.clear();
        }
        out
    }

    /// The keys blank here, taken from `current` (BAK-003).
    pub fn fill_secrets(&mut self, current: &Self) {
        let from: std::collections::HashMap<_, _> = current.secrets().into_iter().collect();
        for (name, value) in self.secrets_mut() {
            if let (true, Some(same)) = (value.is_empty(), from.get(&name)) {
                value.clone_from(same);
            }
        }
    }

    /// Dotted names of the keys this version does not know (for a warning).
    pub fn unknown_keys(&self) -> Vec<String> {
        let mut out: Vec<String> = self.other.keys().cloned().collect();
        out.extend(self.general.other.keys().map(|k| format!("general.{k}")));
        out.extend(self.player.other.keys().map(|k| format!("player.{k}")));
        out.extend(self.lookup.other.keys().map(|k| format!("lookup.{k}")));
        out.extend(self.popup.other.keys().map(|k| format!("popup.{k}")));
        out.extend(self.anki.other.keys().map(|k| format!("anki.{k}")));
        out.extend(self.paths.other.keys().map(|k| format!("paths.{k}")));
        out.extend(self.network.other.keys().map(|k| format!("network.{k}")));
        out.extend(self.online.other.keys().map(|k| format!("online.{k}")));
        out.extend(self.sync.other.keys().map(|k| format!("sync.{k}")));
        out.extend(self.hooker.other.keys().map(|k| format!("hooker.{k}")));
        out.extend(self.books.other.keys().map(|k| format!("books.{k}")));
        out.extend(
            self.word_audio
                .other
                .keys()
                .map(|k| format!("word_audio.{k}")),
        );
        out.extend(
            self.subtitles
                .other
                .keys()
                .map(|k| format!("subtitles.{k}")),
        );
        out.sort();
        out
    }
}

impl crate::Localized for ConfigError {
    fn message_id(&self) -> &'static str {
        match self {
            ConfigError::Read { .. } => "error-config-read",
            ConfigError::Write { .. } => "error-config-write",
            ConfigError::Parse { .. } => "error-config",
            ConfigError::Serialize(_) => "error-config-serialize",
        }
    }

    fn message_args(&self) -> Vec<(&'static str, String)> {
        match self {
            ConfigError::Read { path, source } | ConfigError::Write { path, source } => vec![
                ("path", path.display().to_string()),
                ("reason", source.to_string()),
            ],
            ConfigError::Parse {
                path,
                line,
                message,
            } => vec![
                ("path", path.display().to_string()),
                ("line", line.to_string()),
                ("reason", message.clone()),
            ],
            ConfigError::Serialize(e) => vec![("reason", e.to_string())],
        }
    }
}

/// Replaces what serde quotes in its messages (`string "value"`, `` `value` ``)
/// with `…`: the value may be a secret typed into the wrong field.
fn mask_quoted(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut open: Option<char> = None;
    for c in message.chars() {
        match open {
            Some(q) if c == q => {
                out.push('…');
                out.push(c);
                open = None;
            }
            Some(_) => {}
            None => {
                out.push(c);
                if c == '"' || c == '`' {
                    open = Some(c);
                }
            }
        }
    }
    out
}

/// Writes `new` over `old`: a value that changed takes the new one with the
/// comments of the old, a table that changed is merged key by key, a key
/// gone is removed, a new one added at the end of its table.
fn merge(old: &mut dyn toml_edit::TableLike, new: &dyn toml_edit::TableLike) {
    let gone: Vec<String> = old
        .iter()
        .map(|(k, _)| k.to_string())
        .filter(|k| !new.contains_key(k))
        .collect();
    for key in gone {
        old.remove(&key);
    }
    for (key, item) in new.iter() {
        match old.get_mut(key) {
            Some(slot) => update(slot, item),
            None => {
                old.insert(key, item.clone());
            }
        }
    }
}

fn update(slot: &mut toml_edit::Item, new: &toml_edit::Item) {
    use toml_edit::Item;
    if same_item(slot, new) {
        return;
    }
    if let (Some(o), Some(n)) = (slot.as_inline_table_mut(), new.as_table_like()) {
        merge(o, n);
        // `{ a = 1, b = 2 }` less `b` is not `{ a = 1}`
        o.fmt();
        return;
    }
    if let (Some(o), Some(n)) = (slot.as_table_like_mut(), new.as_table_like()) {
        merge(o, n);
        return;
    }
    match (slot, new) {
        (Item::Value(o), Item::Value(n)) => {
            let decor = o.decor().clone();
            *o = n.clone();
            *o.decor_mut() = decor;
        }
        (Item::ArrayOfTables(o), Item::ArrayOfTables(n)) if o.len() == n.len() => {
            for (o, n) in o.iter_mut().zip(n.iter()) {
                merge(o, n);
            }
        }
        (slot, new) => *slot = new.clone(),
    }
}

/// Whether two items hold the same values, whatever their layout.
fn same_item(a: &toml_edit::Item, b: &toml_edit::Item) -> bool {
    use toml_edit::Item;
    match (a, b) {
        (Item::Value(a), Item::Value(b)) => same(a, b),
        (Item::ArrayOfTables(a), Item::ArrayOfTables(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same_table(a, b))
        }
        _ => match (a.as_table_like(), b.as_table_like()) {
            (Some(a), Some(b)) => same_table(a, b),
            _ => false,
        },
    }
}

fn same_table(a: &dyn toml_edit::TableLike, b: &dyn toml_edit::TableLike) -> bool {
    a.len() == b.len()
        && a.iter()
            .all(|(k, v)| b.get(k).is_some_and(|w| same_item(v, w)))
}

fn same(a: &toml_edit::Value, b: &toml_edit::Value) -> bool {
    use toml_edit::Value;
    match (a, b) {
        (Value::String(a), Value::String(b)) => a.value() == b.value(),
        (Value::Integer(a), Value::Integer(b)) => a.value() == b.value(),
        (Value::Float(a), Value::Float(b)) => a.value() == b.value(),
        // `font_size = 36` is the float the settings write as `36.0`
        #[allow(clippy::cast_precision_loss)]
        (Value::Integer(i), Value::Float(f)) | (Value::Float(f), Value::Integer(i)) => {
            *i.value() as f64 == *f.value()
        }
        (Value::Boolean(a), Value::Boolean(b)) => a.value() == b.value(),
        (Value::Datetime(a), Value::Datetime(b)) => a.value() == b.value(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same(a, b))
        }
        (Value::InlineTable(a), Value::InlineTable(b)) => same_table(a, b),
        _ => false,
    }
}

/// Whether Nikomiru can write in the settings folder `dir`: a file made and
/// removed there. A folder not there yet is fine (saving makes it); one
/// owned by another user (made with `sudo`) is not.
pub fn check_writable(dir: &Path) -> std::io::Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let probe = dir.join(".nikomiru-write-check");
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)?;
    std::fs::remove_file(&probe)
}

#[cfg(test)]
mod tests {
    // T-MNG-013: the pages read ahead and their memory, within bounds, kept,
    // and reset with the General tab
    #[test]
    fn manga_reading_ahead_is_bounded_and_reset() {
        let mut config: Config = toml::from_str(
            "[books]\nocr_ahead = 900\nocr_memory_mb = 0\nmanga_popup = [0.5, 0.25]\n",
        )
        .unwrap();
        assert_eq!(config.books.ocr_ahead(), 200);
        assert_eq!(config.books.ocr_memory_bytes(), 1 << 20);
        assert_eq!(config.books.manga_popup, Some([0.5, 0.25]));
        let defaults = BooksConfig::default();
        assert_eq!(defaults.ocr_ahead(), 3);
        assert_eq!(defaults.ocr_memory_bytes(), 32 << 20);
        config.reset(Section::General);
        assert_eq!(
            (config.books.ocr_ahead, config.books.ocr_memory_mb),
            (None, None)
        );
        assert_eq!(
            config.books.manga_popup,
            Some([0.5, 0.25]),
            "not a setting of the tab"
        );
    }

    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    // T-LNG-001, T-LNG-004: profiles roundtrip within bounds; invalid ones fall back.
    #[test]
    fn language_profiles_are_bounded() {
        let c = Config::from_toml("").unwrap();
        assert_eq!(c.general.study_language, "ja");
        assert_eq!(c.language_profile(), LanguageProfile::default());
        let (c, bad) = Config::parse(
            "[general]\nstudy_language='en'\n[languages.en]\ndictionaries=['a','a','']\nsegmentation='words'\nreadings=false\n[languages.xx]\nsegmentation='words'\n[languages.fr]\nsegmentation='nonsense'\n",
        )
        .unwrap();
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(c.general.study_language, "en");
        let en = c.language_profile();
        assert_eq!(en.dictionaries, ["a"]);
        assert_eq!(en.segmentation, "words");
        assert!(!en.readings);
        assert!(!c.languages.contains_key("xx"), "not a study language");
        assert_eq!(c.languages["fr"].segmentation, "dictionary");
        let text = c.to_text().unwrap();
        assert_eq!(Config::from_toml(&text).unwrap(), c);
        assert_eq!(
            Config::from_toml("[general]\nstudy_language='zz'")
                .unwrap()
                .general
                .study_language,
            "ja"
        );
    }

    // T-RDR-004: the reading mode roundtrips; old and invalid values scroll.
    #[test]
    fn reading_modes_are_explicit() {
        assert_eq!(Config::from_toml("[books]").unwrap().books.mode, "");
        for mode in ["scroll", "pages", "sentence"] {
            let (config, bad) = Config::parse(&format!("[books]\nmode='{mode}'")).unwrap();
            assert!(bad.is_empty());
            let text = config.to_text().unwrap();
            assert_eq!(Config::parse(&text).unwrap().0.books.mode, mode);
        }
        assert_eq!(Config::parse("[books]\nmode='x'").unwrap().0.books.mode, "");
    }

    // T-GDL-001, T-GDL-004: old configurations stay off; the explicit rule roundtrips without transient key state.
    #[test]
    fn guided_pause_rules_are_explicit_and_legacy_defaults_remain_off() {
        assert_eq!(
            Config::from_toml("[lookup]").unwrap().lookup.pause_lookup,
            "off"
        );
        for rule in ["off", "unknown", "kanji"] {
            let (config, bad) = Config::parse(&format!("[lookup]\npause_lookup='{rule}'")).unwrap();
            assert!(bad.is_empty());
            let text = config.to_text().unwrap();
            assert_eq!(Config::parse(&text).unwrap().0.lookup.pause_lookup, rule);
            assert!(!text.contains("translation_hold"));
        }
        assert_eq!(
            Config::parse("[lookup]\npause_lookup='invalid'")
                .unwrap()
                .0
                .lookup
                .pause_lookup,
            "off"
        );
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let (c, invalid) = Config::load(&dir.path().join("config.toml")).unwrap();
        assert_eq!(c, Config::default());
        assert!(invalid.is_empty());
        assert_eq!(c.player.hwdec, "auto-safe");
        assert_eq!(c.player.seek_seconds, 3);
    }

    #[test]
    fn unknown_keys_survive_a_round_trip() {
        let text = r#"
future_section = { a = 1 }

[general]
theme = "dark"
new_flag = true

[player]
seek_seconds = 5
mpv_options = { deband = "yes" }
later = "x"

[anki]
deck = "Mining"
someday = 1

[shortcuts]
play_pause = ["Space"]
"#;
        let c = Config::from_toml(text).unwrap();
        assert_eq!(c.general.theme, "dark");
        assert_eq!(c.player.seek_seconds, 5);
        assert_eq!(c.player.mpv_options["deband"], "yes");
        assert_eq!(c.shortcuts["play_pause"], ["Space"]);
        assert_eq!(
            c.unknown_keys(),
            [
                "anki.someday",
                "future_section",
                "general.new_flag",
                "player.later"
            ]
        );
        let again = Config::from_toml(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(again, c);
    }

    #[test]
    fn anki_settings_have_defaults_and_limits() {
        let c = Config::from_toml(
            r#"
[anki]
api_key = "s3cret"
audio_pad_head_ms = 5000
audio_quality_level = 9
image_quality_level = 7
duplicate_scope = "galaxy"
audio_format = "flac"
tags = ["mine"]

[anki.field_mapping.Lapis]
Expression = "{expression}"
"#,
        )
        .unwrap();
        let a = &c.anki;
        assert_eq!(a.audio_pad_head_ms, 1000);
        assert_eq!(a.audio_pad_tail_ms, 200);
        assert_eq!((a.audio_quality_level, a.image_quality_level), (2, 3));
        assert_eq!(
            (a.duplicate_scope.as_str(), a.audio_format.as_str()),
            ("deck", "aac-m4a")
        );
        assert_eq!(a.field_mapping["Lapis"]["Expression"], "{expression}");
        assert_eq!(a.tags, ["mine"]);
        // T-PRV-002: the key never shows in a debug print
        assert!(!format!("{c:?}").contains("s3cret"));
        let d = AnkiConfig::default();
        assert_eq!(
            (d.url.as_str(), d.deck.as_str()),
            ("http://127.0.0.1:8765", "Lapis")
        );
    }

    // T-VID-002: a link kept once, the last first, bounded; written only when there are some
    #[test]
    fn links_are_kept_once_and_bounded() {
        let mut v = VideosConfig::default();
        v.keep("https://a.example/1", "One", 1);
        v.keep(" https://b.example/2 ", "", 2);
        v.keep("https://a.example/1", "", 3);
        assert_eq!(
            v.links
                .iter()
                .map(|l| (l.url.as_str(), l.title.as_str()))
                .collect::<Vec<_>>(),
            [("https://a.example/1", "One"), ("https://b.example/2", "")]
        );
        v.keep("  ", "x", 4);
        assert_eq!(v.links.len(), 2);
        for i in 0..VideosConfig::MAX_LINKS + 5 {
            v.keep(&format!("https://c.example/{i}"), "", 10 + i as i64);
        }
        assert_eq!(v.links.len(), VideosConfig::MAX_LINKS);
        assert!(!Config::default().to_text().unwrap().contains("[videos]"));
        let mut c = Config::default();
        c.videos.keep("https://a.example/1", "One", 1);
        let text = c.to_text().unwrap();
        assert!(text.contains("[[videos.links]]"), "{text}");
        assert_eq!(Config::from_toml(&text).unwrap(), c);
    }

    // T-MET-005
    #[test]
    // T-BAK-002, T-BAK-003
    fn a_backup_leaves_the_secrets_out_and_a_restore_puts_them_back() {
        let mut config = Config::default();
        config.anki.api_key = "s3cret-a".into();
        config.online.jimaku_api_key = "s3cret-b".into();
        config.online.opensubtitles_api_key = "s3cret-c".into();
        config.online.opensubtitles_password = "s3cret-d".into();
        config.online.anidb_password = "s3cret-g".into();
        config.online.deepl_key = "s3cret-h".into();
        config.online.claude_key = "s3cret-i".into();
        config.sync.password = "s3cret-e".into();
        // T-BAK-012: the passphrase is a secret too
        config.sync.passphrase = "s3cret-j".into();
        config.servers.push(ServerConfig {
            id: "a".into(),
            token: "s3cret-f".into(),
            ..ServerConfig::default()
        });
        let mut blank = config.without_secrets();
        let text = toml::to_string(&blank).unwrap();
        assert!(!text.contains("s3cret"), "{text}");
        blank.fill_secrets(&config);
        assert_eq!(blank, config);
    }

    // T-BAK-011
    #[test]
    fn backups_made_by_themselves_are_weekly_by_default() {
        let c = Config::default();
        assert_eq!((c.sync.backup_days(), c.sync.backups_kept()), (Some(7), 4));
        let c = Config::from_toml("[sync]\nbackup_every = \"daily\"\nbackups_kept = 99\n").unwrap();
        assert_eq!((c.sync.backup_days(), c.sync.backups_kept()), (Some(1), 30));
        let c =
            Config::from_toml("[sync]\nbackup_every = \"monthly\"\nbackups_kept = 0\n").unwrap();
        assert_eq!((c.sync.backup_days(), c.sync.backups_kept()), (None, 1));
        // an older file without the keys: weekly
        let c = Config::from_toml("[sync]\nurl = \"\"\n").unwrap();
        assert_eq!(c.sync.backup_days(), Some(7));
    }

    #[test]
    fn online_settings_keep_their_secrets() {
        let c = Config::from_toml(
            r#"
[network]
proxy = "http://me:pw0@proxy.lan:3128"

[online]
auto_subtitles = true
jimaku_api_key = "jk-s3cret"
opensubtitles_api_key = "os-s3cret"
opensubtitles_username = "me"
opensubtitles_password = "pw-s3cret"
anidb_user = "me"
anidb_password = "adb-s3cret"
deepl_key = "dl-s3cret:fx"
claude_key = "sk-ant-s3cret"
"#,
        )
        .unwrap();
        assert!(c.online.auto_subtitles);
        assert_eq!(c.online.jimaku_url, JIMAKU_URL);
        assert_eq!(c.online.opensubtitles_url, OPENSUBTITLES_URL);
        let shown = format!("{c:?}");
        for secret in [
            "jk-s3cret",
            "os-s3cret",
            "pw-s3cret",
            "pw0",
            "adb-s3cret",
            "dl-s3cret",
            "sk-ant-s3cret",
        ] {
            assert!(!shown.contains(secret), "{secret}");
        }
        // the addresses are written only when they are not the services'
        let text = toml::to_string_pretty(&c).unwrap();
        assert!(!text.contains("jimaku_url"), "{text}");
        assert!(!text.contains("anidb_address") && !text.contains("anidb_client"));
        assert!(!text.contains("deepl_address") && !text.contains("claude_model"));
        assert_eq!(c.online.anidb_address, ANIDB_ADDRESS);
        let mut test = c.clone();
        test.online.jimaku_url = "http://127.0.0.1:9/api".into();
        let text = toml::to_string_pretty(&test).unwrap();
        assert!(text.contains("jimaku_url"), "{text}");
        assert_eq!(Config::from_toml(&text).unwrap(), test);
        let d = Config::default();
        assert!(!d.online.auto_subtitles);
        assert!(d.network.proxy.is_empty());
    }

    #[test]
    fn lookup_settings_have_defaults_and_limits() {
        let c = Config::from_toml("[lookup]\nmax_results = 500\nhover_without_modifier = true")
            .unwrap();
        assert_eq!(c.lookup.max_results, 50);
        assert!(c.lookup.hover_without_modifier && c.lookup.resume_on_leave);
        assert_eq!(Config::default().lookup.max_results, 10);
    }

    // T-PLY-022
    #[test]
    fn openings_are_skipped_by_hand_and_nothing_is_asked_online() {
        // T-PLY-025
        let c = Config::from_toml("").unwrap();
        assert_eq!(c.player.skip_marks, "button");
        assert!(!c.online.aniskip);
        for (value, expected) in [("off", "off"), ("auto", "auto"), ("x", "button")] {
            let c = Config::from_toml(&format!("[player]\nskip_marks = \"{value}\"")).unwrap();
            assert_eq!(c.player.skip_marks, expected);
        }
        let mut c =
            Config::from_toml("[player]\nskip_marks = \"auto\"\n[online]\naniskip = true").unwrap();
        c.reset(Section::General);
        assert_eq!(c.player.skip_marks, "button");
        assert!(c.online.aniskip);
        c.reset(Section::Services);
        assert!(!c.online.aniskip);
    }

    #[test]
    fn gap_speed_is_opt_in_bounded_and_owned_by_the_general_tab() {
        assert_eq!(Config::from_toml("").unwrap().player.gap_speed, 0);
        for speed in [0, 1, 2, 3, 4, 5, 255] {
            let c = Config::from_toml(&format!("[player]\ngap_speed = {speed}")).unwrap();
            let expected = if (2..=4).contains(&speed) { speed } else { 0 };
            assert_eq!(c.player.gap_speed, expected);
            assert!(c.unknown_keys().is_empty());
            let text = toml::to_string(&c).unwrap();
            assert_eq!(Config::from_toml(&text).unwrap(), c);
        }
        let draft = Config::from_toml("[player]\ngap_speed = 4").unwrap();
        let mut c = Config::default();
        c.copy_section(Section::Subtitles, &draft);
        assert_eq!(c.player.gap_speed, 0);
        c.copy_section(Section::General, &draft);
        assert_eq!(c.player.gap_speed, 4);
        c.reset(Section::General);
        assert_eq!(c.player.gap_speed, 0);
    }

    // T-POP-006
    #[test]
    fn popup_sizes_have_defaults_and_bounds() {
        let size = |text: &str| {
            let c = Config::from_toml(text).unwrap();
            (c.popup.max_width, c.popup.max_height)
        };
        assert_eq!(size(""), (560.0, 500.0));
        // whole numbers, as people write them
        assert_eq!(
            size("[popup]\nmax_width = 700\nmax_height = 320"),
            (700.0, 320.0)
        );
        assert_eq!(
            size("[popup]\nmax_width = 10\nmax_height = 100000.5"),
            (240.0, 4096.0)
        );
        // TOML has floats that are not numbers
        assert_eq!(
            size("[popup]\nmax_width = nan\nmax_height = -inf"),
            (560.0, 500.0)
        );
        assert_eq!(PopupConfig::bounded(f64::INFINITY, 0.0), (560.0, 120.0));
        let c =
            Config::from_toml("[popup]\nmax_width = 600\nlater = 1\n[lookup]\nlater = 2").unwrap();
        assert_eq!(c.unknown_keys(), ["lookup.later", "popup.later"]);
        let again = Config::from_toml(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(again, c);
    }

    // T-SUB-021, T-SUB-023, T-LKP-052, T-PLY-021
    #[test]
    fn the_subtitles_look_and_the_fit_have_defaults_and_bounds() {
        let c = Config::from_toml("").unwrap();
        let s = &c.subtitles;
        assert_eq!(
            (s.furigana_size, s.text_color.as_str(), s.margin),
            (50, "#ffffff", 75.0)
        );
        assert_eq!(
            (s.outline_color.as_str(), s.shadow_color.as_str()),
            ("#00000099", "#00000050")
        );
        assert_eq!((s.list_text_size, s.list_width), (16.0, 420.0));
        assert!(s.reveal_on_hover && !s.bold && s.position == "bottom");
        assert_eq!(c.player.fit, "contain");
        let chosen = Config::from_toml(
            "[subtitles]\nfurigana_size = 70\ntext_color = \"#ffe08a\"\n\
             box_color = \"#00000080\"\nmargin = 120\nposition = \"top\"\n\
             outline_width = 0\nlist_width = 600\n[player]\nfit = \"cover\"",
        )
        .unwrap();
        let s = &chosen.subtitles;
        assert_eq!(
            (s.furigana_size, s.margin, s.outline_width),
            (70, 120.0, 0.0)
        );
        assert_eq!(
            (s.text_color.as_str(), s.box_color.as_str()),
            ("#ffe08a", "#00000080")
        );
        assert_eq!((s.position.as_str(), s.list_width), ("top", 600.0));
        assert_eq!(chosen.player.fit, "cover");
        // T-SUB-024
        assert_eq!(c.subtitles.font, "");
        let font = |text: &str| Config::from_toml(text).unwrap().subtitles.font;
        assert_eq!(
            font("[subtitles]\nfont = \" Noto Serif CJK JP \""),
            "Noto Serif CJK JP"
        );
        assert_eq!(font("[subtitles]\nfont = \"a\\nb\""), "");
        // out of range, not a colour, not an edge or a fit: the defaults
        let wrong = Config::from_toml(
            "[subtitles]\nfurigana_size = 95\ntext_color = \"#ffe08a80\"\n\
             outline_color = \"black\"\nmargin = -3\nposition = \"left\"\n\
             outline_width = nan\nlist_text_size = 40\n[player]\nfit = \"zoom\"",
        )
        .unwrap();
        let s = &wrong.subtitles;
        assert_eq!(
            (s.furigana_size, s.margin, s.outline_width),
            (50, 75.0, 1.5)
        );
        assert_eq!(
            (s.text_color.as_str(), s.outline_color.as_str()),
            ("#ffffff", "#00000099")
        );
        assert_eq!((s.position.as_str(), s.list_text_size), ("bottom", 16.0));
        assert_eq!(wrong.player.fit, "contain");
        assert_eq!(parse_rgba("#11223344"), Some([0x11, 0x22, 0x33, 0x44]));
        assert_eq!(parse_rgba("#112233"), Some([0x11, 0x22, 0x33, 0xff]));
        assert_eq!(parse_rgb("#11223344"), None);
        assert_eq!(rgba_text([0, 0, 0, 0x99]), "#00000099");
        // the fit goes with General, the look with Subtitles (SET-006)
        let mut reset = chosen.clone();
        reset.reset(Section::General);
        assert_eq!(reset.player.fit, "contain");
        assert_eq!(reset.subtitles, chosen.subtitles);
        reset.reset(Section::Subtitles);
        assert_eq!(reset.subtitles.margin, 75.0);
    }

    #[test]
    fn seek_step_is_clamped() {
        assert_eq!(
            Config::from_toml("[player]\nseek_seconds = 0")
                .unwrap()
                .player
                .seek_seconds,
            1
        );
        assert_eq!(
            Config::from_toml("[player]\nseek_seconds = 99")
                .unwrap()
                .player
                .seek_seconds,
            30
        );
    }

    #[test]
    fn invalid_file_is_a_parse_error_with_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            "[anki]\napi_key = \"secret\"\n[player]\nseek_seconds = \"three\n",
        )
        .unwrap();
        let err = Config::load(&path).unwrap_err();
        assert!(matches!(err, ConfigError::Parse { line: 4, .. }), "{err}");
        let text = err.to_string();
        assert!(text.contains("config.toml"), "{text}");
        assert!(
            !text.contains("secret") && !text.contains("three"),
            "{text}"
        );
    }

    // T-SEC-008
    #[test]
    fn saved_file_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nikomiru/config.toml");
        Config::default().save(&path).unwrap();
        // on Windows the profile's folder keeps it private
        #[cfg(unix)]
        {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        assert_eq!(Config::load(&path).unwrap().0, Config::default());
    }

    // T-SET-001
    #[test]
    fn a_wrong_value_takes_its_default_and_is_told() {
        let (c, invalid) = Config::parse(
            "lookup = 7\n\
             [general]\ntheme = \"light\"\nui_scale = \"big\"\naccent = \"blue\"\n\
             [player]\nseek_seconds = \"three\"\nauto_next = false\n\
             [network]\nproxy = 3\nlater = 1\n",
        )
        .unwrap();
        assert_eq!(
            invalid,
            [
                "general.ui_scale",
                "lookup",
                "network.proxy",
                "player.seek_seconds"
            ]
        );
        let d = Config::default();
        assert_eq!(c.general.theme, "light");
        assert_eq!(c.general.ui_scale, 100);
        // not a color: the default, as for a number out of range
        assert_eq!(c.general.accent, General::ACCENT);
        assert_eq!(c.player.seek_seconds, d.player.seek_seconds);
        assert!(!c.player.auto_next);
        assert_eq!(c.lookup, d.lookup);
        assert_eq!(c.network.proxy, "");
        assert_eq!(c.unknown_keys(), ["network.later"]);
        assert_eq!(
            Config::parse("[general]\nui_scale = 500")
                .unwrap()
                .0
                .general
                .ui_scale,
            200
        );
        assert_eq!(
            Config::parse("[general]\naccent = \"#A0b1C2\"")
                .unwrap()
                .0
                .general
                .accent_rgb(),
            Some([0xa0, 0xb1, 0xc2])
        );
        assert!(Config::parse("[general\n").is_err());
        // T-SET-009 the default of before follows the new one; a choice stays
        let accent = |text: &str| Config::parse(text).unwrap().0.general.accent;
        assert_eq!(accent("[general]\naccent = \"#6AA0FF\""), General::ACCENT);
        assert_eq!(accent("[general]\naccent = \"#e01b24\""), "#e01b24");
    }

    // T-REV-003
    #[test]
    fn the_review_settings_have_bounds() {
        let c = Config::default();
        assert_eq!(c.anki.destination, "anki");
        assert!(!c.anki.to_review());
        assert_eq!((c.review.retention, c.review.new_per_day), (0.9, 20));
        let (c, invalid) = Config::parse(
            "[anki]\ndestination = \"nikomiru\"\n\
             [review]\nretention = 0.5\nnew_per_day = 100000\nmax_interval_days = 0\n",
        )
        .unwrap();
        assert!(invalid.is_empty());
        assert!(c.anki.to_review());
        assert_eq!(c.review.retention, 0.9);
        assert_eq!(
            (c.review.new_per_day, c.review.max_interval_days),
            (9999, 1)
        );
        // T-ANK-044
        assert!(!c.anki.later());
        let (c, _) = Config::parse("[anki]\ndestination = \"anki-later\"\n").unwrap();
        assert!(c.anki.later() && !c.anki.to_review());
        let (c, _) = Config::parse("[anki]\ndestination = \"paper\"\n").unwrap();
        assert_eq!(c.anki.destination, "anki");
    }

    // T-SET-001: what the user wrote stays
    #[test]
    fn saving_keeps_the_comments_and_the_layout() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let text = "# my settings\n\n[player]\n# a bigger step\nseek_seconds = 5 # seconds\n\
                    mpv_options = { deband = \"yes\", scale = \"ewa_lanczos\" }\n\n\
                    [subtitles]\nfont_size = 40 # a little bigger\n\n\
                    [general]\ntheme = \"dark\"   # at night\nfuture = 1\n";
        std::fs::write(&path, text).unwrap();
        let (mut c, _) = Config::load(&path).unwrap();
        c.general.theme = "light".into();
        c.player.mpv_options.remove("scale");
        c.save(&path).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(
            saved.starts_with(
                "# my settings\n\n[player]\n# a bigger step\nseek_seconds = 5 # seconds\n"
            ),
            "{saved}"
        );
        assert!(
            saved.contains("font_size = 40 # a little bigger\n"),
            "{saved}"
        );
        assert!(
            saved.contains("theme = \"light\"   # at night\n"),
            "{saved}"
        );
        assert!(
            saved.contains("mpv_options = { deband = \"yes\" }\n")
                && !saved.contains("ewa_lanczos"),
            "{saved}"
        );
        assert!(saved.contains("future = 1"), "{saved}");
        assert_eq!(Config::load(&path).unwrap(), (c.clone(), Vec::new()));
        // saved again unchanged: the same text
        c.save(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), saved);
    }

    // T-SET-006
    #[test]
    fn a_section_goes_back_to_its_defaults_alone() {
        let (mut c, _) = Config::parse(
            "[general]\ntheme = \"light\"\nui_scale = 150\nlater = 1\n\
             [player]\nseek_seconds = 10\nhwdec = \"no\"\n\
             [subtitles]\nfont_size = 50\n\
             [lookup]\nmax_results = 3\n[popup]\nmax_width = 900\n\
             [online]\nproviders = [\"jimaku\"]\njimaku_api_key = \"k\"\n\
             [network]\nproxy = \"http://p:1\"\n\
             [anki]\ndeck = \"Mining\"\napi_key = \"a\"\n\
             [paths]\nffmpeg = \"/opt/ffmpeg\"\n\
             [shortcuts]\nplay_pause = [\"K\"]\n\
             [word_audio]\nvolume = 50\n\
             [[word_audio.sources]]\nname = \"Local\"\nurl = \"http://localhost:5050/?term={term}\"\n",
        )
        .unwrap();
        let d = Config::default();
        let before = c.clone();
        c.reset(Section::General);
        assert_eq!(
            (
                c.general.theme.as_str(),
                c.general.ui_scale,
                c.player.seek_seconds
            ),
            ("system", 100, 3)
        );
        assert_eq!(c.general.other, before.general.other);
        assert_eq!(c.player.hwdec, "no");
        assert_eq!(
            (&c.subtitles, &c.lookup, &c.anki),
            (&before.subtitles, &before.lookup, &before.anki)
        );
        c.reset(Section::Subtitles);
        assert_eq!(c.subtitles, d.subtitles);
        c.reset(Section::Lookup);
        assert_eq!((&c.lookup, &c.popup), (&d.lookup, &d.popup));
        c.reset(Section::Services);
        assert_eq!(c.online.providers, d.online.providers);
        assert_eq!(
            (c.online.jimaku_api_key.as_str(), c.network.proxy.as_str()),
            ("k", "")
        );
        c.reset(Section::Anki);
        assert_eq!(
            (c.anki.deck.as_str(), c.anki.api_key.as_str()),
            ("Lapis", "a")
        );
        c.reset(Section::WordAudio);
        assert_eq!((c.word_audio.volume, c.word_audio.sources.len()), (100, 1));
        c.reset(Section::Shortcuts);
        assert!(c.shortcuts.is_empty());
        assert_eq!(c.paths, before.paths);
        c.reset(Section::Advanced);
        assert_eq!(c.paths, d.paths);
        assert_eq!(c.player.hwdec, "no");
        // TOML laid over the settings changes its keys alone
        let over = before
            .laid_over("[general]\nui_scale = 125\n[popup]\nmax_height = 300")
            .unwrap();
        assert_eq!(
            (over.general.ui_scale, over.general.theme.as_str()),
            (125, "light")
        );
        assert_eq!(
            (over.popup.max_height, over.popup.max_width),
            (300.0, 900.0)
        );
        // a tab saves its keys alone
        let mut saved = before.clone();
        saved.copy_section(Section::General, &c);
        assert_eq!(saved.general.ui_scale, 100);
        assert_eq!(saved.player.seek_seconds, 3);
        assert_eq!(saved.player.hwdec, "no");
        assert_eq!(saved.subtitles, before.subtitles);
    }

    // T-ERR-001
    #[test]
    fn every_error_has_its_messages() {
        use serde::ser::Error as _;
        let io = || std::io::Error::other("x");
        let path = || PathBuf::from("/c/config.toml");
        let errors = [
            ConfigError::Read {
                path: path(),
                source: io(),
            },
            ConfigError::Write {
                path: path(),
                source: io(),
            },
            ConfigError::Parse {
                path: path(),
                line: 3,
                message: "x".into(),
            },
            ConfigError::Serialize(toml::ser::Error::custom("x")),
        ];
        let mut all: Vec<&dyn crate::Localized> = errors.iter().map(|e| e as _).collect();
        all.push(&crate::PathsError::NoHome);
        let problems = crate::error::message_problems(crate::error::I18N_DIR.as_ref(), &all);
        assert!(problems.is_empty(), "{problems:#?}");
    }

    // T-AUD-001, T-AUD-007: the sources in order, on or off; none built in
    #[test]
    fn word_audio_sources_keep_their_order() {
        assert!(Config::default().word_audio.sources.is_empty());
        assert!(Config::default().word_audio.autoplay);
        let text = r#"
[[word_audio.sources]]
name = "Local"
url = "http://localhost:5050/?term={term}&reading={reading}"

[[word_audio.sources]]
name = "Other"
url = "https://audio.example.org/{term}"
enabled = false
"#;
        let c = Config::from_toml(text).unwrap();
        let names: Vec<(&str, bool)> = c
            .word_audio
            .sources
            .iter()
            .map(|s| (s.name.as_str(), s.enabled))
            .collect();
        assert_eq!(names, [("Local", true), ("Other", false)]);
        let again = Config::from_toml(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(again.word_audio, c.word_audio);
    }

    // the settings folder is checked at start; a read-only folder is made
    // with Unix permissions
    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_written_is_told() {
        let dir = tempfile::tempdir().unwrap();
        assert!(check_writable(dir.path()).is_ok());
        assert!(check_writable(&dir.path().join("not yet")).is_ok());
        let locked = dir.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
        // root writes anywhere: the check only holds for a user
        if std::fs::write(locked.join("x"), b"").is_err() {
            assert!(check_writable(&locked).is_err());
        }
        assert!(!locked.join(".nikomiru-write-check").exists());
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[cfg(test)]
mod study_preset_tests {
    use super::*;
    // T-KNW-041: restart round-trip and invalid/duplicate/bounded snapshots.
    #[test]
    fn named_presets_round_trip_and_bound() {
        let p = StudyPreset {
            name: "Listening".into(),
            query: "猫".into(),
            exact: true,
            ..Default::default()
        };
        let mut c = Config::default();
        c.lookup.study_presets = vec![p.clone(), p.clone(), StudyPreset::default()];
        let text = toml::to_string(&c).unwrap();
        let read = Config::from_toml(&text).unwrap();
        assert_eq!(read.lookup.study_presets, vec![p.clone()]);
        assert!(p.valid());
        assert!(
            !StudyPreset {
                name: " x ".into(),
                ..p.clone()
            }
            .valid()
        );
        assert!(
            !StudyPreset {
                query: "x".repeat(4097),
                ..p.clone()
            }
            .valid()
        );
        c.lookup.study_presets = (0..20)
            .map(|i| StudyPreset {
                name: i.to_string(),
                ..p.clone()
            })
            .collect();
        assert_eq!(
            Config::from_toml(&toml::to_string(&c).unwrap())
                .unwrap()
                .lookup
                .study_presets
                .len(),
            16
        );
    }
}

#[cfg(test)]
mod subtitle_preset_tests {
    use super::*;
    // T-SUB-052: configuration restart, choice validation and bounded deduplication.
    #[test]
    fn subtitle_study_presets_round_trip_and_bound() {
        let p = SubtitleStudyPreset {
            name: "Listening".into(),
            query: "猫".into(),
            unique: true,
            min_text: Some(2),
            from: Some(1234),
            shape: 2,
            ..Default::default()
        };
        let mut c = Config::default();
        c.subtitles.study_presets = vec![p.clone(), p.clone(), SubtitleStudyPreset::default()];
        assert_eq!(
            Config::from_toml(&toml::to_string(&c).unwrap())
                .unwrap()
                .subtitles
                .study_presets
                .as_slice(),
            std::slice::from_ref(&p)
        );
        assert!(
            !SubtitleStudyPreset {
                shape: 3,
                ..p.clone()
            }
            .valid()
        );
        assert!(
            !SubtitleStudyPreset {
                query: "x".repeat(4097),
                ..p.clone()
            }
            .valid()
        );
        c.subtitles.study_presets = (0..20)
            .map(|i| SubtitleStudyPreset {
                name: i.to_string(),
                ..p.clone()
            })
            .collect();
        assert_eq!(
            Config::from_toml(&toml::to_string(&c).unwrap())
                .unwrap()
                .subtitles
                .study_presets
                .len(),
            16
        );
    }
}

#[cfg(test)]
mod recall_history_tests {
    use super::*;
    // T-KNW-062: local summaries round-trip, retain the latest hundred and deduplicate stable round identities.
    #[test]
    fn recall_history_keeps_only_valid_recent_unique_aggregates() {
        let row = RecallSummary {
            id: "00000000-0000-0000-0000-000000000001".into(),
            source: "Study".into(),
            recorded: "2026-11-15 10:30".into(),
            cards: 2,
            good: 1,
            again: 1,
            skipped: 1,
            attempts: 2,
        };
        assert!(row.valid());
        let mut c = Config::default();
        c.lookup.recall_history = vec![row.clone(), row.clone(), RecallSummary::default()];
        let read = Config::from_toml(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(read.lookup.recall_history, vec![row.clone()]);
        c.lookup.recall_history = (0..105)
            .map(|i| RecallSummary {
                id: format!("00000000-0000-0000-0000-{i:012x}"),
                ..row.clone()
            })
            .collect();
        let read = Config::from_toml(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(read.lookup.recall_history.len(), 100);
        assert!(read.lookup.recall_history[0].id.ends_with("000000000005"));
        assert!(
            !RecallSummary {
                cards: 1001,
                ..row.clone()
            }
            .valid()
        );
        assert!(
            !RecallSummary {
                attempts: 7,
                ..row.clone()
            }
            .valid()
        );
        assert!(
            !RecallSummary {
                skipped: 2,
                ..row.clone()
            }
            .valid()
        );
        assert!(
            !RecallSummary {
                source: "x\n".into(),
                ..row
            }
            .valid()
        );
        assert!(
            Config::from_toml("[lookup]\nmax_results=10")
                .unwrap()
                .lookup
                .recall_history
                .is_empty()
        );
    }
}
