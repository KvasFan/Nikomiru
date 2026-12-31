// SPDX-License-Identifier: GPL-3.0-only

//! The window of the subtitle's sections (SUB-064): the offset of each, to
//! listen to, correct, keep, or undo.

use egui::{Align2, DragValue, Grid, Id, RichText, ScrollArea, Ui, WidgetInfo, vec2};
use nikomiru_subs::sections::Section;

use super::palette;
use crate::session::Session;
use crate::subtitles::clock;
use crate::ui::{Command, SectionsCommand};

/// The interface's strings.
type Tr<'a> = &'a dyn Fn(&str) -> String;

/// What the window shows.
pub(crate) struct Scene<'a> {
    pub sections: Vec<Section>,
    /// The subtitles are placed by them.
    pub active: bool,
    /// They are not kept yet.
    pub trying: bool,
    pub busy: bool,
    pub tr: Tr<'a>,
}

/// The window, when it is open.
pub(crate) fn show(ctx: &egui::Context, s: &Session, out: &mut Vec<Command>) {
    let tr = |id: &str| s.translator().tr(id, &[]);
    let scene = Scene {
        sections: s.sections_shown(),
        active: !s.subs.sections().is_empty(),
        trying: s.subs.trying_sections(),
        busy: s.sections_busy,
        tr: &tr,
    };
    let mut open = true;
    egui::Window::new(tr("sub-sections"))
        .id(Id::unique("sub-sections"))
        .open(&mut open)
        .anchor(Align2::LEFT_TOP, vec2(16.0, 16.0))
        .default_width(360.0)
        .resizable(true)
        .collapsible(true)
        .show(ctx, |ui| draw(ui, &scene, out));
    if !open {
        out.push(Command::Sections(SectionsCommand::Open(false)));
    }
}

/// The window's contents.
pub(crate) fn draw(ui: &mut Ui, s: &Scene<'_>, out: &mut Vec<Command>) {
    let tr = s.tr;
    let mut push = |c| out.push(Command::Sections(c));
    ui.label(RichText::new(tr("sub-sections-hint")).color(palette::current().details));
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!s.busy, egui::Button::new(tr("sub-sections-find")))
            .clicked()
        {
            push(SectionsCommand::Find);
        }
        if ui
            .add_enabled(!s.busy, egui::Button::new(tr("sub-sections-split")))
            .on_hover_text(tr("sub-sections-split-hint"))
            .clicked()
        {
            push(SectionsCommand::Split);
        }
        if s.busy {
            ui.spinner();
            ui.label(tr("sub-sections-busy"));
        }
    });
    ui.separator();
    let several = s.sections.len() > 1;
    ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
        Grid::new("sub-sections-list")
            .num_columns(4)
            .striped(true)
            .show(ui, |ui| {
                for (i, section) in s.sections.iter().enumerate() {
                    let named = |text: String| {
                        move || WidgetInfo::labeled(egui::Role::Button, true, text.clone())
                    };
                    let go = ui.button("▶").on_hover_text(tr("sub-sections-go"));
                    go.widget_info(named(format!("{} {}", tr("sub-sections-go"), i + 1)));
                    if go.clicked() {
                        push(SectionsCommand::GoTo(i));
                    }
                    ui.label(clock(section.from_ms + section.offset_ms));
                    let mut offset = section.offset_ms as f64 / 1000.0;
                    let value = ui.add_enabled(
                        !s.busy,
                        DragValue::new(&mut offset)
                            .speed(0.05)
                            .fixed_decimals(2)
                            .range(-1_200.0..=1_200.0)
                            .suffix(" s"),
                    );
                    if value.changed() {
                        push(SectionsCommand::Offset(i, (offset * 1000.0).round() as i64));
                    }
                    let remove = ui
                        .add_enabled(several && !s.busy, egui::Button::new("✖"))
                        .on_hover_text(tr("sub-sections-remove"));
                    remove.widget_info(named(format!("{} {}", tr("sub-sections-remove"), i + 1)));
                    if remove.clicked() {
                        push(SectionsCommand::Remove(i));
                    }
                    ui.end_row();
                }
            });
    });
    ui.separator();
    let state = match (s.active, s.trying) {
        (false, _) => "sub-sections-none",
        (true, true) => "sub-sections-trying",
        (true, false) => "sub-sections-kept",
    };
    ui.label(tr(state));
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                s.trying && !s.busy,
                egui::Button::new(tr("sub-sections-keep")),
            )
            .clicked()
        {
            push(SectionsCommand::Keep);
        }
        if ui
            .add_enabled(
                s.active && !s.busy,
                egui::Button::new(tr("sub-sections-restore")),
            )
            .clicked()
        {
            push(SectionsCommand::Restore);
        }
    });
}
