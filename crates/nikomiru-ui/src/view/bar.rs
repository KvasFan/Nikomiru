// SPDX-License-Identifier: GPL-3.0-only

//! The control bar (PLY-001, PLY-003, PLY-004): progress, with the time and a
//! thumbnail under the pointer (PLY-014), play/pause, time, volume, speed,
//! audio track, the subtitle menu, the dictionaries page, open and
//! fullscreen. It fades with the controls; its buttons never take the
//! keyboard, so Space stays play/pause.

use egui::{
    Align2, Area, Button, Color32, ComboBox, Frame, Id, Margin, Order, RichText, Role, Slider,
    WidgetInfo, pos2,
};
use nikomiru_player::player::Chapter;

use super::palette;
use super::settings::SettingsTab;
use super::{Dialog, View};
use crate::session::Session;
use crate::shortcuts::Action;
use crate::subtitles::{Obscure, clock};
use crate::ui::Command;

/// The subtitle encodings that can be forced (SUB-005); "" is automatic.
const ENCODINGS: [&str; 7] = ["", "UTF-8", "CP932", "EUC-JP", "GB18030", "BIG5", "CP1252"];

/// What the bar keeps between frames.
#[derive(Default)]
pub(crate) struct State {
    /// The bar's height, for the subtitles above it.
    pub height: f32,
    /// Where the progress slider was drawn last (the harness points at it).
    pub progress: Option<egui::Rect>,
    /// Where the "more" button of a narrow bar was drawn last (PLY-024).
    pub more: Option<egui::Rect>,
    /// The window's width the wide bar needs, as measured last.
    wide_width: f32,
    /// How wide the controls at the bar's right were last drawn: the
    /// chapter's name takes only the room left of them.
    pub right_width: f32,
    /// The entries of its menu, by name, while it is open.
    pub menu: Vec<(String, egui::Rect)>,
    /// The position while the progress slider is dragged: the slider does not
    /// follow mpv meanwhile.
    seek: Option<f64>,
    /// The volume while its slider is dragged.
    volume: Option<f64>,
    /// The step of the progress bar under the pointer, last told the
    /// session (PLY-014).
    hovered: Option<i64>,
    /// The thumbnail shown, by its file's generation and step.
    thumbnail: Option<((u64, i64), egui::TextureHandle)>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("height", &self.height)
            .field("seek", &self.seek)
            .field("hovered", &self.hovered)
            .finish_non_exhaustive()
    }
}

fn named(response: &egui::Response, enabled: bool, name: &str) {
    let name = name.to_string();
    response.widget_info(move || WidgetInfo::labeled(Role::Button, enabled, &name));
}

/// A button with a glyph, a tooltip and an accessible name (NFR-A11Y-01).
fn icon(ui: &mut egui::Ui, enabled: bool, glyph: &str, name: &str) -> bool {
    let response = ui
        .add_enabled(
            enabled,
            Button::new(RichText::new(glyph).size(16.0)).min_size(egui::vec2(34.0, 30.0)),
        )
        .on_hover_text(name);
    named(&response, enabled, name);
    response.clicked()
}

fn track_label(s: &Session, t: &nikomiru_player::player::Track) -> String {
    let mut label = t
        .lang
        .clone()
        .unwrap_or_else(|| s.translator().tr("track-unknown-language", &[]));
    if let Some(title) = &t.title {
        label.push_str(" — ");
        label.push_str(title);
    }
    if let Some(n) = t.channels {
        label.push_str(&format!(" ({n} ch)"));
    }
    label
}

