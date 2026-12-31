// SPDX-License-Identifier: GPL-3.0-only

//! The GUI test harness (TEST §2.1), compiled only with the `test-harness`
//! feature: never in release builds (T-SEC-004). Each command runs on the UI
//! thread through the entry points of the user's input: [`Ui::key`] for keys,
//! [`Ui::dropped`] for drops, the overlay's click command for graphemes, the
//! close path for `quit`. Load milestones arrive as events.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::popup::Rect;
use crate::session::UiEvent;
use crate::shortcuts::{Modifiers, evdev_code};
use crate::ui::{Command, Inbound, Key, Ui, Waker};

static EVENTS: Mutex<VecDeque<(&'static str, Value)>> = Mutex::new(VecDeque::new());
static ARRIVED: Condvar = Condvar::new();
static RELAY: Mutex<Option<Arc<dyn Waker>>> = Mutex::new(None);

/// The UI exists: commands can reach it.
pub(crate) fn install(waker: Arc<dyn Waker>) {
    if let Ok(mut relay) = RELAY.lock() {
        *relay = Some(waker);
    }
}

/// The UI is closing: later commands fail.
pub(crate) fn uninstall() {
    if let Ok(mut relay) = RELAY.lock() {
        *relay = None;
    }
}

/// Records a load milestone for [`wait`].
pub(crate) fn push(event: UiEvent) {
    let entry = match event {
        UiEvent::FileLoaded => ("file-loaded", json!({})),
        UiEvent::FirstFrame => ("first-frame", json!({})),
        UiEvent::NextUp => ("next-up", json!({})),
        UiEvent::WordAudio { found } => ("word-audio", json!({ "found": found })),
        UiEvent::Error(code) => ("error", json!({ "code": code })),
        UiEvent::DictionaryImported => ("dictionary-imported", json!({})),
        UiEvent::CardCreated(note_id) => ("card-created", json!({ "note_id": note_id })),
        UiEvent::ScreenshotSaved(path) => (
            "screenshot-saved",
            json!({ "path": path.to_string_lossy() }),
        ),
        UiEvent::PopupRendered {
            level,
            query,
            headwords,
        } => (
            "popup-rendered",
            json!({ "level": level, "query": query, "headwords": headwords }),
        ),
        UiEvent::CueShown { index, time_pos_ms } => (
            "cue-shown",
            json!({ "index": index, "time_pos": time_pos_ms as f64 / 1000.0 }),
        ),
    };
    if let Ok(mut q) = EVENTS.lock() {
        q.push_back(entry);
        ARRIVED.notify_all();
    }
}

/// Waits for `event`, dropping the events before it. An `error` event ends
/// the wait for anything else with a failure.
pub fn wait(event: &str, timeout: Duration) -> Result<Value, String> {
    let deadline = Instant::now() + timeout;
    let mut q = EVENTS.lock().map_err(|_| "poisoned".to_string())?;
    loop {
        while let Some((name, data)) = q.pop_front() {
            if name == event {
                return Ok(data);
            }
            if name == "error" {
                return Err(format!("error while waiting for {event}: {data}"));
            }
        }
        let left = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| format!("timeout waiting for {event}"))?;
        q = ARRIVED
            .wait_timeout(q, left)
            .map_err(|_| "poisoned".to_string())?
            .0;
    }
}

