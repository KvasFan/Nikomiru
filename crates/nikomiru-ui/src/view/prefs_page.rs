// SPDX-License-Identifier: GPL-3.0-only

//! The tabs of the settings that edit `config.toml` alone (SET-001): General,
//! Subtitles, Lookup, Shortcuts and Advanced, and About. Each edits a copy of
//! the settings; Save applies and writes the keys of its section (SET-002),
//! Reset puts them back to their defaults in the copy (SET-006).

use std::path::{Path, PathBuf};

use egui::{Button, ComboBox, Grid, Response, RichText, Slider, TextEdit, Ui, vec2};
use nikomiru_core::Config;
use nikomiru_core::config::{General, SubtitlesConfig, parse_rgba, rgba_text};

use super::popups::Translate;
use super::settings::{self, Leave, SettingsTab};
use super::{View, overlay, palette, shortcuts_page, theme};
use crate::session::Session;
use crate::ui::Command;

/// The repository, shown in About.
const REPOSITORY: &str = "https://github.com/KvasFan/nikomiru";
/// The text of the license.
const LICENSE: &str = "https://www.gnu.org/licenses/gpl-3.0.html";

/// What the tabs keep between frames; dropped when the settings close.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The settings being edited, and the tab they are for.
    draft: Option<(SettingsTab, Config)>,
    /// The preferred languages as typed.
    languages: String,
    /// The decks of the known words as typed (KNW-005).
    known_decks: String,
    /// The Shortcuts tab.
    pub shortcuts: shortcuts_page::State,
    /// The sample cue of the Subtitles tab's preview (SUB-021), and how the
    /// overlay keeps it.
    sample: Option<crate::subtitles::Subtitles>,
    preview: overlay::State,
}

/// The preview's cue: ruby, so the furigana's size shows (LKP-052).
const SAMPLE: &str = "WEBVTT\n\n00:00:00.000 --> 99:00:00.000\n\
    <ruby>日本語<rt>にほんご</rt></ruby>の<ruby>字幕<rt>じまく</rt></ruby>を<ruby>見<rt>み</rt></ruby>る\n";

fn sample() -> crate::subtitles::Subtitles {
    use crate::subtitles::{Loaded, Source, Subtitles};
    let mut subs = Subtitles::default();
    subs.set_track(
        Source::File("preview.vtt".into()),
        Loaded {
            track: nikomiru_subs::parse(nikomiru_subs::Format::Vtt, SAMPLE),
            encoding: None,
            fonts: Vec::new(),
            edit_key: None,
            sections: Vec::new(),
        },
    );
    subs.update(1000);
    subs
}

/// What the tabs show.
pub(crate) struct Scene<'a> {
    pub tab: SettingsTab,
    /// The settings as saved.
    pub saved: &'a Config,
    /// The last message, and whether it is good news.
    pub status: Option<&'a (String, bool)>,
    /// `config.toml`.
    pub config_file: &'a Path,
    /// The logs' folder.
    pub logs_dir: &'a Path,
    /// `THIRD_PARTY_LICENSES.html`, where the package put it.
    pub licenses: Option<PathBuf>,
    /// Whether the session waits for a shortcut's key, and the chord it got.
    pub capture: (bool, Option<&'a str>),
    /// An imported shortcut map waiting for Apply (KEY-009).
    pub shortcut_preview: Option<&'a crate::shortcut_maps::Preview>,
    /// The installed dictionaries, for the language profile (LNG-004).
    pub dictionaries: &'a [(String, nikomiru_library::DictionaryRecord)],
    /// The Anime4K pack: installed, busy, and shaders set by the user's own
    /// mpv options (THM-002, THM-003).
    pub shaders: (bool, bool, bool),
    /// Updates: their state, who owns this install, and whether this build
    /// can check (UPD-001…UPD-004).
    pub updates: Option<(&'a crate::updates::State, crate::updates::Owner, bool)>,
    pub tr: &'a Translate<'a>,
}

pub(crate) fn show(ctx: &egui::Context, s: &Session, view: &mut View, out: &mut Vec<Command>) {
    let Some(tab) = view.prefs_open else {
        return;
    };
    let tr = |id: &str, args: &[(&str, String)]| s.translator().tr(id, args);
    let scene = Scene {
        tab,
        saved: s.config(),
        status: s.settings_status.as_ref(),
        config_file: s.config_file(),
        logs_dir: s.logs_dir(),
        licenses: third_party_licenses(),
        capture: s.capture(),
        shortcut_preview: s.shortcut_preview.as_ref(),
        dictionaries: &s.dict_page.rows,
        shaders: (
            s.shader_pack_installed(),
            s.shader_pack_busy(),
            s.shaders_overridden(),
        ),
        updates: Some((&s.updates, s.update_owner(), s.updates_configured())),
        tr: &tr,
    };
    let leave = draw(ctx, &scene, &mut view.prefs, out);
    view.leave(leave, out);
}

/// Where the packages put `THIRD_PARTY_LICENSES.html`: the system's
/// licenses (Arch), the Flatpak's, or next to the program (a build).
fn third_party_licenses() -> Option<PathBuf> {
    const NAME: &str = "THIRD_PARTY_LICENSES.html";
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(NAME)));
    [
        Some(PathBuf::from("/usr/share/licenses/nikomiru").join(NAME)),
        Some(PathBuf::from("/app/share/licenses/nikomiru").join(NAME)),
        beside,
    ]
    .into_iter()
    .flatten()
    .find(|p| p.is_file())
}

