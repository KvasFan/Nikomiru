// SPDX-License-Identifier: GPL-3.0-only

//! The listening practice's panel over the video (SUB-066): where the line
//! is, what to do with it, its choices, and what the user writes of it
//! (SUB-067).

use egui::{Align2, Area, Button, Color32, CornerRadius, Frame, Id, Margin, Order, RichText, Ui};
use egui::{Key, Modifiers, pos2, vec2};
use nikomiru_core::config::SubtitlesConfig;

use super::popups::Translate;
use super::{palette, theme};
use crate::dictation::Dictation;
use crate::listening::{ListenChoice, ListenCommand, Phase};
use crate::session::Session;
use crate::ui::Command;

/// The seconds of wait offered by the menu.
const WAITS: [u8; 6] = [0, 1, 2, 3, 5, SubtitlesConfig::MAX_LINE_WAIT];

/// What is being written.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// The line it is of.
    span: Option<(i64, i64)>,
    text: String,
    /// The field, or the button after it, takes the keyboard once.
    focus: bool,
    compared: bool,
}

/// What the panel shows.
pub(crate) struct Scene<'a> {
    pub phase: Phase,
    pub paused: bool,
    /// The text is hidden and can be asked for.
    pub hidden: bool,
    pub dictation: Option<&'a Dictation>,
    /// The lines written, and their mean score.
    pub dictated: Option<(u32, u32)>,
    pub config: &'a SubtitlesConfig,
    pub tr: &'a Translate<'a>,
}

/// The panel, while the practice is on.
pub(crate) fn show(ctx: &egui::Context, s: &Session, state: &mut State, out: &mut Vec<Command>) {
    let Some(phase) = s.listening_phase() else {
        *state = State::default();
        return;
    };
    let tr = |id: &str, args: &[(&str, String)]| s.translator().tr(id, args);
    let scene = Scene {
        phase,
        paused: s.view.paused,
        hidden: s.line_hidden(),
        dictation: s.dictation(),
        dictated: s.dictated(),
        config: &s.config().subtitles,
        tr: &tr,
    };
    let screen = ctx.content_rect();
    Area::new(Id::unique("listening-card"))
        .order(Order::Middle)
        .fixed_pos(pos2(screen.left() + 16.0, screen.top() + 16.0))
        .pivot(Align2::LEFT_TOP)
        .show(ctx, |ui| {
            palette::on_video(ui);
            Frame::new()
                .fill(Color32::from_black_alpha(0xcc))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_max_width((screen.width() - 56.0).clamp(160.0, 380.0));
                    draw(ui, &scene, state, out);
                });
        });
    // the seconds go down by themselves
    if matches!(phase, Phase::GoingOn(_)) {
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

/// The choices of the practice, in the subtitle menu and in the panel.
pub(crate) fn choices(
    ui: &mut Ui,
    c: &SubtitlesConfig,
    tr: &Translate<'_>,
    out: &mut Vec<Command>,
) {
    let mut set = |choice| out.push(Command::Listen(ListenCommand::Set(choice)));
    let mut first = c.listen_first;
    if ui.checkbox(&mut first, tr("listen-first", &[])).changed() {
        set(ListenChoice::First(first));
    }
    let mut dictation = c.dictation;
    if ui
        .checkbox(&mut dictation, tr("listen-dictation", &[]))
        .on_hover_text(tr("listen-dictation-hint", &[]))
        .changed()
    {
        set(ListenChoice::Dictation(dictation));
    }
    ui.separator();
    ui.label(tr("listen-repeats", &[]));
    ui.horizontal(|ui| {
        for n in 0..=SubtitlesConfig::MAX_LINE_REPEATS {
            let label = ui.selectable_label(c.line_repeats == n, n.to_string());
            let name = format!("{} {n}", tr("listen-repeats", &[]));
            label.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, true, c.line_repeats == n, &name)
            });
            if label.clicked() {
                set(ListenChoice::Repeats(n));
            }
        }
    });
    // a dictation goes on when the user says so
    ui.add_enabled_ui(!c.dictation, |ui| {
        ui.label(tr("listen-wait", &[]));
        ui.horizontal(|ui| {
            for n in WAITS {
                let text = if n == 0 {
                    tr("listen-wait-never", &[])
                } else {
                    tr("listen-seconds", &[("n", n.to_string())])
                };
                let label = ui.selectable_label(c.line_wait == n, &text);
                if label.clicked() {
                    set(ListenChoice::Wait(n));
                }
            }
        });
    });
}