/// Runs `f` on the UI thread and returns its result, waiting up to 10 s for
/// the window to exist and up to 10 s for the answer.
fn call<T: Send + 'static>(f: impl FnOnce(&mut Ui) -> T + Send + 'static) -> Result<T, String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let waker = loop {
        if let Some(waker) = RELAY.lock().ok().and_then(|r| r.clone()) {
            break waker;
        }
        if Instant::now() >= deadline {
            return Err("the window did not appear".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let (tx, rx) = mpsc::channel();
    waker.wake(Inbound::Harness(Box::new(move |ui| {
        let _ = tx.send(f(ui));
    })));
    // long enough for a machine with far more work than cores: the UI thread
    // waits for mpv's video thread while it draws (`mpv_render_context_render`)
    rx.recv_timeout(Duration::from_secs(30))
        .map_err(|_| "the UI did not answer".to_string())
}

/// Opens a file as the file dialog does.
pub fn open(path: &str) -> Result<(), String> {
    let path = path.to_string();
    call(move |ui| {
        ui.handle(Inbound::Open(path));
    })
}

/// Drops files on the window, through the drop handler (the first counts).
pub fn drop(paths: &[String]) -> Result<(), String> {
    let path = paths
        .first()
        .map(PathBuf::from)
        .ok_or_else(|| "drop: no paths".to_string())?;
    call(move |ui| ui.dropped(&path))
}

/// Presses and releases a key, given by its W3C `code` name, with modifiers
/// (`Ctrl`, `Shift`, `Alt`), through the window's key handler.
pub fn key(code: &str, mods: &[String], repeats: u64, text_focus: bool) -> Result<(), String> {
    let evdev = evdev_code(code).ok_or_else(|| format!("unknown key {code}"))?;
    let mut held = Modifiers::default();
    for m in mods {
        match m.as_str() {
            "Shift" => held.shift = true,
            "Ctrl" => held.ctrl = true,
            "Alt" => held.alt = true,
            other => return Err(format!("unknown modifier {other}")),
        }
    }
    let name = code.to_string();
    call(move |ui| {
        let key = |pressed, repeat| Key {
            evdev,
            mods: held,
            pressed,
            repeat,
        };
        let taken = ui.key(key(true, false), text_focus);
        // held: the auto-repeats of the window system
        for _ in 0..repeats {
            ui.key(key(true, true), text_focus);
        }
        ui.key(key(false, false), text_focus);
        // what the window gives egui: a key no shortcut took, on a page
        if !taken && (ui.page_open() || held.ctrl) {
            let short = name
                .strip_prefix("Key")
                .or_else(|| name.strip_prefix("Digit"))
                .unwrap_or(&name);
            if let Some(k) = egui::Key::from_name(short) {
                let modifiers = egui::Modifiers {
                    alt: held.alt,
                    ctrl: held.ctrl,
                    shift: held.shift,
                    command: held.ctrl,
                    mac_cmd: false,
                };
                for pressed in [true, false] {
                    ui.inject(egui::Event::Key {
                        key: k,
                        physical_key: Some(k),
                        pressed,
                        repeat: false,
                        modifiers,
                    });
                }
            }
        }
    })
}

/// One physical window key event, preserving a held key across calls.
pub fn key_event(
    code: &str,
    mods: Vec<String>,
    pressed: bool,
    repeat: bool,
    text_focus: bool,
) -> Result<(), String> {
    let evdev = evdev_code(code).ok_or_else(|| format!("unknown key {code}"))?;
    let mut held = Modifiers::default();
    for m in mods {
        match m.as_str() {
            "Shift" => held.shift = true,
            "Ctrl" => held.ctrl = true,
            "Alt" => held.alt = true,
            _ => return Err("unknown modifier".into()),
        }
    }
    call(move |ui| {
        ui.key(
            Key {
                evdev,
                mods: held,
                pressed,
                repeat,
            },
            text_focus,
        );
    })
}

/// Deliver the same transient-control cleanup as the native focus-loss event.
pub fn focus_lost() -> Result<(), String> {
    call(|ui| ui.focus_lost())
}

/// "Hide" on the library's first steps (LIB-013).
pub fn hide_first_steps() -> Result<(), String> {
    call(|ui| ui.run(Command::HideFirstSteps))
}

/// Moves the pointer to `(x, y)`, in points, as the window would.
pub fn pointer(x: f32, y: f32) -> Result<(), String> {
    call(move |ui| {
        ui.run(Command::MouseMoved);
        ui.inject(egui::Event::PointerMoved(egui::pos2(x, y)));
    })
}

/// Presses or releases the primary button at (`x`, `y`), as a mouse does:
/// with [`pointer`] in between, a real drag.
pub fn button(x: f32, y: f32, pressed: bool) -> Result<(), String> {
    call(move |ui| {
        ui.run(Command::MouseMoved);
        ui.inject(egui::Event::PointerMoved(egui::pos2(x, y)));
        ui.inject(egui::Event::PointerButton {
            pos: egui::pos2(x, y),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    })
}

/// Turns the mouse wheel by `y` points where the pointer is: positive
/// scrolls the page down.
pub fn wheel(y: f32) -> Result<(), String> {
    call(move |ui| {
        ui.inject(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
    })
}

/// Clicks grapheme `grapheme` of cue `cue` (layer `main`, the only one before
/// M7) through the overlay's click command. The anchor is empty, so the popup
/// takes the fallback place.
pub fn click_grapheme(layer: &str, cue: usize, grapheme: usize) -> Result<(), String> {
    if layer != "main" {
        return Err(format!("no subtitle layer {layer}"));
    }
    call(move |ui| {
        let offset = ui
            .session
            .subs
            .cue(cue)
            .and_then(|q| q.graphemes().get(grapheme).map(|g| g.offset))
            .ok_or_else(|| format!("no grapheme {grapheme} in cue {cue}"))?;
        ui.run(Command::GraphemeClicked {
            cue,
            offset,
            anchor: Rect::default(),
        });
        Ok(())
    })?
}

/// An episode's score in the state (KNW-008).
fn episode_score_json(score: Option<crate::scores::EpisodeScore>) -> Value {
    match score {
        Some(crate::scores::EpisodeScore::Score(x)) => {
            json!({ "words": x.words, "known": x.known, "lines": x.lines, "clear": x.clear })
        }
        Some(crate::scores::EpisodeScore::Counting) => json!("counting"),
        None => Value::Null,
    }
}

/// The player state as the page shows it.
pub fn state() -> Result<Value, String> {
    call(|ui| {
        let s = &ui.session;
        let v = &s.view;
        let guided_lookup = json!({
            "rule": s.config().lookup.pause_lookup,
            "target": s.keyboard_lookup(),
            "peeking": s.translation_peeking(),
            "secondary_mode": s.config().subtitles.secondary_obscure,
        });
        // the progress bar and the thumbnail under the pointer (PLY-014)
        let bar_progress = ui
            .view
            .bar
            .progress
            .map_or(Value::Null, |p| json!([p.min.x, p.min.y, p.max.x, p.max.y]));
        let thumbnail = s.bar_hovered().map(|at| {
            json!({
                "at_ms": at,
                "size": s.thumbnail(at).map(|(_, px)| json!(px.size)),
            })
        });
        // the words' marks of each cue shown (LKP-051, LKP-061, KNW-002)
        let marks: Vec<Value> = s
            .subs
            .shown(false)
            .map(|c| match s.word_marks(&c.cue.plain_text) {
                Some(m) => json!({
                    "readings": m.readings.iter().map(|(r, t)| json!([r.start, r.end, t])).collect::<Vec<_>>(),
                    "mined": m.mined.iter().map(|r| json!([r.start, r.end])).collect::<Vec<_>>(),
                    // KNW-002, KNW-003
                    "unknown": m.unknown.iter().map(|r| json!([r.start, r.end])).collect::<Vec<_>>(),
                    "learning": m.learning.iter().map(|r| json!([r.start, r.end])).collect::<Vec<_>>(),
                    "plus_one": m.plus_one,
                    // LKP-062
                    "pitch": m.pitch.iter().map(|(r, p)| json!([r.start, r.end, p.name()])).collect::<Vec<_>>(),
                }),
                None => Value::Null,
            })
            .collect();
        // the words of the subtitle, the most frequent first (KNW-009)
        let word_list = s.word_list().map(|list| {
            list.iter()
                .take(100)
                .map(|w| {
                    json!({
                        "expression": w.expression, "reading": w.reading, "count": w.count,
                        "status": w.status.name(), "card": w.card,
                    })
                })
                .collect::<Vec<_>>()
        });
        let visible: Vec<Value> = s
            .subs
            .active()
            .iter()
            .filter_map(|&i| {
                s.subs
                    .cue(i)
                    .map(|q| json!({ "index": i, "text": q.plain_text }))
            })
            .collect();
        // apart from the big json! below, whose macro would recurse too deep
        let results = s.online_page.results.as_ref().map(|r| {
            let files: Vec<Value> = r
                .candidates
                .iter()
                .map(|c| {
                    json!({
                        "provider": c.provider.name(), "name": c.file_name,
                        "language": c.language, "episode": c.episode,
                    })
                })
                .collect();
            json!({ "files": files, "failed": r.failed })
        });
        let online_page = json!({
            "open": ui.view.online_page_open,
            "busy": s.online_page.busy,
            "status": s.online_page.status.as_ref().map(|(t, ok)| json!({ "text": t, "ok": ok })),
            "query": s.online_page.query.as_ref().map(|q| json!({
                "title": q.title, "season": q.season, "episode": q.episode,
            })),
            "results": results,
        });
        let advanced = s.advanced_card().map(|a| {
            json!({
                "sentence": a.sentence,
                "offset": a.offset,
                "first": a.first,
                "last": a.last,
                "clip": a.clip.map(|(s, e)| [s, e]),
                "frame": format!("{:?}", a.frame),
                "audio": a.audio,
                "fields": a.fields,
                "available_fields": a.available_fields,
                "pinned": a.pinned,
                "senses": a.senses.iter().map(|s| json!({"id":s.id,"label":s.label,"selected":s.selected})).collect::<Vec<_>>(),
                "error": a.error,
            })
        });
        let settings_status = s
            .settings_status
            .as_ref()
            .map(|(t, ok)| json!({ "text": t, "ok": ok }));
        let look = json!({
            "dark": s.look().dark,
            "accent": s.look().accent,
            "scale": s.look().scale,
            "zoom": ui.view.zoom,
            "language": s.translator().language(),
            "subtitle_px": ui.view.overlay.font_px,
        });
        let series_info = s.library_page.series_info.as_ref().map(|i| {
            json!({
                "source": i.source, "anilist_id": i.anilist_id, "mal_id": i.mal_id,
                "romaji": i.romaji, "native": i.native, "episodes": i.episodes,
            })
        });
        let identify = s.library_page.identify.as_ref().map(|i| {
            let choices: Vec<&str> = i.choices.iter().map(|c| c.romaji.as_str()).collect();
            json!({ "series": i.series, "busy": i.busy, "choices": choices })
        });
        let library_page = {
            let page = &s.library_page;
            let home = page.home.as_ref();
            let review = &page.review;
            let review = json!({
                "busy": review.busy,
                "revealed": review.revealed,
                "error": review.error,
                "undo": review.undo.is_some(),
                "confirm_delete": review.confirm_delete.is_some(),
                "cards": review.review.as_ref().map(|r| r.queue.cards.iter().map(|(id, c)| json!({
                    "id": id, "expression": c.expression, "reading": c.reading,
                    "sentence": c.sentence, "glossaries": c.glossaries.len(),
                    "phase": format!("{:?}", c.memory.phase), "reps": c.memory.reps,
                })).collect::<Vec<_>>()),
                "counts": review.review.as_ref().map(|r| json!({
                    "new": r.queue.new, "learning": r.queue.learning,
                    "review": r.queue.review, "total": r.queue.total,
                })),
                "picture": review.review.as_ref().is_some_and(|r| r.picture.is_some()),
                "list": review.review.as_ref().map_or(0, |r| r.list.len()),
                "audio": review.review.as_ref().is_some_and(|r| r.audio.is_some()),
            });
            json!({
                "open": ui.view.library_page_open,
                "review": review,
                "busy": page.busy,
                "status": page.status.as_ref().map(|(t, ok)| json!({ "text": t, "ok": ok })),
                "continue": home.map(|h| h.continue_watching.iter().map(|(u, _)| u.clone()).collect::<Vec<_>>()),
                "series": home.map(|h| h.series.iter().map(|x| json!({
                    "id": x.id, "title": x.record.title, "episodes": x.episodes,
                    "watched": x.watched, "started": x.started,
                    "score": series_score_json(page.scores.get(x.id)),
                })).collect::<Vec<_>>()),
                "folders": home.map(|h| h.folders.iter().map(|(p, f)| json!({
                    "path": p, "grouping": format!("{:?}", f.grouping),
                })).collect::<Vec<_>>()),
                "open_series": page.series.as_ref().map(|(id, eps)| json!({
                    "id": id,
                    "episodes": eps.as_ref().map(|e| e.iter().map(|(u, v)| json!({
                        "uid": u, "path": v.path, "season": v.season, "episode": v.episode,
                        "score": episode_score_json(s.episode_score(u)),
                    })).collect::<Vec<_>>()),
                })),
                "covers": page.covers.keys().collect::<Vec<_>>(),
                "series_info": series_info,
                "identify": identify,
                "episode_words": s.library_page.episode_words.as_ref().map(|study| json!({
                    "uid": study.uid, "words": study.words.iter().map(|w| json!({"expression":w.expression,"reading":w.reading,"count":w.count,"status":w.status.name(),"card":w.card})).collect::<Vec<_>>() })),
                "stats": page.stats.as_ref().map(|st| json!({
                    "analysis_cache": st.analysis_cache,
                    "encounter_words": st.encounter_words,
                    // KNW-063
                    "lookups": st.lookups.iter().map(|(w, name)| json!({
                        "expression": w.expression, "reading": w.reading,
                        "count": w.count, "recent": w.recent, "name": name,
                    })).collect::<Vec<_>>(),
                    "encounters": st.encounters.iter().map(|(uid,title,count)| json!({"uid":uid,"title":title,"count":count})).collect::<Vec<_>>(),
                    "days": st.days.iter().map(|d| json!({
                        "date": d.date, "ms": d.duration_ms, "chars": d.chars,
                    })).collect::<Vec<_>>(),
                    "sessions": st.sessions.iter().map(|(_, s, name)| json!({
                        "name": name, "ms": s.duration_ms, "chars": s.chars,
                        "lookups": s.lookups, "cards": s.cards,
                    })).collect::<Vec<_>>(),
                    "review": st.review.as_ref().map(|r| json!({
                        "today": [r.today.0, r.today.1], "new": r.new,
                        "learning": r.learning, "young": r.young, "mature": r.mature,
                        "ahead": r.ahead,
                    })),
                    // KNW-010
                    "words": st.words.as_ref().map(|w| json!({
                        "known": w.known, "learning": w.learning, "ignored": w.ignored,
                        "anki_known": w.anki_known, "known_today": w.known_by_day.last(),
                    })),
                })),
            })
        };
        let mut state = json!({
            "loaded": v.loaded,
            "title": v.title,
            "time_pos": v.time_pos,
            "duration": v.duration,
            "paused": v.paused,
            "auto_pause_end": s.auto_pause_end(),
            "volume": v.volume,
            "muted": v.muted,
            "speed": v.speed,
            "aid": v.aid.unwrap_or(0),
            "error": v.error.clone().unwrap_or_default(),
            "toast": ui.view.last_toast,
            "controls_visible": s.controls_visible(),
            "fullscreen": ui.view.fullscreen,
            "subtitles": {
                "version": s.sub_list_version,
                "source": s.subs.source.as_ref().map(|x| x.key()),
                "incomplete": s.subs.incomplete,
                "read_progress": s.subs.read_progress,
                "menu": s.subtitle_menu(),
                "encoding": s.subs.encoding,
                "delay_ms": s.subs.timeline().delay_ms,
                "sections": s.subs.sections().iter()
                    .map(|x| [x.from_ms, x.offset_ms]).collect::<Vec<_>>(),
                "sections_trying": s.subs.trying_sections(),
                "sections_open": s.sections_open,
                "sections_busy": s.sections_busy,
                "starts": s.subs.timeline().cues().iter().take(8)
                    .map(|c| c.start_ms).collect::<Vec<_>>(),
                "cues": s.subs.timeline().cues().len(),
                "visible": visible,
                "selected": s.subs.selection.map(|(c, o)| json!([c, o])),
                "obscure": s.obscure_now().name(),
                "disabled": s.subs.disabled,
                "highlight": s.subs.highlight.as_ref().map(|(c, r)| json!([c, r.start, r.end])),
                "marks": marks,
                "words": word_list,
                // KNW-007
                "score": s.score().map(|r| match r {
                    Ok(x) => json!({ "words": x.words, "known": x.known, "lines": x.lines, "clear": x.clear }),
                    Err(done) => json!({ "counting": done }),
                }),
            },
            "secondary": {
                "source": s.secondary.source.as_ref().map(|x| x.key()),
                "cues": s.secondary.timeline().cues().len(),
                "delay_ms": s.secondary.timeline().delay_ms,
                "visible": s.secondary.shown(false).map(|q| q.cue.plain_text.clone()).collect::<Vec<_>>(),
                "obscure": s.secondary_obscure_now().name(),
            },
            "popups": s.popups.stack().iter().map(|p| json!({
                "query": p.query,
                "entry": p.entry,
                "entries": p.reply.as_ref().map_or(0, |r| r.entries),
                "loading": p.reply.is_none(),
                "empty": p.reply.as_ref().is_some_and(|r| r.empty),
                "cards": p.cards.iter().map(|c| c.name()).collect::<Vec<_>>(),
                "menu": p.menu,
                "audio": p.audio.as_ref().map(|(entry, menu)| match menu {
                    crate::word_audio::AudioMenu::Loading => json!({ "entry": entry, "loading": true }),
                    crate::word_audio::AudioMenu::Items(items) => json!({
                        "entry": entry,
                        "items": items.iter().map(|i| json!({ "label": i.label, "url": i.url })).collect::<Vec<_>>(),
                    }),
                }),
            })).collect::<Vec<_>>(),
            "paused_for_lookup": s.popups.paused_for_lookup(),
            "anki_page": json!({
                "open": ui.view.anki_page_open,
                "busy": s.anki_page.busy,
                "profiles": s.anki_config().profiles.iter().map(|p|p.name.clone()).collect::<Vec<_>>(),
                "active_profile": s.anki_config().active_profile,
                "deck": s.anki_config().deck,
                "model": s.anki_config().note_type,
                "status": s.anki_page.status.as_ref().map(|(t, ok)| json!({ "text": t, "ok": ok })),
                "decks": s.anki_page.lists.as_ref().map(|l| l.decks.clone()),
                "models": s.anki_page.lists.as_ref().map(|l| l.models.clone()),
                "fields": s.anki_page.lists.as_ref().map(|l| l.fields.clone()),
            }),
            "advanced": advanced,
            "settings_tab": ui.view.settings_tab.key(),
            "settings_open": ui.view.settings_open(),
            "settings_status": settings_status,
            "look": look,
            "next_up": s.next_up().map(|(t, n)| json!({ "title": t, "seconds": n })),
            "library_page": library_page,
            "sub_list_open": ui.view.sub_list_open,
            "services_page": json!({
                "open": ui.view.services_page_open,
                "status": s.services_status.as_ref().map(|(t, ok)| json!({ "text": t, "ok": ok })),
                "providers": s.online_config().0.providers,
            }),
            "player_page": json!({
                "open": ui.view.player_page_open,
                "presets": s.player_page.presets,
                "status": s.player_page.status.as_ref().map(|(t, ok)| json!({ "text": t, "ok": ok })),
                "preview": s.player_page.preview.as_ref().map(|p| json!({
                    "source": p.source,
                    "lines": p.lines.iter().map(|l| json!({
                        "line": l.line, "text": l.text, "status": format!("{:?}", l.status),
                    })).collect::<Vec<_>>(),
                })),
                "set": s.player_set().values,
                "import_folder": s.mpv_conf_folder(),
                "raw": s.player_set().raw,
                "preset": s.player_preset(),
            }),
            "online_page": online_page,
            "missing_link": s.missing_link.as_ref().map(|m| json!({
                "uid": m.link.uid,
                "path": m.path,
            })),
            "dictionaries": s.dict_page.json(),
        });
        state["guided_lookup"] = guided_lookup;
        state["web_video"] =
            json!({ "page": s.web_page(), "loading": s.web_loading(), "error": s.web_error });
        state["audio_export"] = json!({
            "running": s.audio_export.running.is_some(),
            "written": s.audio_export.report.as_ref().map(|r| &r.written),
            "failed": s.audio_export.report.as_ref().map(|r| &r.failed),
        });
        // SUB-027
        state["moving_subtitles"] = json!(s.moving_subtitles().is_some());
        // INS-001
        state["concordance"] = s.subtitle_examples().map_or(
            Value::Null,
            |c| json!({"label":c.label,"indices":c.indices}),
        );
        // SUB-065
        let (left, wait) = s.listening();
        state["line_repeats_left"] = json!(left);
        state["line_wait"] = json!(wait);
        // SUB-066, SUB-067
        state["listening"] = json!({
            "phase": s.listening_phase().map(|p| p.name()),
            "answer": s.dictation().and_then(|d| d.answer.as_ref()),
            "score": s.dictation().and_then(|d| d.result.as_ref()).map(|r| r.score),
            "dictated": s.dictated(),
        });
        state["study_goal"] = json!([
            s.config().statistics.goal_minutes,
            s.config().statistics.goal_characters
        ]);
        state["subtitle_study"] = json!({"shown":ui.view.list.study_rows(), "vocabulary_scope":s.vocabulary_scope_id(), "practice_remaining":s.practice_remaining(), "practice_cues":s.practice_cues_remaining(), "practice_wait_ms":s.practice_wait_ms(), "selected":ui.view.list.study_selection(), "revealed":ui.view.list.study_reveals()});
        state["recall"]=s.recall().map_or(Value::Null,|r| {
            let summary=r.summary();json!({"id":r.id,"source":r.source,"cards":r.cards,"order":r.order,"pending":r.pending,"history":r.history,"revealed":r.revealed,"hint_revealed":r.hint_revealed,"hint_source":r.hint_source,"current":r.current().map(|c|&c.expression),"done":r.done(),"summary":{"good":summary.good,"again":summary.again,"skipped":summary.skipped,"attempts":summary.attempts},"covered":s.recall_covered})
        });
        state["recall_history"] = json!(s.config().lookup.recall_history);
        state["recall_history_failed"] = json!(s.recall_history_failed());
        state["recall_history_open"] = json!(ui.view.recall_history_open);
        state["word_status_undo"] = json!(s.word_status_undo_available());
        state["study_presets"] = json!(s.config().lookup.study_presets);
        state["subtitle_presets"] = json!(s.config().subtitles.study_presets);
        state["study_popup"] = json!({"open": s.study_popup_open(), "cue": s.popups.root_cue()});
        state["setup_open"] = json!(s.setup_page.open);
        state["setup"] = json!({
            "running": s.setup_page.running,
            "items": s.setup_page.items.iter().map(|(id, state)| (id.clone(), format!("{state:?}"))).collect::<std::collections::BTreeMap<_, _>>(),
            "paths": { "ffmpeg": s.config().paths.ffmpeg, "deno": s.config().paths.deno, "yt_dlp": s.config().paths.yt_dlp, "pdftotext": s.config().paths.pdftotext, "whisper": s.config().paths.whisper },
        });
        state["line_tools"] = s.line_tools.json();
        state["speech"] = json!({
            "running": s.speech_running(),
            "status": s.speech_status().map(|(text, _)| text),
        });
        state["card_dialog"] = json!(s.card_dialog.as_ref().map(|d| json!({
            "busy": d.busy,
            "error": d.error,
            "status": d.status,
            "note": d.found.as_ref().map(|f| f.note_id),
            "word": d.found.as_ref().map(|f| f.word.clone()),
            "fields": d.found.as_ref().map(|f| f.fields.iter()
                .map(|f| json!([f.name, f.value])).collect::<Vec<_>>()),
            "sentence": d.request.sentence,
            "undo": d.change.is_some(),
        })));
        state["skip"] = json!({
            "off": s.skip.record.off,
            "marks": s.skip.marks.iter()
                .map(|m| json!([if m.ending { "ending" } else { "opening" }, m.start_ms, m.end_ms]))
                .collect::<Vec<_>>(),
            "offered": s.skip_offered().map(|m| m.start_ms),
            "back": s.skip_back_offered().map(|m| m.start_ms),
        });
        state["chapters"] = json!(v.chapters.iter().map(|c| c.time).collect::<Vec<_>>());
        state["batch_mining"] = json!({"open":s.batch.open,"stage":format!("{:?}",s.batch.stage),"active":s.batch.active,"stop_requested":s.batch.stop_requested,"error":s.batch.error,"cursor":s.batch.cursor,"run":s.batch.run,"journals":s.batch.journals,"entries":s.batch.selection.entries.iter().map(|e|json!({"operation":e.operation,"selected":e.selected,"enabled":e.enabled,"audio":e.audio,"image":e.image,"status":e.status,"contexts":e.contexts.iter().map(|c|json!({"expression":c.request.expression,"reading":c.request.reading,"sentence":c.request.sentence,"title":c.request.title,"offset":c.request.offset,"clip":c.request.clip,"source_uid":c.source_uid})).collect::<Vec<_>>(),"preview":e.preview.as_ref().map(|p|json!({"destination":p.destination,"deck":p.deck,"note_type":p.note_type,"tags":p.tags,"fields":p.fields,"audio":p.audio,"image":p.image}))})).collect::<Vec<_>>()});
        state["sentence_bank"] = json!({"open":s.bank.open,"indexing":s.bank.indexing,"querying":s.bank.querying,"error":s.bank.error,"epoch":s.bank.epoch,"expression":s.bank.expression,"reading":s.bank.reading,"batches":s.bank.batches.iter().map(|b|json!({"key":b.key,"title":b.title,"count":b.count})).collect::<Vec<_>>(),"examples":s.bank.examples.iter().map(|e|json!({"sentence":e.sentence,"batch":e.batch,"title":e.title,"ranges":e.ranges})).collect::<Vec<_>>()});
        state["cloze"] = json!({"open":s.clozes.open,"busy":s.clozes.busy,"error":s.clozes.error,"preview":s.clozes.preview,"items":s.clozes.items,"round":s.clozes.round.as_ref().map(|r|json!({"index":r.index,"total":r.rows.len(),"scheduled":r.scheduled,"mode":format!("{:?}",r.mode),"prompt":r.current().and_then(|c|c.prompt()),"feedback":r.feedback,"input":r.input,"options":r.options(),"results":r.results.iter().map(|x|format!("{x:?}")).collect::<Vec<_>>(),"undo":r.undo.is_some(),"answer":r.feedback.and_then(|_|r.current().map(|c|&c.phrase.text))}))});
        state["dictionary_sound"] = json!(s.last_dictionary_sound);
        state["study_language"] = json!(s.study_language());
        state["updates"] = json!({
            "configured": s.updates_configured(),
            "owner": format!("{:?}", s.update_owner()),
            "checking": s.updates.checking,
            "up_to_date": s.updates.up_to_date,
            "available": s.updates.available.as_ref().map(|a| json!({"release": a.release, "artifact": a.artifact.is_some()})),
            "downloading": s.updates.downloading.is_some(),
            "downloaded": s.updates.downloaded,
            "installing": s.updates.installing,
            "installed": s.updates.installed,
            "error": s.updates.error,
            "channel": s.config().updates.channel,
        });
        state["shaders"] = json!({
            "installed": s.shader_pack_installed(),
            "busy": s.shader_pack_busy(),
            "overridden": s.shaders_overridden(),
            "preset": s.config().player.shader_preset,
            "palette": s.config().general.palette,
        });
        state["shortcuts"] = json!({
            "overrides": s.config().shortcuts,
            "status": s.settings_status.as_ref().map(|(t, _)| t),
            "preview": s.shortcut_preview.as_ref().map(|p| json!({
                "changes": p.changes.iter().map(|c| json!({"action": c.action.name(), "before": c.before, "after": c.after})).collect::<Vec<_>>(),
                "unknown": p.unknown,
                "invalid": p.invalid,
                "conflicts": p.conflicts.iter().map(|c| &c.chord).collect::<Vec<_>>(),
                "applicable": p.applicable(),
            })),
        });
        state["podcasts"] = json!({
            "open": s.podcasts.open,
            "busy": s.podcasts.busy,
            "fetching": s.podcasts.fetching,
            "error": s.podcasts.error,
            "notice": s.podcasts.notice,
            "download": s.podcasts.download.as_ref().map(|d| json!({"feed":d.feed,"episode":d.episode,"done":d.done,"total":d.total})),
            "dir": s.podcasts_dir(),
            "feeds": s.podcasts.feeds.iter().map(|f| json!({
                "id": f.id, "url": f.url, "title": f.title, "link": f.link,
                "episodes": f.episodes.iter().map(|e| json!({
                    "id": e.id, "title": e.title, "link": e.link, "listed": e.listed,
                    "file": e.file, "transcript_file": e.transcript_file,
                    "transcript": e.transcript.as_ref().map(|t| &t.mime),
                    "partial": e.file.is_none() && s.podcast_partial(&f.id, e),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        });
        state["reader_tools"] = json!({
            "open": s.reader.open,
            "tab": format!("{:?}", s.reader.tab),
            "busy": s.reader.busy,
            "error": s.reader.error,
            "editor": s.reader.editor.as_ref().map(annotation_json),
            "items": s.reader.items.iter().map(|a| {
                let mut row = annotation_json(a);
                row["current"] = json!(s.annotation_current(a));
                row
            }).collect::<Vec<_>>(),
            "search": {
                "query": s.reader.search.query,
                "epoch": s.reader.search.epoch,
                "running": s.reader.search.running,
                "error": s.reader.search.error,
                "outcome": s.reader.search.outcome.as_ref().map(|o| json!({
                    "epoch": o.epoch,
                    "searched": o.searched,
                    "failed": o.failed,
                    "truncated": o.truncated,
                    "hits": o.hits.iter().map(|h| json!({"uid":h.uid,"title":h.title,"chapter":h.chapter,"paragraph":h.paragraph,"start":h.start,"end":h.end,"text":h.text,"snippet":h.snippet.0})).collect::<Vec<_>>(),
                })),
            },
        });
        state["phrases"] = json!({"open":ui.view.phrases_open,"busy":s.phrases.busy,"error":s.phrases.error,"editor":s.phrases.editor,"items":s.phrases.items});
        state["books"] = json!({
            "list": s.books_page.list.iter().map(|(uid, b)| {
                let whole_score = match s.books_page.scores.get(uid) {
                    Some(crate::book_scores::Status::Counting) => json!("counting"),
                    Some(crate::book_scores::Status::Score(score)) => json!({"words":score.words,"known":score.known,"paragraphs":score.lines,"clear":score.clear}),
                    Some(crate::book_scores::Status::NoText) => json!("no-text"),
                    Some(crate::book_scores::Status::TooLarge) => json!("too-large"),
                    Some(crate::book_scores::Status::Failed(error)) => json!({"error":error}),
                    None => Value::Null,
                };
                json!({ "uid":uid, "title": b.title, "read": b.read_chars, "chapter": b.chapter, "chars": b.chars,
                    "last_read_at": b.last_read_at, "whole_score":whole_score })
            }).collect::<Vec<_>>(),
            "open": s.books_page.open.as_ref().map(|o| o.book.title.clone()),
            "busy":s.books_page.busy,
            "uid":s.books_page.open.as_ref().map(|o|&o.uid),
            "path":s.books_page.open.as_ref().and_then(|o|s.books_page.list.iter().find(|(u,_)|*u==o.uid).map(|(_,b)|&b.path)),
            "paragraph":s.books_page.open.as_ref().map(|o|o.paragraph),
            "paragraphs":s.books_page.open.as_ref().and_then(|o|o.book.chapters.get(o.chapter).map(|c|c.paragraphs.iter().map(|p|json!({"text":p.text,"heading":p.heading,"ruby":p.ruby.iter().map(|r|json!({"start":r.range.start,"end":r.range.end,"text":r.text})).collect::<Vec<_>>()})).collect::<Vec<_>>())),
            "chapter": s.books_page.open.as_ref().map(|o| o.chapter),
            "vertical": s.book_vertical(),
            "mode": s.book_mode(),
            "sentence": s.books_page.open.as_ref().map(|o| o.sentence),
            "found": s.books_page.found.as_ref().map(|(p, r)| json!([p, r.start, r.end])),
            "annotated": s.chapter_annotations().iter().map(|(p, r)| json!([p, r.start, r.end])).collect::<Vec<_>>(),
            "highlight": s.books_page.highlight.as_ref().map(|(p, r)| json!([p, r.start, r.end])),
            "status": s.books_page.status.as_ref().map(|(t, _)| t.clone()),
            "page_text": s.books_page.open.as_ref().and_then(|o| {
                Some(o.book.chapters.get(o.chapter)?.paragraphs.first()?.text.clone())
            }),
            "ocr_installed": s.books_page.ocr.installed,
            "region_counts":s.books_page.open.as_ref().map(|o|o.book.manga_regions.iter().map(|(page,data)|(*page,data.regions.len())).collect::<std::collections::BTreeMap<_,_>>()),
            "crop_bytes":s.books_page.ocr.crop.as_ref().map(|(_,bytes)|bytes.len()),
            // MNG-011: the pages read ahead, the blocks on each, and those under way
            "ahead": s.books_page.ocr.found.iter().map(|(page, data)| (page.to_string(), data.regions.len())).collect::<std::collections::BTreeMap<_, _>>(),
            "preparing": s.books_page.ocr.preparing.iter().collect::<Vec<_>>(),
            // MNG-011, MNG-012: what was read on the page shown, block by block
            "read_here": s.books_page.open.as_ref().and_then(|o| s.books_page.ocr.found.get(&o.chapter)).map(|page| page.regions.iter().map(|r| json!({"text": r.text, "bounds": r.bounds, "vertical": r.vertical, "covers": r.covers, "lines": r.lines.iter().map(|(range, b)| json!({"chars": r.text.get(range.clone()).map_or(0, |t| t.chars().count()), "box": b})).collect::<Vec<_>>()})).collect::<Vec<_>>()),
            "paragraph": s.books_page.open.as_ref().map(|o| o.paragraph),
            "along": s.books_page.along.as_ref().map(|a| json!({
                "found": a.places.iter().flatten().count(),
                "heard": a.heard.map(|(c, p)| json!([c, p])),
            })),
        });
        state["books"]["marks"] = json!({
            "unknown": ui.view.books.drawn_marks.unknown,
            "learning": ui.view.books.drawn_marks.learning,
        });
        state["books"]["score"] = s
            .books_page
            .study
            .score
            .map(|score| match score {
                Ok(score) => json!({"words": score.words, "known": score.known,
                "paragraphs": score.lines, "clear": score.clear}),
                Err(done) => json!({"counted": done, "of": s.books_page.study.paragraphs}),
            })
            .unwrap_or(Value::Null);
        state["books"]["words"] = json!(s.books_page.study.words.as_ref().map(|words| {
            words
                .iter()
                .map(|w| {
                    json!({"expression": w.expression, "reading": w.reading,
                "count": w.count, "status": w.status.name(), "card": w.card})
                })
                .collect::<Vec<_>>()
        }));
        state["hooker"] = json!({
            "lines": s.hooker_page.lines,
            "connected": s.hooker_page.connected,
        });
        state["bar_progress"] = bar_progress;
        // PLY-024: the narrow bar and its menu
        let rect = |r: &egui::Rect| json!([r.min.x, r.min.y, r.max.x, r.max.y]);
        state["bar"] = json!({
            "compact": ui.view.bar.more.is_some(),
            "more": ui.view.bar.more.as_ref().map(rect),
            "menu": ui.view.bar.menu.iter().map(|(name, r)| (name.clone(), rect(r)))
                .collect::<serde_json::Map<_, _>>(),
        });
        state["thumbnail"] = thumbnail.unwrap_or(Value::Null);
        state["first_steps"] = json!(s.first_steps());
        state
    })
}

/// Looks `text` up in a root popup, as a click on a subtitle word does but
/// with no cue behind it; the popup takes the fallback place.
pub fn lookup(text: &str) -> Result<(), String> {
    let text = text.to_string();
    call(move |ui| {
        // as a click on the video's text, which the Library page covers
        ui.view.close_library_page();
        ui.session.look_up_text(&text);
    })
}

/// Open the subtitle study list, set its query, or navigate its last rendered matching rows.
pub fn subtitle_study(
    query: Option<String>,
    forward: Option<bool>,
    filters: Option<nikomiru_core::config::SubtitleStudyPreset>,
    mask: Option<bool>,
) -> Result<(), String> {
    call(move |ui| {
        ui.view.sub_list_open = true;
        if let Some(preset) = filters {
            ui.view.list.set_study_filters(&preset);
        }
        if let Some(enabled) = mask {
            ui.view.list.study_mask(enabled);
        }
        if let Some(query) = query {
            ui.view.list.set_study_query(query);
        }
        if let Some(forward) = forward
            && let Some(cue) = ui.view.list.matching_target(&ui.session, forward)
        {
            ui.run(Command::ListTime(cue));
        }
    })
}

/// Native-save vocabulary practice sheet from the active captured/full vocabulary.
pub fn vocabulary_html(path: &str) -> Result<(), String> {
    let path = PathBuf::from(path);
    call(move |ui| {
        if let Some(rows) = ui.session.word_list()
            && ui
                .session
                .vocabulary_html_prepare(&ui.session.view.title.clone(), &rows)
        {
            ui.handle(Inbound::Chosen {
                dialog: crate::view::Dialog::VocabularyHtml,
                path,
            });
        }
    })
}

/// Save/delete subtitle presets through the normal configuration writer.
pub fn subtitle_preset(
    name: String,
    preset: Option<nikomiru_core::config::SubtitleStudyPreset>,
) -> Result<(), String> {
    call(move |ui| {
        if let Some(mut preset) = preset {
            preset.name = name;
            ui.run(Command::SubtitleStudyPresetSave(preset));
        } else {
            ui.run(Command::SubtitleStudyPresetDelete(name));
        }
    })
}

/// Capture the same finite queue as the study scope buttons.
pub fn practice_queue(indices: Vec<usize>, passes: u8, version: Option<u64>) -> Result<(), String> {
    call(move |ui| {
        ui.run(Command::PracticeQueue {
            version: version.unwrap_or(ui.session.sub_list_version),
            indices,
            passes,
        })
    })
}

/// Exercise an explicit practice control without changing the captured queue.
pub fn practice_control(action: &str) -> Result<(), String> {
    let command = match action {
        "skip" => Command::PracticeSkip,
        "restart" => Command::PracticeRestart,
        "stop" => Command::PracticeCancel,
        _ => return Err("unknown practice control".into()),
    };
    call(move |ui| ui.run(command))
}
/// Change the same session pause used by the visible practice control.
pub fn practice_pause(milliseconds: u16) -> Result<(), String> {
    call(move |ui| ui.run(Command::PracticePause(milliseconds)))
}
/// Change or undo a study status through the production command path.
pub fn study_word_status(
    expression: Option<String>,
    reading: String,
    status: String,
) -> Result<(), String> {
    let status = crate::words::WordStatus::from_name(&status).ok_or("unknown word status")?;
    call(move |ui| {
        if let Some(e) = expression {
            ui.run(Command::WordsStatus(vec![(e, reading)], status));
        } else {
            ui.run(Command::UndoWordStatuses);
        }
    })
}
/// Save exact current-track word examples through the native TSV handler.
pub fn word_examples_export(
    path: &str,
    expression: Option<String>,
    reading: String,
    version: Option<u64>,
) -> Result<(), String> {
    let path = PathBuf::from(path);
    call(move |ui| {
        if let Some(all) = ui.session.word_list() {
            let rows = all
                .iter()
                .filter(|w| {
                    expression
                        .as_ref()
                        .is_none_or(|e| &w.expression == e && w.reading == reading)
                })
                .cloned()
                .collect::<Vec<_>>();
            if ui
                .session
                .concordance_export_prepare(version.unwrap_or(ui.session.sub_list_version), &rows)
            {
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::ConcordanceExport,
                    path,
                });
            }
        }
    })
}
/// Import or export both preset collections through their actual native-file handlers.
pub fn preset_file(path: &str, export: bool) -> Result<(), String> {
    let path = PathBuf::from(path);
    call(move |ui| {
        if export {
            if ui.session.preset_export_prepare() {
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::StudyPresetsExport,
                    path,
                });
            }
        } else {
            ui.handle(Inbound::Chosen {
                dialog: crate::view::Dialog::StudyPresetsImport,
                path,
            });
        }
    })
}

/// Exercise the same explicit finite-repetition commands as the study buttons.
pub fn practice(cue: Option<usize>, passes: u8) -> Result<(), String> {
    call(move |ui| {
        if let Some(cue) = cue {
            ui.run(Command::Practice {
                version: ui.session.sub_list_version,
                cue,
                passes,
            });
        } else {
            ui.run(Command::PracticeCancel);
        }
    })
}

/// Capture explicit subtitle vocabulary, or return to the full track.
pub fn vocabulary_scope(indices: Option<Vec<usize>>) -> Result<(), String> {
    call(move |ui| {
        if let Some(indices) = indices {
            ui.run(Command::VocabularyScope {
                version: ui.session.sub_list_version,
                indices,
            });
        } else {
            ui.run(Command::VocabularyScopeClear);
        }
    })
}

/// Save/delete a real named preset through the configuration writer.
pub fn study_preset(name: String, query: Option<String>) -> Result<(), String> {
    call(move |ui| {
        if let Some(query) = query {
            ui.run(Command::StudyPresetSave(
                nikomiru_core::config::StudyPreset {
                    name,
                    query,
                    exact: true,
                    ..Default::default()
                },
            ));
        } else {
            ui.run(Command::StudyPresetDelete(name));
        }
    })
}

/// Save the complete current vocabulary as a frequency dictionary through the native-save handler.
pub fn frequency_export(path: &str) -> Result<(), String> {
    let path = PathBuf::from(path);
    call(move |ui| {
        if let Some(rows) = ui.session.word_list() {
            let source = ui.session.view.title.clone();
            if ui.session.frequency_export_prepare(&source, &rows) {
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::FrequencyExport,
                    path,
                });
            }
        }
    })
}

/// Exact primary-subtitle word examples, or clear the filter.
pub fn vocabulary_examples(expression: Option<String>, reading: String) -> Result<(), String> {
    call(move |ui| {
        ui.run(match expression {
            Some(expression) => Command::VocabularyExamples {
                expression,
                reading,
            },
            None => Command::SubtitleExamplesClear,
        })
    })
}

/// Study lookup, preserving an open library/analysis view.
pub fn vocabulary_lookup(text: &str) -> Result<(), String> {
    let text = text.to_string();
    call(move |ui| {
        ui.run(Command::VocabularyLookup {
            text,
            anchor: crate::popup::Rect::default(),
        })
    })
}

/// The view model of popup `level` (POP-009), as drawn: `null` while its
/// lookup runs.
pub fn popup_content(level: usize) -> Result<Value, String> {
    call(move |ui| {
        let popup = ui
            .session
            .popups
            .stack()
            .get(level)
            .ok_or_else(|| format!("no popup at level {level}"))?;
        match &popup.reply {
            Some(reply) => serde_json::to_value(&*reply.content).map_err(|e| e.to_string()),
            None => Ok(Value::Null),
        }
    })?
}

/// A one-finger touch from `from` to `to` (PORT-003), as the window gives it
/// to egui, in the next frame.
pub fn touch(from: (f32, f32), to: (f32, f32)) -> Result<(), String> {
    call(move |ui| {
        for (phase, (x, y)) in [
            (egui::TouchPhase::Start, from),
            (
                egui::TouchPhase::Move,
                ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0),
            ),
            (egui::TouchPhase::End, to),
        ] {
            ui.inject(egui::Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(7),
                phase,
                pos: egui::pos2(x, y),
                force: None,
            });
        }
    })
}

/// Updates (UPD-001…UPD-004) through production commands: `check`,
/// `download`, `install`, `channel` (`channel`).
pub fn updates(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        match action.as_str() {
            "check" => ui.run(Command::UpdateCheck),
            "download" => ui.run(Command::UpdateDownload),
            "install" => ui.run(Command::UpdateInstall),
            "channel" => ui.run(Command::UpdateChannel(
                args["channel"].as_str().unwrap_or_default().into(),
            )),
            _ => return Err("unknown updates action".into()),
        }
        Ok(())
    })?
}

/// Installs a shader pack from a local archive checked against `sha256` and
/// `bytes` (THM-002's offline test pack), as the download would.
pub fn shader_pack_local(path: PathBuf, sha256: String, bytes: u64) -> Result<(), String> {
    call(move |ui| ui.session.shader_pack_from(&path, (&sha256, bytes)))?
}

/// The first dictionary sound of popup `level`, clicked (DIC-038).
pub fn popup_sound(level: usize) -> Result<(), String> {
    use nikomiru_dict::structured::{Block, Run, Target};
    fn find(blocks: &[Block]) -> Option<(std::sync::Arc<Vec<u8>>, String)> {
        for b in blocks {
            let found = match b {
                Block::Flow { runs } => runs.iter().find_map(|r| match r {
                    Run::Link {
                        target:
                            Target::Sound {
                                path,
                                bytes: Some(bytes),
                            },
                        ..
                    } => Some((bytes.clone(), path.clone())),
                    _ => None,
                }),
                Block::Box { blocks, .. } => find(blocks),
                Block::List { items, .. } => items.iter().find_map(|i| find(i)),
                Block::Table { rows, .. } => {
                    rows.iter().flatten().find_map(|cell| find(&cell.blocks))
                }
                Block::Details { blocks, .. } => find(blocks),
                Block::Pairs { .. } => None,
            };
            if found.is_some() {
                return found;
            }
        }
        None
    }
    call(move |ui| {
        let sound = ui
            .session
            .popups
            .stack()
            .get(level)
            .and_then(|p| p.reply.as_ref())
            .and_then(|r| {
                r.content.entries.iter().find_map(|e| {
                    e.sections
                        .iter()
                        .flat_map(|s| &s.glossaries)
                        .find_map(|g| find(&g.blocks))
                })
            })
            .ok_or("no dictionary sound")?;
        ui.run(Command::DictionarySound(sound.0, sound.1));
        Ok(())
    })?
}

/// A button of the root popup, like the user's click (POP-015).
pub fn popup_button(button: &str) -> Result<(), String> {
    let command = match button {
        "replay" => Command::PopupReplay,
        "goto" => Command::PopupGoto,
        other => return Err(format!("no popup button {other}")),
    };
    call(move |ui| ui.run(command))
}

/// The card button of entry `entry` of popup `level`, or an item of its
/// menu (`overwrite`, `open-in-anki`, `add-anyway`), like the user's click
/// (ANK-030).
pub fn card(level: usize, entry: usize, item: Option<&str>) -> Result<(), String> {
    let command = match item {
        None => Command::CardButton { level, entry },
        // Shift+click (ANK-040)
        Some("advanced") => Command::CardAdvanced { level, entry },
        Some(name) => Command::CardMenu {
            level,
            entry,
            item: crate::mining::MenuItem::from_name(name)
                .ok_or_else(|| format!("no card menu item {name}"))?,
        },
    };
    call(move |ui| ui.run(command))
}

/// The status chosen for the word of entry `entry` of popup `level`
/// (`unknown`, `learning`, `known`, `ignored`), like the user's click
/// (KNW-001).
pub fn word_status(level: usize, entry: usize, status: &str) -> Result<(), String> {
    use crate::words::WordStatus;
    let status = match status {
        "unknown" => WordStatus::Unknown,
        "learning" => WordStatus::Learning,
        "known" => WordStatus::Known,
        "ignored" => WordStatus::Ignored,
        other => return Err(format!("no word status {other}")),
    };
    call(move |ui| {
        ui.run(Command::WordStatus {
            level,
            entry,
            status,
        })
    })
}

/// A word list imported from `path` or the words exported to it, as from
/// their file dialogs, or the known words read from Anki now (`anki`)
/// (KNW-005, KNW-006).
pub fn words(action: &str, path: Option<String>) -> Result<(), String> {
    use crate::view::Dialog;
    let action = action.to_string();
    call(move |ui| {
        let dialog = match action.as_str() {
            "anki" => {
                ui.run(Command::KnownFromAnki);
                return Ok(());
            }
            "import" => Dialog::WordsImport,
            "export" => Dialog::WordsExport,
            other => return Err(format!("no words action {other}")),
        };
        let path = PathBuf::from(path.ok_or("missing \"path\"")?);
        ui.handle(Inbound::Chosen { dialog, path });
        Ok(())
    })?
}

/// ♪ of an entry (`action` `play`), its right click (`menu`), or an audio
/// of the menu (`url`) (AUD-004).
pub fn word_audio(
    action: &str,
    level: usize,
    entry: usize,
    url: Option<String>,
) -> Result<(), String> {
    let command = match action {
        "play" => Command::WordAudio { level, entry },
        "menu" => Command::WordAudioMenu { level, entry },
        "url" => Command::WordAudioPlay(url.ok_or("missing \"url\"")?),
        other => return Err(format!("no word audio action {other}")),
    };
    call(move |ui| ui.run(command))
}

/// Answers the file dialog of "Locate the file" with `path`, as the portal
/// does (ANK-052).
pub fn locate(path: &str) -> Result<(), String> {
    let path = PathBuf::from(path);
    call(move |ui| {
        ui.handle(Inbound::Chosen {
            dialog: crate::view::Dialog::Locate,
            path,
        });
    })
}

/// The Player settings page (PLY-016, PLY-018): `open`, `close`;
/// `import` and `export` with the file the dialog would give (`path`);
/// `preview-apply`, `preview-cancel`; `save-preset` and `load-preset` with a
/// `name`; `apply` with the saved set and `raw` as its raw options.
pub fn player(
    action: &str,
    path: Option<String>,
    name: Option<String>,
    raw: Option<String>,
) -> Result<(), String> {
    let action = action.to_string();
    call(move |ui| {
        use crate::view::Dialog;
        let set = ui.session.player_set();
        let command = match action.as_str() {
            "open" => {
                let mut out = Vec::new();
                ui.view.open_player_page(&mut out);
                for c in out {
                    ui.run(c);
                }
                return Ok(());
            }
            "close" => {
                ui.view.close_player_page();
                return Ok(());
            }
            "import" => {
                let path = PathBuf::from(path.ok_or("missing \"path\"")?);
                ui.handle(Inbound::Chosen {
                    dialog: Dialog::MpvImport,
                    path,
                });
                return Ok(());
            }
            "export" => {
                let path = PathBuf::from(path.ok_or("missing \"path\"")?);
                ui.run(Command::PlayerExport(Box::new(set)));
                ui.view.dialog = None;
                ui.handle(Inbound::Chosen {
                    dialog: Dialog::MpvExport,
                    path,
                });
                return Ok(());
            }
            "preview-apply" => Command::PlayerPreviewApply,
            "preview-cancel" => Command::PlayerPreviewCancel,
            "save-preset" => {
                Command::PlayerSavePreset(name.ok_or("missing \"name\"")?, Box::new(set))
            }
            "load-preset" => Command::PlayerLoadPreset(name.ok_or("missing \"name\"")?),
            "apply" => {
                let mut set = set;
                if let Some(raw) = raw {
                    set.raw = raw;
                }
                Command::PlayerApply(Box::new((set, None)))
            }
            other => return Err(format!("no Player page action {other}")),
        };
        ui.run(command);
        Ok(())
    })?
}

/// Export current-episode audio through the menu and folder-dialog paths (AUD-010).
pub fn condense(folder: &str, format: &str) -> Result<(), String> {
    let folder = PathBuf::from(folder);
    let format = match format {
        "opus" => nikomiru_media::condense::Format::Opus,
        "mp3" => nikomiru_media::condense::Format::Mp3,
        _ => return Err("unknown audio format".into()),
    };
    call(move |ui| {
        ui.run(Command::Condense(crate::condense::Target::Current, format));
        ui.view.dialog = None;
        ui.session.condense_to(folder);
    })
}

/// The settings (SET-008): the tab `tab` opened as ⚙ or a tab does, or
/// `close`d. With `save`, TOML laid over the settings in use, the tab saves
/// it as its Save button does (SET-001: General, Subtitles, Lookup,
/// Shortcuts, Advanced).
pub fn settings(tab: &str, save: Option<&str>) -> Result<(), String> {
    let tab = tab.to_string();
    let save = save.map(str::to_string);
    call(move |ui| {
        if tab == "close" {
            ui.view.close_settings();
            return Ok(());
        }
        let tab = crate::view::settings::SettingsTab::from_key(&tab)
            .ok_or_else(|| format!("no settings tab {tab}"))?;
        let mut out = Vec::new();
        ui.view.open_settings(tab, &mut out);
        for c in out {
            ui.run(c);
        }
        if let Some(text) = save {
            let section = tab
                .section()
                .ok_or_else(|| format!("the tab {} saves no section", tab.key()))?;
            let draft = ui.session.config().laid_over(&text)?;
            ui.run(Command::SettingsSave(section, Box::new(draft)));
        }
        Ok(())
    })?
}

/// Saves the Subtitle services tab (MET-011) as its Save button does, with
/// the services `providers` in their order and `auto` for the automatic
/// subtitles, the rest as saved.
pub fn services(providers: Vec<String>, auto: Option<bool>) -> Result<(), String> {
    call(move |ui| {
        let (online, network) = ui.session.online_config();
        let (mut online, network) = (online.clone(), network.clone());
        online.providers = providers;
        if let Some(auto) = auto {
            online.auto_subtitles = auto;
        }
        ui.run(Command::OnlineSave(Box::new((online, network))));
    })
}

/// The Books page (BOK-004…BOK-006): `open`, `add` (`path`), `click`
/// (`paragraph`, `offset`), `next`, `close`.
pub fn books(
    action: &str,
    path: Option<String>,
    paragraph: Option<usize>,
    offset: Option<usize>,
) -> Result<(), String> {
    let action = action.to_string();
    call(move |ui| {
        let mut out = Vec::new();
        match action.as_str() {
            "open" => ui.view.open_books_page(&mut out),
            "add" => ui
                .session
                .book_add(PathBuf::from(path.clone().unwrap_or_default())),
            "analyse" | "cancel-analysis" => {
                let uid = ui
                    .session
                    .books_page
                    .list
                    .iter()
                    .find(|(uid, b)| path.as_ref().is_some_and(|p| p == uid || p == &b.path))
                    .map(|(uid, _)| uid.clone())
                    .ok_or("book to analyse not found")?;
                out.push(if action == "analyse" {
                    Command::BookAnalyse(uid)
                } else {
                    Command::BookAnalysisCancel(uid)
                });
            }
            "choose" => out.push(Command::BookChoose(path.clone().unwrap_or_default())),
            "region" => out.push(Command::MokuroSelect {
                page: paragraph.unwrap_or_else(|| {
                    ui.session.books_page.open.as_ref().map_or(0, |o| o.chapter)
                }),
                region: offset.unwrap_or(0),
            }),
            // ABK-005: Read along, and Listen from here
            "along" => out.push(Command::BookAlong(ui.session.books_page.along.is_none())),
            "listen" => out.push(Command::BookListen),
            // RDR-004: `path` is the mode; `paragraph` the page's first
            "mode" => out.push(Command::BookMode(path.clone().unwrap_or_default())),
            "turn" => out.push(Command::BookTurn(paragraph.unwrap_or(0))),
            "next-sentence" => out.push(Command::BookSentence(true)),
            "previous-sentence" => out.push(Command::BookSentence(false)),
            // WEB-001: `path` is the address typed
            "page" => out.push(Command::BookPage(path.clone().unwrap_or_default())),
            "read" => out.push(Command::MangaRead {
                page: ui.session.books_page.open.as_ref().map_or(0, |o| o.chapter),
                area: [0.25, 0.25, 0.5, 0.5],
                anchor: Rect::default(),
            }),
            // MNG-010: a click on region `paragraph`'s text, at byte `offset`
            "region-at" => out.push(Command::MokuroLookup {
                page: ui.session.books_page.open.as_ref().map_or(0, |o| o.chapter),
                region: paragraph.unwrap_or(0),
                offset: offset.unwrap_or(0),
                anchor: Rect::default(),
            }),
            "next" => out.push(Command::BookChapter(
                ui.session
                    .books_page
                    .open
                    .as_ref()
                    .map_or(0, |o| o.chapter + 1),
            )),
            "previous" => out.push(Command::BookChapter(
                ui.session
                    .books_page
                    .open
                    .as_ref()
                    .map_or(0, |o| o.chapter.saturating_sub(1)),
            )),
            "click" => out.push(Command::BookClicked {
                paragraph: paragraph.unwrap_or(0),
                offset: offset.unwrap_or(0),
                anchor: crate::popup::Rect::default(),
            }),
            _ => out.push(Command::BookClose),
        }
        for c in out {
            ui.run(c);
        }
        Ok(())
    })?
}

/// The Texthooker page (HOK-001…HOK-004): `open`, `close`, `click` (`line`,
/// at its first character).
pub fn hooker(action: &str, line: Option<usize>) -> Result<(), String> {
    let action = action.to_string();
    call(move |ui| {
        let mut out = Vec::new();
        match action.as_str() {
            "open" => ui.view.open_hooker_page(&mut out),
            "close" => ui.view.close_hooker_page(&mut out),
            _ => out.push(Command::HookerClicked {
                line: line.unwrap_or(0),
                offset: 0,
                anchor: crate::popup::Rect::default(),
            }),
        }
        for c in out {
            ui.run(c);
        }
    })
}

/// The Library page (LIB-002…LIB-012): `open`, `close`, `import` (`path`,
/// `grouping` `by-series` or `by-folder`), `series` (`id`, none to go
/// back), `play` (`path`), `rename` (`id`, `title`), `delete` (`id`);
/// the Review tab's `review`, `reveal`, `answer`, `undo`, `delete-card`.
pub fn library(
    action: &str,
    path: Option<String>,
    grouping: Option<String>,
    id: Option<u64>,
    title: Option<String>,
) -> Result<(), String> {
    use crate::catalog::LibraryEdit;
    use nikomiru_library::Grouping;
    let action = action.to_string();
    call(move |ui| {
        let path = || path.clone().map(PathBuf::from).ok_or("missing \"path\"");
        let id = || id.ok_or("missing \"id\"");
        let command = match action.as_str() {
            "open" => {
                let mut out = Vec::new();
                ui.view.open_library_page(&mut out);
                for c in out {
                    ui.run(c);
                }
                return Ok(());
            }
            "close" => {
                ui.view.close_library_page();
                return Ok(());
            }
            // VID-001, BOK-015: `path` names the shelf
            "shelf" => {
                use crate::view::library_page::Shelf;
                let name = path()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let shelf = match name.as_str() {
                    "videos" => Shelf::Videos,
                    "books" => Shelf::Books,
                    "manga" => Shelf::Manga,
                    "web" => Shelf::Web,
                    _ => Shelf::Collection,
                };
                ui.view.library.show_statistics(false);
                ui.view.library.shelf = shelf;
                if matches!(shelf, Shelf::Books | Shelf::Manga | Shelf::Web) {
                    ui.run(Command::BooksOpen);
                }
                return Ok(());
            }
            "statistics" | "library" => {
                ui.view.library.show_statistics(action == "statistics");
                if action == "statistics" {
                    ui.run(Command::StatsLoad);
                }
                return Ok(());
            }
            // REV-004: the Review tab, as its title; `reveal`, `answer` (`id`
            // the grade, 1–4), `undo` and `delete` as its buttons
            "review" => {
                ui.view.library.show_review(true);
                Command::Review(crate::review::ReviewJob::Load)
            }
            "reveal" => Command::ReviewReveal,
            "answer" => {
                let grade = match id()? {
                    1 => nikomiru_library::review::Grade::Again,
                    2 => nikomiru_library::review::Grade::Hard,
                    3 => nikomiru_library::review::Grade::Good,
                    _ => nikomiru_library::review::Grade::Easy,
                };
                let card = ui
                    .session
                    .library_page
                    .review
                    .current()
                    .map(|(id, _)| *id)
                    .ok_or("no card shown")?;
                Command::Review(crate::review::ReviewJob::Answer(card, grade))
            }
            "undo" => Command::ReviewUndo,
            // REV-009: the list of the cards, and Start over on the card shown
            "cards" | "study" => {
                ui.view.library.show_review_cards(action == "cards");
                return Ok(());
            }
            "reset-card" => {
                let card = ui
                    .session
                    .library_page
                    .review
                    .current()
                    .map(|(id, _)| *id)
                    .ok_or("no card shown")?;
                Command::Review(crate::review::ReviewJob::Reset(card))
            }
            "delete-card" => Command::ReviewDelete,
            "import" => {
                let grouping = match grouping.as_deref() {
                    Some("by-folder") => Grouping::ByFolder,
                    _ => Grouping::BySeries,
                };
                Command::LibraryScan(path()?, grouping)
            }
            "series" => Command::LibrarySeries(id().ok()),
            "cancel-analysis" => Command::SeriesAnalysisCancel(id()?),
            "export-encounters" => {
                let uid = title.as_deref().ok_or("missing history uid in title")?;
                if !ui.session.history_export_prepare(uid) {
                    return Err("history not loaded".into());
                }
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::EncounterExport,
                    path: path()?,
                });
                return Ok(());
            }
            "clear-analysis-cache" => Command::LibraryEdit(LibraryEdit::ClearAnalysisCache),
            "clear-encounters" => Command::LibraryEdit(LibraryEdit::ClearEncounters(
                path()?.to_string_lossy().into_owned(),
            )),
            "episode-words" => Command::EpisodeWords(title.clone()),
            // SRV-006, SRV-021: a server's tab, and an item of it played or read
            "server-show" => {
                Command::ServerShow(title.clone().ok_or("missing server id in title")?)
            }
            "server-play" => Command::ServerPlay(title.clone().ok_or("missing item id in title")?),
            "analyse-series" => Command::SeriesAnalyse(id()?),
            // MET-001: "Identify online", a result chosen (`id` its index,
            // none without), "Forget"
            "identify" => Command::LibraryIdentify(id()?),
            "identify-file" => Command::LibraryIdentifyFile(id()?),
            "choose" => Command::LibraryIdentifyChoose(id().ok().map(|i| i as usize)),
            "forget" => Command::LibraryForget(id()?),
            "play" => Command::LibraryPlay(path()?),
            "rename" => Command::LibraryEdit(LibraryEdit::Rename(
                id()?,
                title.clone().unwrap_or_default(),
            )),
            "delete" => Command::LibraryEdit(LibraryEdit::Delete(id()?)),
            other => return Err(format!("no Library page action {other}")),
        };
        ui.run(command);
        Ok(())
    })?
}