/// The label of an entry of the subtitle menu (`Session::subtitle_menu`).
fn source_label(source: &serde_json::Value) -> String {
    let text = |k: &str| source.get(k).and_then(|v| v.as_str()).unwrap_or("");
    if text("kind") == "file" {
        return text("name").to_string();
    }
    let codec = text("codec");
    let parts: Vec<String> = [
        text("name").to_string(),
        text("lang").to_string(),
        text("title").to_string(),
        if codec.is_empty() {
            String::new()
        } else {
            format!("({codec})")
        },
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect();
    let label = parts.join(" · ");
    match text("kind") {
        "bitmap" => format!("🖼 {label}"),
        // SUB-028
        "read" => format!("🖼 {label} → {}", text("note")),
        _ => label,
    }
}

fn subtitle_menu(ui: &mut egui::Ui, s: &Session, view: &mut View, out: &mut Vec<Command>) {
    let tr = |id: &str| s.translator().tr(id, &[]);
    if let Some((text, fraction)) = s.graphic_read_status() {
        super::ocr_progress::show(ui, &text, fraction, &tr("sub-reading-cancel"), out);
        ui.separator();
    }
    if ui
        .add_enabled(
            s.subtitle_export_ready(),
            egui::Button::new(tr("sub-export")),
        )
        .clicked()
    {
        out.push(Command::SubtitleExport);
        ui.close();
    }
    let current = s.subs.source.as_ref().map(|x| x.key()).unwrap_or_default();
    if ui
        .selectable_label(current.is_empty(), tr("subtitles-off"))
        .clicked()
    {
        out.push(Command::SelectSubtitles("off".into()));
        ui.close();
    }
    if let serde_json::Value::Array(sources) = s.subtitle_menu() {
        for source in &sources {
            let key = source.get("key").and_then(|k| k.as_str()).unwrap_or("");
            if ui
                .selectable_label(key == current, source_label(source))
                .clicked()
            {
                out.push(Command::SelectSubtitles(key.to_string()));
                ui.close();
            }
        }
    }
    ui.separator();
    if ui.button(tr("subtitle-open-file")).clicked() {
        view.dialog = Some(Dialog::Subtitles);
        ui.close();
    }
    // MET-009
    if ui.button(tr("subtitle-search-online")).clicked() {
        view.open_online_page(out);
        ui.close();
    }
    // SUB-017: a second text track, e.g. a translation
    ui.menu_button(tr("subtitle-secondary"), |ui| {
        let current = s
            .secondary
            .source
            .as_ref()
            .map(|x| x.key())
            .unwrap_or_default();
        if ui
            .selectable_label(current.is_empty(), tr("subtitles-off"))
            .clicked()
        {
            out.push(Command::SelectSecondary("off".into()));
            ui.close();
        }
        if let serde_json::Value::Array(sources) = s.subtitle_menu() {
            for source in sources.iter().filter(|x| x["kind"] != "bitmap") {
                let key = source.get("key").and_then(|k| k.as_str()).unwrap_or("");
                if ui
                    .selectable_label(key == current, source_label(source))
                    .clicked()
                {
                    out.push(Command::SelectSecondary(key.to_string()));
                    ui.close();
                }
            }
        }
        ui.separator();
        for (mode, label) in [
            (Obscure::None, "subtitle-secondary-shown"),
            (Obscure::Blur, "subtitle-secondary-blur"),
            (Obscure::Hidden, "subtitle-secondary-hidden"),
        ] {
            if ui
                .selectable_label(s.secondary.mode == mode, tr(label))
                .clicked()
            {
                out.push(Command::SecondaryObscure(mode));
                ui.close();
            }
        }
    });
    super::condense::menu(
        ui,
        &|id, args| s.translator().tr(id, args),
        crate::condense::Target::Current,
        s.audio_export.running.is_some(),
        out,
    );
    // SUB-062: subtitles read from the speech by whisper.cpp
    if let Some((text, fraction)) = s.speech_status() {
        super::ocr_progress::show_with(
            ui,
            &text,
            fraction,
            &tr("speech-cancel"),
            Command::SpeechCancel,
            out,
        );
    } else if ui.button(tr("speech-generate")).clicked() {
        out.push(Command::SpeechGenerate);
        ui.close();
    }
    // M121…M125
    if ui
        .selectable_label(s.line_tools.open, tr("line-tools"))
        .clicked()
    {
        out.push(Command::LineTools(!s.line_tools.open));
        ui.close();
    }
    // ANK-056
    if ui
        .add_enabled(!current.is_empty(), egui::Button::new(tr("card-update")))
        .clicked()
    {
        out.push(Command::Card(crate::card_update::CardCommand::Open));
        ui.close();
    }
    // SUB-018
    if ui
        .add_enabled(!current.is_empty(), egui::Button::new(tr("subtitle-align")))
        .clicked()
    {
        out.push(Command::AlignSubtitles);
        ui.close();
    }
    // SUB-064
    if ui
        .add_enabled(
            s.sections_ready(),
            egui::Button::selectable(s.sections_open, tr("subtitle-align-sections")),
        )
        .clicked()
    {
        out.push(Command::Sections(crate::ui::SectionsCommand::Open(
            !s.sections_open,
        )));
        ui.close();
    }
    if ui
        .selectable_label(s.subs.disabled, format!("{}  (V)", tr("subtitles-disable")))
        .clicked()
    {
        out.push(Command::Action(Action::SubToggle));
        ui.close();
    }
    // SUB-027
    if ui
        .selectable_label(s.moving_subtitles().is_some(), tr("subtitles-move"))
        .clicked()
    {
        out.push(Command::MoveSubtitles);
        ui.close();
    }
    // SUB-026
    if ui
        .selectable_label(
            s.config().subtitles.auto_pause,
            format!("{}  (Shift+P)", tr("subtitles-auto-pause")),
        )
        .clicked()
    {
        out.push(Command::Action(Action::SubAutoPause));
        ui.close();
    }
    // SUB-066
    ui.menu_button(tr("listen-title"), |ui| {
        super::listening_card::choices(
            ui,
            &s.config().subtitles,
            &|id, args| s.translator().tr(id, args),
            out,
        );
    });
    let detected = s
        .subs
        .encoding
        .as_deref()
        .map(|e| s.encoding_label(e))
        .unwrap_or_default();
    let title = if detected.is_empty() {
        tr("subtitle-encoding")
    } else {
        format!("{}: {detected}", tr("subtitle-encoding"))
    };
    let forced = s.subs.forced_encoding.clone().unwrap_or_default();
    ui.menu_button(title, |ui| {
        for e in ENCODINGS {
            let label = if e.is_empty() {
                if forced.is_empty() && !detected.is_empty() {
                    format!("{} — {detected}", tr("encoding-auto"))
                } else {
                    tr("encoding-auto")
                }
            } else {
                s.encoding_label(e)
            };
            if ui.selectable_label(forced == e, label).clicked() {
                out.push(Command::ForceEncoding(e.to_string()));
                ui.close();
            }
        }
    });
    if ui.button(tr("subtitle-list")).clicked() {
        view.sub_list_open = !view.sub_list_open;
        ui.close();
    }
}

/// The chapter at `seconds` (PLY-019): the last one that has started.
fn chapter_at(chapters: &[Chapter], seconds: f64) -> Option<usize> {
    chapters.iter().rposition(|c| c.time <= seconds)
}

/// The name of chapter `index`: its title, or its number.
fn chapter_name(s: &Session, chapters: &[Chapter], index: usize) -> String {
    chapters
        .get(index)
        .and_then(|c| c.title.clone())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| {
            s.translator()
                .tr("chapter-n", &[("n", (index + 1).to_string())])
        })
}