/// Draws the tab; returns what it asks for.
pub(crate) fn draw(
    ctx: &egui::Context,
    s: &Scene<'_>,
    state: &mut State,
    out: &mut Vec<Command>,
) -> Leave {
    if state.draft.as_ref().is_none_or(|(tab, _)| *tab != s.tab) {
        state.draft = Some((s.tab, s.saved.clone()));
        state.languages.clear();
        state.known_decks.clear();
    }
    let tr = |id: &str| (s.tr)(id, &[]);
    let leave = settings::page(ctx, s.tab, &tr, s.status, |buttons, ui| {
        let Some((_, draft)) = state.draft.as_mut() else {
            return;
        };
        if let Some(section) = s.tab.section() {
            if buttons
                .add(palette::suggested(tr("settings-save")))
                .clicked()
            {
                out.push(Command::SettingsSave(section, Box::new(draft.clone())));
            }
            let reset = buttons
                .button(tr("settings-reset"))
                .on_hover_text(tr("settings-reset-hint"));
            if reset.clicked() {
                draft.reset(section);
                state.languages.clear();
                state.known_decks.clear();
                state.shortcuts.reset();
            }
        }
        ui.spacing_mut().item_spacing.y = 8.0;
        match s.tab {
            SettingsTab::General => general(ui, s, draft, out),
            SettingsTab::Subtitles => {
                subtitles(
                    ui,
                    s,
                    draft,
                    (&mut state.languages, &mut state.known_decks),
                    out,
                );
                let subs = state.sample.get_or_insert_with(sample);
                look(ui, s, draft, subs, &mut state.preview);
            }
            SettingsTab::Lookup => lookup(ui, s, draft),
            SettingsTab::Shortcuts => {
                let shortcuts = &mut state.shortcuts;
                let preview = s.shortcut_preview;
                let applied = shortcuts_page::body(
                    ui,
                    s.tr,
                    &mut draft.shortcuts,
                    shortcuts,
                    (s.capture, preview),
                    out,
                );
                // KEY-010: the map replaced the draft; the usual save applies it
                if applied {
                    out.push(Command::SettingsSave(
                        section_shortcuts(),
                        Box::new(draft.clone()),
                    ));
                    out.push(Command::ShortcutsPreviewClose);
                }
            }
            SettingsTab::Advanced => advanced(ui, s, draft),
            SettingsTab::About => about(ui, s, out),
            _ => {}
        }
    });
    // a key awaited by a tab that closes would be lost
    if leave != Leave::Stay && state.shortcuts.capturing() {
        out.push(Command::ShortcutCapture(false));
    }
    leave
}

fn section_shortcuts() -> nikomiru_core::config::Section {
    nikomiru_core::config::Section::Shortcuts
}

fn section(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    // in the accent, as Fushi's section labels (SET-010)
    ui.label(
        RichText::new(text)
            .size(15.0)
            .family(theme::bold())
            .color(palette::current().accent_text),
    );
}

fn hint(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(palette::current().details)).wrap());
}

/// A row of a form: the label, then the control, named by the label for
/// the screen readers.
fn row(ui: &mut Ui, label: &str, control: impl FnOnce(&mut Ui) -> Response) {
    let label = ui.label(label);
    control(ui).labelled_by(label.id);
    ui.end_row();
}

/// A choice among `options` (the value written, its name).
fn choice(ui: &mut Ui, id: &str, value: &mut String, options: &[(&str, String)]) -> Response {
    let shown = options
        .iter()
        .find(|(v, _)| v == value)
        .map_or_else(|| value.clone(), |(_, name)| name.clone());
    let mut combo = ComboBox::from_id_salt(id)
        .selected_text(shown)
        .width(240.0)
        .show_ui(ui, |ui| {
            for (v, name) in options {
                ui.selectable_value(value, (*v).to_string(), name);
            }
        });
    if combo.inner.is_some() {
        combo.response.mark_changed();
    }
    combo.response
}

fn form(ui: &mut Ui, id: &str, rows: impl FnOnce(&mut Ui)) {
    Grid::new(id)
        .num_columns(2)
        .spacing(vec2(16.0, 10.0))
        .min_col_width(200.0)
        .show(ui, rows);
}

fn general(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config, out: &mut Vec<Command>) {
    general_form(ui, s, draft);
    shaders(ui, s, draft, out);
    manga(ui, s, draft);
    let tr = |id: &str| (s.tr)(id, &[]);
    // INS-001
    section(ui, &tr("setup-title"));
    if ui.button(tr("setup-open")).clicked() {
        out.push(Command::SetupOpen);
    }
    hint(ui, &tr("setup-open-hint"));
    // APP-004
    section(ui, &tr("default-player"));
    if ui.button(tr("default-player-set")).clicked() {
        out.push(Command::DefaultPlayer);
    }
    hint(ui, &tr("default-player-hint"));
    section(ui, &tr("settings-keys"));
    ui.checkbox(&mut draft.general.keyring, tr("settings-keyring"));
    hint(ui, &tr("settings-keyring-hint"));
}

/// How far a manga is read ahead, and the memory its text may take
/// (MNG-013).
fn manga(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config) {
    use nikomiru_core::config::BooksConfig;
    let tr = |id: &str| (s.tr)(id, &[]);
    let books = &mut draft.books;
    let (mut ahead, mut memory) = (books.ocr_ahead(), (books.ocr_memory_bytes() >> 20) as u32);
    section(ui, &tr("settings-manga"));
    form(ui, "settings-manga-form", |ui| {
        row(ui, &tr("settings-ocr-ahead"), |ui| {
            ui.add(Slider::new(&mut ahead, BooksConfig::OCR_AHEAD).logarithmic(true))
        });
        row(ui, &tr("settings-ocr-memory"), |ui| {
            ui.add(
                Slider::new(&mut memory, BooksConfig::OCR_MEMORY)
                    .logarithmic(true)
                    .suffix(" MB"),
            )
        });
    });
    hint(ui, &tr("settings-ocr-hint"));
    if ahead != books.ocr_ahead() {
        books.ocr_ahead = Some(ahead);
    }
    if memory as usize != books.ocr_memory_bytes() >> 20 {
        books.ocr_memory_mb = Some(memory);
    }
}