/// The Anki settings page (ANK-006, ANK-011): `open` and `close` as its
/// button and Esc, `test`, `create-lapis` and `save` as its buttons, with the
/// settings given (the saved ones changed by `config`, a TOML `[anki]` table).
pub fn anki(action: &str, config: Option<&str>) -> Result<(), String> {
    let action = action.to_string();
    let config = config.map(str::to_string);
    call(move |ui| {
        let mut draft = ui.session.anki_config().clone();
        if let Some(text) = &config {
            let table: nikomiru_core::Config =
                nikomiru_core::Config::from_toml(&format!("[anki]\n{text}"))
                    .map_err(|e| e.to_string())?;
            draft = table.anki;
        }
        let command = match action.as_str() {
            "open" => {
                let mut out = Vec::new();
                ui.view.open_anki_page(&mut out);
                for c in out {
                    ui.run(c);
                }
                return Ok(());
            }
            "close" => {
                ui.view.close_anki_page();
                return Ok(());
            }
            "test" => Command::AnkiTest(draft),
            "create-lapis" => Command::AnkiCreateLapis(draft),
            "save" => Command::AnkiSave(draft),
            other => return Err(format!("no Anki page action {other}")),
        };
        ui.run(command);
        Ok(())
    })?
}

/// Named profile operations through the same config save/apply paths as the page.
pub fn mining_profile(action: String, name: String) -> Result<(), String> {
    call(move |ui| {
        if action == "apply" {
            ui.run(Command::MiningProfileApply(name));
            return Ok(());
        }
        let mut draft = ui.session.anki_config().clone();
        match action.as_str() {
            "save" => {
                if !draft.save_profile(name) {
                    return Err("invalid profile".into());
                }
            }
            "delete" => draft.delete_profile(&name),
            _ => return Err("unknown profile action".into()),
        }
        ui.run(Command::AnkiSave(draft));
        Ok(())
    })?
}