/// The places of the chapters on the rail, from 0 to 1: the first one, at
/// the start of the video, shows nothing.
/// The time in the control bar: played, or left with a minus (PLY-020),
/// then the duration.
fn time_text(position: f64, duration: f64, left: bool) -> String {
    let ms = |seconds: f64| (seconds * 1000.0) as i64;
    let now = if left {
        format!("-{}", clock(ms((duration - position).max(0.0))))
    } else {
        clock(ms(position))
    };
    format!("{now} / {}", clock(ms(duration)))
}

fn chapter_marks(chapters: &[Chapter], duration: f64) -> Vec<f32> {
    chapters
        .iter()
        .filter(|c| c.time > 0.0 && c.time < duration)
        .map(|c| (c.time / duration) as f32)
        .collect()
}

/// The list of chapters: a click goes to one (PLY-019).
fn chapter_menu(ui: &mut egui::Ui, s: &Session, out: &mut Vec<Command>) {
    let v = &s.view;
    // PLY-025
    if s.skip_known() {
        let mut on = !s.skip.record.off;
        if ui
            .checkbox(&mut on, s.translator().tr("skip-here", &[]))
            .changed()
        {
            out.push(Command::SkipOff(!on));
        }
        ui.separator();
    }
    let current = chapter_at(&v.chapters, v.time_pos);
    for (index, chapter) in v.chapters.iter().enumerate() {
        let label = format!(
            "{}  {}",
            clock((chapter.time * 1000.0) as i64),
            chapter_name(s, &v.chapters, index)
        );
        if ui.selectable_label(current == Some(index), label).clicked() {
            out.push(Command::SeekTo(chapter.time));
            ui.close();
        }
    }
}