/// The shader presets and their pack (THM-002, THM-003).
fn shaders(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config, out: &mut Vec<Command>) {
    let tr = |id: &str| (s.tr)(id, &[]);
    let (installed, busy, overridden) = s.shaders;
    section(ui, &tr("settings-shaders"));
    if overridden {
        hint(ui, &tr("settings-shaders-overridden"));
    }
    ui.add_enabled_ui(installed && !overridden, |ui| {
        form(ui, "settings-shaders", |ui| {
            row(ui, &tr("settings-shaders-preset"), |ui| {
                choice(
                    ui,
                    "settings-shaders-preset",
                    &mut draft.player.shader_preset,
                    &[
                        ("", tr("settings-shaders-off")),
                        ("anime4k-fast", tr("settings-shaders-fast")),
                        ("anime4k-quality", tr("settings-shaders-quality")),
                    ],
                )
            });
        });
    });
    hint(ui, &tr("settings-shaders-hint"));
    ui.horizontal(|ui| {
        if installed {
            if ui
                .add_enabled(!busy, Button::new(tr("settings-shaders-remove")))
                .clicked()
            {
                out.push(Command::ShaderPack(false));
            }
        } else if ui
            .add_enabled(!busy, Button::new(tr("settings-shaders-download")))
            .clicked()
        {
            out.push(Command::ShaderPack(true));
        }
        if busy {
            ui.spinner();
        }
    });
}

/// The study language and its profile (LNG-001, LNG-004).
fn study_language(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config) {
    let tr = |id: &str| (s.tr)(id, &[]);
    section(ui, &tr("settings-study"));
    let mut profile = draft.language_profile();
    form(ui, "settings-study", |ui| {
        row(ui, &tr("settings-study-language"), |ui| {
            let options: Vec<(&str, String)> = nikomiru_core::config::STUDY_LANGUAGES
                .iter()
                .map(|code| (*code, language_name(code)))
                .collect();
            let before = draft.general.study_language.clone();
            let response = choice(
                ui,
                "settings-study-language",
                &mut draft.general.study_language,
                &options,
            );
            if draft.general.study_language != before {
                profile = draft.language_profile();
            }
            response
        });
        row(ui, &tr("settings-study-segmentation"), |ui| {
            choice(
                ui,
                "settings-study-segmentation",
                &mut profile.segmentation,
                &[
                    ("dictionary", tr("settings-study-segmentation-dictionary")),
                    ("words", tr("settings-study-segmentation-words")),
                ],
            )
        });
        row(ui, &tr("settings-study-readings"), |ui| {
            ui.checkbox(&mut profile.readings, tr("settings-study-readings-on"))
        });
    });
    let automatic = profile.dictionaries.is_empty();
    let mut auto = automatic;
    ui.checkbox(&mut auto, tr("settings-study-dictionaries-auto"));
    hint(ui, &tr("settings-study-dictionaries-hint"));
    if auto != automatic {
        profile.dictionaries = if auto {
            Vec::new()
        } else {
            // start from what the automatic choice uses
            s.dictionaries
                .iter()
                .filter(|(_, r)| {
                    r.language
                        .as_deref()
                        .is_none_or(|l| l.is_empty() || l == draft.general.study_language)
                })
                .map(|(id, _)| id.clone())
                .collect()
        };
    }
    if !auto {
        for (id, record) in s.dictionaries {
            let mut on = profile.dictionaries.contains(id);
            let label = match &record.language {
                Some(l) if !l.is_empty() => format!("{} ({l})", record.name()),
                _ => record.name().to_string(),
            };
            if ui.checkbox(&mut on, label).changed() {
                if on {
                    profile.dictionaries.push(id.clone());
                } else {
                    profile.dictionaries.retain(|d| d != id);
                }
            }
        }
    }
    let language = draft.general.study_language.clone();
    if profile == nikomiru_core::config::LanguageProfile::default() {
        draft.languages.remove(&language);
    } else {
        draft.languages.insert(language, profile);
    }
}

/// A study language's name in its own language, with its code.
fn language_name(code: &str) -> String {
    let name = match code {
        "ar" => "العربية",
        "de" => "Deutsch",
        "el" => "Ελληνικά",
        "en" => "English",
        "eo" => "Esperanto",
        "es" => "Español",
        "eu" => "Euskara",
        "fr" => "Français",
        "ga" => "Gaeilge",
        "grc" => "Ἀρχαία ἑλληνική",
        "ja" => "日本語",
        "ka" => "ქართული",
        "ko" => "한국어",
        "la" => "Latina",
        "sga" => "Goídelc",
        "sq" => "Shqip",
        "tl" => "Tagalog",
        "yi" => "ייִדיש",
        _ => code,
    };
    format!("{name} ({code})")
}