/// Composer literal overrides and exact sense controls, as on the page.
pub fn composer(
    action: String,
    field: String,
    text: String,
    index: usize,
    on: bool,
) -> Result<(), String> {
    use crate::mining::AdvancedEdit;
    let edit = match action.as_str() {
        "field" => AdvancedEdit::Field(field, text),
        "pin" => AdvancedEdit::Pin(field, on),
        "reset" => AdvancedEdit::Reset(field),
        "sense" => AdvancedEdit::Sense(index, on),
        _ => return Err("unknown composer action".into()),
    };
    call(move |ui| ui.run(Command::Advanced(edit)))
}

/// A property of mpv, as text (T-PERF-03: `frame-drop-count`,
/// `vo-delayed-frame-count`); `null` when mpv has none.
pub fn mpv_property(name: &str) -> Result<Option<String>, String> {
    let name = name.to_string();
    call(move |ui| ui.session.player().property_string(&name))
}

/// The pointer moved over the window: the controls show (PLY-004).
pub fn mouse_moved() -> Result<(), String> {
    call(|ui| ui.run(Command::MouseMoved))
}

/// The "Advanced mining" dialog (ANK-040, ANK-041), as its controls do:
/// `previous`, `next`, `drop-previous`, `drop-next`, `start`/`end` with
/// `value` in ms, `frame-click`, `frame-start`, `frame-none`, `audio-on`,
/// `audio-off`, `preview`, `create`, `cancel`.
pub fn advanced(edit: &str, value: Option<i64>) -> Result<(), String> {
    use crate::mining::{AdvancedEdit, FrameKind};
    let ms = || value.ok_or_else(|| "missing \"value\"".to_string());
    let edit = match edit {
        "previous" => AdvancedEdit::Previous(true),
        "drop-previous" => AdvancedEdit::Previous(false),
        "next" => AdvancedEdit::Next(true),
        "drop-next" => AdvancedEdit::Next(false),
        "start" => AdvancedEdit::Start(ms()?),
        "end" => AdvancedEdit::End(ms()?),
        "frame-click" => AdvancedEdit::Frame(FrameKind::Click),
        "frame-start" => AdvancedEdit::Frame(FrameKind::SentenceStart),
        "frame-none" => AdvancedEdit::Frame(FrameKind::None),
        "audio-on" => AdvancedEdit::Audio(true),
        "audio-off" => AdvancedEdit::Audio(false),
        "preview" => AdvancedEdit::Preview,
        "create" => AdvancedEdit::Create,
        "cancel" => AdvancedEdit::Cancel,
        other => return Err(format!("no advanced mining edit {other}")),
    };
    call(move |ui| ui.run(Command::Advanced(edit)))
}

