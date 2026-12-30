// SPDX-License-Identifier: GPL-3.0-only

//! The setup assistant (INS-001…INS-006): the free dictionaries of the
//! catalogue, the audio libraries of Fushi's pack, and how cards are made,
//! as Fushi's welcome wizard asks. Everything it does goes through the
//! session; the page keeps nothing of its own.

use egui::{Area, Button, Frame, Id, Margin, Order, RichText, ScrollArea, Ui, vec2};
use nikomiru_core::config::AnkiConfig;

use super::{palette, theme};
use crate::mining::AnkiPage;
use crate::session::Session;
use crate::setup::{ItemState, SetupPage};
use crate::ui::Command;

/// The interface strings.
type Translate<'a> = dyn Fn(&str, &[(&str, String)]) -> String + 'a;

/// What the page shows.
pub(crate) struct Scene<'a> {
    /// The assistant's state.
    pub page: &'a SetupPage,
    /// The catalogue's dictionaries installed already.
    pub installed: std::collections::BTreeSet<String>,
    /// The Anki settings as saved.
    pub anki: &'a AnkiConfig,
    /// What AnkiConnect said last.
    pub anki_page: &'a AnkiPage,
    /// The interface strings.
    pub tr: &'a Translate<'a>,
}

pub(crate) fn show(ctx: &egui::Context, s: &Session, out: &mut Vec<Command>) {
    let tr = |id: &str, args: &[(&str, String)]| s.translator().tr(id, args);
    let scene = Scene {
        page: &s.setup_page,
        installed: s.setup_installed(),
        anki: s.anki_config(),
        anki_page: &s.anki_page,
        tr: &tr,
    };
    draw(ctx, &scene, out);
}

/// A size as people read it.
pub(crate) fn size(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{mb:.0} MB")
    }
}

fn section(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(
        RichText::new(text)
            .size(17.0)
            .family(theme::bold())
            .color(palette::current().accent_text),
    );
}

fn note(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(palette::current().details)).wrap());
}

/// Where an item is, in words; `installed` for a dictionary there already.
fn state_text(s: &Scene<'_>, id: &str, installed: bool) -> Option<(String, bool)> {
    let tr = |key: &str, args: &[(&str, String)]| (s.tr)(key, args);
    if installed {
        return Some((tr("setup-state-installed", &[]), true));
    }
    Some(match s.page.items.get(id)? {
        ItemState::Idle => return None,
        ItemState::Waiting => (tr("setup-state-waiting", &[]), true),
        ItemState::Downloading { done, total } => {
            let percent = if *total > 0 { done * 100 / total } else { 0 };
            (
                tr(
                    "setup-state-downloading",
                    &[("percent", percent.to_string()), ("size", size(*total))],
                ),
                true,
            )
        }
        ItemState::Checking => (tr("setup-tool-checking", &[]), true),
        ItemState::Importing => (tr("setup-state-importing", &[]), true),
        ItemState::Done => (tr("setup-state-done", &[]), true),
        ItemState::Failed(message) => (message.clone(), false),
    })
}

/// A row: its box, its name and details, where it is.
fn item(
    ui: &mut Ui,
    s: &Scene<'_>,
    id: &str,
    name: &str,
    details: &str,
    installed: bool,
    out: &mut Vec<Command>,
) {
    // on a narrow screen the details go to the next line
    ui.horizontal_wrapped(|ui| {
        let mut on = s.page.ticked.contains(id) && !installed;
        let enabled = !installed && !s.page.running;
        if ui
            .add_enabled(enabled, egui::Checkbox::new(&mut on, name))
            .changed()
        {
            out.push(Command::SetupTick {
                id: id.to_string(),
                on,
            });
        }
        ui.label(RichText::new(details).color(palette::current().details));
        if let Some((text, good)) = state_text(s, id, installed) {
            let colors = palette::current();
            ui.label(RichText::new(text).color(if good { colors.good } else { colors.bad }));
        }
    });
}

fn dictionaries(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = |key: &str| (s.tr)(key, &[]);
    section(ui, &tr("setup-dictionaries"));
    note(ui, &tr("setup-dictionaries-hint"));
    for d in &s.page.catalog.dictionaries {
        let license = if d.license.is_empty() {
            tr("setup-license-unstated")
        } else {
            d.license.clone()
        };
        let details = format!("{} · {license} · {}", size(d.size_bytes), d.source);
        let installed = s.installed.contains(&d.id);
        item(ui, s, &d.id, &d.name, &details, installed, out);
    }
}