/// The panel's contents.
pub(crate) fn draw(ui: &mut Ui, s: &Scene<'_>, state: &mut State, out: &mut Vec<Command>) {
    let tr = |id: &str| (s.tr)(id, &[]);
    let span = s.dictation.map(|d| d.span);
    let compared = s.phase == Phase::Compared;
    if span != state.span || (compared != state.compared) {
        if span != state.span {
            state.text.clear();
        }
        state.span = span;
        state.compared = compared;
        state.focus = true;
    }
    let listen = |out: &mut Vec<Command>, command| out.push(Command::Listen(command));
    let status = match s.phase {
        Phase::Listen => tr("listen-now"),
        Phase::Again(0) => tr("listen-again-last"),
        Phase::Again(n) => (s.tr)("listen-again-left", &[("n", n.to_string())]),
        Phase::Ended => tr("listen-ended"),
        Phase::GoingOn(n) => (s.tr)("listen-going-on", &[("n", n.to_string())]),
        Phase::Write => tr("listen-write"),
        Phase::Compared => tr("listen-compared"),
    };
    let status = ui.label(RichText::new(status).size(16.0).family(theme::bold()));
    // the line again from the keyboard, while the field has it
    if s.dictation.is_some() && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::R)) {
        listen(out, ListenCommand::Again);
    }
    match s.phase {
        Phase::Write => {
            let edit = ui
                .add(
                    egui::TextEdit::singleline(&mut state.text)
                        .hint_text(tr("listen-write-hint"))
                        .char_limit(crate::dictation::MAX_ANSWER)
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(status.id);
            if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                listen(out, ListenCommand::Answer(state.text.clone()));
            } else if std::mem::take(&mut state.focus) {
                edit.request_focus();
            }
        }
        Phase::Compared => {
            if let Some(d) = s.dictation {
                comparison(ui, s, d);
            }
        }
        _ => {}
    }
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        match s.phase {
            Phase::Write => {
                if ui.button(tr("listen-check")).clicked() {
                    listen(out, ListenCommand::Answer(state.text.clone()));
                }
                if ui.button(tr("listen-show-line")).clicked() {
                    listen(out, ListenCommand::Answer(String::new()));
                }
            }
            _ if s.paused => {
                let go_on = ui.add(Button::new(tr("listen-go-on")).selected(true));
                if compared && std::mem::take(&mut state.focus) {
                    go_on.request_focus();
                }
                if go_on.clicked() {
                    listen(out, ListenCommand::GoOn);
                }
            }
            _ => {}
        }
        if s.hidden && ui.button(tr("listen-reveal")).clicked() {
            listen(out, ListenCommand::Reveal);
        }
        let again = ui.button(tr("listen-again"));
        let again = if s.dictation.is_some() {
            again.on_hover_text(tr("listen-again-hint"))
        } else {
            again
        };
        if again.clicked() {
            listen(out, ListenCommand::Again);
        }
        ui.menu_button(tr("listen-choices"), |ui| {
            choices(ui, s.config, s.tr, out);
        });
        if ui
            .button(tr("listen-stop"))
            .on_hover_text(tr("listen-stop-hint"))
            .clicked()
        {
            out.push(Command::Listen(ListenCommand::Stop));
        }
    });
    if let Some((lines, score)) = s.dictated.filter(|_| s.config.dictation) {
        ui.label(
            RichText::new((s.tr)(
                "listen-dictated",
                &[("lines", lines.to_string()), ("score", score.to_string())],
            ))
            .color(palette::current_on_video().details)
            .small(),
        );
    }
}

