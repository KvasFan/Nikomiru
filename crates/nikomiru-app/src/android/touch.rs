// SPDX-License-Identifier: GPL-3.0-only

//! The window on a touch screen (PORT-006): the pages' size on every format,
//! the system bars and the keyboard kept off them, the on-screen keyboard's
//! text into the focused field, the clipboard and the full screen, which
//! winit and egui leave out on Android.

use egui_glow::EguiGlow;
use nikomiru_ui::{Buttons, Edit, Ui, button_at, press};
use winit::window::Window;

use super::activity::{self, Event};

/// The fewest points across the pages are laid out for: a narrower screen
/// (a phone held upright) draws them smaller rather than cut off.
const NARROWEST: f32 = 560.0;
/// The fewest points down, for a phone on its side.
const SHORTEST: f32 = 400.0;

/// How much smaller the pages are drawn on a window of so many points.
pub fn fit(width: f32, height: f32) -> f32 {
    (width / NARROWEST).min(height / SHORTEST).clamp(0.4, 1.0)
}

/// What the activity was asked for last.
#[derive(Debug, Default)]
pub struct Touch {
    /// The field with the on-screen keyboard.
    field: Option<egui::Id>,
    fullscreen: bool,
    /// Whether the system's icons were asked to be dark.
    bright: Option<bool>,
    /// The edits over the keyboard, and the finger that is on one.
    buttons: Buttons,
    pressing: Option<(u64, Edit)>,
}

impl Touch {
    /// Before a frame: the zoom, the safe area, the full screen's state.
    pub fn before(&mut self, egui: &mut EguiGlow, ui: &Ui, window: &Window) {
        let ctx = egui.egui_ctx.clone();
        let size = window.inner_size();
        let native = window.scale_factor() as f32;
        let scale = activity::scale().unwrap_or(native);
        // the user's scale is over what fits (SET-005)
        let zoom = fit(size.width as f32 / scale, size.height as f32 / scale) * ui.scale() * scale
            / native;
        if (ctx.zoom_factor() - zoom).abs() > 0.01 {
            ctx.set_zoom_factor(zoom);
        }
        let input = egui.egui_winit.egui_input_mut();
        if let Some(covered) = activity::insets() {
            let [left, top, right, bottom] =
                covered.map(|p| p.clamp(0, 4096) as f32 / (native * zoom));
            input.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
                left,
                top,
                right,
                bottom,
            }));
        }
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .fullscreen = Some(self.fullscreen);
    }

    /// The frame, and what it asks of the activity.
    pub fn run(&mut self, egui: &mut EguiGlow, ui: &mut Ui, window: &Window) {
        let mut wanted = None;
        let mut copied = Vec::new();
        egui.run(window, |root| {
            let ctx = root.ctx().clone();
            ui.frame(root);
            self.buttons = match self.field {
                Some(_) => ui.edit_bar(&ctx),
                None => Vec::new(),
            };
            ctx.output(|o| {
                wanted = o.ime.as_ref().map(|ime| ime.purpose);
                copied.extend(o.commands.iter().filter_map(|c| match c {
                    egui::OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                }));
            });
        });
        let bright = Some(ui.bright_edges());
        if bright != self.bright {
            activity::bright(bright == Some(true));
            self.bright = bright;
        }
        if let Some(text) = copied.pop() {
            activity::copy(&text);
        }
        let field = wanted.and_then(|_| egui.egui_ctx.memory(|m| m.focused()));
        if field != self.field {
            let password = wanted == Some(egui::IMEPurpose::Password);
            activity::keyboard(field.is_some(), password);
            self.field = field;
            // the edit bar comes or goes with it
            egui.egui_ctx.request_repaint();
        }
        // leaving the video shows the bars again
        let asked = ui
            .take_fullscreen()
            .or((self.fullscreen && !ui.video_shown()).then_some(false));
        if let Some(on) = asked
            && on != self.fullscreen
        {
            self.fullscreen = on;
            activity::fullscreen(on, ui.video_shown());
            egui.egui_ctx.request_repaint();
        }
    }

    /// Whether a touch is the edit bar's, which egui does not see; lifted on
    /// the button it came down on, the edit is made.
    pub fn takes(&mut self, egui: &mut EguiGlow, touch: &winit::event::Touch) -> bool {
        use winit::event::TouchPhase;
        let scale = egui.egui_ctx.pixels_per_point();
        let at = egui::pos2(
            touch.location.x as f32 / scale,
            touch.location.y as f32 / scale,
        );
        match (touch.phase, self.pressing) {
            (TouchPhase::Started, _) => {
                self.pressing = button_at(&self.buttons, at).map(|edit| (touch.id, edit));
                self.pressing.is_some()
            }
            (TouchPhase::Moved, Some((id, _))) => id == touch.id,
            (TouchPhase::Ended | TouchPhase::Cancelled, Some((id, edit))) if id == touch.id => {
                self.pressing = None;
                if touch.phase == TouchPhase::Ended && button_at(&self.buttons, at) == Some(edit) {
                    self.edit(egui, edit);
                }
                true
            }
            _ => false,
        }
    }

    fn edit(&self, egui: &mut EguiGlow, edit: Edit) {
        let clipboard = match edit {
            Edit::Paste => activity::clipboard(),
            _ => None,
        };
        egui.egui_winit
            .egui_input_mut()
            .events
            .extend(edit.events(clipboard));
        egui.egui_ctx.request_repaint();
    }

    /// The on-screen keyboard's text and keys, given to egui.
    pub fn typed(&self, egui: &mut EguiGlow, event: &Event) {
        use egui::{ImeEvent, Key};
        let plain = egui::Modifiers::NONE;
        let events = match event {
            Event::Commit(text) if text == "\n" => press(Key::Enter, plain),
            Event::Commit(text) => vec![egui::Event::Ime(ImeEvent::Commit(text.clone()))],
            Event::Compose(text) => vec![egui::Event::Ime(ImeEvent::Preedit {
                text: text.clone(),
                active_range_chars: None,
            })],
            Event::Delete(before, after) => (0..*before)
                .flat_map(|_| press(Key::Backspace, plain))
                .chain((0..*after).flat_map(|_| press(Key::Delete, plain)))
                .collect(),
            Event::Edit(name) => {
                let key = match name.as_str() {
                    "paste" => return self.edit(egui, Edit::Paste),
                    "copy" => return self.edit(egui, Edit::Copy),
                    "cut" => return self.edit(egui, Edit::Cut),
                    "all" => return self.edit(egui, Edit::All),
                    // the user put the keyboard away: the field lets go, so
                    // that a tap on it shows the keyboard again
                    "hidden" => {
                        if let Some(field) = self.field {
                            egui.egui_ctx.memory_mut(|m| m.surrender_focus(field));
                        }
                        return;
                    }
                    "backspace" => Key::Backspace,
                    "delete" => Key::Delete,
                    "enter" => Key::Enter,
                    "left" => Key::ArrowLeft,
                    "right" => Key::ArrowRight,
                    "up" => Key::ArrowUp,
                    "down" => Key::ArrowDown,
                    "tab" => Key::Tab,
                    _ => return,
                };
                press(key, plain)
            }
            Event::Open(_) | Event::Dark(_) | Event::Insets => return,
        };
        egui.egui_winit.egui_input_mut().events.extend(events);
    }
}
