// SPDX-License-Identifier: GPL-3.0-only

//! The GUI test harness's connection (TEST §2.1), only with the `test-harness`
//! feature: the test listens on a Unix socket, `nikomiru --test-harness
//! <socket>` connects to it, and each JSON line is a command with a JSON line
//! for answer: `{"ok":true,"result":…}` or `{"ok":false,"error":"…"}`.
//!
//! Commands: `{"cmd":"open","path":…}`, `{"cmd":"wait","event":…,"timeout_ms":…}`,
//! `{"cmd":"key","code":"Space","mods":["Ctrl"],"repeat":0}` (`repeat`: auto-repeats
//! while held), `{"cmd":"drop","paths":[…]}`,
//! `{"cmd":"click_grapheme","layer":"main","cue_index":0,"grapheme_index":1}`,
//! `{"cmd":"popup_button","button":"replay"|"goto"}`, `{"cmd":"lookup","text":…}`,
//! `{"cmd":"popup_content","level":0}`, `{"cmd":"dict_css","id":…,"css":…}`,
//! `{"cmd":"card","level":0,"entry":0,"item":"add-anyway"}` (`item` optional),
//! `{"cmd":"word_status","level":0,"entry":0,"status":"known"}`,
//! `{"cmd":"words","action":"import"|"export"|"anki","path":…}`,
//! `{"cmd":"locate","path":…}`, `{"cmd":"anki","action":"save","config":"deck = \"x\""}`,
//! `{"cmd":"online","action":"open"|"search"|"use","title":…,"episode":…,"index":…}`,
//! `{"cmd":"align"}`, `{"cmd":"card-part","action":…,"part":…}`, `{"cmd":"skip","action":…}`, `{"cmd":"sections","action":…,"index":…,"ms":…}`, `{"cmd":"move_subtitles"}`, `{"cmd":"line","action":…,"area":[…],"offset":…}`, `{"cmd":"setup","action":"open"|"close"}`, `{"cmd":"secondary","key":…,"obscure":…}`, `{"cmd":"player","action":"open"|"import"|"export"|"preview-apply"|"save-preset"|…,"path":…,"name":…}`,
//! `{"cmd":"settings","tab":"general"|"player"|…|"close","save"?:"<toml>"}`,
//! `{"cmd":"word_audio","action":"play"|"menu"|"url","level":0,"entry":0,"url":…}`,
//! `{"cmd":"library","action":"open"|"import"|"series"|"play"|…,"path":…,"grouping":…,"id":…}`,
//! `{"cmd":"services","providers":["opensubtitles",…],"auto":true}`, `{"cmd":"state"}`,
//! `{"cmd":"mpv_get","property":…}`, `{"cmd":"quit"}`.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nikomiru_ui::harness;
use serde_json::{Value, json};

/// Connects to `socket` and serves the commands on a thread.
pub fn start(socket: &Path) {
    let socket = socket.to_path_buf();
    let spawned = std::thread::Builder::new()
        .name("harness".into())
        .spawn(move || {
            if let Err(e) = serve(&socket) {
                tracing::error!("test harness: {e}");
            }
        });
    if let Err(e) = spawned {
        tracing::error!("test harness thread: {e}");
    }
}

fn serve(socket: &PathBuf) -> std::io::Result<()> {
    let stream = UnixStream::connect(socket)?;
    let mut out = stream.try_clone()?;
    tracing::info!("test harness connected to {}", socket.display());
    for line in BufReader::new(stream).lines() {
        let line = line?;
        let command: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let quit = command["cmd"] == "quit";
        let answer = match run(&command) {
            Ok(result) => json!({ "ok": true, "result": result }),
            Err(error) => json!({ "ok": false, "error": error }),
        };
        writeln!(out, "{answer}")?;
        if quit {
            break;
        }
    }
    Ok(())
}

fn text<'a>(command: &'a Value, field: &str) -> Result<&'a str, String> {
    command[field]
        .as_str()
        .ok_or_else(|| format!("missing \"{field}\""))
}