/// The secondary subtitle (SUB-017): a source key or `off`, and the
/// obscuring mode if given.
pub fn secondary(key: Option<String>, obscure: Option<String>) -> Result<(), String> {
    call(move |ui| {
        if let Some(key) = key {
            ui.run(Command::SelectSecondary(key));
        }
        if let Some(mode) = obscure {
            ui.run(Command::SecondaryObscure(
                crate::subtitles::Obscure::from_config(&mode),
            ));
        }
    })
}

/// "Align with the audio" in the subtitle menu (SUB-018).
pub fn align() -> Result<(), String> {
    call(|ui| ui.run(Command::AlignSubtitles))
}

/// Some fields of a card made again (ANK-056): `open`, `last`, `selected`,
/// `part` (with `part`: `audio`, `picture`, `sentence`), `append`, `next`,
/// `apply`, `undo`, `close`.
pub fn card_part(action: &str, part: Option<&str>) -> Result<(), String> {
    use crate::card_update::{CardCommand as C, CardTarget, Part};
    let part = match part {
        Some("audio") => Some(Part::Audio),
        Some("picture") => Some(Part::Picture),
        Some("sentence") => Some(Part::Sentence),
        _ => None,
    };
    let command = match action {
        "open" => C::Open,
        "selected" => C::Target(CardTarget::Selected),
        "last" => {
            return call(|ui| {
                if let Some(last) = ui.session.card_dialog.as_ref().and_then(|d| d.last) {
                    ui.run(Command::Card(C::Target(CardTarget::Last(last))));
                }
            });
        }
        "part" => C::Part(part.ok_or("missing \"part\"")?, true),
        "append" => C::Append(true),
        "next" => C::Next(true),
        "apply" => C::Apply,
        "undo" => C::Undo,
        "close" => C::Close,
        other => return Err(format!("unknown card action {other:?}")),
    };
    call(move |ui| ui.run(Command::Card(command)))
}