fn audio(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = |key: &str| (s.tr)(key, &[]);
    section(ui, &tr("setup-audio"));
    note(ui, &tr("setup-audio-hint"));
    for a in &s.page.catalog.audio {
        let name = tr(match a.kind.as_str() {
            "english" => "setup-audio-english",
            _ => "setup-audio-japanese",
        });
        let details = format!("{} · {}", size(a.size_bytes), a.name);
        item(ui, s, &a.id, &name, &details, false, out);
    }
}

fn tools(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = |key: &str| (s.tr)(key, &[]);
    section(ui, &tr("setup-tools"));
    // Android runs only the programs of the app's own package (PORT-006)
    let android = cfg!(target_os = "android");
    if android {
        note(ui, &tr("setup-tools-hint-android"));
    } else {
        note(ui, &tr("setup-tools-hint"));
        note(ui, &tr("setup-runtime-ready"));
    }
    if ui
        .add_enabled(!s.page.running, Button::new(tr("setup-tools-refresh")))
        .clicked()
    {
        out.push(Command::SetupInspect);
    }
    let plan = s.page.plan(&s.installed);
    let platform = nikomiru_online::setup::tools::platform();
    for tool in &s.page.tools {
        let artifact = tool.artifacts.iter().find(|a| a.platform == platform);
        // yt-dlp has another JavaScript engine in the app (PORT-006)
        if android && tool.id == "deno" {
            continue;
        }
        let supported = artifact.is_some()
            || (tool.system_package
                && !android
                && s.page.inventory.get(&tool.id).is_some_and(|s| s.supported));
        if tool.system_package && !android {
            note(ui, &tr("setup-tool-system-package-hint"));
        }
        let required = plan.tools.contains(&tool.id) && !s.page.ticked.contains(&tool.id);
        ui.horizontal_wrapped(|ui| {
            let mut on = s.page.ticked.contains(&tool.id) || required;
            if ui
                .add_enabled(
                    supported && !required && !s.page.running,
                    egui::Checkbox::new(&mut on, &tool.name),
                )
                .changed()
            {
                out.push(Command::SetupTick {
                    id: tool.id.clone(),
                    on,
                });
            }
            if let Some(artifact) = artifact {
                ui.label(format!(
                    "{} · {} · {}",
                    tool.version,
                    tool.license,
                    size(artifact.bytes)
                ));
            } else if tool.system_package && supported {
                ui.label(format!(
                    "{} · {}",
                    tool.license,
                    tr("setup-tool-system-package")
                ));
            } else if s
                .page
                .inventory
                .get(&tool.id)
                .is_none_or(|r| r.path.is_none())
            {
                ui.label(tr("setup-tool-unsupported"));
            }
            if required {
                ui.label(tr("setup-tool-required"));
            }
            if let Some((text, good)) = state_text(s, &tool.id, false) {
                ui.label(RichText::new(text).color(if good {
                    palette::current().good
                } else {
                    palette::current().bad
                }));
            } else if let Some(row) = s.page.inventory.get(&tool.id)
                && row.path.is_some()
            {
                ui.label(tr("setup-tool-available"))
                    .on_hover_text(&row.detail);
            }
        });
    }
    item(
        ui,
        s,
        "ocr-model",
        &tr("setup-tool-model"),
        &format!("{} · Apache-2.0", size(nikomiru_ocr::model_bytes())),
        false,
        out,
    );
    if s.page
        .inventory
        .get("ocr-model")
        .is_some_and(|r| r.path.is_some())
    {
        note(ui, &tr("setup-tool-available"));
    }
    // INS-008: whisper.cpp's model, for subtitles read from the speech
    item(
        ui,
        s,
        "speech-model",
        &tr("setup-tool-speech-model"),
        &format!(
            "{} · {}",
            size(nikomiru_online::setup::speech::bytes()),
            nikomiru_online::setup::speech::LICENSE
        ),
        false,
        out,
    );
    if s.page
        .inventory
        .get("speech-model")
        .is_some_and(|r| r.path.is_some())
    {
        note(ui, &tr("setup-tool-available"));
    }
}