/// The time under the pointer over the progress bar, and its thumbnail once
/// made (PLY-014).
fn preview(
    ctx: &egui::Context,
    s: &Session,
    bar: &mut State,
    slider: &egui::Response,
    duration: f64,
    out: &mut Vec<Command>,
) {
    let Some(pointer) = slider.hover_pos().filter(|_| s.view.loaded) else {
        bar.hovered = None;
        return;
    };
    // the rail stops half a handle short of each end
    let rail = slider.rect.x_range().shrink(slider.rect.height() / 2.0);
    let share = f64::from((pointer.x - rail.min) / rail.span().max(1.0)).clamp(0.0, 1.0);
    let at_ms = (share * duration * 1000.0) as i64;
    let step = crate::thumbnails::step((duration * 1000.0) as i64, at_ms);
    if bar.hovered != Some(step) {
        bar.hovered = Some(step);
        out.push(Command::BarHover(step));
    }
    let made = s.thumbnail(step);
    if let Some((generation, pixels)) = &made
        && bar.thumbnail.as_ref().map(|(k, _)| *k) != Some((*generation, step))
    {
        let image = egui::ColorImage::from_rgba_unmultiplied(pixels.size, &pixels.rgba);
        let texture = ctx.load_texture("bar-thumbnail", image, Default::default());
        bar.thumbnail = Some(((*generation, step), texture));
    }
    let texture = made.and_then(|(generation, _)| {
        bar.thumbnail
            .as_ref()
            .filter(|(k, _)| *k == (generation, step))
            .map(|(_, t)| t.clone())
    });
    Area::new(Id::unique("bar-preview"))
        .order(Order::Tooltip)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(pos2(pointer.x, slider.rect.top() - 6.0))
        .constrain(true)
        .interactable(false)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(0x14, 0x14, 0x18, 0xe6))
                .corner_radius(4.0)
                .inner_margin(Margin::same(4))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(texture) = &texture {
                            ui.image((texture.id(), texture.size_vec2()));
                        }
                        ui.label(
                            RichText::new(clock(at_ms))
                                .monospace()
                                .color(Color32::WHITE),
                        );
                        let chapters = &s.view.chapters;
                        if let Some(index) = chapter_at(chapters, at_ms as f64 / 1000.0) {
                            let name = chapter_name(s, chapters, index);
                            ui.label(RichText::new(name).color(Color32::WHITE));
                        }
                    });
                });
        });
}

/// Android has ⏸ only as an orange picture.
const PAUSE: &str = if cfg!(target_os = "android") {
    "❚❚"
} else {
    "⏸"
};

/// Below this width (in points) the bar keeps only what is used most and
/// puts the rest in a menu (PLY-024).
const COMPACT_WIDTH: f32 = 720.0;

/// The buttons at the right end of the bar, right to left.
#[derive(Debug, Clone, Copy)]
enum Tool {
    Fullscreen,
    Open,
    WebVideo,
    Dictionaries,
    Anki,
    Settings,
}

const TOOLS: [Tool; 6] = [
    Tool::Fullscreen,
    Tool::Open,
    Tool::WebVideo,
    Tool::Dictionaries,
    Tool::Anki,
    Tool::Settings,
];

impl Tool {
    fn label(self, s: &Session, view: &View) -> (&'static str, String) {
        let tr = |id: &str| s.translator().tr(id, &[]);
        match self {
            Tool::Fullscreen if view.fullscreen => ("⛶", tr("exit-fullscreen")),
            Tool::Fullscreen => ("⛶", tr("fullscreen")),
            Tool::Open => ("📂", tr("open-file")),
            Tool::WebVideo => ("↗", tr("webvideo-open")),
            Tool::Dictionaries => ("📚", tr("dict-page-title")),
            Tool::Anki => ("Anki", tr("anki-open")),
            Tool::Settings => ("⚙", tr("settings-title")),
        }
    }

    fn run(self, view: &mut View, out: &mut Vec<Command>) {
        match self {
            Tool::Fullscreen => view.effect(crate::session::UiEffect::ToggleFullscreen),
            Tool::Open => view.dialog = Some(Dialog::Video),
            Tool::WebVideo => out.push(Command::WebOpenDialog),
            Tool::Dictionaries => view.open_settings(SettingsTab::Dictionaries, out),
            Tool::Anki => view.open_settings(SettingsTab::Anki, out),
            // SET-008: the tab shown last
            Tool::Settings => view.open_settings(view.settings_tab, out),
        }
    }
}