/// The listening practice's panel (SUB-066, SUB-067): `again`, `reveal`,
/// `go-on`, `answer` (with `text`), `stop`, `dictation` and `no-dictation`.
pub fn listen(action: &str, text: String) -> Result<(), String> {
    use crate::listening::{ListenChoice, ListenCommand as C};
    let command = match action {
        "again" => C::Again,
        "reveal" => C::Reveal,
        "go-on" => C::GoOn,
        "answer" => C::Answer(text),
        "stop" => C::Stop,
        "dictation" => C::Set(ListenChoice::Dictation(true)),
        "no-dictation" => C::Set(ListenChoice::Dictation(false)),
        other => return Err(format!("unknown listening action {other:?}")),
    };
    call(move |ui| ui.run(Command::Listen(command)))
}

/// The openings and endings (PLY-025): `now`, `back`, `off` or `on`.
pub fn skip(action: &str) -> Result<(), String> {
    let command = match action {
        "now" => Command::SkipNow,
        "back" => Command::SkipBack,
        "off" => Command::SkipOff(true),
        "on" => Command::SkipOff(false),
        other => return Err(format!("unknown skip action {other:?}")),
    };
    call(move |ui| ui.run(command))
}

/// The sections of the subtitles (SUB-064): `open`, `close`, `find`,
/// `split`, `offset` (with `index` and `ms`), `remove`, `go` (with `index`),
/// `keep` and `restore`.
pub fn sections(action: &str, index: usize, ms: i64) -> Result<(), String> {
    use crate::ui::SectionsCommand as S;
    let command = match action {
        "open" => S::Open(true),
        "close" => S::Open(false),
        "find" => S::Find,
        "split" => S::Split,
        "offset" => S::Offset(index, ms),
        "remove" => S::Remove(index),
        "go" => S::GoTo(index),
        "keep" => S::Keep,
        "restore" => S::Restore,
        other => return Err(format!("unknown sections action {other:?}")),
    };
    call(move |ui| ui.run(Command::Sections(command)))
}

/// "Move the subtitles" on or off (SUB-027).
pub fn move_subtitles() -> Result<(), String> {
    call(|ui| ui.run(Command::MoveSubtitles))
}