fn buttons(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = |key: &str| (s.tr)(key, &[]);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let plan = s.page.plan(&s.installed);
        let any = !(plan.dictionaries.is_empty() && plan.audio.is_empty() && plan.tools.is_empty());
        if ui
            .add_enabled(
                any && !s.page.running,
                palette::suggested(tr("setup-install")),
            )
            .clicked()
        {
            out.push(Command::SetupInstall);
        }
        if s.page.running {
            if ui.button(tr("setup-stop")).clicked() {
                out.push(Command::SetupStop);
            }
            ui.spinner();
        } else if s.page.busy() {
            ui.spinner();
        }
    });
}

/// How cards are made (INS-005), as Fushi's wizard asks.
fn cards(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = |key: &str| (s.tr)(key, &[]);
    section(ui, &tr("setup-cards"));
    let review = s.anki.to_review();
    ui.horizontal(|ui| {
        if ui.radio(!review, tr("setup-cards-anki")).clicked() && review {
            let mut config = s.anki.clone();
            config.destination = "anki".into();
            out.push(Command::AnkiSave(config.clone()));
            out.push(Command::AnkiTest(config));
        }
        if ui.radio(review, tr("setup-cards-review")).clicked() && !review {
            let mut config = s.anki.clone();
            config.destination = "nikomiru".into();
            out.push(Command::AnkiSave(config));
        }
    });
    if review {
        note(ui, &tr("anki-destination-hint"));
        return;
    }
    let page = s.anki_page;
    let colors = palette::current();
    match &page.lists {
        Some(lists) => {
            let has_lapis = lists.models.iter().any(|m| m == "Lapis");
            let using_lapis = s.anki.note_type == "Lapis";
            ui.label(
                RichText::new((s.tr)(
                    "setup-anki-answers",
                    &[("version", lists.version.to_string())],
                ))
                .color(colors.good),
            );
            if using_lapis && has_lapis {
                ui.label(RichText::new(tr("setup-anki-lapis-in-use")).color(colors.good));
            } else if has_lapis {
                if ui
                    .add(palette::suggested(tr("setup-anki-use-lapis")))
                    .clicked()
                {
                    let mut config = s.anki.clone();
                    config.note_type = "Lapis".into();
                    if lists.decks.iter().any(|d| d == "Lapis") {
                        config.deck = "Lapis".into();
                    }
                    out.push(Command::AnkiSave(config));
                }
            } else if ui
                .add_enabled(!page.busy, palette::suggested(tr("anki-create-lapis")))
                .clicked()
            {
                out.push(Command::AnkiCreateLapis(s.anki.clone()));
            }
        }
        None if page.busy => {
            ui.spinner();
        }
        None => {
            ui.label(RichText::new(tr("setup-anki-away")).color(colors.bad));
            note(
                ui,
                &tr(if cfg!(target_os = "android") {
                    "setup-ankidroid-steps"
                } else {
                    "setup-anki-steps"
                }),
            );
            ui.horizontal(|ui| {
                if ui.button(tr("setup-anki-retry")).clicked() {
                    out.push(Command::AnkiTest(s.anki.clone()));
                }
                if !s.anki.later() && ui.button(tr("setup-anki-later")).clicked() {
                    let mut config = s.anki.clone();
                    config.destination = "anki-later".into();
                    out.push(Command::AnkiSave(config));
                }
            });
        }
    }
    if let Some((text, good)) = &page.status
        && page.lists.is_none()
        && !page.busy
    {
        let color = if *good { colors.good } else { colors.details };
        ui.label(RichText::new(text).color(color).size(12.0));
    }
}