fn general_form(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config) {
    let tr = |id: &str| (s.tr)(id, &[]);
    section(ui, &tr("settings-interface"));
    form(ui, "settings-general", |ui| {
        let g = &mut draft.general;
        row(ui, &tr("settings-language"), |ui| {
            choice(
                ui,
                "settings-language",
                &mut g.ui_language,
                &[
                    ("system", tr("settings-language-system")),
                    ("en", "English".into()),
                    ("it", "Italiano".into()),
                    ("ja", "日本語".into()),
                ],
            )
        });
        row(ui, &tr("settings-theme"), |ui| {
            choice(
                ui,
                "settings-theme",
                &mut g.theme,
                &[
                    ("system", tr("settings-theme-system")),
                    ("dark", tr("settings-theme-dark")),
                    ("light", tr("settings-theme-light")),
                ],
            )
        });
        // THM-001
        row(ui, &tr("settings-palette"), |ui| {
            choice(
                ui,
                "settings-palette",
                &mut g.palette,
                &[
                    ("", tr("settings-palette-default")),
                    ("oled", tr("settings-palette-oled")),
                    ("high-contrast", tr("settings-palette-high-contrast")),
                ],
            )
        });
        row(ui, &tr("settings-accent"), |ui| {
            let mut rgb = g.accent_rgb().unwrap_or([0x35, 0x84, 0xe4]);
            let response = ui.color_edit_button_srgb(&mut rgb);
            if response.changed() {
                g.accent = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
            }
            response
        });
        row(ui, &tr("settings-scale"), |ui| {
            ui.add(
                Slider::new(&mut g.ui_scale, General::SCALES)
                    .step_by(5.0)
                    .suffix(" %"),
            )
        });
    });
    study_language(ui, s, draft);
    section(ui, &tr("settings-playback"));
    form(ui, "settings-playback", |ui| {
        row(ui, &tr("settings-seek"), |ui| {
            ui.add(Slider::new(&mut draft.player.seek_seconds, 1..=30).suffix(" s"))
        });
        // PLY-021
        row(ui, &tr("settings-fit"), |ui| {
            let names = [
                ("contain", tr("settings-fit-contain")),
                ("cover", tr("settings-fit-cover")),
                ("stretch", tr("settings-fit-stretch")),
            ];
            choice(ui, "settings-fit", &mut draft.player.fit, &names)
        });
        // PLY-025
        row(ui, &tr("settings-skip"), |ui| {
            let names = [
                ("button", tr("settings-skip-button")),
                ("auto", tr("settings-skip-auto")),
                ("off", tr("settings-skip-off")),
            ];
            choice(ui, "settings-skip", &mut draft.player.skip_marks, &names)
                .on_hover_text(tr("settings-skip-hint"))
        });
        row(ui, &tr("settings-gap-speed"), |ui| {
            let label = |speed: u8| {
                if speed == 0 {
                    tr("settings-gap-speed-off")
                } else {
                    format!("{speed}×")
                }
            };
            ComboBox::from_id_salt("settings-gap-speed")
                .selected_text(label(draft.player.gap_speed))
                .show_ui(ui, |ui| {
                    for speed in [0, 2, 3, 4] {
                        ui.selectable_value(&mut draft.player.gap_speed, speed, label(speed));
                    }
                })
                .response
                .on_hover_text(tr("settings-gap-speed-hint"))
        });
    });
    ui.checkbox(&mut draft.player.auto_next, tr("settings-auto-next"));
}

fn subtitles(
    ui: &mut Ui,
    s: &Scene<'_>,
    draft: &mut Config,
    (languages, decks): (&mut String, &mut String),
    out: &mut Vec<Command>,
) {
    let tr = |id: &str| (s.tr)(id, &[]);
    let modes = [
        ("none", tr("subtitle-secondary-shown")),
        ("blur", tr("subtitle-secondary-blur")),
        ("hidden", tr("subtitle-secondary-hidden")),
    ];
    let subs = &mut draft.subtitles;
    form(ui, "settings-subtitles", |ui| {
        row(ui, &tr("settings-sub-size"), |ui| {
            ui.add(Slider::new(&mut subs.font_size, 8.0..=200.0).step_by(1.0))
        });
        row(ui, &tr("settings-sub-languages"), |ui| {
            if languages.is_empty() {
                *languages = subs.preferred_languages.join(", ");
            }
            let response = ui.add(TextEdit::singleline(languages).desired_width(240.0));
            if response.changed() {
                subs.preferred_languages = languages
                    .split([',', ' '])
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            response
        });
        row(ui, &tr("settings-sub-obscure"), |ui| {
            choice(ui, "settings-sub-obscure", &mut subs.obscure, &modes)
        });
        row(ui, &tr("settings-sub-secondary-obscure"), |ui| {
            choice(
                ui,
                "settings-sub-secondary-obscure",
                &mut subs.secondary_obscure,
                &modes,
            )
        });
        row(ui, &tr("settings-sub-secondary-position"), |ui| {
            choice(
                ui,
                "settings-sub-secondary-position",
                &mut subs.secondary_position,
                &[
                    ("top", tr("settings-position-top")),
                    ("bottom", tr("settings-position-bottom")),
                ],
            )
        });
    });
    // SUB-022
    ui.checkbox(&mut subs.reveal_on_hover, tr("settings-sub-reveal"));
    hint(ui, &tr("settings-sub-hint"));
    ui.checkbox(&mut subs.respect_ass_styles, tr("settings-sub-ass"));
    // SUB-028
    ui.checkbox(&mut subs.read_graphic, tr("settings-sub-read-graphic"));
    hint(ui, &tr("settings-sub-read-graphic-hint"));
    // the words of the subtitles (LKP-051, LKP-061)
    ui.checkbox(&mut subs.furigana, tr("settings-sub-furigana"));
    ui.checkbox(&mut subs.mark_mined, tr("settings-sub-mark-mined"));
    hint(ui, &tr("settings-sub-words-hint"));
    // KNW-002, KNW-004
    ui.checkbox(&mut subs.word_colors, tr("settings-sub-word-colors"));
    hint(ui, &tr("settings-sub-word-colors-hint"));
    ui.add_enabled(
        subs.furigana,
        egui::Checkbox::new(
            &mut subs.furigana_unknown_only,
            tr("settings-sub-furigana-unknown-only"),
        ),
    );
    // LKP-062
    ui.checkbox(&mut subs.pitch_colors, tr("settings-sub-pitch-colors"));
    hint(ui, &tr("settings-sub-pitch-colors-hint"));
    // KNW-011, KNW-012: help only where a word is new
    ui.add_enabled_ui(subs.word_colors, |ui| {
        form(ui, "settings-known-lines", |ui| {
            row(ui, &tr("settings-sub-known-lines"), |ui| {
                choice(
                    ui,
                    "settings-sub-known-lines",
                    &mut subs.known_lines,
                    &modes,
                )
            });
        });
        ui.checkbox(
            &mut subs.auto_pause_new_only,
            tr("settings-sub-pause-new-only"),
        );
    });
    // SUB-026, SUB-065
    section(ui, &tr("settings-line-end"));
    ui.checkbox(&mut subs.auto_pause, tr("settings-line-pause"));
    ui.add_enabled_ui(subs.auto_pause, |ui| {
        ui.checkbox(&mut subs.listen_first, tr("settings-listen-first"));
        ui.checkbox(&mut subs.dictation, tr("listen-dictation"))
            .on_hover_text(tr("listen-dictation-hint"));
        form(ui, "settings-line-end", |ui| {
            row(ui, &tr("settings-line-repeats"), |ui| {
                ui.add(Slider::new(
                    &mut subs.line_repeats,
                    0..=nikomiru_core::config::SubtitlesConfig::MAX_LINE_REPEATS,
                ))
            });
            row(ui, &tr("settings-line-wait"), |ui| {
                ui.add(Slider::new(
                    &mut subs.line_wait,
                    0..=nikomiru_core::config::SubtitlesConfig::MAX_LINE_WAIT,
                ))
            });
        });
    });
    hint(ui, &tr("settings-line-end-hint"));
    // KNW-005, KNW-006
    section(ui, &tr("settings-known-words"));
    form(ui, "settings-known-words", |ui| {
        row(ui, &tr("settings-known-decks"), |ui| {
            if decks.is_empty() {
                *decks = subs.known_decks.join(", ");
            }
            let response = ui.add(TextEdit::singleline(decks).desired_width(240.0));
            if response.changed() {
                subs.known_decks = decks
                    .split(',')
                    .map(str::trim)
                    .filter(|d| !d.is_empty())
                    .map(str::to_string)
                    .collect();
            }
            response
        });
        row(ui, &tr("settings-known-field"), |ui| {
            ui.add(TextEdit::singleline(&mut subs.known_field).desired_width(160.0))
        });
    });
    hint(ui, &tr("settings-known-hint"));
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("settings-known-read")).clicked() {
            out.push(Command::KnownFromAnki);
        }
        if ui.button(tr("words-import")).clicked() {
            out.push(Command::WordsImport);
        }
        if ui.button(tr("words-export")).clicked() {
            out.push(Command::WordsExport);
        }
    });
    hint(ui, &tr("words-list-hint"));
}