/// The line with what was missed, and what the user wrote.
fn comparison(ui: &mut Ui, s: &Scene<'_>, d: &Dictation) {
    let p = palette::current_on_video();
    let Some(result) = &d.result else {
        ui.label(RichText::new(&d.line).size(18.0));
        return;
    };
    let score = (s.tr)("listen-score", &[("score", result.score.to_string())]);
    let color = if result.score == 100 { p.good } else { p.text };
    ui.label(RichText::new(score).color(color));
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width();
    for (text, right) in &result.pieces {
        let color = if *right { p.good } else { p.bad };
        let mut format = egui::TextFormat::simple(egui::FontId::proportional(18.0), color);
        // not by the colour alone (NFR-A11Y)
        if !right {
            format.underline = egui::Stroke::new(2.0, color);
        }
        job.append(text, 0.0, format);
    }
    ui.add(egui::Label::new(job).selectable(true));
    if let Some(answer) = d.answer.as_deref().filter(|_| result.score < 100) {
        ui.label((s.tr)("listen-wrote", &[("text", answer.to_string())]));
    }
    ui.allocate_space(vec2(0.0, 2.0));
}

#[cfg(test)]
mod tests {
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    struct Test {
        phase: Phase,
        paused: bool,
        hidden: bool,
        dictation: Option<Dictation>,
        config: SubtitlesConfig,
        state: State,
        out: Vec<Command>,
    }