/// Draws the page.
pub(crate) fn draw(ctx: &egui::Context, s: &Scene<'_>, out: &mut Vec<Command>) {
    let screen = ctx.content_rect();
    // above the library and the settings, where it is opened from (AK-BUG-004)
    Area::new(Id::unique("setup-page"))
        .order(Order::Foreground)
        .fade_in(false)
        .constrain(false)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            super::dict_page::fill_window(ui, palette::current().page);
            Frame::new()
                .fill(palette::current().page)
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.set_min_size(screen.size() - vec2(48.0, 48.0));
                    ui.set_max_size(screen.size() - vec2(48.0, 48.0));
                    ui.visuals_mut().override_text_color = Some(palette::current().text);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.horizontal(|ui| {
                        ui.heading((s.tr)("setup-title", &[]));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(Button::new((s.tr)("setup-close", &[]))).clicked() {
                                out.push(Command::SetupClose);
                            }
                        });
                    });
                    note(ui, &(s.tr)("setup-intro", &[]));
                    ScrollArea::vertical()
                        .id_salt("setup-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_max_width(ui.available_width().min(820.0));
                            dictionaries(ui, s, out);
                            audio(ui, s, out);
                            tools(ui, s, out);
                            buttons(ui, s, out);
                            cards(ui, s, out);
                        });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    struct Test {
        page: SetupPage,
        installed: std::collections::BTreeSet<String>,
        anki: AnkiConfig,
        anki_page: AnkiPage,
        out: Vec<Command>,
    }

    fn harness(test: Test) -> Harness<'static, Test> {
        harness_sized(test, vec2(1100.0, 1400.0))
    }

    fn harness_sized(test: Test, size: egui::Vec2) -> Harness<'static, Test> {
        Harness::builder()
            .with_size(size)
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, t: &mut Test| {
                    let tr = |id: &str, _: &[(&str, String)]| id.to_string();
                    let scene = Scene {
                        page: &t.page,
                        installed: t.installed.clone(),
                        anki: &t.anki,
                        anki_page: &t.anki_page,
                        tr: &tr,
                    };
                    draw(ui.ctx(), &scene, &mut t.out);
                },
                test,
            )
    }

    fn test() -> Test {
        Test {
            page: SetupPage::default(),
            installed: ["jitendex".to_string()].into(),
            anki: AnkiConfig::default(),
            anki_page: AnkiPage::default(),
            out: Vec::new(),
        }
    }

    fn click(h: &mut Harness<'_, Test>, label: &str) -> Vec<Command> {
        h.get_by_label(label).click();
        h.run();
        std::mem::take(&mut h.state_mut().out)
    }

    // T-INS-001, T-INS-002: the items, an installed one marked; Install
    #[test]
    fn the_items_and_install() {
        let mut h = harness(test());
        h.run();
        assert!(h.query_by_label("setup-state-installed").is_some());
        for name in [
            "KANJIDIC",
            "JMnedict",
            "setup-audio-japanese",
            "setup-audio-english",
        ] {
            assert!(h.query_by_label(name).is_some(), "{name}");
        }
        let out = click(&mut h, "JMnedict");
        assert!(
            matches!(out.as_slice(), [Command::SetupTick { id, on: true }] if id == "jmnedict"),
            "{out:?}"
        );
        let out = click(&mut h, "setup-install");
        assert!(matches!(out.as_slice(), [Command::SetupInstall]), "{out:?}");
        assert!(matches!(
            click(&mut h, "setup-close").as_slice(),
            [Command::SetupClose]
        ));
    }

    // T-PORT-009: on an upright phone nothing goes past the right edge.
    #[test]
    fn a_narrow_window_cuts_nothing_off() {
        let mut h = harness_sized(test(), vec2(560.0, 3000.0));
        h.run();
        for name in [
            "setup-dictionaries-hint",
            "KANJIDIC",
            "setup-tools-hint",
            "FFmpeg + ffprobe",
            "setup-anki-steps",
        ] {
            let rect = h.get_by_label(name).rect();
            assert!(rect.right() <= 560.0, "{name}: {rect:?}");
        }
    }

    // T-INS-007: tools are explicit opt-ins, with platform metadata and an offline refresh.
    #[test]
    fn selecting_support_tools_is_explicit() {
        let mut h = harness(test());
        h.run();
        for name in [
            "FFmpeg + ffprobe",
            "yt-dlp",
            "Deno",
            "setup-tool-model",
            // T-INS-008
            "whisper.cpp",
            "setup-tool-speech-model",
        ] {
            assert!(h.query_by_label(name).is_some(), "{name}");
        }
        assert!(matches!(
            click(&mut h, "setup-tool-speech-model").as_slice(),
            [Command::SetupTick { id, on: true }] if id == "speech-model"
        ));
        let commands = click(&mut h, "yt-dlp");
        assert!(
            matches!(commands.as_slice(), [Command::SetupTick { id, on: true }] if id == "yt-dlp")
        );
        assert!(matches!(
            click(&mut h, "setup-tools-refresh").as_slice(),
            [Command::SetupInspect]
        ));
    }

    // T-DOC-004, T-DOC-005: native packages are separately labelled and never preselected.
    #[test]
    fn poppler_requires_an_explicit_supported_selection() {
        let mut state = test();
        assert!(!state.page.ticked.contains("pdftotext"));
        state.page.inventory.insert(
            "pdftotext".into(),
            crate::setup::ToolStatus {
                id: "pdftotext".into(),
                path: None,
                detail: String::new(),
                supported: true,
            },
        );
        let mut h = harness(state);
        h.run();
        assert!(h.query_by_label("setup-tool-system-package-hint").is_some());
        assert!(
            !h.get_by_label("Poppler pdftotext")
                .accesskit_node()
                .is_disabled()
        );
        assert!(matches!(click(&mut h, "Poppler pdftotext").as_slice(),
            [Command::SetupTick { id, on: true }] if id == "pdftotext"));
        h.state_mut()
            .page
            .inventory
            .get_mut("pdftotext")
            .unwrap()
            .supported = false;
        h.run();
        assert!(
            h.get_by_label("Poppler pdftotext")
                .accesskit_node()
                .is_disabled()
        );
    }

    // AK-BUG-004: opened from the library or the settings, which are drawn
    // as full pages of their own, the assistant comes above them and takes
    // the clicks
    #[test]
    fn ak_bug_004_the_setup_assistant_opens_above_its_page() {
        struct Over {
            setup: Test,
            open: bool,
        }
        let mut h = Harness::builder()
            .with_size(vec2(1100.0, 1400.0))
            .allow_missing_glyphs()
            .build_ui_state(
                |ui, o: &mut Over| {
                    let ctx = ui.ctx().clone();
                    super::super::dict_page::full_screen(
                        &ctx,
                        "library-page",
                        palette::current().page,
                        |ui| {
                            let _ = ui.button("library");
                        },
                    );
                    if o.open {
                        let t = &mut o.setup;
                        let tr = |id: &str, _: &[(&str, String)]| id.to_string();
                        let scene = Scene {
                            page: &t.page,
                            installed: t.installed.clone(),
                            anki: &t.anki,
                            anki_page: &t.anki_page,
                            tr: &tr,
                        };
                        draw(&ctx, &scene, &mut t.out);
                    }
                },
                Over {
                    setup: test(),
                    open: false,
                },
            );
        h.run();
        h.state_mut().open = true;
        h.run();
        h.get_by_label("setup-close").click();
        h.run();
        assert!(
            matches!(h.state().setup.out.as_slice(), [Command::SetupClose]),
            "{:?}",
            h.state().setup.out
        );
    }

    // T-INS-005: Lapis found and chosen in one click; made when missing;
    // Anki away: try again or "Anki, later"; the review chosen
    #[test]
    fn the_cards_as_fushi_asks() {
        let lists = |models: &[&str]| crate::mining::AnkiLists {
            version: 6,
            decks: vec!["Default".into(), "Lapis".into()],
            models: models.iter().map(|m| (*m).to_string()).collect(),
            deck: "Default".into(),
            model: "Basic".into(),
            fields: Vec::new(),
        };
        let mut t = test();
        t.anki.note_type = "Basic".into();
        t.anki_page.lists = Some(lists(&["Basic", "Lapis"]));
        let mut h = harness(t);
        h.run();
        let out = click(&mut h, "setup-anki-use-lapis");
        assert!(
            matches!(out.as_slice(), [Command::AnkiSave(c)] if c.note_type == "Lapis" && c.deck == "Lapis"),
            "{out:?}"
        );
        h.state_mut().anki_page.lists = Some(lists(&["Basic"]));
        h.run();
        let out = click(&mut h, "anki-create-lapis");
        assert!(
            matches!(out.as_slice(), [Command::AnkiCreateLapis(_)]),
            "{out:?}"
        );
        h.state_mut().anki_page.lists = None;
        h.run();
        assert!(matches!(
            click(&mut h, "setup-anki-retry").as_slice(),
            [Command::AnkiTest(_)]
        ));
        let out = click(&mut h, "setup-anki-later");
        assert!(
            matches!(out.as_slice(), [Command::AnkiSave(c)] if c.destination == "anki-later"),
            "{out:?}"
        );
        let out = click(&mut h, "setup-cards-review");
        assert!(
            matches!(out.as_slice(), [Command::AnkiSave(c)] if c.destination == "nikomiru"),
            "{out:?}"
        );
    }
}