/// The line tools (M121…M125): `open`, `close`, `translate`, `explain`,
/// `shadow`, `play`, `read`, `area` (with `area`: left, top, width, height
/// as shares of the picture), `cancel-read`, `click` (with `offset`), and
/// `speech` / `speech-cancel` (SUB-062).
pub fn line(action: &str, area: Option<[f32; 4]>, offset: Option<usize>) -> Result<(), String> {
    let command = match action {
        "open" => Command::LineTools(true),
        "close" => Command::LineTools(false),
        "translate" => Command::LineTranslate,
        "explain" => Command::LineExplain,
        "shadow" => Command::LineShadow,
        "play" => Command::LinePlayRecording,
        "read" => Command::LineRead,
        "area" => Command::LineReadArea(area.ok_or("missing \"area\"")?),
        "cancel-read" => Command::LineReadCancel,
        "click" => Command::LineClicked(
            offset.ok_or("missing \"offset\"")?,
            Rect {
                x: 100.0,
                y: 100.0,
                w: 20.0,
                h: 20.0,
            },
        ),
        "speech" => Command::SpeechGenerate,
        "speech-cancel" => Command::SpeechCancel,
        other => return Err(format!("unknown line action {other:?}")),
    };
    call(|ui| ui.run(command))
}

/// The setup assistant (INS-001, INS-007): open/close, tick/clear, install/stop/refresh.
pub fn setup(action: &str, id: Option<String>, on: bool) -> Result<(), String> {
    if action == "clear" {
        return call(|ui| {
            let ids = ui.session.setup_page.ticked.clone();
            for id in ids {
                ui.run(Command::SetupTick { id, on: false });
            }
        });
    }
    let command = match action {
        "open" => Command::SetupOpen,
        "close" => Command::SetupClose,
        "refresh" => Command::SetupInspect,
        "install" => Command::SetupInstall,
        "stop" => Command::SetupStop,
        "tick" => Command::SetupTick {
            id: id.ok_or("missing tool id")?,
            on,
        },
        other => return Err(format!("unknown setup action {other:?}")),
    };
    call(|ui| ui.run(command))
}

/// The Online subtitles page (MET-009): `open`, `close`, `search` (with the
/// title, season and episode given or as filled), `use` (a result's index).
pub fn online(
    action: &str,
    title: Option<String>,
    episode: Option<u32>,
    index: Option<usize>,
) -> Result<(), String> {
    let action = action.to_string();
    call(move |ui| {
        let command = match action.as_str() {
            "open" => {
                let mut out = Vec::new();
                ui.view.open_online_page(&mut out);
                for c in out {
                    ui.run(c);
                }
                return Ok(());
            }
            "close" => {
                ui.view.close_online_page();
                return Ok(());
            }
            "search" => {
                let filled = ui.session.online_page.query.clone();
                Command::OnlineSearch {
                    title: title
                        .or_else(|| filled.as_ref().map(|q| q.title.clone()))
                        .unwrap_or_default(),
                    season: filled.as_ref().and_then(|q| q.season),
                    episode: episode.or_else(|| filled.as_ref().and_then(|q| q.episode)),
                }
            }
            "use" => Command::OnlineUse(index.ok_or("missing \"index\"")?),
            other => return Err(format!("no Online page action {other}")),
        };
        ui.run(command);
        Ok(())
    })?
}

/// Saves a dictionary's CSS like the Save button of its editor (DIC-035).
pub fn dict_css(id: &str, css: &str) -> Result<(), String> {
    let (id, css) = (id.to_string(), css.to_string());
    call(move |ui| ui.run(Command::DictSetUserCss(id, css)))
}

/// An mpv property, read-only, for metrics. Read on this thread: a
/// synchronous read must never run on the UI thread, which renders the video.
pub fn mpv_get(property: &str) -> Result<Value, String> {
    let player = call(|ui| ui.session.player().clone())?;
    Ok(player
        .property_string(property)
        .map_or(Value::Null, Value::String))
}

/// Closes the window like the user does.
pub fn quit() -> Result<(), String> {
    call(Ui::quit)
}

fn series_score_json(status: Option<&crate::series_scores::Status>) -> Value {
    use crate::series_scores::Status;
    match status {
        None => Value::Null,
        Some(Status::Loading) => json!("loading"),
        Some(Status::Counting { done, total }) => json!({ "counting": done, "total": total }),
        Some(Status::Ready(s)) => json!({ "words": s.score.words, "known": s.score.known,
            "lines": s.score.lines, "clear": s.score.clear, "scored": s.scored,
            "total": s.total, "failed": s.failed }),
        Some(Status::Unavailable { total, failed }) => {
            json!({ "unavailable": true, "total": total, "failed": failed })
        }
        Some(Status::TooLarge) => json!("too-large"),
        Some(Status::Failed(error)) => json!({ "error": error }),
    }
}

/// Explicit primary graphic OCR cancellation (SUB-033).
pub fn graphic_read_cancel() -> Result<(), String> {
    call(|ui| ui.run(Command::GraphicReadCancel))
}

/// Native-save equivalent for current complete subtitle SRT (SUB-034).
pub fn subtitle_export(
    path: &str,
    indices: Option<Vec<usize>>,
    format: &str,
    version: Option<u64>,
) -> Result<(), String> {
    let path = PathBuf::from(path);
    let format = match format {
        "srt" => crate::subtitle_export::ExportFormat::Srt,
        "vtt" => crate::subtitle_export::ExportFormat::Vtt,
        "bilingual" => crate::subtitle_export::ExportFormat::Bilingual,
        "bilingual-srt" => crate::subtitle_export::ExportFormat::BilingualSrt,
        "html" => crate::subtitle_export::ExportFormat::Html,
        _ => return Err("unknown subtitle format".into()),
    };
    call(move |ui| {
        let indices =
            indices.unwrap_or_else(|| (0..ui.session.subs.timeline().cues().len()).collect());
        let version = version.unwrap_or(ui.session.sub_list_version);
        if ui
            .session
            .subtitle_selected_prepare(version, &indices, format)
        {
            let dialog = match format {
                crate::subtitle_export::ExportFormat::Html => crate::view::Dialog::SubtitleHtml,
                crate::subtitle_export::ExportFormat::BilingualSrt => {
                    crate::view::Dialog::SubtitleBilingualSrt
                }
                crate::subtitle_export::ExportFormat::Srt => crate::view::Dialog::SubtitleExport,
                crate::subtitle_export::ExportFormat::Vtt => crate::view::Dialog::SubtitleVtt,
                crate::subtitle_export::ExportFormat::Bilingual => {
                    crate::view::Dialog::SubtitleBilingual
                }
            };
            ui.handle(Inbound::Chosen { dialog, path });
        }
    })
}

/// Native-save equivalent for a completed-analysis report (KNW-033).
pub fn study_report(scope: &str, path: &str) -> Result<(), String> {
    let scope = match scope {
        "books" => crate::study_report::Scope::Books,
        "series" => crate::study_report::Scope::Series,
        _ => return Err("unknown report scope".into()),
    };
    let path = PathBuf::from(path);
    call(move |ui| {
        if ui.session.study_report_prepare(scope) {
            ui.handle(Inbound::Chosen {
                dialog: crate::view::Dialog::StudyReport,
                path,
            });
        }
    })
}

/// Exercise finite recall through normal UI commands and native selected-file handlers.
pub fn recall(action: String, args: Value) -> Result<(), String> {
    call(move |ui| match action.as_str() {
        "start" => {
            let rows = if let Some(rows) = args["words"].as_array() {
                rows.iter()
                    .map(|w| crate::words::ListedWord {
                        expression: w["expression"].as_str().unwrap_or_default().into(),
                        reading: w["reading"].as_str().unwrap_or_default().into(),
                        count: w["count"].as_u64().unwrap_or(1) as usize,
                        status: crate::words::WordStatus::Unknown,
                        card: false,
                    })
                    .collect()
            } else {
                ui.session
                    .word_list()
                    .map(|words| {
                        words
                            .iter()
                            .filter(|w| args["text"].as_str().is_none_or(|t| w.expression == t))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default()
            };
            ui.run(Command::RecallStart {
                source: args["source"].as_str().unwrap_or("Recall test").into(),
                rows,
            });
        }
        "reveal" => ui.run(Command::RecallReveal),
        "again" => ui.run(Command::RecallRate(false)),
        "good" => ui.run(Command::RecallRate(true)),
        "skip" => ui.run(Command::RecallSkip),
        "close" => ui.run(Command::RecallClose),
        "hints" => ui.run(Command::RecallCaptureHints),
        "hint" => ui.run(Command::RecallRevealHint),
        "lookup" => ui.run(Command::RecallLookup(Rect {
            x: 300.0,
            y: 300.0,
            w: 80.0,
            h: 30.0,
        })),
        "restart" => {
            ui.session.recall_restart(
                args["order"].as_u64().unwrap_or(0) as u8,
                args["seed"].as_u64(),
            );
        }
        "focused" => ui.run(Command::RecallFocused(
            args["skipped"].as_bool().unwrap_or(false),
        )),
        "record" => ui.run(Command::RecallHistoryChange {
            record: true,
            delete: None,
        }),
        "delete" => ui.run(Command::RecallHistoryChange {
            record: false,
            delete: args["id"].as_str().map(str::to_string),
        }),
        "retry" => ui.run(Command::RecallHistoryRetry),
        "history" => ui.run(Command::RecallHistoryOpen),
        "save" | "load" | "results" => {
            let path = PathBuf::from(args["path"].as_str().unwrap_or_default());
            let dialog = match action.as_str() {
                "save" if ui.session.recall_save_prepare() => Some(crate::view::Dialog::RecallSave),
                "results" if ui.session.recall_results_prepare() => {
                    Some(crate::view::Dialog::RecallResults)
                }
                "load" => Some(crate::view::Dialog::RecallLoad),
                _ => None,
            };
            if let Some(dialog) = dialog {
                ui.handle(Inbound::Chosen { dialog, path });
            }
        }
        _ => {}
    })
}

/// Submit the explicit paste-and-read flow through the normal asynchronous source worker.
pub fn book_paste(title: String, text: String, markdown: bool) -> Result<(), String> {
    call(move |ui| {
        ui.run(Command::BookPaste(crate::books::Paste {
            title,
            text,
            format: if markdown {
                nikomiru_books::text::Format::Markdown
            } else {
                nikomiru_books::text::Format::Plain
            },
        }))
    })
}

fn annotation_json(a: &nikomiru_library::annotations::Annotation) -> Value {
    json!({"id":a.id,"kind":a.kind.name(),"book":a.book,"title":a.title,"chapter":a.chapter,
        "paragraph":a.paragraph,"start":a.start,"end":a.end,"quote":a.quote,"name":a.name,"note":a.note})
}

/// Shortcut maps (KEY-008…KEY-010): `export`/`import` with `path` through
/// the dialogs' handlers; `apply` does what the tab's Apply does: the
/// preview's bindings saved as the Shortcuts section.
pub fn shortcuts(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        let path = || {
            args["path"]
                .as_str()
                .map(PathBuf::from)
                .ok_or("missing path")
        };
        let overrides = ui.session.config().shortcuts.clone();
        match action.as_str() {
            "export" => {
                ui.run(Command::ShortcutsExport(overrides.clone()));
                ui.view.dialog = None;
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::ShortcutsExport,
                    path: path()?,
                });
            }
            "import" => {
                ui.run(Command::ShortcutsImport(overrides));
                ui.view.dialog = None;
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::ShortcutsImport,
                    path: path()?,
                });
            }
            "apply" => {
                let preview = ui.session.shortcut_preview.clone().ok_or("no preview")?;
                if !preview.applicable() {
                    return Err("not applicable".into());
                }
                let mut draft = ui.session.config().clone();
                draft.shortcuts = preview.overrides;
                ui.run(Command::SettingsSave(
                    nikomiru_core::config::Section::Shortcuts,
                    Box::new(draft),
                ));
                ui.run(Command::ShortcutsPreviewClose);
            }
            "cancel" => ui.run(Command::ShortcutsPreviewClose),
            _ => return Err("unknown shortcuts action".into()),
        }
        Ok(())
    })?
}