/// A colour with its opacity, written as `#rrggbbaa`.
fn rgba_button(ui: &mut Ui, value: &mut String, default: &str) -> Response {
    let mut c = parse_rgba(value)
        .or_else(|| parse_rgba(default))
        .unwrap_or_default();
    let response = ui.color_edit_button_srgba_unmultiplied(&mut c);
    if response.changed() {
        *value = rgba_text(c);
    }
    response
}

/// The subtitles' look, with its preview (SUB-021, LKP-052), and the list's
/// size (SUB-023).
fn look(
    ui: &mut Ui,
    s: &Scene<'_>,
    draft: &mut Config,
    sample: &crate::subtitles::Subtitles,
    preview: &mut overlay::State,
) {
    let tr = |id: &str| (s.tr)(id, &[]);
    let d = SubtitlesConfig::default();
    let subs = &mut draft.subtitles;
    section(ui, &tr("settings-sub-look"));
    form(ui, "settings-sub-look", |ui| {
        // SUB-024: the installed families with Japanese characters
        row(ui, &tr("settings-sub-font"), |ui| {
            let families = super::theme::japanese_families();
            if families.is_none() {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(200));
            }
            let mut options: Vec<(&str, String)> = vec![("", tr("settings-sub-font-default"))];
            let current = subs.font.clone();
            let listed = families.unwrap_or_default();
            if !current.is_empty() && !listed.contains(&current) {
                options.push((current.as_str(), current.clone()));
            }
            options.extend(listed.iter().map(|f| (f.as_str(), f.clone())));
            choice(ui, "settings-sub-font", &mut subs.font, &options)
        });
        row(ui, &tr("settings-sub-furigana-size"), |ui| {
            ui.add(
                Slider::new(&mut subs.furigana_size, SubtitlesConfig::FURIGANA_SIZES).suffix(" %"),
            )
        });
        row(ui, &tr("settings-sub-text-color"), |ui| {
            let mut rgb = nikomiru_core::config::parse_rgb(&subs.text_color).unwrap_or([0xff; 3]);
            let response = ui.color_edit_button_srgb(&mut rgb);
            if response.changed() {
                subs.text_color = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
            }
            response
        });
        row(ui, &tr("settings-sub-bold"), |ui| {
            ui.checkbox(&mut subs.bold, "")
        });
        row(ui, &tr("settings-sub-outline"), |ui| {
            ui.horizontal(|ui| {
                rgba_button(ui, &mut subs.outline_color, &d.outline_color);
                ui.add(
                    Slider::new(&mut subs.outline_width, SubtitlesConfig::OUTLINE_WIDTHS)
                        .step_by(0.5)
                        .suffix(" px"),
                )
            })
            .inner
        });
        row(ui, &tr("settings-sub-shadow"), |ui| {
            rgba_button(ui, &mut subs.shadow_color, &d.shadow_color)
        });
        row(ui, &tr("settings-sub-box"), |ui| {
            rgba_button(ui, &mut subs.box_color, &d.box_color)
        });
        row(ui, &tr("settings-sub-position"), |ui| {
            choice(
                ui,
                "settings-sub-position",
                &mut subs.position,
                &[
                    ("bottom", tr("settings-sub-edge-bottom")),
                    ("top", tr("settings-sub-edge-top")),
                ],
            )
        });
        row(ui, &tr("settings-sub-margin"), |ui| {
            ui.add(
                Slider::new(&mut subs.margin, SubtitlesConfig::MARGINS)
                    .step_by(5.0)
                    .suffix(" px"),
            )
        });
    });
    hint(ui, &tr("settings-sub-look-hint"));
    overlay::preview(ui, overlay::Appearance::of(subs), sample, preview);
    section(ui, &tr("settings-sub-list"));
    form(ui, "settings-sub-list", |ui| {
        row(ui, &tr("settings-sub-list-text"), |ui| {
            ui.add(
                Slider::new(&mut subs.list_text_size, SubtitlesConfig::LIST_TEXT_SIZES)
                    .step_by(1.0)
                    .suffix(" pt"),
            )
        });
        row(ui, &tr("settings-sub-list-width"), |ui| {
            ui.add(
                Slider::new(&mut subs.list_width, SubtitlesConfig::LIST_WIDTHS)
                    .step_by(10.0)
                    .suffix(" pt"),
            )
        });
    });
}

