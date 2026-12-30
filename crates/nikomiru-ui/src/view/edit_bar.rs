// SPDX-License-Identifier: GPL-3.0-only

//! The edits of a text field where no keyboard has Ctrl (PORT-006, Android):
//! paste, copy, cut and select all, in a bar above the on-screen keyboard
//! while a field has the focus.

use egui::{Align2, Area, Event, Frame, Id, Key, Margin, Modifiers, Order, Pos2, Rect, vec2};

use super::palette;
use crate::i18n::Translator;

/// An edit asked of the focused field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// The clipboard's text goes in: the app reads it.
    Paste,
    /// The selection goes to the clipboard.
    Copy,
    /// The same, taken away from the field.
    Cut,
    /// Everything is selected.
    All,
}

impl Edit {
    /// egui's events for it; `clipboard` is what a paste puts in.
    pub fn events(self, clipboard: Option<String>) -> Vec<Event> {
        match self {
            Edit::Paste => clipboard
                .filter(|t| !t.is_empty())
                .map(Event::Paste)
                .into_iter()
                .collect(),
            Edit::Copy => vec![Event::Copy],
            Edit::Cut => vec![Event::Cut],
            Edit::All => press(Key::A, Modifiers::COMMAND),
        }
    }
}

/// A key pressed and released.
pub fn press(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .into()
}

/// Where each button of the bar is, in points.
pub type Buttons = Vec<(Edit, Rect)>;

/// The button at `at`.
pub fn button_at(buttons: &[(Edit, Rect)], at: Pos2) -> Option<Edit> {
    buttons
        .iter()
        .find(|(_, rect)| rect.contains(at))
        .map(|(edit, _)| *edit)
}

/// Draws the bar at the bottom of the content. Its buttons only show: a press
/// egui sees outside a field takes the field's focus and selection away, so
/// the app presses them itself, where they are said to be.
pub(crate) fn show(ctx: &egui::Context, tr: &Translator) -> Buttons {
    let mut buttons = Vec::new();
    let content = ctx.content_rect();
    Area::new(Id::unique("edit-bar"))
        .order(Order::Tooltip)
        .fade_in(false)
        .interactable(false)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(content.center_bottom() - vec2(0.0, 6.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(palette::current().card)
                .stroke(egui::Stroke::new(1.0, palette::current().card_border))
                .corner_radius(18.0)
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (key, edit) in [
                            ("edit-paste", Edit::Paste),
                            ("edit-copy", Edit::Copy),
                            ("edit-cut", Edit::Cut),
                            ("edit-all", Edit::All),
                        ] {
                            let button = egui::Button::new(tr.tr(key, &[]));
                            let drawn = ui.add(button.min_size(vec2(44.0, 34.0)));
                            buttons.push((edit, drawn.rect));
                        }
                    });
                });
        });
    buttons
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    // T-PORT-009: the bar's edits reach the focused field.
    #[test]
    fn the_bar_edits_the_focused_field() {
        #[derive(Default)]
        struct State {
            text: String,
            buttons: Buttons,
        }
        let tr = Translator::new("en");
        let mut h = Harness::builder()
            .with_size(vec2(400.0, 300.0))
            .allow_missing_glyphs()
            .build_ui_state(
                move |ui, s: &mut State| {
                    s.buttons = show(ui.ctx(), &tr);
                    let label = ui.label("Word");
                    ui.text_edit_singleline(&mut s.text).labelled_by(label.id);
                },
                State {
                    text: "猫".into(),
                    ..State::default()
                },
            );
        h.get_by_role(egui::Role::TextInput).focus();
        h.run();
        let edit = |h: &mut Harness<'_, State>, label: &str, clipboard: &str| {
            let at = h.get_by_label(label).rect().center();
            let asked = button_at(&h.state().buttons, at).unwrap();
            for event in asked.events(Some(clipboard.into())) {
                h.event(event);
            }
            h.run();
            asked
        };
        assert_eq!(edit(&mut h, "Select all", ""), Edit::All);
        assert_eq!(edit(&mut h, "Paste", "犬が好き"), Edit::Paste);
        assert_eq!(
            h.state().text,
            "犬が好き",
            "the paste replaced the selection"
        );
        edit(&mut h, "Select all", "");
        assert_eq!(edit(&mut h, "Cut", ""), Edit::Cut);
        assert_eq!(h.state().text, "");
        assert_eq!(button_at(&h.state().buttons, Pos2::ZERO), None);
    }

    #[test]
    fn an_empty_clipboard_pastes_nothing() {
        assert!(Edit::Paste.events(None).is_empty());
        assert!(Edit::Paste.events(Some(String::new())).is_empty());
    }
}