/// Podcasts (POD-001…POD-004) through production commands; `index` picks
/// the feed and `episode` the episode by position.
pub fn podcasts(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        let feed = |ui: &Ui| {
            ui.session
                .podcasts
                .feeds
                .get(args["feed"].as_u64().unwrap_or(0) as usize)
                .cloned()
                .ok_or("no such feed")
        };
        let episode = |ui: &Ui| -> Result<(String, String), String> {
            let f = feed(ui)?;
            let e = f
                .episodes
                .get(args["episode"].as_u64().unwrap_or(0) as usize)
                .ok_or("no such episode")?;
            Ok((f.id.clone(), e.id.clone()))
        };
        match action.as_str() {
            "open" => ui.run(Command::PodcastsOpen),
            "close" => ui.run(Command::PodcastsClose),
            "add" => ui.run(Command::PodcastFetch(
                args["url"].as_str().ok_or("missing url")?.into(),
            )),
            "refresh" => {
                let f = feed(ui)?;
                ui.run(Command::PodcastFetch(f.url));
            }
            "remove" => {
                let f = feed(ui)?;
                ui.run(Command::PodcastRemove(f.id));
            }
            "download" => {
                let (f, e) = episode(ui)?;
                ui.run(Command::PodcastDownload(f, e));
            }
            "cancel" => ui.run(Command::PodcastDownloadCancel),
            "delete" => {
                let (f, e) = episode(ui)?;
                ui.run(Command::PodcastDelete(f, e));
            }
            "play" => {
                let (f, e) = episode(ui)?;
                ui.run(Command::PodcastPlay(f, e));
            }
            "import" => {
                let (f, e) = episode(ui)?;
                ui.run(Command::PodcastImport(f, e));
                let path = args["path"].as_str().ok_or("missing path")?;
                ui.view.dialog = None;
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::PodcastTranscript,
                    path: PathBuf::from(path),
                });
            }
            "link" => {
                let (f, _) = episode(ui)?;
                let link = ui
                    .session
                    .podcasts
                    .feeds
                    .iter()
                    .find(|x| x.id == f)
                    .map(|x| x.link.clone())
                    .unwrap_or_default();
                ui.run(Command::PodcastLink(link));
            }
            _ => return Err("unknown podcasts action".into()),
        }
        Ok(())
    })?
}

/// Annotations and the library search (RDR-001…RDR-003) through production commands.
pub fn reader_tools(action: String, args: Value) -> Result<(), String> {
    use crate::reader_tools::{Scope, Tab};
    call(move |ui| -> Result<(), String> {
        let text = |key: &str| args[key].as_str().map(str::to_owned);
        match action.as_str() {
            "open" => ui.run(Command::ReaderToolsOpen(
                if text("tab").as_deref() == Some("search") {
                    Tab::Search
                } else {
                    Tab::Annotations
                },
            )),
            "close" => ui.run(Command::ReaderToolsClose),
            "new" => ui.run(Command::AnnotationNew(
                crate::reader_tools::kind(&text("kind").ok_or("missing kind")?)
                    .ok_or("unknown kind")?,
            )),
            "scope" => ui.run(Command::AnnotationScope(match text("scope").as_deref() {
                Some("word") => Scope::Word,
                Some("sentence") => Scope::Sentence,
                Some("paragraph") => Scope::Paragraph,
                _ => return Err("unknown scope".into()),
            })),
            "edit" => {
                let mut a = match text("id") {
                    Some(id) => ui.session.reader.items.iter().find(|a| a.id == id).cloned(),
                    None => ui.session.reader.editor.clone(),
                }
                .ok_or("annotation missing")?;
                if let Some(name) = text("name") {
                    a.name = name;
                }
                if let Some(note) = text("note") {
                    a.note = note;
                }
                ui.run(Command::AnnotationEdit(Some(a)));
            }
            "save" => ui.run(Command::AnnotationSave),
            "cancel" => ui.run(Command::AnnotationEdit(None)),
            "delete" => ui.run(Command::AnnotationDelete(text("id").ok_or("missing id")?)),
            "go" => ui.run(Command::AnnotationGo(text("id").ok_or("missing id")?)),
            "export" => {
                let query = text("query").unwrap_or_default();
                let ids = ui
                    .session
                    .reader
                    .items
                    .iter()
                    .filter(|a| crate::reader_tools::matches(a, &query))
                    .map(|a| a.id.clone())
                    .collect();
                ui.run(Command::AnnotationExport(ids));
                if let Some(path) = text("path") {
                    ui.view.dialog = None;
                    ui.handle(Inbound::Chosen {
                        dialog: crate::view::Dialog::AnnotationsExport,
                        path: PathBuf::from(path),
                    });
                }
            }
            "search" => ui.run(Command::SearchRun(text("query").unwrap_or_default())),
            "search-cancel" => ui.run(Command::SearchCancel),
            "search-go" => ui.run(Command::SearchGo(
                args["index"].as_u64().ok_or("missing index")? as usize,
            )),
            _ => return Err("unknown reader-tools action".into()),
        }
        Ok(())
    })?
}

/// Phrase notebook through production commands; editing changes a draft, never a saved record.
pub fn phrases(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        match action.as_str() {
            "open" => ui.run(Command::PhrasesOpen),
            "capture" => ui.run(Command::PhraseNew(true)),
            "new" => ui.run(Command::PhraseNew(false)),
            "edit" => {
                let mut p = if let Some(id) = args["id"].as_str() {
                    ui.session
                        .phrases
                        .items
                        .iter()
                        .find(|p| p.id == id)
                        .cloned()
                } else {
                    ui.session.phrases.editor.clone()
                }
                .ok_or("phrase draft missing")?;
                if let Some(text) = args["text"].as_str() {
                    p.text = text.into();
                }
                if let Some(text) = args["definition"].as_str() {
                    p.definition = text.into();
                }
                if let Some(text) = args["context"].as_str() {
                    p.context = text.into();
                }
                if let Some(text) = args["status"].as_str() {
                    p.status = crate::words::WordStatus::from_name(text).ok_or("invalid status")?;
                }
                ui.run(Command::PhraseEdit(Some(p)));
            }
            "save" => ui.run(Command::PhraseSave),
            "cancel" => ui.run(Command::PhraseEdit(None)),
            "delete" => ui.run(Command::PhraseDelete(
                args["id"].as_str().ok_or("missing id")?.into(),
            )),
            "source" => ui.run(Command::PhraseSource(
                args["id"].as_str().ok_or("missing id")?.into(),
            )),
            "export" => {
                let query = args["query"].as_str().unwrap_or_default();
                let ids = ui
                    .session
                    .phrases
                    .items
                    .iter()
                    .filter(|p| crate::phrases::matches(p, query))
                    .map(|p| p.id.clone())
                    .collect();
                ui.run(Command::PhraseExport(ids));
                if let Some(path) = args["path"].as_str() {
                    ui.view.dialog = None;
                    ui.handle(Inbound::Chosen {
                        dialog: crate::view::Dialog::PhrasesExport,
                        path: PathBuf::from(path),
                    });
                }
            }
            _ => return Err("unknown phrase action".into()),
        }
        Ok(())
    })?
}

/// Exercise cloze commands through normal preview, submission and committed job replies.
pub fn cloze(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        use crate::cloze::Mode;
        use nikomiru_library::review::Grade;
        let id = || args["id"].as_str().map(str::to_owned).ok_or("missing id");
        match action.as_str() {
            "open" => ui.run(Command::ClozeOpen),
            "close" => ui.run(Command::ClozeClose),
            "preview" => ui.run(Command::ClozePreview(id()?)),
            "create" => ui.run(Command::ClozeCreate),
            "enrol" => ui.run(Command::ClozeEnrol(id()?)),
            "delete" => ui.run(Command::ClozeDelete(id()?)),
            "start" => ui.run(Command::ClozeStart {
                ids: args["ids"]
                    .as_array()
                    .map(|ids| {
                        ids.iter()
                            .filter_map(|id| id.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_else(|| {
                        ui.session
                            .clozes
                            .items
                            .iter()
                            .map(|r| r.phrase.id.clone())
                            .collect()
                    }),
                mode: if args["mode"] == "choice" {
                    Mode::Choice
                } else {
                    Mode::Typed
                },
                scheduled: args["scheduled"].as_bool().unwrap_or(false),
            }),
            "input" => ui.run(Command::ClozeInput(
                args["text"].as_str().unwrap_or_default().into(),
            )),
            "submit" => ui.run(Command::ClozeSubmit),
            "next" => ui.run(Command::ClozeNext(
                match args["grade"].as_str().unwrap_or("good") {
                    "again" => Grade::Again,
                    "hard" => Grade::Hard,
                    "good" => Grade::Good,
                    "easy" => Grade::Easy,
                    _ => return Err("unknown grade".into()),
                },
                false,
            )),
            "skip" => ui.run(Command::ClozeNext(Grade::Again, true)),
            "undo" => ui.run(Command::ClozeUndo),
            "cancel" => ui.run(Command::ClozeCancelRound),
            _ => return Err("unknown cloze action".into()),
        }
        Ok(())
    })?
}

/// Owned source indexing and exact offline examples through production commands and native file handlers.
pub fn sentence_bank(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        match action.as_str() {
            "open" => ui.run(Command::BankOpen),
            "close" => ui.run(Command::BankClose),
            "book" => ui.run(Command::BankIndex(true)),
            "track" => ui.run(Command::BankIndex(false)),
            "cancel" => ui.run(Command::BankCancel),
            "query" => ui.run(Command::BankExamples(
                args["expression"].as_str().unwrap_or_default().into(),
                args["reading"].as_str().unwrap_or_default().into(),
            )),
            "delete" => ui.run(Command::BankDelete(
                args["key"].as_str().ok_or("missing key")?.into(),
            )),
            "source" => {
                let example = ui
                    .session
                    .bank
                    .examples
                    .get(args["index"].as_u64().unwrap_or(0) as usize)
                    .cloned()
                    .ok_or("missing example")?;
                ui.run(Command::BankSource(Box::new(example)));
            }
            "import" => {
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::SentencesImport,
                    path: PathBuf::from(args["path"].as_str().ok_or("missing path")?),
                });
            }
            "export" => {
                ui.run(Command::BankExport);
                ui.view.dialog = None;
                ui.handle(Inbound::Chosen {
                    dialog: crate::view::Dialog::SentencesExport,
                    path: PathBuf::from(args["path"].as_str().ok_or("missing path")?),
                });
            }
            _ => return Err("unknown sentence-bank action".into()),
        }
        Ok(())
    })?
}

/// Previewed batch selection, explicit start and durable reconciliation through production commands.
pub fn batch_mining(action: String, args: Value) -> Result<(), String> {
    call(move |ui| -> Result<(), String> {
        let index = args["index"].as_u64().unwrap_or(0) as usize;
        match action.as_str() {
            "open" => ui.run(Command::BatchOpen),
            "close" => ui.run(Command::BatchClose),
            "new" => ui.run(Command::BatchNew),
            "lookup" => ui.run(Command::BatchAddLookup(
                args["level"].as_u64().unwrap_or(0) as usize,
                args["entry"].as_u64().unwrap_or(0) as usize,
            )),
            "words" => {
                let rows = args["words"]
                    .as_array()
                    .ok_or("missing words")?
                    .iter()
                    .map(|w| crate::words::ListedWord {
                        expression: w["expression"].as_str().unwrap_or_default().into(),
                        reading: w["reading"].as_str().unwrap_or_default().into(),
                        count: 1,
                        status: crate::words::WordStatus::Unknown,
                        card: false,
                    })
                    .collect();
                ui.run(Command::BatchAddWords(
                    args["version"]
                        .as_u64()
                        .unwrap_or(ui.session.sub_list_version),
                    rows,
                ));
            }
            "example" => {
                let example = ui
                    .session
                    .bank
                    .examples
                    .get(index)
                    .cloned()
                    .ok_or("missing example")?;
                ui.run(Command::BatchAddExample(
                    Box::new(example),
                    ui.session.bank.expression.clone(),
                    ui.session.bank.reading.clone(),
                ));
            }
            "edit" => ui.run(Command::BatchEdit {
                index,
                context: args["context"].as_u64().map(|x| x as usize),
                enabled: args["enabled"].as_bool(),
                audio: args["audio"].as_bool(),
                image: args["image"].as_bool(),
            }),
            "preview" => ui.run(Command::BatchPreview),
            "start" => ui.run(Command::BatchStart),
            "cancel" => ui.run(Command::BatchCancel),
            "retry" => ui.run(Command::BatchRetry(index)),
            "continue" => ui.run(Command::BatchContinue),
            "reconcile" => ui.run(Command::BatchReconcile(
                args["batch"].as_str().ok_or("missing batch")?.into(),
                args["operation"]
                    .as_str()
                    .ok_or("missing operation")?
                    .into(),
            )),
            "delete-journal" => ui.run(Command::BatchDeleteJournal(
                args["batch"].as_str().ok_or("missing batch")?.into(),
            )),
            _ => return Err("unknown batch action".into()),
        }
        Ok(())
    })?
}