fn lookup(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config) {
    let tr = |id: &str| (s.tr)(id, &[]);
    form(ui, "settings-lookup", |ui| {
        row(ui, &tr("settings-pause-lookup"), |ui| {
            let result = egui::ComboBox::from_id_salt("pause-lookup-rule")
                .selected_text(tr(&format!("settings-pause-{}", draft.lookup.pause_lookup)))
                .show_ui(ui, |ui| {
                    for (value, key) in [
                        ("off", "settings-pause-off"),
                        ("unknown", "settings-pause-unknown"),
                        ("kanji", "settings-pause-kanji"),
                    ] {
                        ui.selectable_value(&mut draft.lookup.pause_lookup, value.into(), tr(key));
                    }
                });
            result.response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::ComboBox, true, tr("settings-pause-lookup"))
            });
            result.response
        });
        row(ui, &tr("settings-lookup-results"), |ui| {
            ui.add(Slider::new(&mut draft.lookup.max_results, 1..=50))
        });
        let (widths, heights) = (
            nikomiru_core::config::PopupConfig::WIDTHS,
            nikomiru_core::config::PopupConfig::HEIGHTS,
        );
        row(ui, &tr("settings-popup-width"), |ui| {
            ui.add(
                Slider::new(&mut draft.popup.max_width, widths)
                    .step_by(10.0)
                    .logarithmic(true)
                    .suffix(" pt"),
            )
        });
        row(ui, &tr("settings-popup-height"), |ui| {
            ui.add(
                Slider::new(&mut draft.popup.max_height, heights)
                    .step_by(10.0)
                    .logarithmic(true)
                    .suffix(" pt"),
            )
        });
    });
    ui.label(tr("settings-pause-hint"));
    ui.checkbox(
        &mut draft.lookup.hover_without_modifier,
        tr("settings-lookup-hover"),
    );
    ui.checkbox(
        &mut draft.lookup.resume_on_leave,
        tr("settings-lookup-resume"),
    );
}

/// A path the user can select and copy.
fn path_row(ui: &mut Ui, label: &str, path: &Path, copy: &str) {
    let label = ui.label(label);
    ui.horizontal(|ui| {
        let text = path.display().to_string();
        ui.add(egui::Label::new(RichText::new(&text).monospace()).selectable(true))
            .labelled_by(label.id);
        if ui.small_button(copy).clicked() {
            ui.ctx().copy_text(text);
        }
    });
    ui.end_row();
}

fn advanced(ui: &mut Ui, s: &Scene<'_>, draft: &mut Config) {
    let tr = |id: &str| (s.tr)(id, &[]);
    form(ui, "settings-advanced", |ui| {
        row(ui, &tr("settings-pdftotext"), |ui| {
            ui.add(TextEdit::singleline(&mut draft.paths.pdftotext).desired_width(360.0))
        });
        row(ui, &tr("settings-ffmpeg"), |ui| {
            ui.add(
                TextEdit::singleline(&mut draft.paths.ffmpeg)
                    .hint_text(tr("settings-ffmpeg-hint"))
                    .desired_width(360.0),
            )
        });
    });
    form(ui, "settings-web-video", |ui| {
        row(ui, &tr("settings-yt-dlp"), |ui| {
            ui.add(
                TextEdit::singleline(&mut draft.paths.yt_dlp)
                    .hint_text(tr("settings-yt-dlp-hint"))
                    .desired_width(360.0),
            )
        });
    });
    form(ui, "settings-deno", |ui| {
        row(ui, &tr("settings-deno"), |ui| {
            ui.add(TextEdit::singleline(&mut draft.paths.deno).desired_width(360.0))
        });
    });
    // SUB-062, SHD-001: speech read on this computer
    section(ui, &tr("settings-speech"));
    form(ui, "settings-speech", |ui| {
        row(ui, &tr("settings-whisper"), |ui| {
            ui.add(
                TextEdit::singleline(&mut draft.paths.whisper)
                    .hint_text(tr("settings-whisper-hint"))
                    .desired_width(360.0),
            )
        });
        row(ui, &tr("settings-speech-model"), |ui| {
            ui.add(
                TextEdit::singleline(&mut draft.speech.model)
                    .hint_text(tr("settings-speech-model-hint"))
                    .desired_width(360.0),
            )
        });
        row(ui, &tr("settings-speech-language"), |ui| {
            ui.add(TextEdit::singleline(&mut draft.speech.language).desired_width(80.0))
        });
        row(ui, &tr("settings-speech-threads"), |ui| {
            ui.add(egui::DragValue::new(&mut draft.speech.threads).range(0..=64))
        });
        row(ui, &tr("settings-microphone"), |ui| {
            ui.add(
                TextEdit::singleline(&mut draft.speech.microphone)
                    .hint_text(nikomiru_media::speech::default_input())
                    .desired_width(360.0),
            )
        });
    });
    hint(ui, &tr("settings-speech-hint"));
    hint(ui, &tr("settings-next-start"));
    section(ui, &tr("settings-folders"));
    form(ui, "settings-folders", |ui| {
        let copy = tr("settings-copy");
        path_row(ui, &tr("settings-config-file"), s.config_file, &copy);
        path_row(ui, &tr("settings-logs"), s.logs_dir, &copy);
    });
    hint(ui, &tr("settings-mpv-hint"));
}