/// The subtitle list and the subtitle menu (laid out right to left).
fn subtitle_buttons(ui: &mut egui::Ui, s: &Session, view: &mut View, out: &mut Vec<Command>) {
    let tr = |id: &str| s.translator().tr(id, &[]);
    // SUB-015: the list, one click away
    let list = ui
        .selectable_label(view.sub_list_open, tr("subtitle-list-short"))
        .on_hover_text(tr("subtitle-list"));
    named(&list, true, &tr("subtitle-list"));
    if list.clicked() {
        view.sub_list_open = !view.sub_list_open;
    }
    let menu = ui.menu_button(RichText::new("字").size(16.0), |ui| {
        subtitle_menu(ui, s, view, out);
    });
    menu.response.clone().on_hover_text(tr("subtitles"));
    named(&menu.response, true, &tr("subtitles"));
}

/// The audio track, when there is more than one.
fn audio_combo(ui: &mut egui::Ui, s: &Session, out: &mut Vec<Command>) {
    let v = &s.view;
    let audio: Vec<_> = v.audio_tracks.iter().collect();
    if audio.len() < 2 {
        return;
    }
    let selected = audio
        .iter()
        .find(|t| Some(t.id) == v.aid)
        .map(|t| track_label(s, t))
        .unwrap_or_default();
    let combo = ComboBox::from_id_salt("audio")
        .width(200.0)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for t in &audio {
                if ui
                    .selectable_label(Some(t.id) == v.aid, track_label(s, t))
                    .clicked()
                {
                    out.push(Command::SelectAudio(t.id));
                }
            }
        });
    named(
        &combo.response,
        true,
        &s.translator().tr("audio-track", &[]),
    );
}

/// Slower, the speed, faster (`right_to_left`: as laid out in the bar).
fn speed_buttons(ui: &mut egui::Ui, s: &Session, out: &mut Vec<Command>, right_to_left: bool) {
    let tr = |id: &str| s.translator().tr(id, &[]);
    let speed = format!("{:.2}×", s.view.speed);
    let mut order = [
        Some(("−", tr("speed-down"), Action::SpeedDown)),
        None,
        Some(("+", tr("speed-up"), Action::SpeedUp)),
    ];
    if right_to_left {
        order.reverse();
    }
    for item in order {
        match item {
            Some((glyph, name, action)) => {
                if icon(ui, true, glyph, &name) {
                    out.push(Command::Action(action));
                }
            }
            None => {
                ui.label(RichText::new(&speed).monospace());
            }
        }
    }
}

/// The volume and mute (`right_to_left`: as laid out in the bar).
fn volume_controls(
    ui: &mut egui::Ui,
    s: &Session,
    view: &mut View,
    out: &mut Vec<Command>,
    right_to_left: bool,
) {
    let tr = |id: &str| s.translator().tr(id, &[]);
    let v = &s.view;
    let slider = |ui: &mut egui::Ui, view: &mut View, out: &mut Vec<Command>| {
        let mut volume = view.bar.volume.unwrap_or(v.volume);
        ui.spacing_mut().slider_width = 120.0;
        let slider = ui.add(
            Slider::new(&mut volume, 0.0..=150.0)
                .step_by(5.0)
                .show_value(false),
        );
        slider.widget_info(|| WidgetInfo::labeled(Role::Slider, true, tr("volume")));
        if slider.changed() {
            view.bar.volume = Some(volume);
            out.push(Command::SetVolume(volume));
        }
        if !slider.dragged() {
            view.bar.volume = None;
        }
    };
    let mute = |ui: &mut egui::Ui, out: &mut Vec<Command>| {
        let (glyph, name) = if v.muted {
            ("🔇", tr("unmute"))
        } else {
            ("🔊", tr("mute"))
        };
        if icon(ui, true, glyph, &name) {
            out.push(Command::Action(Action::Mute));
        }
    };
    if right_to_left {
        slider(ui, view, out);
        mute(ui, out);
    } else {
        mute(ui, out);
        slider(ui, view, out);
    }
}