fn run(command: &Value) -> Result<Value, String> {
    match command["cmd"].as_str() {
        Some("open") => harness::open(text(command, "path")?).map(|()| Value::Null),
        Some("wait") => {
            let timeout = Duration::from_millis(command["timeout_ms"].as_u64().unwrap_or(10_000));
            harness::wait(text(command, "event")?, timeout)
        }
        Some("focus-lost") => harness::focus_lost().map(|()| Value::Null),
        Some("key-event") => harness::key_event(
            text(command, "code")?,
            command["mods"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            command["pressed"].as_bool().unwrap_or(true),
            command["repeat"].as_bool().unwrap_or(false),
            command["text_focus"].as_bool().unwrap_or(false),
        )
        .map(|()| Value::Null),
        Some("key") => {
            let mods: Vec<String> = command["mods"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|m| m.as_str().map(str::to_string))
                .collect();
            let repeats = command["repeat"].as_u64().unwrap_or(0);
            harness::key(
                text(command, "code")?,
                &mods,
                repeats,
                command["text_focus"].as_bool().unwrap_or(false),
            )
            .map(|()| Value::Null)
        }
        Some("drop") => {
            let paths: Vec<String> = command["paths"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(str::to_string))
                .collect();
            harness::drop(&paths).map(|()| Value::Null)
        }
        Some("click_grapheme") => {
            let index = |name: &str| {
                command[name]
                    .as_u64()
                    .map(|v| v as usize)
                    .ok_or_else(|| format!("missing \"{name}\""))
            };
            let layer = command["layer"].as_str().unwrap_or("main");
            harness::click_grapheme(layer, index("cue_index")?, index("grapheme_index")?)
                .map(|()| Value::Null)
        }
        Some("popup_button") => {
            harness::popup_button(text(command, "button")?).map(|()| Value::Null)
        }
        Some("practice-control") => {
            harness::practice_control(text(command, "action")?).map(|()| Value::Null)
        }
        Some("practice-pause") => harness::practice_pause(
            command["ms"]
                .as_u64()
                .and_then(|n| u16::try_from(n).ok())
                .ok_or("missing pause milliseconds")?,
        )
        .map(|()| Value::Null),
        Some("word-status") => harness::study_word_status(
            command["text"].as_str().map(str::to_string),
            command["reading"].as_str().unwrap_or_default().to_string(),
            command["status"].as_str().unwrap_or("unknown").to_string(),
        )
        .map(|()| Value::Null),
        Some("word-examples-export") => harness::word_examples_export(
            text(command, "path")?,
            command["text"].as_str().map(str::to_string),
            command["reading"].as_str().unwrap_or_default().to_string(),
            command["version"].as_u64(),
        )
        .map(|()| Value::Null),
        Some("preset-file") => harness::preset_file(
            text(command, "path")?,
            command["export"].as_bool().unwrap_or(false),
        )
        .map(|()| Value::Null),
        Some("recall") => harness::recall(
            command["action"].as_str().unwrap_or("start").to_string(),
            command.clone(),
        )
        .map(|()| Value::Null),
        Some("practice-queue") => harness::practice_queue(
            command["indices"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| n.as_u64().map(|i| i as usize))
                .collect(),
            command["passes"]
                .as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .unwrap_or(2),
            command["version"].as_u64(),
        )
        .map(|()| Value::Null),
        Some("vocabulary-html") => {
            harness::vocabulary_html(text(command, "path")?).map(|()| Value::Null)
        }
        Some("subtitle-preset") => harness::subtitle_preset(
            text(command, "name")?.to_string(),
            if command["preset"].is_null() {
                None
            } else {
                Some(serde_json::from_value(command["preset"].clone()).map_err(|e| e.to_string())?)
            },
        )
        .map(|()| Value::Null),
        Some("practice") => harness::practice(
            command["cue"].as_u64().map(|i| i as usize),
            command["passes"]
                .as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .unwrap_or(0),
        )
        .map(|()| Value::Null),
        Some("vocabulary-scope") => {
            harness::vocabulary_scope(command["indices"].as_array().map(|a| {
                a.iter()
                    .filter_map(|n| n.as_u64().map(|i| i as usize))
                    .collect()
            }))
            .map(|()| Value::Null)
        }
        Some("study-preset") => harness::study_preset(
            text(command, "name")?.to_string(),
            command["query"].as_str().map(str::to_string),
        )
        .map(|()| Value::Null),
        Some("subtitle-study") => harness::subtitle_study(
            command["query"].as_str().map(str::to_string),
            command["forward"].as_bool(),
            if command["filters"].is_null() {
                None
            } else {
                Some(
                    serde_json::from_value(command["filters"].clone())
                        .map_err(|e| e.to_string())?,
                )
            },
            command["mask"].as_bool(),
        )
        .map(|()| Value::Null),
        Some("frequency-export") => {
            harness::frequency_export(text(command, "path")?).map(|()| Value::Null)
        }
        Some("vocabulary-examples") => harness::vocabulary_examples(
            command["text"].as_str().map(str::to_string),
            command["reading"].as_str().unwrap_or_default().to_string(),
        )
        .map(|()| Value::Null),
        Some("vocabulary-lookup") => {
            harness::vocabulary_lookup(text(command, "text")?).map(|()| Value::Null)
        }
        Some("lookup") => harness::lookup(text(command, "text")?).map(|()| Value::Null),
        Some("popup_content") => {
            let level = command["level"]
                .as_u64()
                .ok_or_else(|| "missing \"level\"".to_string())?;
            harness::popup_content(level as usize)
        }
        Some("state") => harness::state(),
        Some("condense") => harness::condense(text(command, "folder")?, text(command, "format")?)
            .map(|()| Value::Null),
        Some("dict_css") => {
            harness::dict_css(text(command, "id")?, text(command, "css")?).map(|()| Value::Null)
        }
        Some("card") => {
            let index = |name: &str| {
                command[name]
                    .as_u64()
                    .map(|v| v as usize)
                    .ok_or_else(|| format!("missing \"{name}\""))
            };
            harness::card(index("level")?, index("entry")?, command["item"].as_str())
                .map(|()| Value::Null)
        }
        // KNW-001
        Some("word_status") => {
            let index = |name: &str| {
                command[name]
                    .as_u64()
                    .map(|v| v as usize)
                    .ok_or_else(|| format!("missing \"{name}\""))
            };
            harness::word_status(index("level")?, index("entry")?, text(command, "status")?)
                .map(|()| Value::Null)
        }
        Some("words") => harness::words(
            text(command, "action")?,
            command["path"].as_str().map(str::to_string),
        )
        .map(|()| Value::Null),
        Some("locate") => harness::locate(text(command, "path")?).map(|()| Value::Null),
        Some("anki") => harness::anki(text(command, "action")?, command["config"].as_str())
            .map(|()| Value::Null),
        Some("study-report") => {
            harness::study_report(text(command, "scope")?, text(command, "path")?)
                .map(|()| Value::Null)
        }
        Some("subtitle-export") => harness::subtitle_export(
            text(command, "path")?,
            command["indices"].as_array().map(|a| {
                a.iter()
                    .filter_map(|n| n.as_u64().and_then(|n| usize::try_from(n).ok()))
                    .collect()
            }),
            command["format"].as_str().unwrap_or("srt"),
            command["version"].as_u64(),
        )
        .map(|()| Value::Null),
        Some("graphic-cancel") => harness::graphic_read_cancel().map(|()| Value::Null),
        Some("align") => harness::align().map(|()| Value::Null),
        Some("card-part") => harness::card_part(text(command, "action")?, command["part"].as_str())
            .map(|()| Value::Null),
        Some("listen") => harness::listen(
            text(command, "action")?,
            command["text"].as_str().unwrap_or_default().to_string(),
        )
        .map(|()| Value::Null),
        Some("skip") => harness::skip(text(command, "action")?).map(|()| Value::Null),
        Some("sections") => harness::sections(
            text(command, "action")?,
            command["index"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(0),
            command["ms"].as_i64().unwrap_or(0),
        )
        .map(|()| Value::Null),
        Some("move_subtitles") => harness::move_subtitles().map(|()| Value::Null),
        Some("line") => harness::line(
            text(command, "action")?,
            command["area"].as_array().and_then(|a| {
                let v: Vec<f32> = a
                    .iter()
                    .filter_map(|x| x.as_f64().map(|x| x as f32))
                    .collect();
                <[f32; 4]>::try_from(v).ok()
            }),
            command["offset"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok()),
        )
        .map(|()| Value::Null),
        Some("setup") => harness::setup(
            text(command, "action")?,
            command["id"].as_str().map(str::to_string),
            command["on"].as_bool().unwrap_or(true),
        )
        .map(|()| Value::Null),
        Some("mpv_property") => harness::mpv_property(text(command, "name")?)
            .map(|v| v.map_or(Value::Null, Value::String)),
        Some("mouse_moved") => harness::mouse_moved().map(|()| Value::Null),
        Some("hide_first_steps") => harness::hide_first_steps().map(|()| Value::Null),
        Some("pointer") => harness::pointer(
            command["x"].as_f64().ok_or("missing \"x\"")? as f32,
            command["y"].as_f64().ok_or("missing \"y\"")? as f32,
        )
        .map(|()| Value::Null),
        Some("button") => harness::button(
            command["x"].as_f64().ok_or("missing \"x\"")? as f32,
            command["y"].as_f64().ok_or("missing \"y\"")? as f32,
            command["pressed"].as_bool().unwrap_or(true),
        )
        .map(|()| Value::Null),
        Some("wheel") => harness::wheel(command["y"].as_f64().ok_or("missing \"y\"")? as f32)
            .map(|()| Value::Null),
        Some("mining-profile") => harness::mining_profile(
            text(command, "action")?.into(),
            text(command, "name")?.into(),
        )
        .map(|()| Value::Null),
        Some("composer") => harness::composer(
            text(command, "action")?.into(),
            command["field"].as_str().unwrap_or_default().into(),
            command["text"].as_str().unwrap_or_default().into(),
            command["index"].as_u64().unwrap_or(0) as usize,
            command["on"].as_bool().unwrap_or(false),
        )
        .map(|()| Value::Null),
        Some("advanced") => harness::advanced(text(command, "edit")?, command["value"].as_i64())
            .map(|()| Value::Null),
        Some("settings") => {
            harness::settings(text(command, "tab")?, command["save"].as_str()).map(|()| Value::Null)
        }
        Some("word_audio") => harness::word_audio(
            text(command, "action")?,
            command["level"].as_u64().unwrap_or(0) as usize,
            command["entry"].as_u64().unwrap_or(0) as usize,
            command["url"].as_str().map(str::to_string),
        )
        .map(|()| Value::Null),
        Some("batch-mining") => {
            harness::batch_mining(text(command, "action")?.into(), command.clone())
                .map(|()| Value::Null)
        }
        Some("sentence-bank") => {
            harness::sentence_bank(text(command, "action")?.into(), command.clone())
                .map(|()| Value::Null)
        }
        Some("cloze") => {
            harness::cloze(text(command, "action")?.into(), command.clone()).map(|()| Value::Null)
        }
        Some("popup_sound") => {
            harness::popup_sound(command["level"].as_u64().unwrap_or(0) as usize)
                .map(|()| Value::Null)
        }
        Some("touch") => {
            let point = |key: &str| -> Result<(f32, f32), String> {
                let p = &command[key];
                Ok((
                    p[0].as_f64().ok_or("x")? as f32,
                    p[1].as_f64().ok_or("y")? as f32,
                ))
            };
            harness::touch(point("from")?, point("to")?).map(|()| Value::Null)
        }
        Some("shader-pack-local") => harness::shader_pack_local(
            text(command, "path")?.into(),
            text(command, "sha256")?.into(),
            command["bytes"].as_u64().unwrap_or(0),
        )
        .map(|()| Value::Null),
        Some("updates") => {
            harness::updates(text(command, "action")?.into(), command.clone()).map(|()| Value::Null)
        }
        Some("shortcuts") => harness::shortcuts(text(command, "action")?.into(), command.clone())
            .map(|()| Value::Null),
        Some("podcasts") => harness::podcasts(text(command, "action")?.into(), command.clone())
            .map(|()| Value::Null),
        Some("reader-tools") => {
            harness::reader_tools(text(command, "action")?.into(), command.clone())
                .map(|()| Value::Null)
        }
        Some("phrases") => {
            harness::phrases(text(command, "action")?.into(), command.clone()).map(|()| Value::Null)
        }
        Some("books-paste") => harness::book_paste(
            text(command, "title")?.into(),
            text(command, "text")?.into(),
            command["markdown"].as_bool().unwrap_or(false),
        )
        .map(|()| Value::Null),
        Some("books") => harness::books(
            text(command, "action")?,
            command["path"].as_str().map(str::to_string),
            command["paragraph"].as_u64().map(|p| p as usize),
            command["offset"].as_u64().map(|o| o as usize),
        )
        .map(|()| Value::Null),
        Some("hooker") => harness::hooker(
            text(command, "action")?,
            command["line"].as_u64().map(|l| l as usize),
        )
        .map(|()| Value::Null),
        Some("library") => harness::library(
            text(command, "action")?,
            command["path"].as_str().map(str::to_string),
            command["grouping"].as_str().map(str::to_string),
            command["id"].as_u64(),
            command["title"].as_str().map(str::to_string),
        )
        .map(|()| Value::Null),
        Some("services") => harness::services(
            command["providers"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            command["auto"].as_bool(),
        )
        .map(|()| Value::Null),
        Some("secondary") => harness::secondary(
            command["key"].as_str().map(str::to_string),
            command["obscure"].as_str().map(str::to_string),
        )
        .map(|()| Value::Null),
        Some("player") => harness::player(
            text(command, "action")?,
            command["path"].as_str().map(str::to_string),
            command["name"].as_str().map(str::to_string),
            command["raw"].as_str().map(str::to_string),
        )
        .map(|()| Value::Null),
        Some("online") => harness::online(
            text(command, "action")?,
            command["title"].as_str().map(str::to_string),
            command["episode"]
                .as_u64()
                .and_then(|e| u32::try_from(e).ok()),
            command["index"]
                .as_u64()
                .and_then(|i| usize::try_from(i).ok()),
        )
        .map(|()| Value::Null),
        Some("mpv_get") => harness::mpv_get(text(command, "property")?),
        Some("quit") => harness::quit().map(|()| Value::Null),
        _ => Err(format!("unknown command {command}")),
    }
}
