// SPDX-License-Identifier: GPL-3.0-only

//! The dialog that makes some fields of a card again (ANK-056): which note,
//! what each field holds and what it will hold, then the change, and its
//! undo.

use egui::{
    Align, Button, Frame, Layout, Margin, Rect, RichText, ScrollArea, Stroke, Ui, UiBuilder, vec2,
};

use super::dict_page::full_screen;
use super::popups::Translate;
use super::{palette, theme};
use crate::card_update::{CardCommand, CardDialog, CardField, CardTarget, Part};
use crate::session::Session;
use crate::ui::Command;

pub(crate) fn show(ctx: &egui::Context, s: &Session, d: &CardDialog, out: &mut Vec<Command>) {
    let tr = |id: &str, args: &[(&str, String)]| s.translator().tr(id, args);
    draw(ctx, d, &tr, out);
}

/// A field's value as it is read: its text, or the names of its media.
fn readable(value: &str) -> String {
    let text = nikomiru_anki::html::text(value);
    let shown = if text.trim().is_empty() {
        value.trim()
    } else {
        text.trim()
    };
    let mut cut: String = shown.chars().take(200).collect();
    if cut.len() < shown.len() {
        cut.push('…');
    }
    cut
}

/// What `field` will hold.
fn new_value(d: &CardDialog, field: &CardField, tr: &Translate<'_>) -> String {
    let new = match field.part {
        Part::Sentence => d.request.sentence.clone(),
        Part::Audio => {
            let (start, end) = d.request.clip.unwrap_or_default();
            tr(
                "card-update-new-audio",
                &[
                    ("start", crate::subtitles::precise_clock(start)),
                    ("end", crate::subtitles::precise_clock(end)),
                ],
            )
        }
        Part::Picture => tr(
            "card-update-new-picture",
            &[("time", crate::subtitles::clock(d.request.position_ms))],
        ),
    };
    if d.append && !field.value.trim().is_empty() {
        format!("{}\n{new}", readable(&field.value))
    } else {
        new
    }
}

fn target(ui: &mut Ui, d: &CardDialog, tr: &Translate<'_>, edit: &mut dyn FnMut(CardCommand)) {
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled_ui(!d.busy, |ui| {
            if let Some(last) = d.last {
                let on = d.target == CardTarget::Last(last);
                if ui.radio(on, tr("card-update-last", &[])).clicked() {
                    edit(CardCommand::Target(CardTarget::Last(last)));
                }
            }
            let on = d.target == CardTarget::Selected;
            if ui.radio(on, tr("card-update-selected", &[])).clicked() {
                edit(CardCommand::Target(CardTarget::Selected));
            }
            if ui.button(tr("card-update-look-again", &[])).clicked() {
                edit(CardCommand::Target(d.target));
            }
        });
        if d.busy {
            ui.spinner();
        }
    });
}

fn lines(ui: &mut Ui, d: &CardDialog, tr: &Translate<'_>, edit: &mut dyn FnMut(CardCommand)) {
    ui.add(egui::Label::new(RichText::new(&d.request.sentence).size(17.0)).wrap());
    ui.horizontal_wrapped(|ui| {
        for (enabled, id, command) in [
            (d.more.0, "mining-add-previous", CardCommand::Previous(true)),
            (
                d.cues.0 < d.reference,
                "mining-drop-previous",
                CardCommand::Previous(false),
            ),
            (d.more.1, "mining-add-next", CardCommand::Next(true)),
            (
                d.cues.1 > d.reference,
                "mining-drop-next",
                CardCommand::Next(false),
            ),
        ] {
            if ui
                .add_enabled(enabled && !d.busy, Button::new(tr(id, &[])))
                .clicked()
            {
                edit(command);
            }
        }
    });
}