/// The menu of a narrow bar (PLY-024): what the wide bar shows at its right.
fn more_menu(ui: &mut egui::Ui, s: &Session, view: &mut View, out: &mut Vec<Command>) {
    let tr = |id: &str| s.translator().tr(id, &[]);
    ui.set_min_width(240.0);
    ui.horizontal(|ui| volume_controls(ui, s, view, out, false));
    ui.horizontal(|ui| speed_buttons(ui, s, out, false));
    audio_combo(ui, s, out);
    if !s.view.chapters.is_empty() || s.skip_known() {
        let menu = ui.menu_button(tr("chapters"), |ui| {
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| chapter_menu(ui, s, out));
        });
        named(&menu.response, true, &tr("chapters"));
    }
    ui.separator();
    for tool in TOOLS.iter().rev() {
        let (glyph, name) = tool.label(s, view);
        let button = ui.add(
            Button::new(RichText::new(format!("{glyph}  {name}")).size(15.0))
                .min_size(egui::vec2(220.0, 34.0)),
        );
        named(&button, true, &name);
        view.bar.menu.push((name.clone(), button.rect));
        if button.clicked() {
            tool.run(view, out);
        }
    }
}

pub(crate) fn show(
    ctx: &egui::Context,
    s: &Session,
    view: &mut View,
    opacity: f32,
    out: &mut Vec<Command>,
) {
    let screen = ctx.content_rect();
    let tr = |id: &str| s.translator().tr(id, &[]);
    let v = &s.view;
    view.bar.more = None;
    view.bar.menu.clear();
    let response = Area::new(Id::unique("bar"))
        .order(Order::Middle)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(pos2(screen.left(), screen.bottom()))
        .show(ctx, |ui| {
            palette::on_video(ui);
            ui.multiply_opacity(opacity);
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(0x14, 0x14, 0x18, 0xd9))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(screen.width() - 20.0);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    // the bar's many controls keep the room they had before
                    // the pages' larger targets (SET-010)
                    ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);
                    ui.visuals_mut().override_text_color = Some(Color32::WHITE);

                    // progress: does not fight mpv while dragged
                    let duration = v.duration.max(0.001);
                    let mut position = view.bar.seek.unwrap_or(v.time_pos);
                    ui.spacing_mut().slider_width = ui.available_width();
                    let slider = ui.add_enabled(
                        v.loaded,
                        Slider::new(&mut position, 0.0..=duration).show_value(false),
                    );
                    slider.widget_info(|| {
                        WidgetInfo::labeled(Role::Slider, v.loaded, tr("position"))
                    });
                    if slider.changed() {
                        view.bar.seek = Some(position);
                        out.push(Command::SeekTo(position));
                    }
                    if !slider.dragged() {
                        view.bar.seek = None;
                    }
                    view.bar.progress = Some(slider.rect);
                    // PLY-019: where the chapters start
                    let rail = slider.rect.x_range().shrink(slider.rect.height() / 2.0);
                    for share in chapter_marks(&v.chapters, duration) {
                        let x = rail.min + share * rail.span();
                        ui.painter().vline(
                            x,
                            slider.rect.y_range(),
                            egui::Stroke::new(2.0, Color32::from_white_alpha(0xc0)),
                        );
                    }
                    preview(ui.ctx(), s, &mut view.bar, &slider, duration, out);

                    // a wide bar whose buttons met the time is a narrow one too: a
                    // phone on its side, a longer language, one more menu
                    let compact =
                        screen.width() < COMPACT_WIDTH || screen.width() < view.bar.wide_width;
                    let row = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = if compact { 6.0 } else { 10.0 };
                        // LIB-005: back to the library, in words
                        let back = ui
                            .add(
                                Button::new(RichText::new(tr("library-back")).size(15.0))
                                    .min_size(egui::vec2(34.0, 30.0)),
                            )
                            .on_hover_text(tr("library-title"));
                        named(&back, true, &tr("library-back"));
                        if back.clicked() {
                            view.open_library_page(out);
                        }
                        let (glyph, name) = if v.paused {
                            ("▶", tr("play"))
                        } else {
                            (PAUSE, tr("pause"))
                        };
                        if icon(ui, v.loaded, glyph, &name) {
                            out.push(Command::Action(Action::PlayPause));
                        }
                        // PLY-020: a click shows the time left, or the time played
                        let left = s.config().player.time_remaining;
                        let time = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(time_text(v.time_pos, v.duration, left))
                                        .monospace(),
                                )
                                .sense(egui::Sense::click()),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(tr("time-switch"));
                        if time.clicked() {
                            out.push(Command::TimeClicked);
                        }
                        if !compact && let Some(index) = chapter_at(&v.chapters, v.time_pos) {
                            let room = ui.available_width()
                                - view.bar.right_width
                                - 2.0 * ui.spacing().item_spacing.x;
                            if room > 24.0 {
                                ui.allocate_ui(egui::vec2(room, ui.available_height()), |ui| {
                                    ui.add(
                                        egui::Label::new(chapter_name(s, &v.chapters, index))
                                            .truncate(),
                                    );
                                });
                            }
                        }
                        let right = ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if compact {
                                    // PLY-024: a narrow screen (a phone upright)
                                    // keeps the subtitles at hand and puts the
                                    // rest in one menu
                                    let more =
                                        ui.menu_button(RichText::new("⋯").size(18.0), |ui| {
                                            more_menu(ui, s, view, out);
                                        });
                                    more.response.clone().on_hover_text(tr("player-more"));
                                    named(&more.response, true, &tr("player-more"));
                                    view.bar.more = Some(more.response.rect);
                                    subtitle_buttons(ui, s, view, out);
                                    return ui.min_rect().width();
                                }
                                for tool in TOOLS {
                                    let (glyph, name) = tool.label(s, view);
                                    if icon(ui, true, glyph, &name) {
                                        tool.run(view, out);
                                    }
                                }
                                if !v.chapters.is_empty() || s.skip_known() {
                                    let menu = ui.menu_button(tr("chapters"), |ui| {
                                        egui::ScrollArea::vertical().max_height(320.0).show(
                                            ui,
                                            |ui| {
                                                chapter_menu(ui, s, out);
                                            },
                                        );
                                    });
                                    named(&menu.response, true, &tr("chapters"));
                                }
                                subtitle_buttons(ui, s, view, out);
                                audio_combo(ui, s, out);
                                speed_buttons(ui, s, out, true);
                                volume_controls(ui, s, view, out, true);
                                ui.min_rect().width()
                            },
                        );
                        view.bar.right_width = right.inner;
                        if !compact {
                            let left = time.rect.right() - ui.min_rect().left();
                            let needed = left + right.inner + 2.0 * ui.spacing().item_spacing.x;
                            // with the frame's margins
                            view.bar.wide_width = needed + screen.width() - row;
                            if needed > row {
                                ui.ctx().request_discard("the bar is narrow");
                            }
                        }
                    });
                });
        });
    view.bar.height = response.response.rect.height();
}