    fn harness(phase: Phase) -> Harness<'static, Test> {
        let tr = |id: &str, args: &[(&str, String)]| {
            args.iter()
                .fold(id.to_string(), |text, (_, v)| format!("{text} {v}"))
        };
        Harness::builder().allow_missing_glyphs().build_ui_state(
            move |ui, t: &mut Test| {
                let scene = Scene {
                    phase: t.phase,
                    paused: t.paused,
                    hidden: t.hidden,
                    dictation: t.dictation.as_ref(),
                    dictated: Some((3, 80)),
                    config: &t.config,
                    tr: &tr,
                };
                palette::on_video(ui);
                draw(ui, &scene, &mut t.state, &mut t.out);
            },
            Test {
                phase,
                paused: false,
                hidden: false,
                dictation: None,
                config: SubtitlesConfig::default(),
                state: State::default(),
                out: Vec::new(),
            },
        )
    }

    fn commands(h: &mut Harness<'static, Test>) -> Vec<ListenCommand> {
        std::mem::take(&mut h.state_mut().out)
            .into_iter()
            .map(|c| match c {
                Command::Listen(c) => c,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    // T-SUB-066: each phase has its text and its buttons
    #[test]
    fn the_panel_says_where_the_line_is() {
        let mut h = harness(Phase::Listen);
        h.state_mut().hidden = true;
        h.run();
        h.get_by_label("listen-now");
        assert!(h.query_by_label("listen-go-on").is_none(), "it is playing");
        h.get_by_label("listen-reveal").click();
        h.run();
        h.get_by_label("listen-again").click();
        h.run();
        assert_eq!(
            commands(&mut h),
            [ListenCommand::Reveal, ListenCommand::Again]
        );
        h.state_mut().phase = Phase::Again(2);
        h.run();
        h.get_by_label("listen-again-left 2");
        h.state_mut().phase = Phase::GoingOn(3);
        h.state_mut().hidden = false;
        h.state_mut().paused = true;
        h.run();
        h.get_by_label("listen-going-on 3");
        assert!(h.query_by_label("listen-reveal").is_none());
        h.get_by_label("listen-go-on").click();
        h.run();
        h.get_by_label("listen-stop").click();
        h.run();
        assert_eq!(commands(&mut h), [ListenCommand::GoOn, ListenCommand::Stop]);
    }

    // T-SUB-067: the panel is dark in either theme, so its texts are light
    // with the light one too
    #[test]
    fn every_text_reads_with_the_light_theme() {
        let mut h = harness(Phase::Compared);
        // as the app does: the dark style first, then the chosen theme
        palette::apply(&h.ctx, true, palette::ACCENT);
        palette::apply(&h.ctx, false, palette::ACCENT);
        let mut d = Dictation::new((0, 1_000), "猫が好き".into());
        d.answer = Some("猫か好き".into());
        d.compare(None, None);
        let t = h.state_mut();
        t.paused = true;
        t.config.dictation = true;
        t.dictation = Some(d);
        h.run();
        h.get_by_label("listen-score 75");
        h.get_by_label("listen-dictated 3 80");
        // the panel over a white video, the worst case
        let panel = Color32::from_gray(0x33);
        let mut texts = 0;
        for shape in &h.output().shapes {
            let egui::Shape::Text(text) = &shape.shape else {
                continue;
            };
            for section in &text.galley.job.sections {
                let color = match section.format.color {
                    Color32::PLACEHOLDER => text.fallback_color,
                    color => color,
                };
                texts += 1;
                assert!(
                    palette::contrast(color, panel) >= 4.5,
                    "{:?}: {color:?}",
                    text.galley.job.text
                );
            }
        }
        assert!(texts >= 6, "{texts} texts");
    }

    // T-SUB-066: the choices, from the panel's menu
    #[test]
    fn the_choices_are_in_the_panel() {
        let mut h = harness(Phase::Ended);
        h.run();
        for (label, choice) in [
            ("listen-first", ListenChoice::First(true)),
            ("listen-dictation", ListenChoice::Dictation(true)),
            ("listen-repeats 2", ListenChoice::Repeats(2)),
            ("listen-seconds 3", ListenChoice::Wait(3)),
        ] {
            if h.query_by_label(label).is_none() {
                h.get_by_label("listen-choices").click();
                h.run();
            }
            h.get_by_label(label).click();
            h.run();
            assert_eq!(commands(&mut h), [ListenCommand::Set(choice)], "{label}");
        }
    }

    // T-SUB-067: the line is written and handed in with Enter, then compared,
    // and Enter goes on
    #[test]
    fn a_line_is_written_and_compared() {
        let mut h = harness(Phase::Write);
        h.state_mut().paused = true;
        h.state_mut().config.dictation = true;
        h.state_mut().dictation = Some(Dictation::new((0, 1_000), "猫が好き".into()));
        h.run();
        assert!(h.query_by_label("猫が好き").is_none(), "not shown before");
        // the field has the keyboard by itself
        h.get_by_role(egui::accesskit::Role::TextInput)
            .type_text("猫か好き");
        h.run();
        h.key_press_modifiers(Modifiers::COMMAND, Key::R);
        h.run();
        assert_eq!(commands(&mut h), [ListenCommand::Again]);
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(commands(&mut h), [ListenCommand::Answer("猫か好き".into())]);
        let t = h.state_mut();
        t.phase = Phase::Compared;
        let d = t.dictation.as_mut().unwrap();
        d.answer = Some("猫か好き".into());
        d.compare(None, None);
        h.run();
        h.get_by_label("listen-score 75");
        h.get_by_label("猫が好き");
        h.get_by_label("listen-wrote 猫か好き");
        h.get_by_label("listen-dictated 3 80");
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(commands(&mut h), [ListenCommand::GoOn]);
        // another line: an empty field
        let t = h.state_mut();
        t.phase = Phase::Write;
        t.dictation = Some(Dictation::new((2_000, 3_000), "犬".into()));
        h.run();
        assert_eq!(h.state().state.text, "");
        h.get_by_label("listen-show-line").click();
        h.run();
        assert_eq!(commands(&mut h), [ListenCommand::Answer(String::new())]);
    }
}