/// The updates of the About tab (UPD-001…UPD-004): asked for, never by
/// themselves.
fn update_section(
    ui: &mut Ui,
    s: &Scene<'_>,
    (state, owner, configured): (&crate::updates::State, crate::updates::Owner, bool),
    out: &mut Vec<Command>,
) {
    use crate::updates::Owner;
    let tr = |id: &str| (s.tr)(id, &[]);
    section(ui, &tr("updates-title"));
    let mut channel = s.saved.updates.channel.clone();
    form(ui, "updates", |ui| {
        row(ui, &tr("updates-channel"), |ui| {
            choice(
                ui,
                "updates-channel",
                &mut channel,
                &[
                    ("stable", tr("updates-channel-stable")),
                    ("beta", tr("updates-channel-beta")),
                ],
            )
        });
    });
    if channel != s.saved.updates.channel {
        out.push(Command::UpdateChannel(channel));
    }
    let busy = state.checking || state.downloading.is_some() || state.installing;
    ui.horizontal(|ui| {
        if ui
            .add_enabled(configured && !busy, Button::new(tr("updates-check")))
            .clicked()
        {
            out.push(Command::UpdateCheck);
        }
        if busy {
            ui.spinner();
        }
    });
    if !configured {
        hint(ui, &tr("updates-unconfigured"));
    }
    if state.up_to_date {
        ui.label(tr("updates-up-to-date"));
    }
    if let Some(a) = &state.available {
        ui.label((s.tr)(
            "updates-available",
            &[
                ("version", a.release.clone()),
                ("date", a.published.clone()),
            ],
        ));
        if ui.link(tr("updates-notes")).clicked() {
            out.push(Command::OpenExternal(a.notes_url.clone()));
        }
        match owner {
            Owner::Portable if state.installed.is_none() => {
                ui.horizontal(|ui| {
                    if state.downloaded.is_none() {
                        let size = a.artifact.as_ref().map_or(0, |x| x.bytes >> 20);
                        if ui
                            .add_enabled(
                                a.artifact.is_some() && !busy,
                                Button::new((s.tr)(
                                    "updates-download",
                                    &[("size", size.to_string())],
                                )),
                            )
                            .clicked()
                        {
                            out.push(Command::UpdateDownload);
                        }
                    } else if ui
                        .add_enabled(!busy, Button::new(tr("updates-install")))
                        .clicked()
                    {
                        out.push(Command::UpdateInstall);
                    }
                });
                if let Some((done, total)) = state.downloading {
                    let total = total.map_or_else(|| "?".into(), |t| (t >> 20).to_string());
                    ui.label((s.tr)(
                        "updates-downloading",
                        &[("done", (done >> 20).to_string()), ("total", total)],
                    ));
                }
            }
            Owner::Portable => {}
            Owner::Flatpak => hint(ui, &tr("updates-flatpak")),
            Owner::Package => hint(ui, &tr("updates-package")),
            Owner::ReadOnly => hint(ui, &tr("updates-read-only")),
        }
    }
    if let Some(version) = &state.installed {
        ui.label((s.tr)("updates-installed", &[("version", version.clone())]));
    }
    if let Some(error) = &state.error {
        ui.colored_label(palette::current().bad, error);
    }
}