#[cfg(test)]
mod chapter_tests {
    use super::*;

    fn chapters() -> Vec<Chapter> {
        [0.0, 60.0, 120.0]
            .map(|time| Chapter { time, title: None })
            .to_vec()
    }

    // T-PLY-019
    #[test]
    fn the_chapter_is_the_last_one_started() {
        let c = chapters();
        assert_eq!(chapter_at(&c, 0.0), Some(0));
        assert_eq!(chapter_at(&c, 59.9), Some(0));
        assert_eq!(chapter_at(&c, 60.0), Some(1));
        assert_eq!(chapter_at(&c, 500.0), Some(2));
        assert_eq!(chapter_at(&c[1..], 10.0), None);
        assert_eq!(chapter_at(&[], 10.0), None);
    }

    // T-PLY-019: nothing at the very start, or past the end
    #[test]
    fn marks_sit_where_chapters_start() {
        let mut c = chapters();
        c.push(Chapter {
            time: 900.0,
            title: None,
        });
        assert_eq!(chapter_marks(&c, 240.0), [0.25, 0.5]);
    }
}

#[cfg(test)]
mod time_tests {
    use super::*;

    // T-PLY-020
    #[test]
    fn the_time_shows_played_or_left() {
        assert_eq!(time_text(65.0, 1440.0, false), "1:05 / 24:00");
        assert_eq!(time_text(65.0, 1440.0, true), "-22:55 / 24:00");
        // never below nothing left, as mpv may pass the duration
        assert_eq!(time_text(1441.0, 1440.0, true), "-0:00 / 24:00");
    }
}