/// Draws the dialog.
pub(crate) fn draw(
    ctx: &egui::Context,
    d: &CardDialog,
    tr: &Translate<'_>,
    out: &mut Vec<Command>,
) {
    let t = |id: &str| tr(id, &[]);
    let p = palette::current();
    let screen = ctx.content_rect();
    let size = vec2(
        640.0_f32.min(screen.width() - 32.0).max(0.0),
        640.0_f32.min(screen.height() - 32.0).max(0.0),
    );
    let mut edit = |c: CardCommand| out.push(Command::Card(c));
    let section = |ui: &mut Ui, text: String| {
        ui.add_space(4.0);
        ui.label(
            RichText::new(text)
                .size(15.0)
                .family(theme::bold())
                .color(p.accent_text),
        );
    };
    full_screen(ctx, "card-update", p.backdrop, |ui| {
        let rect = Rect::from_center_size(screen.center(), size);
        let mut ui = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        Frame::new()
            .fill(p.dialog)
            .stroke(Stroke::new(1.0, p.card_border))
            .corner_radius(10)
            .inner_margin(Margin::same(16))
            .show(&mut ui, |ui| {
                ui.set_width((size.x - 34.0).max(0.0));
                ui.visuals_mut().override_text_color = Some(p.text);
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.label(
                    RichText::new(t("card-update-title"))
                        .size(20.0)
                        .family(theme::bold()),
                );
                ScrollArea::vertical()
                    .id_salt("card-update-body")
                    .max_height((size.y - 130.0).max(0.0))
                    .show(ui, |ui| {
                        section(ui, t("card-update-from"));
                        lines(ui, d, tr, &mut edit);
                        section(ui, t("card-update-which"));
                        target(ui, d, tr, &mut edit);
                        if let Some(error) = &d.error {
                            ui.colored_label(p.bad, error);
                        }
                        if let Some(status) = &d.status {
                            ui.colored_label(p.good, status);
                        }
                        let Some(found) = &d.found else {
                            return;
                        };
                        ui.label(RichText::new(&found.word).size(20.0).family(theme::bold()));
                        ui.label(
                            RichText::new(tr(
                                "card-update-note",
                                &[
                                    ("model", found.model.clone()),
                                    ("id", found.note_id.to_string()),
                                ],
                            ))
                            .color(p.details),
                        );
                        section(ui, t("card-update-parts"));
                        for part in Part::ALL {
                            if !found.fields.iter().any(|f| f.part == part) {
                                continue;
                            }
                            let can = d.can(part);
                            let mut on = can && d.parts.contains(&part);
                            let ticked = ui.add_enabled(
                                can && !d.busy,
                                egui::Checkbox::new(&mut on, t(part.label())),
                            );
                            if ticked.changed() {
                                edit(CardCommand::Part(part, on));
                            }
                            for field in found.fields.iter().filter(|f| f.part == part) {
                                ui.indent((&field.name, "values"), |ui| {
                                    let old = readable(&field.value);
                                    let old = if old.is_empty() {
                                        t("card-update-empty")
                                    } else {
                                        old
                                    };
                                    ui.label(
                                        RichText::new(format!("{}: {old}", field.name))
                                            .color(p.details),
                                    );
                                    if on {
                                        ui.label(format!("→ {}", new_value(d, field, tr)));
                                    }
                                });
                            }
                        }
                        let mut append = d.append;
                        if ui
                            .add_enabled(
                                !d.busy,
                                egui::Checkbox::new(&mut append, t("card-update-append")),
                            )
                            .changed()
                        {
                            edit(CardCommand::Append(append));
                        }
                        ui.label(RichText::new(t("card-update-rest")).color(p.details));
                    });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let ready = !d.busy && d.found.is_some() && !d.chosen().is_empty();
                    if ui
                        .add_enabled(ready, Button::new(t("card-update-apply")))
                        .clicked()
                    {
                        edit(CardCommand::Apply);
                    }
                    if let Some(change) = &d.change {
                        let label = tr("card-update-undo", &[("word", change.word.clone())]);
                        if ui.add_enabled(!d.busy, Button::new(label)).clicked() {
                            edit(CardCommand::Undo);
                        }
                    }
                    if ui.button(t("card-update-close")).clicked() {
                        edit(CardCommand::Close);
                    }
                });
            });
    });
}