fn about(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = |id: &str| (s.tr)(id, &[]);
    ui.label(
        RichText::new(format!("Nikomiru {}", env!("CARGO_PKG_VERSION")))
            .size(22.0)
            .family(theme::bold()),
    );
    hint(ui, &tr("about-tagline"));
    if let Some(updates) = s.updates {
        update_section(ui, s, updates, out);
    }
    ui.horizontal(|ui| {
        ui.label(tr("about-license"));
        if ui.link("GPL-3.0-only").clicked() {
            out.push(Command::OpenExternal(LICENSE.into()));
        }
    });
    if ui.link(REPOSITORY).clicked() {
        out.push(Command::OpenExternal(REPOSITORY.into()));
    }
    section(ui, &tr("about-credits"));
    hint(ui, &tr("about-derived"));
    section(ui, &tr("about-third-party"));
    match &s.licenses {
        Some(path) => {
            form(ui, "about-licenses", |ui| {
                path_row(
                    ui,
                    &tr("about-third-party-file"),
                    path,
                    &tr("settings-copy"),
                );
            });
        }
        None => hint(ui, &tr("about-third-party-missing")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Id;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use nikomiru_core::config::Section;

    struct Test {
        tab: SettingsTab,
        saved: Config,
        licenses: Option<PathBuf>,
        state: State,
        out: Vec<Command>,
        leave: Leave,
        updates: Option<(crate::updates::State, crate::updates::Owner, bool)>,
    }

    fn harness(tab: SettingsTab, saved: Config) -> Harness<'static, Test> {
        Harness::builder()
            .with_size(vec2(1280.0, 900.0))
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, t: &mut Test| {
                    let _ = ui.interact(ui.max_rect(), Id::unique("video"), egui::Sense::click());
                    let tr = |id: &str, _: &[(&str, String)]| id.to_string();
                    let scene = Scene {
                        tab: t.tab,
                        saved: &t.saved,
                        status: None,
                        config_file: Path::new("/home/u/.config/nikomiru/config.toml"),
                        logs_dir: Path::new("/home/u/.local/state/nikomiru/logs"),
                        licenses: t.licenses.clone(),
                        capture: (false, None),
                        shortcut_preview: None,
                        dictionaries: &[],
                        shaders: (false, false, false),
                        updates: t.updates.as_ref().map(|(st, o, c)| (st, *o, *c)),
                        tr: &tr,
                    };
                    let leave = draw(ui.ctx(), &scene, &mut t.state, &mut t.out);
                    if leave != Leave::Stay {
                        t.leave = leave;
                    }
                },
                Test {
                    tab,
                    saved,
                    licenses: None,
                    state: State::default(),
                    out: Vec::new(),
                    leave: Leave::Stay,
                    updates: None,
                },
            )
    }

    // T-SUB-062, T-SHD-001: whisper.cpp, its model and the microphone are
    // Advanced settings, saved together with the paths.
    #[test]
    fn the_speech_settings_are_saved_with_the_paths() {
        let mut h = harness(SettingsTab::Advanced, Config::default());
        h.run();
        for (label, text) in [
            ("settings-whisper", "/opt/whisper"),
            ("settings-speech-model", "/m/ggml-small.bin"),
            ("settings-microphone", "alsa:hw:1"),
        ] {
            h.get_by_label(label).focus();
            h.run();
            h.get_by_label(label).type_text(text);
            h.run();
        }
        h.get_by_label("settings-save").click();
        h.run();
        match h.state().out.as_slice() {
            [Command::SettingsSave(Section::Advanced, c)] => {
                assert_eq!(c.paths.whisper, "/opt/whisper");
                assert_eq!(c.speech.model, "/m/ggml-small.bin");
                assert_eq!(c.speech.microphone, "alsa:hw:1");
                assert_eq!(c.speech.language, "ja");
            }
            other => panic!("{other:?}"),
        }
    }

    // T-GDL-001, T-GDL-004: the accessible optional rule remains a draft until explicit Save.
    #[test]
    fn paused_lookup_rule_is_named_and_saved_explicitly() {
        let mut h = harness(SettingsTab::Lookup, Config::default());
        h.run();
        h.get_by_label("settings-pause-lookup").click();
        h.run();
        h.get_by_label("settings-pause-unknown").click();
        h.run();
        assert!(h.state().out.is_empty());
        h.get_by_label("settings-save").click();
        h.run();
        assert!(
            matches!(h.state().out.as_slice(),[Command::SettingsSave(Section::Lookup,c)] if c.lookup.pause_lookup=="unknown")
        );
    }

    // T-LNG-004: the active language's profile is edited in the draft and saved explicitly.
    #[test]
    fn the_study_profile_is_saved_explicitly() {
        let mut saved = Config::default();
        saved.general.study_language = "en".into();
        let mut h = harness(SettingsTab::General, saved);
        h.run();
        h.get_by_label("settings-study-readings").click();
        h.run();
        assert!(h.state().out.is_empty());
        h.get_by_label("settings-save").click();
        h.run();
        let [Command::SettingsSave(Section::General, draft)] = &h.state().out[..] else {
            panic!("{:?}", h.state().out);
        };
        assert!(!draft.languages["en"].readings);
        assert_eq!(draft.languages["en"].segmentation, "dictionary");
        assert!(!draft.languages.contains_key("ja"));
    }

    // T-SET-006: Reset puts the tab's keys back in the draft, Save sends them
    #[test]
    fn the_general_tab_resets_and_saves() {
        let mut saved = Config::default();
        saved.general.theme = "light".into();
        saved.general.ui_scale = 150;
        saved.player.seek_seconds = 10;
        saved.subtitles.font_size = 50.0;
        let mut h = harness(SettingsTab::General, saved);
        h.run();
        h.get_by_label("settings-reset").click();
        h.run();
        h.get_by_label("settings-save").click();
        h.run();
        let [Command::SettingsSave(Section::General, draft)] = &h.state().out[..] else {
            panic!("{:?}", h.state().out);
        };
        assert_eq!(draft.general.theme, "system");
        assert_eq!(
            (draft.general.ui_scale, draft.player.seek_seconds),
            (100, 3)
        );
        // another tab's keys are not the General tab's to reset
        assert_eq!(draft.subtitles.font_size, 50.0);
        h.get_by_label("settings-close").click();
        h.run();
        assert_eq!(h.state().leave, Leave::Close);
        // the tabs lead to one another
        h.get_by_label("settings-shortcuts").click();
        h.run();
        assert_eq!(h.state().leave, Leave::To(SettingsTab::Shortcuts));
    }

    // T-UPD-003: checks are explicit; a package-owned install only gets directions.
    // T-APP-004
    #[test]
    fn the_default_player_is_asked_for_with_a_button() {
        let mut h = harness(SettingsTab::General, Config::default());
        h.run();
        h.get_by_label("default-player-set").scroll_to_me();
        h.run();
        h.get_by_label("default-player-set").click();
        h.run();
        assert!(matches!(&h.state().out[..], [Command::DefaultPlayer]));
    }

    #[test]
    fn updates_are_explicit_and_respect_packages() {
        use crate::updates::{Available, Owner, State as U};
        let mut h = harness(SettingsTab::About, Config::default());
        h.state_mut().updates = Some((U::default(), Owner::Package, true));
        h.run();
        assert!(h.state().out.is_empty(), "nothing by itself");
        h.get_by_label("updates-check").click();
        h.run();
        assert!(matches!(h.state().out[..], [Command::UpdateCheck]));
        h.state_mut().out.clear();
        let available = Available {
            release: "9.0.0".into(),
            published: "2026-11-16".into(),
            notes_url: "https://example.org".into(),
            artifact: None,
        };
        h.state_mut().updates = Some((
            U {
                available: Some(available),
                ..U::default()
            },
            Owner::Package,
            true,
        ));
        h.run();
        h.get_by_label("updates-package");
        assert!(h.query_by_label("updates-install").is_none());
        // a build without a key cannot check
        h.state_mut().updates = Some((U::default(), Owner::Portable, false));
        h.run();
        use egui_kittest::kittest::NodeT;
        assert!(
            h.get_by_label("updates-check")
                .accesskit_node()
                .is_disabled()
        );
    }

    #[test]
    fn about_shows_the_version_and_the_licenses() {
        let mut h = harness(SettingsTab::About, Config::default());
        h.run();
        h.get_by_label(&format!("Nikomiru {}", env!("CARGO_PKG_VERSION")));
        h.get_by_label("about-third-party-missing");
        h.get_by_label("GPL-3.0-only").click();
        h.run();
        assert!(matches!(&h.state().out[..], [Command::OpenExternal(url)] if url == LICENSE));
        // nothing to save or reset
        assert!(h.query_by_label("settings-save").is_none());
        // where the package put the third-party licenses (M8)
        h.state_mut().licenses =
            Some("/app/share/licenses/nikomiru/THIRD_PARTY_LICENSES.html".into());
        h.run();
        h.get_by_label("/app/share/licenses/nikomiru/THIRD_PARTY_LICENSES.html");
        assert!(h.query_by_label("about-third-party-missing").is_none());
    }
}
