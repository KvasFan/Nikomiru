// SPDX-License-Identifier: GPL-3.0-only

//! L6: the real `nikomiru` binary, built with the `test-harness` feature and
//! driven through the GUI test harness in an off-screen KWin (TEST §2).
//! `cargo xtask ci --full` runs them; by hand:
//! `cargo test -p nikomiru-app --features test-harness --test e2e -- --include-ignored`.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod anidb;
mod batch_mining;
mod book_scores;
mod cloze;
mod condense;
mod documents;
mod drag;
mod dvb_subtitles;
mod encounters;
mod episode_scores;
mod gaps;
mod guided_lookup;
mod languages;
mod line_tools;
mod manga_reading;
mod mining_profiles;
mod mokuro;
mod perf;
mod phrases;
mod podcasts;
mod progressive_ocr;
mod reader_tools;
mod reader_words;
mod recall;
mod rich_mdict;
mod sentence_bank;
mod series_scores;
mod servers;
mod shaders;
mod shortcut_maps;
mod skip;
mod subtitle_study;
mod support;
mod text_reading;
mod touch;
mod updates;
mod vobsub_pairs;
mod web_video;

use std::time::Duration;

use support::{Desktop, exit_status, fixture};

const NEEDS: &str = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`";

fn time_pos(state: &serde_json::Value) -> f64 {
    state["time_pos"].as_f64().unwrap_or(-1.0)
}

// T-E2E-001
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn open_play_seek_close_and_reopen_resumes() {
    let _ = NEEDS;
    let video = fixture("av_long.mkv");
    let mut desk = Desktop::start();

    let (mut app, mut h) = desk.launch();
    h.open(&video);
    h.wait("file-loaded");
    h.wait("first-frame");
    let playing = h.state_until("playback", |s| s["paused"] == false && time_pos(s) > 0.0);
    assert_eq!(playing["title"], "av_long.mkv");

    // seek forward from the keyboard: ArrowRight = +3 s by default (PLY-001)
    let before = time_pos(&h.state());
    h.key("ArrowRight");
    h.state_until("the seek", |s| time_pos(s) >= before + 2.5);

    // pause from the keyboard, then close the window
    h.key("Space");
    let paused = h.state_until("the pause", |s| s["paused"] == true);
    let saved = time_pos(&paused);
    assert!(saved > 3.0, "position {saved}");
    h.quit();
    let status = exit_status(&mut app, Duration::from_secs(15));
    assert!(status.success(), "{status}\n{}", desk.log());

    // reopen: the file resumes from the saved position (LIB-006, PLY-007)
    let (mut app, mut h) = desk.launch();
    h.open(&video);
    h.wait("file-loaded");
    let resumed = h.state_until("the resume position", |s| time_pos(s) > 0.0);
    let at = time_pos(&resumed);
    assert!(
        (saved - 0.5..saved + 2.0).contains(&at),
        "saved at {saved}, resumed at {at}\n{}",
        desk.log()
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-APP-001
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_second_launch_opens_its_file_in_the_first() {
    let video = fixture("av_basic.mkv");
    let mut desk = Desktop::start();
    let (mut first, mut h) = desk.launch();
    assert_eq!(h.state()["loaded"], false);

    let mut second = desk.app(&[&video]).spawn().unwrap();
    let status = exit_status(&mut second, Duration::from_secs(15));
    assert!(status.success(), "second launch: {status}\n{}", desk.log());

    h.wait("file-loaded");
    assert_eq!(h.state()["title"], "av_basic.mkv");
    h.quit();
    assert!(exit_status(&mut first, Duration::from_secs(15)).success());
}

// T-LIB-001
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn files_open_from_the_command_line_and_by_drag_and_drop() {
    let basic = fixture("av_basic.mkv");
    let weird = fixture("-weird: name & spaces ü 日本.mkv");
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch_with(&["--", &basic]);
    h.wait("file-loaded");
    assert_eq!(h.state()["title"], "av_basic.mkv");

    // a drop arrives as percent-encoded file:// URLs
    h.drop_files(&[&weird]);
    h.wait("file-loaded");
    assert_eq!(h.state()["title"], "-weird: name & spaces ü 日本.mkv");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-015: Shift+S is what is on screen, the subtitle in it and no bar
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn shift_s_saves_the_frame_with_its_subtitles() {
    let mut desk = Desktop::start();
    let pictures = desk.path("pictures");
    desk.set_env("XDG_PICTURES_DIR", &pictures.to_string_lossy());
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    h.state_until("a subtitle", |s| {
        s["subtitles"]["visible"]
            .as_array()
            .is_some_and(|v| !v.is_empty())
    });
    h.key("Space");
    h.state_until("the pause", |s| s["paused"] == true);
    h.key("KeyS");
    let plain = h.wait("screenshot-saved");
    h.cmd(serde_json::json!({ "cmd": "key", "code": "KeyS", "mods": ["Shift"] }));
    let shown = h.wait("screenshot-saved");
    let read = |saved: &serde_json::Value| std::fs::read(saved["path"].as_str().unwrap()).unwrap();
    let (plain, shown) = (read(&plain), read(&shown));
    assert_eq!(&shown[..8], b"\x89PNG\r\n\x1a\n");
    let int = |at: usize| u32::from_be_bytes(shown[at..at + 4].try_into().unwrap());
    assert!(int(16) > 0 && int(20) > 0);
    assert_ne!(plain, shown);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-019
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_chapters_of_a_file_reach_the_bar() {
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    let state = h.state_until("the chapters", |s| {
        s["chapters"].as_array().is_some_and(|c| !c.is_empty())
    });
    assert!(state["chapters"].as_array().unwrap().len() >= 2, "{state}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-021: the fit reaches mpv before the file and when saved, over the
// raw options
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_picture_fit_reaches_mpv() {
    let mut desk = Desktop::start();
    desk.write_config(
        "[player]\nfit = \"cover\"\nraw_mpv_options = \"panscan=0.3\"\n\
         mpv_options = { ao = \"null\" }\n",
    );
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    let until = |h: &mut crate::support::Harness, name: &str, want: f64| {
        let started = std::time::Instant::now();
        loop {
            let got = h.cmd(serde_json::json!({ "cmd": "mpv_property", "name": name }));
            let value = got.as_str().map(|v| match v {
                "yes" => 1.0,
                "no" => 0.0,
                v => v.parse().unwrap_or(f64::NAN),
            });
            if value.is_some_and(|v| (v - want).abs() < 1e-6) {
                return;
            }
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "{name} = {got}, not {want}"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    until(&mut h, "panscan", 1.0);
    until(&mut h, "keepaspect", 1.0);
    h.cmd(serde_json::json!({
        "cmd": "settings",
        "tab": "general",
        "save": "[player]\nfit = \"stretch\"\n",
    }));
    until(&mut h, "panscan", 0.0);
    until(&mut h, "keepaspect", 0.0);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-026: playback stops on the last frame of each line; Space plays the
// next; Shift+P turns it off
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn playback_pauses_at_the_end_of_each_line() {
    let mut desk = Desktop::start();
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[subtitles]\nauto_pause = true\n",
    );
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    // the lines end at 2.5 s, 5.5 s and 8.5 s; until they are loaded there
    // is no stop, and under load they can come after the first one
    h.key("Space");
    h.state_until("the pause", |s| s["paused"] == true);
    let s = h.state_until("the lines", |s| s["auto_pause_end"].is_number());
    let mut s = s;
    for _ in 0..3 {
        if s["auto_pause_end"] == 2_500 && time_pos(&s) < 1.0 {
            break;
        }
        h.key("ArrowLeft");
        std::thread::sleep(Duration::from_millis(300));
        s = h.state();
    }
    assert_eq!(s["auto_pause_end"], 2_500, "{s}");
    h.key("Space");
    h.state_until("playing", |s| s["paused"] == false);
    let s = h.state_until("the first stop", |s| {
        s["paused"] == true && time_pos(s) > 2.0
    });
    assert!((time_pos(&s) - 2.5).abs() < 0.15, "{s}");
    h.state_until("the next line's end", |s| s["auto_pause_end"] == 5_500);
    h.key("Space");
    // the sound goes on too: mpv's audio stopped at `end` with the picture
    let audio = |h: &mut crate::support::Harness| {
        h.cmd(serde_json::json!({ "cmd": "mpv_property", "name": "audio-pts" }))
            .as_str()
            .and_then(|v| v.parse::<f64>().ok())
    };
    support::until(Duration::from_secs(5), "the sound after the stop", || {
        audio(&mut h).filter(|&t| t > 2.6)
    });
    let s = h.state_until("the second stop", |s| {
        s["paused"] == true && time_pos(s) > 5.0
    });
    assert!((time_pos(&s) - 5.5).abs() < 0.15, "{s}");
    h.cmd(serde_json::json!({ "cmd": "key", "code": "KeyP", "mods": ["Shift"] }));
    h.state_until("no stop", |s| s["auto_pause_end"].is_null());
    h.key("Space");
    h.state_until("past the third line", |s| time_pos(s) > 8.8);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-065: a line is heard without its text, played again with it, then
// playback goes on by itself; a key stops it from going on
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_line_is_listened_to_repeated_and_left() {
    let mut desk = Desktop::start();
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[subtitles]\nauto_pause = true\n\
         line_repeats = 1\nlisten_first = true\nline_wait = 2\n",
    );
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    // the lines end at 2.5 s, 5.5 s and 8.5 s: start again before the first
    h.key("Space");
    h.state_until("the pause", |s| s["paused"] == true);
    let mut s = h.state_until("the lines", |s| s["auto_pause_end"].is_number());
    for _ in 0..3 {
        if s["auto_pause_end"] == 2_500 && time_pos(&s) < 1.0 {
            break;
        }
        h.key("ArrowLeft");
        std::thread::sleep(Duration::from_millis(300));
        s = h.state();
    }
    assert_eq!(s["auto_pause_end"], 2_500, "{s}");
    h.key("Space");
    h.state_until("the first listening", |s| {
        s["paused"] == false && s["subtitles"]["obscure"] == "hidden"
    });
    h.state_until("the line again, with its text", |s| {
        s["paused"] == false
            && time_pos(s) < 2.3
            && s["subtitles"]["obscure"] == "none"
            && s["line_repeats_left"] == 0
            && s["auto_pause_end"] == 2_500
    });
    let s = h.state_until("the wait", |s| {
        s["paused"] == true && s["line_wait"] == true
    });
    assert!((time_pos(&s) - 2.5).abs() < 0.15, "{s}");
    // by itself, to the next line
    h.state_until("going on", |s| s["paused"] == false && time_pos(s) > 2.6);
    h.state_until("the second wait", |s| {
        s["paused"] == true && s["line_wait"] == true && time_pos(s) > 5.0
    });
    // the user takes over: it stays
    h.key("KeyM");
    h.state_until("no wait", |s| s["line_wait"] == false);
    std::thread::sleep(Duration::from_millis(2_500));
    let s = h.state();
    assert!(s["paused"] == true && time_pos(&s) < 5.7, "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-066, T-SUB-067: each line written before it is seen, right in kana
// too, once more on request, then on; the panel's choices are remembered
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_line_is_written_before_it_is_seen() {
    let shots = std::env::var_os("NIKOMIRU_SCREENSHOTS").map(std::path::PathBuf::from);
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    let s = h.state();
    assert!(s["listening"]["phase"].is_null(), "off: {s}");
    let listen = |h: &mut crate::support::Harness, action: &str, text: &str| {
        h.cmd(serde_json::json!({ "cmd": "listen", "action": action, "text": text }));
    };
    let shot = |desk: &Desktop, name: &str| {
        if let Some(dir) = &shots {
            std::thread::sleep(Duration::from_millis(500));
            desk.capture(&dir.join(name));
        }
    };
    // turned on, it brings the pause at the end of each line with it
    listen(&mut h, "dictation", "");
    let s = h.state_until("the line to write", |s| s["listening"]["phase"] == "write");
    assert_eq!(s["paused"], true, "{s}");
    assert_eq!(s["subtitles"]["obscure"], "hidden", "paused too: {s}");
    let end = time_pos(&s);
    shot(&desk, "dictation-write.png");
    // the line once more: it stops at the same place, still to be written
    listen(&mut h, "again", "");
    h.state_until("the line again", |s| {
        s["paused"] == false && time_pos(s) < end - 0.3
    });
    let s = h.state_until("its end again", |s| s["paused"] == true);
    assert!((time_pos(&s) - end).abs() < 0.15, "{s}");
    assert_eq!(s["listening"]["phase"], "write", "{s}");
    // the first line, or the second if the video was past it by then
    let first = end < 3.0;
    let kana = if first {
        "たべました"
    } else {
        "にほんごをべんきょうしています"
    };
    listen(&mut h, "answer", kana);
    let s = h.state_until("the comparison", |s| s["listening"]["score"].is_number());
    assert_eq!(s["subtitles"]["obscure"], "none", "{s}");
    if first {
        // its words are split a moment later
        h.state_until("kana for kanji", |s| s["listening"]["score"] == 100);
    }
    shot(&desk, "dictation-right.png");
    listen(&mut h, "go-on", "");
    let s = h.state_until("the next line", |s| {
        s["listening"]["phase"] == "write" && time_pos(s) > end + 1.0
    });
    assert_eq!(s["paused"], true, "{s}");
    listen(&mut h, "answer", "にほんごをべんきょしてます");
    h.state_until("the second comparison", |s| {
        s["listening"]["dictated"][0] == 2
    });
    shot(&desk, "dictation-missed.png");
    listen(&mut h, "stop", "");
    let s = h.state_until("off", |s| s["listening"]["phase"].is_null());
    assert!(s["auto_pause_end"].is_null(), "{s}");
    // Shift+P brings the same practice back
    h.cmd(serde_json::json!({ "cmd": "key", "code": "KeyP", "mods": ["Shift"] }));
    h.state_until("on again", |s| !s["listening"]["phase"].is_null());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let config = std::fs::read_to_string(desk.path("config/nikomiru/config.toml")).unwrap();
    assert!(config.contains("dictation = true"), "{config}");
}

// T-INS-001: the setup assistant at the first start without dictionaries,
// once; Esc closes it
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_setup_assistant_opens_at_the_first_start() {
    let mut desk = Desktop::start();
    desk.set_env("NIKOMIRU_TEST_NO_SETUP", "");
    let (mut app, mut h) = desk.launch();
    h.state_until("the assistant", |s| s["setup_open"] == true);
    h.key("Escape");
    h.state_until("closed", |s| s["setup_open"] == false);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let (mut app, mut h) = desk.launch();
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(h.state()["setup_open"], false, "only the first time");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-INS-007: a selected locally managed tool is adopted and persisted by the live assistant.
#[test]
#[ignore = "L6: needs kwin_wayland and dbus-daemon"]
fn selected_setup_tools_are_configured_and_survive_restart() {
    use std::os::unix::fs::PermissionsExt;
    let mut desk = Desktop::start();
    let tool = nikomiru_online::setup::tools::catalog()
        .into_iter()
        .find(|t| t.id == "deno")
        .unwrap();
    let program = desk
        .data_file("tools")
        .join("deno")
        .join(tool.version)
        .join(nikomiru_online::setup::tools::platform())
        .join("deno");
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::write(&program, "#!/bin/sh\nprintf 'deno 2.9.8\\n'\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let (mut app, mut h) = desk.launch();
    h.cmd(serde_json::json!({"cmd":"setup", "action":"open"}));
    h.cmd(serde_json::json!({"cmd":"setup", "action":"clear"}));
    h.cmd(serde_json::json!({"cmd":"setup", "action":"tick", "id":"deno"}));
    h.cmd(serde_json::json!({"cmd":"setup", "action":"install"}));
    h.state_until("tool configured and saved", |s| {
        s["setup"]["items"]["deno"] == "Done"
    });
    assert_eq!(
        h.state()["setup"]["paths"]["deno"],
        program.to_string_lossy().as_ref()
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let (mut app, mut h) = desk.launch();
    assert_eq!(
        h.state()["setup"]["paths"]["deno"],
        program.to_string_lossy().as_ref()
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-011: a frame the GPU decoded has to be read back from it
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures --perf`"]
fn s_saves_a_frame_decoded_by_the_gpu() {
    let video = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/fixtures/av_hd60_h264.mkv");
    if !video.exists() {
        eprintln!("skipped: {} is missing", video.display());
        return;
    }
    let mut desk = Desktop::start();
    let pictures = desk.path("pictures");
    desk.set_env("XDG_PICTURES_DIR", &pictures.to_string_lossy());
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch_with(&["--", &video.to_string_lossy()]);
    h.wait("first-frame");
    let hwdec = h.cmd(serde_json::json!({ "cmd": "mpv_property", "name": "hwdec-current" }));
    eprintln!("hwdec {hwdec}");
    h.key("KeyS");
    let saved = h.wait("screenshot-saved");
    let path = std::path::PathBuf::from(saved["path"].as_str().unwrap());
    let png = std::fs::read(&path).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "{}", desk.log());
    // T-ANK-034: a card from it has its picture too
    h.cmd(serde_json::json!({ "cmd": "lookup", "text": "食べました" }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Enter", "mods": ["Ctrl"] }));
    h.cmd(serde_json::json!({ "cmd": "wait", "event": "card-created", "timeout_ms": 30000 }));
    assert!(!fake.collection().media.is_empty(), "{}", desk.log());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-011
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn s_saves_the_frame_shown_in_the_pictures_folder() {
    let mut desk = Desktop::start();
    let pictures = desk.path("pictures");
    desk.set_env("XDG_PICTURES_DIR", &pictures.to_string_lossy());
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    h.key("KeyS");
    let saved = h.wait("screenshot-saved");
    let path = std::path::PathBuf::from(saved["path"].as_str().unwrap());
    assert_eq!(path.parent(), Some(pictures.join("Nikomiru").as_path()));
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.starts_with("av_basic ") && name.ends_with(".png"),
        "{name}"
    );
    let png = std::fs::read(&path).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let int = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    assert_eq!((int(16), int(20)), (1280, 720), "the video's own size");
    // T-KEY-005: S held down saves one picture, not one per repeat
    h.cmd(serde_json::json!({ "cmd": "key", "code": "KeyS", "repeat": 10 }));
    h.wait("screenshot-saved");
    std::thread::sleep(Duration::from_millis(1500));
    let files = std::fs::read_dir(pictures.join("Nikomiru"))
        .unwrap()
        .count();
    assert_eq!(files, 2);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-ANK-030, T-ANK-036, T-ANK-037, T-ANK-039, T-POP-014, T-PERF-08
// (T-POP-014: Ctrl+Enter)
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_card_is_made_from_the_popup() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja", "mini-freq", "mini-pitch"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\ntags = [\"mine\"]\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    // the check found no card: +
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");

    // Ctrl+Enter makes the card of the entry the keyboard is on
    let started = std::time::Instant::now();
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Enter", "mods": ["Ctrl"] }));
    let created = match h
        .try_cmd(serde_json::json!({ "cmd": "wait", "event": "card-created", "timeout_ms": 20000 }))
    {
        Ok(v) => v,
        Err(e) => panic!("{e}\nstate: {}\nlog:\n{}", h.state(), desk.log()),
    };
    let elapsed = started.elapsed();
    eprintln!("T-PERF-08 Ctrl+Enter → card-created: {elapsed:?}");
    if support::machine_is_free() {
        assert!(elapsed <= Duration::from_secs(3), "T-PERF-08: {elapsed:?}");
    }
    let note_id = created["note_id"].as_u64().unwrap();
    {
        let anki = fake.collection();
        let note = anki.notes.iter().find(|n| n.id == note_id).unwrap();
        assert_eq!(
            (note.deck.as_str(), note.model.as_str()),
            ("Lapis", "Lapis")
        );
        assert_eq!(note.tags, ["mine", "nikomiru", "video"]);
        let field = |name: &str| {
            note.fields
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        assert_eq!(field("Expression"), "食べる");
        assert_eq!(field("ExpressionFurigana"), "食[た]べる");
        assert_eq!(field("Sentence"), "<b>食べました</b>");
        assert_eq!(field("FreqSort"), "120");
        assert_eq!(field("IsWordAndSentenceCard"), "x");
        assert!(
            field("Glossary").contains("to eat"),
            "{}",
            field("Glossary")
        );
        let misc = field("MiscInfo");
        assert!(
            misc.contains("nikomiru://source?v=1&amp;kind=video&amp;uid=video%2Fav_basic&amp;ep=0&amp;startMs=1880&amp;endMs=2700"),
            "{misc}"
        );
        assert!(
            misc.ends_with(">av_basic</a> 00:00:01 - 00:00:02"),
            "{misc}"
        );
        let audio = field("SentenceAudio");
        let picture = field("Picture");
        assert!(
            audio.starts_with("[sound:nikomiru_") && audio.ends_with(".m4a]"),
            "{audio}"
        );
        assert!(
            picture.starts_with("<img src=\"nikomiru_") && picture.ends_with(".jpg\">"),
            "{picture}"
        );
        let names: Vec<&String> = anki.media.keys().collect();
        assert_eq!(names.len(), 2, "{names:?}");
        let jpeg = anki
            .media
            .iter()
            .find(|(n, _)| n.ends_with(".jpg"))
            .unwrap()
            .1;
        assert_eq!(&jpeg[..3], [0xFF, 0xD8, 0xFF]);
    }
    h.state_until("the last card", |s| s["popups"][0]["cards"][0] == "last");

    // ✓↩: the menu, then overwrite (ANK-037): the same note
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    h.state_until("the menu", |s| s["popups"][0]["menu"] == 0);
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "overwrite" }));
    let again = h.wait("card-created");
    assert_eq!(again["note_id"].as_u64(), Some(note_id));
    assert_eq!(fake.collection().notes.len(), 1);
    assert!(fake.actions().contains(&"updateNoteFields".to_string()));
    // add anyway: a second note
    h.state_until("the last card", |s| s["popups"][0]["cards"][0] == "last");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "add-anyway" }));
    let second = h.wait("card-created")["note_id"].as_u64().unwrap();
    assert_ne!(second, note_id);
    assert_eq!(fake.collection().notes.len(), 2);

    // T-ANK-056: the sentence and the audio of the last card again, with
    // the line after it; the rest stays, and it can be undone
    let before = fake.collection().notes.clone();
    h.state_until("the last card", |s| s["popups"][0]["cards"][0] == "last");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "update" }));
    let s = h.state_until("the card found", |s| {
        s["card_dialog"]["note"] == second && s["card_dialog"]["busy"] == false
    });
    assert_eq!(s["card_dialog"]["word"], "食べる", "{s}");
    let card = |action: &str, part: &str| serde_json::json!({ "cmd": "card-part", "action": action, "part": part });
    h.cmd(card("part", "sentence"));
    h.cmd(card("part", "audio"));
    h.cmd(card("next", ""));
    let s = h.state_until("two lines", |s| {
        s["card_dialog"]["sentence"]
            .as_str()
            .is_some_and(|t| t.contains('\n'))
    });
    assert_eq!(
        fake.collection().notes,
        before,
        "nothing before the button: {s}"
    );
    if let Ok(dir) = std::env::var("NIKOMIRU_SHOTS") {
        desk.capture(&std::path::Path::new(&dir).join("card.png"));
    }
    h.cmd(card("apply", ""));
    h.state_until("updated", |s| {
        s["card_dialog"]["undo"] == true && s["card_dialog"]["busy"] == false
    });
    {
        let now = fake.collection().notes.clone();
        assert_eq!(now[0], before[0]);
        let changed: Vec<&str> = now[1]
            .fields
            .iter()
            .zip(&before[1].fields)
            .filter(|(a, b)| a != b)
            .map(|(a, _)| a.0.as_str())
            .collect();
        assert_eq!(changed, ["Sentence", "SentenceAudio"]);
    }
    h.cmd(card("undo", ""));
    h.state_until("undone", |s| {
        s["card_dialog"]["undo"] == false && s["card_dialog"]["busy"] == false
    });
    assert_eq!(fake.collection().notes, before);
    h.cmd(card("close", ""));
    h.state_until("closed", |s| s["card_dialog"].is_null());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    // ANK-039: the cards made are in the library
    let library = nikomiru_library::Library::open(&desk.data_file("library.redb")).unwrap();
    let card = library.mined_card(second).unwrap().unwrap();
    assert_eq!(
        (card.expression.as_str(), card.video_uid.as_str()),
        ("食べる", "video/av_basic")
    );
    assert_eq!((card.start_ms, card.end_ms), (1880, 2700));
    assert_eq!(library.mined_card_count().unwrap(), 2);
}

// T-ANK-037: a card made after its popup closed is still the last card
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_card_finished_after_its_popup_closed_is_the_last_card() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja", "mini-freq"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    // the card is asked for, the popup closes before Anki answers
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Enter", "mods": ["Ctrl"] }));
    h.key("Escape");
    h.state_until("no popup", |s| s["popups"] == serde_json::json!([]));
    let note_id = h.wait("card-created")["note_id"].as_u64().unwrap();
    // the word again: ✓↩ on that card
    h.cmd(serde_json::json!({ "cmd": "lookup", "text": "食べました" }));
    h.wait("popup-rendered");
    h.state_until("the last card", |s| s["popups"][0]["cards"][0] == "last");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    h.state_until("the menu", |s| s["popups"][0]["menu"] == 0);
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "overwrite" }));
    assert_eq!(h.wait("card-created")["note_id"].as_u64(), Some(note_id));
    assert_eq!(fake.collection().notes.len(), 1);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-POP-014: a settings page over the popups takes their keys
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_page_over_the_popups_takes_their_keys() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "open" }));
    h.state_until("the page", |s| s["anki_page"]["open"] == true);
    // Ctrl+Enter belongs to the popup under the page: no card
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Enter", "mods": ["Ctrl"] }));
    // Esc closes the page; the popup and its pause wait under it
    h.key("Escape");
    let s = h.state_until("the page closed", |s| s["anki_page"]["open"] == false);
    assert_eq!(s["popups"].as_array().map(Vec::len), Some(1), "{s}");
    assert_eq!(s["popups"][0]["cards"][0], "add", "{s}");
    assert_eq!(s["paused"], true, "{s}");
    assert!(!fake.actions().contains(&"addNote".to_string()));
    // the keys are the popup's again
    h.key("Escape");
    h.state_until("the popup closed", |s| s["popups"] == serde_json::json!([]));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-ANK-052, T-APP-001 with a link
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_card_link_reopens_the_scene_and_a_moved_video_is_located() {
    let mut desk = Desktop::start();
    let videos = desk.path("videos");
    std::fs::create_dir_all(&videos).unwrap();
    let scene = videos.join("scene.mkv");
    std::fs::copy(fixture("av_basic.mkv"), &scene).unwrap();
    let (mut app, mut h) = desk.launch();
    h.open(&scene.to_string_lossy());
    h.wait("file-loaded");
    // the second cue is [5.0, 5.5]; the link's clip is padded around it
    let link = "nikomiru://source?v=1&kind=video&uid=video%2Fscene&ep=0&startMs=4880&endMs=5700&sourceId=12345678-1234-4234-8234-123456789abc";
    let at_the_cue = |s: &serde_json::Value| {
        s["paused"] == true && (time_pos(s) - 5.0).abs() < 0.06 && s["loaded"] == true
    };

    // the video moved: the link offers to locate it
    let moved = videos.join("scene-moved.mkv");
    std::fs::rename(&scene, &moved).unwrap();
    h.cmd(serde_json::json!({ "cmd": "open", "path": link }));
    let s = h.state_until("the offer to locate", |s| !s["missing_link"].is_null());
    assert_eq!(s["missing_link"]["uid"], "video/scene");
    assert_eq!(s["missing_link"]["path"], scene.to_string_lossy().as_ref());
    h.cmd(serde_json::json!({ "cmd": "locate", "path": moved.to_string_lossy() }));
    h.wait("file-loaded");
    let s = h.state_until("at the cue, paused", at_the_cue);
    assert!(s["missing_link"].is_null());

    // from a second launch, as the desktop passes a link from Anki
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Space" }));
    h.state_until("playing", |s| s["paused"] == false);
    let mut second = desk.app(&[link]).spawn().unwrap();
    assert!(exit_status(&mut second, Duration::from_secs(15)).success());
    h.wait("file-loaded");
    h.state_until("at the cue again, paused", at_the_cue);

    // a link that is not one: a message, nothing opens
    h.cmd(serde_json::json!({ "cmd": "open", "path": "nikomiru://source?v=1&kind=video&uid=%2Fetc%2Fpasswd&ep=0&startMs=0&endMs=0&sourceId=12345678-1234-4234-8234-123456789abc" }));
    let s = h.state_until("the message", |s| {
        s["toast"]
            .as_str()
            .is_some_and(|t| t.contains("not a Nikomiru link"))
    });
    assert_eq!(s["title"], "scene-moved.mkv");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    // the library keeps the new place
    let library = nikomiru_library::Library::open(&desk.data_file("library.redb")).unwrap();
    let record = library.video("video/scene").unwrap().unwrap();
    assert_eq!(record.path, moved.to_string_lossy());
}

// T-ANK-006, T-ANK-011, T-SEC-008, SET-002 for Anki
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_anki_settings_test_create_lapis_and_save() {
    use std::os::unix::fs::PermissionsExt;
    let fake = nikomiru_anki::fake::FakeAnki::start().unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\ndeck = \"Default\"\nnote_type = \"Basic\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    // the page reads what Anki has at once
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "open" }));
    let s = h.state_until("the lists", |s| !s["anki_page"]["models"].is_null());
    assert_eq!(s["anki_page"]["open"], true);
    assert_eq!(s["anki_page"]["models"], serde_json::json!(["Basic"]));
    assert_eq!(
        s["anki_page"]["fields"],
        serde_json::json!(["Front", "Back"])
    );
    // Create Lapis deck: the page then chooses Lapis and reads its fields
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "create-lapis" }));
    let s = h.state_until("Lapis", |s| {
        s["anki_page"]["fields"]
            .as_array()
            .is_some_and(|f| f.len() == 22)
    });
    assert_eq!(
        s["anki_page"]["models"],
        serde_json::json!(["Basic", "Lapis"])
    );
    // the choice of Lapis is saved (ANK-011)
    let file = desk.path("config/nikomiru/config.toml");
    let saved = support::until(Duration::from_secs(10), "the Lapis choice saved", || {
        let text = std::fs::read_to_string(&file).ok()?;
        let config = nikomiru_core::Config::from_toml(&text).ok()?;
        (config.anki.deck == "Lapis").then_some(config)
    });
    assert_eq!(saved.anki.note_type, "Lapis");
    assert_eq!(
        saved.anki.field_mapping["Lapis"]["Expression"],
        "{expression}"
    );
    // a deck Anki does not have is reported (ANK-006)
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "test", "config": format!("url = \"{}\"\ndeck = \"Nowhere\"", fake.url()) }));
    h.state_until("the missing deck", |s| {
        s["anki_page"]["status"]["text"]
            .as_str()
            .is_some_and(|t| t.contains("Nowhere"))
            && s["anki_page"]["status"]["ok"] == false
    });
    // Save: the file, readable by the user only
    let url = fake.url();
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "save", "config": format!(
        "url = \"{url}\"\ndeck = \"Lapis\"\nnote_type = \"Lapis\"\ntags = [\"from-settings\"]\naudio_pad_head_ms = 0\n"
    ) }));
    h.state_until("saved", |s| {
        s["anki_page"]["status"]["text"]
            .as_str()
            .is_some_and(|t| t.contains("saved"))
    });
    let text = std::fs::read_to_string(&file).unwrap();
    let config = nikomiru_core::Config::from_toml(&text).unwrap();
    assert_eq!(
        (config.anki.deck.as_str(), config.anki.note_type.as_str()),
        ("Lapis", "Lapis")
    );
    assert_eq!(config.anki.tags, ["from-settings"]);
    assert_eq!(config.player.mpv_options["ao"], "null", "the rest is kept");
    let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    // the next card follows the new settings
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "close" }));
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    let id = h.wait("card-created")["note_id"].as_u64().unwrap();
    {
        let anki = fake.collection();
        let note = anki.notes.iter().find(|n| n.id == id).unwrap();
        assert_eq!(note.deck, "Lapis");
        assert_eq!(note.tags, ["from-settings", "nikomiru", "video"]);
        let misc = &note.fields.iter().find(|(n, _)| n == "MiscInfo").unwrap().1;
        assert!(
            misc.contains("startMs=2000&amp;endMs=2700"),
            "no head pad: {misc}"
        );
    }
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

/// Screenshots of the interface with the project's own media and test
/// dictionaries, for review and for the repository page (ROADMAP M4), into
/// the folder named by `NIKOMIRU_SCREENSHOTS`; without it, nothing. In the
/// locale named by `NIKOMIRU_SCREENSHOTS_LANG`, such as `ja_JP.UTF-8`.
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon, spectacle and `cargo xtask fixtures`"]
fn screenshots_of_the_interface() {
    let Some(dir) = std::env::var_os("NIKOMIRU_SCREENSHOTS").map(std::path::PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let fake = nikomiru_anki::fake::FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let online = nikomiru_online::fake::FakeOnline::start().unwrap();
    {
        let mut d = online.data();
        d.entries = vec![(1, "av basic".into(), true)];
        d.files.insert(
            1,
            vec![
                ("av basic 01.ja.srt".into(), ONLINE_SRT.as_bytes().to_vec()),
                ("av basic 01.en.srt".into(), ONLINE_SRT.as_bytes().to_vec()),
                ("av basic S1.zip".into(), Vec::new()),
            ],
        );
    }
    let mut desk = Desktop::start();
    if let Ok(locale) = std::env::var("NIKOMIRU_SCREENSHOTS_LANG") {
        desk.set_env("LANG", &locale);
    }
    desk.import_dictionaries(&["mini-ja", "mini-freq", "mini-pitch"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\", deband = \"yes\", scale = \"ewa_lanczossharp\" }}\n\
         [anki]\nurl = \"{}\"\n[online]\njimaku_api_key = \"jimaku-key\"\njimaku_url = \"{}\"\n",
        fake.url(),
        online.jimaku_url()
    ));
    // av_basic's tracks over a calm gradient, made here: the test pattern
    // would take the eye off the interface
    let scene = desk.path("av basic.mkv");
    let status = std::process::Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-y", "-f", "lavfi", "-i"])
        .arg("gradients=s=1280x720:d=12:r=25:c0=0x16213e:c1=0x3a2a5e:c2=0x0f3d4a:n=3:speed=0.004")
        .arg("-i")
        .arg(fixture("av_basic.mkv"))
        .args([
            "-map", "0:v", "-map", "1:a", "-map", "1:s", "-c:v", "libx264",
        ])
        .args([
            "-preset", "veryfast", "-pix_fmt", "yuv420p", "-c:a", "copy", "-c:s", "copy",
        ])
        .arg("-shortest")
        .arg(&scene)
        .status()
        .unwrap();
    assert!(status.success(), "ffmpeg: {status}");
    // a library of links to the scene
    let root = desk.path("videos");
    for name in [
        "Frieren/Season 1/Frieren - 01.mkv",
        "Frieren/Season 1/Frieren - 02.mkv",
        "Frieren/Season 1/Frieren - 03.mkv",
        "Dandadan/Dandadan - 01.mkv",
        "Dandadan/Dandadan - 02.mkv",
        "Perfect Days (2023).mkv",
    ] {
        let link = root.join(name);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&scene, &link).unwrap();
    }
    let (mut app, mut h) = desk.launch();
    h.cmd(serde_json::json!({ "cmd": "library", "action": "import", "path": root }));
    h.state_until("the covers", |s| {
        s["library_page"]["covers"]
            .as_array()
            .is_some_and(|a| a.len() == 3)
    });
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("library.png"));
    // VID-001, BOK-004: the other shelves
    for shelf in ["videos", "books", "manga", "web"] {
        h.cmd(serde_json::json!({ "cmd": "library", "action": "shelf", "path": shelf }));
        std::thread::sleep(Duration::from_millis(300));
        desk.capture(&dir.join(format!("shelf-{shelf}.png")));
    }
    h.cmd(serde_json::json!({ "cmd": "library", "action": "shelf", "path": "collection" }));
    h.open(&scene.to_string_lossy());
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("popup.png"));
    // the same popup in the light theme (SET-003)
    for (theme, dark) in [("light", false), ("dark", true)] {
        h.cmd(serde_json::json!({
            "cmd": "settings",
            "tab": "general",
            "save": format!("[general]\ntheme = \"{theme}\"\n"),
        }));
        h.state_until("the theme", |s| s["look"]["dark"] == dark);
        h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
        if !dark {
            std::thread::sleep(Duration::from_millis(300));
            desk.capture(&dir.join("popup-light.png"));
        }
    }
    // the card made by hand (ANK-040)
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "advanced" }));
    h.state_until("the dialog", |s| s["advanced"].is_object());
    h.cmd(serde_json::json!({ "cmd": "advanced", "edit": "next" }));
    h.state_until("two lines", |s| s["advanced"]["last"] == 1);
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("mining-advanced.png"));
    h.cmd(serde_json::json!({ "cmd": "advanced", "edit": "cancel" }));
    h.state_until("the dialog closed", |s| s["advanced"].is_null());
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Enter", "mods": ["Ctrl"] }));
    h.wait("card-created");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    h.state_until("the menu", |s| s["popups"][0]["menu"] == 0);
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("popup-card-menu.png"));
    // the menu, then the popup; the rest is taken paused, so that the video
    // stays short of watched and in "Continue watching"
    h.key("Escape");
    h.state_until("the menu closed", |s| s["popups"][0]["menu"].is_null());
    h.key("Escape");
    h.state_until("the popup closed and playback resumed", |s| {
        s["popups"].as_array().is_some_and(Vec::is_empty) && s["paused"] == false
    });
    h.key("Space");
    h.state_until("paused", |s| s["paused"] == true);
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "open" }));
    h.state_until("the lists", |s| {
        s["anki_page"]["fields"]
            .as_array()
            .is_some_and(|f| f.len() == 22)
    });
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("anki-settings.png"));
    // the toast of the card gone
    std::thread::sleep(Duration::from_secs(2));
    for tab in [
        "general",
        "player",
        "subtitles",
        "services",
        "dictionaries",
        "lookup",
        "audio",
        "shortcuts",
        "advanced",
        "about",
    ] {
        h.cmd(serde_json::json!({ "cmd": "settings", "tab": tab }));
        h.state_until("the tab", |s| s["settings_tab"] == tab);
        std::thread::sleep(Duration::from_millis(300));
        desk.capture(&dir.join(format!("settings-{tab}.png")));
        // the look of the subtitles and its preview, further down (SUB-021)
        if tab == "subtitles" {
            h.cmd(serde_json::json!({ "cmd": "pointer", "x": 700.0, "y": 400.0 }));
            h.cmd(serde_json::json!({ "cmd": "wheel", "y": 2000.0 }));
            std::thread::sleep(Duration::from_millis(500));
            desk.capture(&dir.join("settings-subtitles-look.png"));
        }
    }
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.cmd(serde_json::json!({ "cmd": "online", "action": "open" }));
    h.cmd(serde_json::json!({ "cmd": "online", "action": "search" }));
    h.state_until("the results", |s| {
        s["online_page"]["results"]["files"]
            .as_array()
            .is_some_and(|f| f.len() == 3)
    });
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("online-search.png"));
    h.cmd(serde_json::json!({ "cmd": "online", "action": "close" }));
    // the Library page covers the player: its keys wait under it
    h.cmd(serde_json::json!({ "cmd": "library", "action": "close" }));
    std::thread::sleep(Duration::from_millis(300));
    h.key("KeyL");
    h.state_until("the list", |s| s["sub_list_open"] == true);
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("subtitle-list.png"));
    // a look of one's own: yellow on a box, at the top (SUB-021)
    h.cmd(serde_json::json!({
        "cmd": "settings",
        "tab": "subtitles",
        "save": "[subtitles]\ntext_color = \"#ffe08a\"\nbox_color = \"#000000a0\"\n\
                 outline_width = 0\nposition = \"top\"\nfurigana = true\nfurigana_size = 60\n",
    }));
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.key("KeyL");
    h.state_until("the list closed", |s| s["sub_list_open"] == false);
    std::thread::sleep(Duration::from_millis(500));
    desk.capture(&dir.join("subtitles-look.png"));
    // the setup assistant (INS-001)
    h.cmd(serde_json::json!({ "cmd": "setup", "action": "open" }));
    h.state_until("the assistant", |s| s["setup_open"] == true);
    std::thread::sleep(Duration::from_millis(500));
    desk.capture(&dir.join("setup.png"));
    h.cmd(serde_json::json!({ "cmd": "setup", "action": "close" }));
    h.state_until("no assistant", |s| s["setup_open"] == false);
    // moving them with the mouse (SUB-027)
    h.cmd(serde_json::json!({ "cmd": "move_subtitles" }));
    h.state_until("moving", |s| s["moving_subtitles"] == true);
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("subtitles-move.png"));
    h.key("Escape");
    h.state_until("moved", |s| s["moving_subtitles"] == false);
    // an episode of the imported folder is to continue (LIB-005)
    let episode = root.join("Frieren/Season 1/Frieren - 02.mkv");
    h.cmd(serde_json::json!({ "cmd": "library", "action": "play", "path": episode }));
    h.wait("file-loaded");
    h.wait("first-frame");
    std::thread::sleep(Duration::from_millis(1_500));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "open" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "series" }));
    h.state_until("continue watching", |s| {
        s["library_page"]["continue"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    });
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("library-continue.png"));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "statistics" }));
    h.state_until("the statistics", |s| s["library_page"]["stats"].is_object());
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("statistics.png"));
    // the light theme (SET-003)
    h.cmd(serde_json::json!({
        "cmd": "settings",
        "tab": "general",
        "save": "[general]\ntheme = \"light\"\n",
    }));
    h.state_until("the light theme", |s| s["look"]["dark"] == false);
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("settings-light.png"));
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "open" }));
    h.state_until("the library", |s| s["library_page"]["open"] == true);
    std::thread::sleep(Duration::from_millis(300));
    desk.capture(&dir.join("library-light.png"));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-ANKI-001 (L7): a real Anki with AnkiConnect, on a throwaway profile
// named by NIKOMIRU_ANKI_URL (`cargo xtask test --anki-e2e`)
#[test]
#[ignore = "L7: needs a running Anki with AnkiConnect (NIKOMIRU_ANKI_URL) and the L6 tools"]
fn l7_a_card_in_a_real_anki() {
    let url = std::env::var("NIKOMIRU_ANKI_URL")
        .expect("NIKOMIRU_ANKI_URL: the AnkiConnect of a throwaway Anki profile");
    let client = nikomiru_anki::Client::new(&url, "").unwrap();
    // Create Lapis deck, twice: idempotent
    nikomiru_anki::lapis::create(&client).unwrap();
    assert_eq!(
        nikomiru_anki::lapis::create(&client).map(|m| m.setup),
        Ok(nikomiru_anki::lapis::Setup::AlreadyExists)
    );
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja", "mini-freq", "mini-pitch"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{url}\"\n"
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] != "unknown");
    // add anyway: the profile may hold the card of an earlier run
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "add-anyway" }));
    let id = h.wait("card-created")["note_id"].as_u64().unwrap();
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let note = client.notes_info(&[id]).unwrap().remove(0).unwrap();
    assert_eq!(note.model, "Lapis");
    let field = |name: &str| {
        note.fields
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    assert_eq!(field("Expression"), "食べる");
    assert_eq!(field("Sentence"), "<b>食べました</b>");
    assert!(
        field("MiscInfo").contains("nikomiru://source?v=1"),
        "{}",
        field("MiscInfo")
    );
    // the media are in collection.media
    let names: Vec<String> = [field("SentenceAudio"), field("Picture")]
        .iter()
        .filter_map(|v| {
            let start = v.find("nikomiru_")?;
            let end = v[start..].find([']', '"'])?;
            Some(v[start..start + end].to_string())
        })
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(client.media_exist(&names).unwrap(), [true, true]);
}

// SET-002, T-SEC-008: a config.toml that cannot be read is never written over
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn anki_settings_do_not_overwrite_a_config_file_that_did_not_load() {
    let mut desk = Desktop::start();
    // not TOML (a wrong value alone takes its default, SET-001)
    let broken =
        "[player]\nmpv_options = { ao = \"null\" }\nseek_seconds = \"five\n# the user's comment\n";
    desk.write_config(broken);
    let (mut app, mut h) = desk.launch();
    h.cmd(serde_json::json!({ "cmd": "anki", "action": "save", "config": "deck = \"Mining\"" }));
    h.state_until("not saved", |s| {
        s["anki_page"]["status"]["ok"] == false
            && s["anki_page"]["status"]["text"]
                .as_str()
                .is_some_and(|t| t.contains("config.toml"))
    });
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let text = std::fs::read_to_string(desk.path("config/nikomiru/config.toml")).unwrap();
    assert_eq!(text, broken, "the user's file is untouched");
}

// T-PRV-002
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_logs_never_hold_an_api_key() {
    const SENTINEL: &str = "SENTINEL-4f2a9c";
    let mut desk = Desktop::start();
    // a key in its place and one in the wrong field, which makes the file invalid
    desk.write_config(&format!(
        "[anki]\napi_key = \"{SENTINEL}-key\"\n[player]\nseek_seconds = \"{SENTINEL}-misplaced\"\n"
    ));
    let (mut app, mut h) = desk.launch_with(&["--debug"]);
    let error = h.state()["error"].as_str().unwrap_or_default().to_string();
    assert!(
        error.contains("config.toml"),
        "the invalid settings are reported: {error:?}"
    );
    assert!(!error.contains(SENTINEL), "{error}");
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let logs = desk.log();
    assert!(logs.contains("Nikomiru"), "the logs were written");
    assert!(
        !logs.contains(SENTINEL),
        "a secret reached the logs:\n{logs}"
    );
}

// T-SEC-004
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon, `cargo xtask fixtures` and the release build"]
fn the_release_build_starts_and_quits() {
    // `cargo xtask ci --full` builds it just before; by hand:
    // `cargo build --release -p nikomiru-app`
    let release =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/release/nikomiru");
    assert!(
        release.exists(),
        "{} is missing: cargo build --release -p nikomiru-app",
        release.display()
    );
    let mut desk = Desktop::start();
    let mut app = desk
        .command(&release, &[&fixture("av_basic.mkv")])
        .spawn()
        .unwrap();
    support::until(
        Duration::from_secs(20),
        "the release build loads a file",
        || {
            if let Some(status) = app.try_wait().unwrap() {
                panic!("the release build exited: {status}\n{}", desk.log());
            }
            desk.log().contains("file loaded").then_some(())
        },
    );
    let kill = std::process::Command::new("kill")
        .args(["-TERM", &app.id().to_string()])
        .status()
        .unwrap();
    assert!(kill.success());
    let status = exit_status(&mut app, Duration::from_secs(15));
    assert!(status.success(), "{status}\n{}", desk.log());
}

fn subs(state: &serde_json::Value) -> &serde_json::Value {
    &state["subtitles"]
}

fn visible_text(state: &serde_json::Value) -> Vec<String> {
    subs(state)["visible"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["text"].as_str().map(str::to_string))
        .collect()
}

// T-SUB-009
// T-SUB-012
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn embedded_subtitles_are_drawn_clickable_and_navigable() {
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    let shown = h.wait("cue-shown");
    assert_eq!(shown["index"], 0);
    let s = h.state();
    assert_eq!(visible_text(&s), ["食べました"]);
    // the Japanese SRT track, extracted and drawn by Nikomiru (SUB-007, SUB-008)
    assert!(
        subs(&s)["source"]
            .as_str()
            .unwrap_or("")
            .starts_with("track:"),
        "{s}"
    );
    assert_eq!(subs(&s)["cues"], 3);

    // a click on the second grapheme selects it and pauses (byte offset 3: べ)
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 1 }));
    let s = h.state_until("the pause after the click", |s| s["paused"] == true);
    assert_eq!(subs(&s)["selected"], serde_json::json!([0, 3]));
    // no dictionary: the popup says so; Esc closes it and playback resumes
    let s = h.state_until("the empty popup", |s| s["popups"][0]["empty"] == true);
    assert_eq!(s["popups"][0]["query"], "べました", "{s}");
    h.key("Escape");
    h.state_until("the popup closed and playback resumed", |s| {
        s["popups"].as_array().is_some_and(Vec::is_empty) && s["paused"] == false
    });

    // Ctrl+→ goes 180 ms before the next cue; paused, so that the position
    // stays there long enough to be read
    h.key("Space");
    h.state_until("paused", |s| s["paused"] == true);
    h.cmd(serde_json::json!({ "cmd": "key", "code": "ArrowRight", "mods": ["Ctrl"] }));
    let s = h.state_until("the jump to the next cue", |s| {
        (time_pos(s) - 4.82).abs() < 0.05
    });
    assert!(visible_text(&s).is_empty(), "{s}");
    // F enters fullscreen, Esc leaves it (M1 checklist, item 10)
    h.key("KeyF");
    h.state_until("fullscreen", |s| s["fullscreen"] == true);
    h.key("Escape");
    h.state_until("windowed again", |s| s["fullscreen"] == false);
    // V turns the subtitles off and on again, keeping the track
    h.key("KeyV");
    h.state_until("subtitles off", |s| subs(s)["disabled"] == true);
    h.key("KeyV");
    let s = h.state_until("subtitles on", |s| subs(s)["disabled"] == false);
    assert!(
        subs(&s)["source"]
            .as_str()
            .unwrap_or("")
            .starts_with("track:"),
        "{s}"
    );
    // X moves the subtitles 100 ms later
    h.key("KeyX");
    let s = h.state_until("the offset", |s| subs(s)["delay_ms"] == 100);
    assert!(s["toast"].as_str().unwrap_or("").contains("+100"), "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-029: a Japanese VobSub track, a DVD's, chosen by itself and read
// as text with the palette of its `.idx` header
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_dvd_track_is_read_as_text() {
    use nikomiru_subs::pgs::testing::block;
    use nikomiru_subs::vobsub::testing::{PALETTE, idx, program_stream, spu};
    let dir = tempfile::tempdir().unwrap();
    let (sub, starts) = program_stream(
        &[
            (1000, spu(100, 380, &block(300, 40), 1500)),
            (4000, spu(100, 380, &block(200, 40), 1500)),
        ],
        2000,
    );
    std::fs::write(dir.path().join("in.sub"), &sub).unwrap();
    std::fs::write(
        dir.path().join("in.idx"),
        idx(&PALETTE, &[1000, 4000], &starts),
    )
    .unwrap();
    let video = dir.path().join("DVD.mkv");
    let muxed = std::process::Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-copyts", "-i"])
        .arg(fixture("av_basic.mkv"))
        .arg("-i")
        .arg(dir.path().join("in.idx"))
        .args(["-map", "0:v", "-map", "0:a", "-map", "1:0", "-c", "copy"])
        .args(["-metadata:s:s:0", "language=jpn"])
        .arg(&video)
        .status()
        .unwrap();
    assert!(muxed.success());
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&video.to_string_lossy());
    h.wait("file-loaded");
    let s = h.state_until("the track read", |s| subs(s)["cues"] == 2);
    assert!(
        subs(&s)["source"]
            .as_str()
            .unwrap_or("")
            .starts_with("read:"),
        "{s}"
    );
    let menu = subs(&s)["menu"].as_array().cloned().unwrap_or_default();
    let kinds: Vec<&str> = menu.iter().filter_map(|m| m["kind"].as_str()).collect();
    assert_eq!(kinds, ["bitmap", "read"], "{s}");
    let s = h.state_until("its first line", |s| !visible_text(s).is_empty());
    // the tests' model reads every line as this
    assert_eq!(visible_text(&s), ["明日も食べました"]);
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 3 }));
    let s = h.state_until("the popup", |s| s["popups"][0]["empty"] == true);
    assert_eq!(s["popups"][0]["query"], "食べました", "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-028: a Japanese PGS track chosen by itself and read as text; the
// words of its lines are clicked as those of a text track
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_graphic_track_is_read_as_text() {
    use nikomiru_subs::pgs::testing;
    let dir = tempfile::tempdir().unwrap();
    let mut sup = Vec::new();
    testing::display_set(&mut sup, 1000, &[(100, 900, testing::block(300, 40))], 255);
    testing::display_set(&mut sup, 2500, &[], 255);
    testing::display_set(&mut sup, 4000, &[(100, 900, testing::block(200, 40))], 255);
    testing::display_set(&mut sup, 5500, &[], 255);
    let sup_path = dir.path().join("in.sup");
    std::fs::write(&sup_path, &sup).unwrap();
    let video = dir.path().join("Blu-ray.mkv");
    // `-copyts`: ffmpeg would start the stream at 0
    let muxed = std::process::Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-copyts", "-i"])
        .arg(fixture("av_basic.mkv"))
        .arg("-i")
        .arg(&sup_path)
        .args(["-map", "0:v", "-map", "0:a", "-map", "1:0", "-c", "copy"])
        .args(["-metadata:s:s:0", "language=jpn"])
        .arg(&video)
        .status()
        .unwrap();
    assert!(muxed.success());
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&video.to_string_lossy());
    h.wait("file-loaded");
    let s = h.state_until("the track read", |s| subs(s)["cues"] == 2);
    assert!(
        subs(&s)["source"]
            .as_str()
            .unwrap_or("")
            .starts_with("read:"),
        "{s}"
    );
    let menu = subs(&s)["menu"].as_array().cloned().unwrap_or_default();
    let kinds: Vec<&str> = menu.iter().filter_map(|m| m["kind"].as_str()).collect();
    assert_eq!(kinds, ["bitmap", "read"], "{s}");
    let s = h.state_until("its first line", |s| !visible_text(s).is_empty());
    // the tests' model reads every line as this
    assert_eq!(visible_text(&s), ["明日も食べました"]);
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 3 }));
    let s = h.state_until("the popup", |s| s["popups"][0]["empty"] == true);
    assert_eq!(s["popups"][0]["query"], "食べました", "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-006
// T-SUB-008
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_subtitle_file_next_to_the_video_wins_over_embedded_tracks() {
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("Ep01.mkv");
    std::fs::copy(fixture("av_basic.mkv"), &video).unwrap();
    std::fs::write(
        dir.path().join("Ep01.ja.srt"),
        "1\n00:00:01,000 --> 00:00:03,000\n<i>外部</i>の字幕ファイル\n",
    )
    .unwrap();
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&video.to_string_lossy());
    h.wait("file-loaded");
    h.wait("cue-shown");
    let s = h.state();
    assert_eq!(visible_text(&s), ["外部の字幕ファイル"]);
    assert!(
        subs(&s)["source"]
            .as_str()
            .unwrap_or("")
            .ends_with("Ep01.ja.srt"),
        "{s}"
    );
    assert_eq!(subs(&s)["encoding"], "UTF-8");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-006: names that differ from the video's
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn subtitles_of_the_same_episode_open_with_the_video() {
    let srt = |text: &str| format!("1\n00:00:01,000 --> 00:00:03,000\n{text}\n");
    let menu = |s: &serde_json::Value| -> Vec<String> {
        subs(s)["menu"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["kind"] == "file")
            .map(|m| m["name"].as_str().unwrap_or("").to_string())
            .collect()
    };
    // a release: the episode in a different name, another episode beside it
    let release = tempfile::tempdir().unwrap();
    let video = release.path().join("[Group] Show - 02 [1080p].mkv");
    std::fs::copy(fixture("av_basic.mkv"), &video).unwrap();
    std::fs::write(release.path().join("[Group] Show - 03 [1080p].mkv"), b"").unwrap();
    std::fs::write(release.path().join("Show 02.ja.srt"), srt("二話の字幕")).unwrap();
    std::fs::write(release.path().join("Show 03.ja.srt"), srt("三話の字幕")).unwrap();
    std::fs::create_dir(release.path().join("Subs")).unwrap();
    std::fs::write(
        release.path().join("Subs/Show_E02.en.srt"),
        srt("Episode two"),
    )
    .unwrap();
    // a film: its subtitles in a folder of its own
    let film = tempfile::tempdir().unwrap();
    let movie = film.path().join("Movie (2016).mkv");
    std::fs::copy(fixture("av_basic.mkv"), &movie).unwrap();
    std::fs::create_dir_all(film.path().join("Subs/Movie (2016)")).unwrap();
    std::fs::write(
        film.path().join("Subs/Movie (2016)/Japanese.srt"),
        srt("映画の字幕"),
    )
    .unwrap();
    std::fs::write(
        film.path().join("Subs/Movie (2016)/English.srt"),
        srt("The film"),
    )
    .unwrap();

    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&video.to_string_lossy());
    h.wait("file-loaded");
    h.wait("cue-shown");
    let s = h.state();
    assert_eq!(visible_text(&s), ["二話の字幕"], "{s}");
    assert_eq!(menu(&s), ["Show 02.ja.srt", "Show_E02.en.srt"], "{s}");

    h.open(&movie.to_string_lossy());
    h.wait("file-loaded");
    h.wait("cue-shown");
    let s = h.state();
    assert_eq!(visible_text(&s), ["映画の字幕"], "{s}");
    assert_eq!(menu(&s).len(), 2, "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-LIB-002, T-LIB-005: a folder imported from the Library page
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_folder_is_imported_and_played_from_the_library() {
    let mut desk = Desktop::start();
    let root = desk.path("videos");
    for name in [
        "Show/Season 1/Show - 01.mkv",
        "Show/Season 1/Show - 02.mkv",
        "Film.mkv",
    ] {
        let link = root.join(name);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(fixture("av_basic.mkv"), &link).unwrap();
    }
    let (mut app, mut h) = desk.launch();
    // no file given: the Library page, empty
    let s = h.state_until("the page", |s| s["library_page"]["series"].is_array());
    assert_eq!(s["library_page"]["open"], true);
    assert_eq!(s["library_page"]["series"], serde_json::json!([]));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "import", "path": root }));
    let s = h.state_until("the series", |s| {
        s["library_page"]["series"]
            .as_array()
            .is_some_and(|a| a.len() == 2)
    });
    let series = s["library_page"]["series"].as_array().unwrap().clone();
    let titles: Vec<&str> = series
        .iter()
        .map(|x| x["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Film", "Show"], "{s}");
    let show = series[1]["id"].as_u64().unwrap();
    assert_eq!(series[1]["episodes"], 2);
    // the covers, made with ffmpeg and kept
    h.state_until("the covers", |s| {
        s["library_page"]["covers"]
            .as_array()
            .is_some_and(|a| a.len() == 2)
    });
    let covers = std::fs::read_dir(desk.path("cache/nikomiru/covers"))
        .unwrap()
        .count();
    assert_eq!(covers, 2);
    h.cmd(serde_json::json!({ "cmd": "library", "action": "series", "id": show }));
    let s = h.state_until("the episodes", |s| {
        s["library_page"]["open_series"]["episodes"].is_array()
    });
    let episodes = s["library_page"]["open_series"]["episodes"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(
        (
            episodes[0]["season"].as_u64(),
            episodes[0]["episode"].as_u64()
        ),
        (Some(1), Some(1))
    );
    let first = episodes[0]["path"].as_str().unwrap().to_string();
    // played from the page: it closes, the video shows
    h.cmd(serde_json::json!({ "cmd": "library", "action": "play", "path": first }));
    h.wait("file-loaded");
    h.state_until("the page closed", |s| s["library_page"]["open"] == false);
    h.wait("first-frame");
    std::thread::sleep(Duration::from_millis(1_500));
    // Esc over the video: back to the library, where it is to continue
    h.key("Escape");
    let s = h.state_until("continue watching", |s| {
        s["library_page"]["continue"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    });
    assert_eq!(s["library_page"]["continue"][0], "video/Show - 01", "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-LIB-009, T-LIB-007, T-LIB-010: the next episode after a countdown Esc
// cancels, with the series' choices
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_next_episode_starts_after_a_countdown() {
    let mut desk = Desktop::start();
    let root = desk.path("videos");
    std::fs::create_dir_all(&root).unwrap();
    for name in ["Show - 01.mkv", "Show - 02.mkv"] {
        std::os::unix::fs::symlink(fixture("av_basic.mkv"), root.join(name)).unwrap();
    }
    let (mut app, mut h) = desk.launch();
    h.cmd(serde_json::json!({ "cmd": "library", "action": "import", "path": root }));
    h.state_until("the series", |s| {
        s["library_page"]["series"]
            .as_array()
            .is_some_and(|a| a.len() == 1)
    });
    h.cmd(serde_json::json!({
        "cmd": "library", "action": "play", "path": root.join("Show - 01.mkv")
    }));
    h.wait("file-loaded");
    h.wait("first-frame");
    // LIB-010: an offset set on episode 1 is the series'
    h.key("KeyX");
    let delay =
        h.state_until("the offset", |s| subs(s)["delay_ms"] != 0)["subtitles"]["delay_ms"].clone();
    // to the end: a countdown, Esc stops it
    for _ in 0..4 {
        h.key("ArrowRight");
    }
    h.wait("next-up");
    let s = h.state();
    assert_eq!(s["next_up"]["title"], "Show - 02", "{s}");
    h.key("Escape");
    h.state_until("cancelled", |s| s["next_up"].is_null());
    std::thread::sleep(Duration::from_secs(6));
    assert_eq!(h.state()["title"], "Show - 01.mkv");
    // back a little and played (the end paused it), to the end again: this
    // time it goes on
    h.key("ArrowLeft");
    h.key("Space");
    h.wait("next-up");
    let loaded = h.wait("file-loaded");
    assert!(loaded.is_object());
    // from its beginning (LIB-007), playing, with the series' offset (LIB-010)
    let s = h.state_until("episode 2 playing", |s| {
        s["title"] == "Show - 02.mkv" && s["paused"] == false && time_pos(s) < 2.0
    });
    assert_eq!(subs(&s)["delay_ms"], delay, "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-AUD-002, T-AUD-004, T-AUD-006: the word of the popup, played by itself
// and from its menu, from a source of the user's
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_word_is_played_from_the_popup() {
    let fake = nikomiru_online::fake::FakeOnline::start().unwrap();
    let mut desk = Desktop::start();
    // half a second of a tone, as a word's audio
    let wav = desk.path("word.wav");
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=d=0.5",
        ])
        .args(["-ar", "8000", "-ac", "1"])
        .arg(&wav)
        .status()
        .unwrap();
    assert!(status.success());
    fake.data()
        .words
        .insert("食べる".into(), std::fs::read(&wav).unwrap());
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[[word_audio.sources]]\nname = \"Fake\"\n\
         url = \"{}/words/list?term={{term}}&reading={{reading}}\"\n",
        fake.proxy_url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    // by itself, when the popup opens (AUD-006)
    let played = h.wait("word-audio");
    assert_eq!(played["found"], true, "{played}");
    let asked: Vec<String> = fake.requests().into_iter().map(|r| r.target).collect();
    assert!(
        asked.iter().any(|t| t.contains(
            "/words/list?term=%E9%A3%9F%E3%81%B9%E3%82%8B&reading=%E3%81%9F%E3%81%B9%E3%82%8B"
        )),
        "{asked:?}"
    );
    assert!(
        asked.iter().any(|t| t.contains("/words/file/")),
        "{asked:?}"
    );
    // the menu: every source, then one of them played, from the cache
    h.cmd(serde_json::json!({ "cmd": "word_audio", "action": "menu", "level": 0, "entry": 0 }));
    let s = h.state_until("the menu", |s| s["popups"][0]["audio"]["items"].is_array());
    let items = s["popups"][0]["audio"]["items"].as_array().unwrap().clone();
    assert_eq!(items.len(), 1, "{s}");
    assert_eq!(items[0]["label"], "Fake: fake");
    let files_before = fake
        .requests()
        .iter()
        .filter(|r| r.target.contains("/words/file/"))
        .count();
    h.cmd(serde_json::json!({ "cmd": "word_audio", "action": "url", "url": items[0]["url"] }));
    assert_eq!(h.wait("word-audio")["found"], true);
    let files_after = fake
        .requests()
        .iter()
        .filter(|r| r.target.contains("/words/file/"))
        .count();
    assert_eq!(files_before, files_after, "played from the cache (AUD-008)");
    // the video stays paused for the lookup
    assert_eq!(h.state()["paused"], true);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-AUD-003: the word from a database of the Local Audio Server
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_word_is_played_from_a_local_database() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[[word_audio.sources]]\nname = \"Local\"\n\
         url = \"{}\"\npriority = [\"jpod\", \"nhk16\"]\n",
        fixture("audio/android.db")
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    assert_eq!(h.wait("word-audio")["found"], true);
    h.cmd(serde_json::json!({ "cmd": "word_audio", "action": "menu", "level": 0, "entry": 0 }));
    let s = h.state_until("the menu", |s| s["popups"][0]["audio"]["items"].is_array());
    let labels: Vec<String> = s["popups"][0]["audio"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["label"].as_str().unwrap().to_string())
        .collect();
    // the sub-sources of the settings first, then the others
    assert_eq!(
        labels,
        [
            "Local: jpod",
            "Local: nhk16",
            "Local: forvo",
            "Local: forvo"
        ],
        "{s}"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-STA-001, T-STA-002, T-STA-004, T-STA-005: what is watched is in the
// statistics, counted once
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn watching_fills_the_statistics() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    // T-STA-006
    desk.write_config("[statistics]\ngoal_characters = 10\n");
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("first-frame");
    assert_eq!(h.state()["study_goal"], serde_json::json!([0, 10]));
    // the first cue, 2–5 s, played whole, then a word looked up
    h.state_until("past the first cue", |s| time_pos(s) >= 5.5);
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.key("Escape");
    // Esc over the video: the library, its statistics with this session
    h.key("Escape");
    let s = h.state_until("the session", |s| {
        s["library_page"]["stats"]["sessions"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    });
    let session = &s["library_page"]["stats"]["sessions"][0];
    assert_eq!(session["name"], "av_basic", "{s}");
    let ms = session["ms"].as_i64().unwrap();
    assert!((4_000..=9_000).contains(&ms), "{session}");
    // 食べました, 5 characters; with 日本語を勉強しています, 11 more, if the
    // click came 1.5 s into the second cue
    let chars = session["chars"].as_i64().unwrap();
    assert!(chars == 5 || chars == 16, "{session}");
    assert_eq!(session["lookups"], 1, "{session}");
    // T-KNW-063: the word, with where it was looked up, and forgotten
    let word = &s["library_page"]["stats"]["lookups"][0];
    assert_eq!(word["expression"], "食べる", "{s}");
    assert_eq!((&word["count"], &word["recent"]), (&1.into(), &1.into()));
    assert_eq!(word["name"], "av_basic", "{word}");
    if let Some(dir) = std::env::var_os("NIKOMIRU_SCREENSHOTS") {
        h.cmd(serde_json::json!({ "cmd": "library", "action": "statistics" }));
        std::thread::sleep(Duration::from_millis(600));
        desk.capture(&std::path::Path::new(&dir).join("statistics-goal.png"));
    }
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PERF-07
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn perf_cues_appear_within_50_ms_of_their_start() {
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    for start in [2.0, 5.0, 8.0] {
        let shown = h.wait("cue-shown");
        let at = shown["time_pos"].as_f64().unwrap();
        assert!(
            (0.0..=0.050).contains(&(at - start)),
            "cue at {start} shown at {at}"
        );
    }
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-POP-001, T-POP-002, T-POP-004 with real dictionaries
// T-PERF-06
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_click_on_a_subtitle_word_opens_the_dictionary_popup() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja", "mini-freq", "mini-pitch"]);
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    // 食べました: the lookup finds 食べる, the popup is drawn, the video pauses
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    let rendered = match h.try_cmd(
        serde_json::json!({ "cmd": "wait", "event": "popup-rendered", "timeout_ms": 20000 }),
    ) {
        Ok(v) => v,
        Err(e) => panic!("{e}\nstate: {}\nlog:\n{}", h.state(), desk.log()),
    };
    assert_eq!(rendered["query"], "食べました");
    assert_eq!(rendered["headwords"][0], "食べる", "{rendered}");
    let s = h.state_until("paused for the lookup", |s| s["paused"] == true);
    assert_eq!(s["paused_for_lookup"], true);
    // the matched text is highlighted: the whole 食べました (15 bytes)
    assert_eq!(subs(&s)["highlight"], serde_json::json!([0, 0, 15]), "{s}");
    // Esc closes it and playback resumes (POP-004)
    h.key("Escape");
    h.state_until("resumed", |s| {
        s["popups"].as_array().is_some_and(Vec::is_empty) && s["paused"] == false
    });

    // T-PERF-06: from the click to the drawn popup, p95 ≤ 100 ms
    let mut times = Vec::new();
    for i in 0..30 {
        let started = std::time::Instant::now();
        h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": i % 3 }));
        h.wait("popup-rendered");
        times.push(started.elapsed());
    }
    times.sort();
    let p95 = times[times.len() * 95 / 100];
    eprintln!(
        "T-PERF-06 click → popup: median {:?}, p95 {p95:?}",
        times[times.len() / 2]
    );
    if support::machine_is_free() {
        assert!(p95 <= Duration::from_millis(100), "p95 {p95:?}");
    } else {
        eprintln!("T-PERF-06: not judged, the machine is busy");
    }
    // nothing went wrong in the interface while drawing them
    let log = desk.log();
    let bad: Vec<&str> = log
        .lines()
        .filter(|l| (l.contains("WARN") || l.contains("ERROR")) && l.contains("nikomiru_ui"))
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SEC-001, T-SEC-006, T-PRV-001
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_hostile_dictionary_entry_shows_only_what_the_allowlist_lets_through() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    // a spy proxy: anything that fetched an address of the entry through the
    // usual proxy variables would connect here
    let spy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    spy.set_nonblocking(true).unwrap();
    let proxy = format!("http://{}", spy.local_addr().unwrap());
    for var in [
        "http_proxy",
        "https_proxy",
        "all_proxy",
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
    ] {
        desk.set_env(var, &proxy);
    }
    let (mut app, mut h) = desk.launch();
    // 危険: a <script>, an onclick, a remote image and a javascript: link
    h.cmd(serde_json::json!({ "cmd": "lookup", "text": "危険" }));
    let rendered = h.wait("popup-rendered");
    assert_eq!(
        rendered["headwords"],
        serde_json::json!(["危険"]),
        "{rendered}"
    );
    let content = h.cmd(serde_json::json!({ "cmd": "popup_content", "level": 0 }));
    let section = &content["entries"][0]["sections"][0];
    assert_eq!(section["dictionary"], "Nikomiru mini-ja", "{content}");
    assert_eq!(
        section["glossaries"][0]["blocks"],
        serde_json::json!([{ "k": "flow", "runs": [
            { "k": "text", "t": "danger", "s": { "color": "#ff0000" } },
            { "k": "link", "t": "click", "target": { "kind": "lookup", "to": "click" }, "s": {} }
        ] }]),
        "only the span's text and colour and the link's text survive"
    );
    let text = content.to_string();
    for bad in [
        "alert",
        "steal",
        "evil.example",
        "javascript",
        "script",
        "url(",
    ] {
        assert!(!text.contains(bad), "{bad} in {text}");
    }
    // nothing reached for the network
    let accepted = spy.accept();
    assert!(
        accepted
            .as_ref()
            .is_err_and(|e| e.kind() == std::io::ErrorKind::WouldBlock),
        "the spy proxy was reached: {accepted:?}"
    );
    let sockets = support::internet_sockets(app.id());
    assert!(sockets.is_empty(), "{sockets:#?}");
    assert!(
        !support::internet_sockets(std::process::id()).is_empty(),
        "the check sees the spy's own socket"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PRV-001: under strace, a session that opens a video, looks a word up,
// browses the library and the settings reaches for no address but
// AnkiConnect's on loopback: no DNS, no internet
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon, strace and `cargo xtask fixtures`"]
fn nothing_reaches_for_the_network_under_strace() {
    if std::process::Command::new("strace")
        .arg("-V")
        .output()
        .is_err()
    {
        eprintln!("skipped: strace is not installed");
        return;
    }
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let trace = desk.path("strace.txt");
    let trace_arg = trace.to_string_lossy().into_owned();
    desk.run_under(&[
        "strace",
        "-f",
        "-qq",
        "-e",
        "trace=connect,sendto,sendmsg",
        "-o",
        &trace_arg,
    ]);
    let (mut app, mut h) = desk.launch();
    h.state_until("the library", |s| s["library_page"]["open"] == true);
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.key("Escape");
    for tab in ["general", "services", "dictionaries", "anki"] {
        h.cmd(serde_json::json!({ "cmd": "settings", "tab": tab }));
        std::thread::sleep(Duration::from_millis(300));
    }
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "open" }));
    h.state_until("the library again", |s| s["library_page"]["open"] == true);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(30)).success());
    let text = std::fs::read_to_string(&trace).unwrap();
    let reached = network_calls(&text);
    assert!(reached.is_empty(), "{reached:#?}");
    assert!(
        text.contains("AF_UNIX"),
        "the trace saw the app's own sockets (D-Bus, the harness)"
    );
}

/// The calls of an strace log that reach an internet address other than
/// AnkiConnect's default one on loopback (PRV-001).
fn network_calls(trace: &str) -> Vec<&str> {
    trace
        .lines()
        .filter(|l| l.contains("AF_INET"))
        .filter(|l| {
            let loopback = l.contains("inet_addr(\"127.0.0.1\")") || l.contains("\"::1\"");
            !(loopback && l.contains("htons(8765)"))
        })
        .collect()
}

#[test]
fn the_strace_filter_lets_only_anki_connect_through() {
    let trace = "\
        12 connect(5, {sa_family=AF_UNIX, sun_path=\"/run/bus\"}, 110) = 0\n\
        12 connect(7, {sa_family=AF_INET, sin_port=htons(8765), sin_addr=inet_addr(\"127.0.0.1\")}, 16) = -1 ECONNREFUSED\n\
        13 connect(8, {sa_family=AF_INET, sin_port=htons(53), sin_addr=inet_addr(\"127.0.0.53\")}, 16) = 0\n\
        13 sendto(8, \"x\", 1, 0, {sa_family=AF_INET6, sin6_port=htons(443), inet_pton(AF_INET6, \"2a00::1\", &sin6_addr)}, 28) = 1\n";
    let reached = network_calls(trace);
    assert_eq!(reached.len(), 2, "{reached:#?}");
    assert!(reached[0].contains("htons(53)") && reached[1].contains("htons(443)"));
}

// T-DIC-001, T-DIC-032 from the page
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_dropped_dictionary_is_imported_and_used() {
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    // a zip dropped on the window goes to the dictionaries page
    h.drop_files(&[&fixture("dicts/mini-ja.zip")]);
    h.wait("dictionary-imported");
    let s = h.state();
    let rows = &s["dictionaries"]["rows"];
    assert_eq!(rows[0]["name"], "Nikomiru mini-ja", "{s}");
    assert_eq!(rows[0]["terms"], 76);
    assert_eq!(s["dictionaries"]["import"]["state"], "idle");
    // the same zip again: refused, nothing changes
    h.drop_files(&[&fixture("dicts/mini-ja.zip")]);
    let s = h.state_until("the refusal", |s| {
        s["toast"]
            .as_str()
            .unwrap_or("")
            .contains("Nikomiru mini-ja")
    });
    assert_eq!(s["dictionaries"]["rows"].as_array().map(Vec::len), Some(1));
    // Esc closes the page (it covers the popups); the popup uses the dictionary
    h.key("Escape");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    let rendered = h.wait("popup-rendered");
    assert_eq!(rendered["headwords"][0], "食べる", "{rendered}");
    h.key("Escape");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());

    // T-REL-001: the exit closed the library (the lookup worker holds it
    // too): the next start needs no repair and still has the dictionary
    let (mut app, mut h) = desk.launch();
    let s = h.state();
    assert!(
        !desk.data_file("library.redb.bak-repair").exists(),
        "the library was left open at exit"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    assert_eq!(
        s["dictionaries"]["rows"].as_array().map(Vec::len),
        Some(0),
        "the page is read when it opens"
    );
}

/// The style of the first text run of `content` that reads `text`.
fn style_of<'a>(content: &'a serde_json::Value, text: &str) -> Option<&'a serde_json::Value> {
    match content {
        serde_json::Value::Object(o) if o.get("t").and_then(|t| t.as_str()) == Some(text) => {
            o.get("s")
        }
        serde_json::Value::Object(o) => o.values().find_map(|v| style_of(v, text)),
        serde_json::Value::Array(a) => a.iter().find_map(|v| style_of(v, text)),
        _ => None,
    }
}

// T-DIC-035 with a real lookup
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_users_css_saved_on_the_page_styles_the_popup() {
    // 表 in mini-ja has a note, grey in the dictionary's styles.css
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("Ep01.mkv");
    std::fs::copy(fixture("av_basic.mkv"), &video).unwrap();
    std::fs::write(
        dir.path().join("Ep01.ja.srt"),
        "1\n00:00:00,500 --> 00:00:09,500\n表\n",
    )
    .unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    // paused on the cue, so that it stays
    let open = |desk: &mut Desktop| {
        let (app, mut h) = desk.launch();
        h.open(&video.to_string_lossy());
        h.wait("file-loaded");
        h.state_until("the cue", |s| visible_text(s) == ["表"]);
        h.key("Space");
        h.state_until("paused", |s| s["paused"] == true);
        (app, h)
    };
    let (mut app, mut h) = open(&mut desk);
    let note = |h: &mut support::Harness| {
        h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
        h.wait("popup-rendered");
        let content = h.cmd(serde_json::json!({ "cmd": "popup_content", "level": 0 }));
        let style = style_of(&content, "a table").cloned();
        h.key("Escape");
        h.state_until("the popup closed", |s| {
            s["popups"].as_array().is_some_and(Vec::is_empty)
        });
        style.unwrap_or_else(|| panic!("no note in {content}"))
    };
    let style = note(&mut h);
    assert_eq!(style["color"], "#808080", "{style}");
    assert_eq!(style["italic"], true, "{style}");

    // the page, opened by a drop of the installed zip (refused as the same
    // revision); then its editor's Save
    h.drop_files(&[&fixture("dicts/mini-ja.zip")]);
    let s = h.state_until("the page's list", |s| {
        s["dictionaries"]["rows"]
            .as_array()
            .is_some_and(|r| !r.is_empty())
    });
    let id = s["dictionaries"]["rows"][0]["id"].clone();
    let css = r#"span[data-sc-class="note"] { color: #ff0000; position: fixed }"#;
    h.cmd(serde_json::json!({ "cmd": "dict_css", "id": id, "css": css }));
    let s = h.state();
    assert_eq!(s["dictionaries"]["rows"][0]["userCss"], css, "{s}");
    assert!(
        s["toast"]
            .as_str()
            .unwrap_or("")
            .contains("Nikomiru mini-ja"),
        "{s}"
    );
    // Esc closes the page, which covers the popups
    h.key("Escape");

    // the user's rule comes after the dictionary's and wins; the rest of the
    // style stays, and what the subset refuses does nothing
    let style = note(&mut h);
    assert_eq!(style["color"], "#ff0000", "{style}");
    assert_eq!(style["italic"], true, "{style}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());

    // kept for the next start
    let (mut app, mut h) = open(&mut desk);
    assert_eq!(note(&mut h)["color"], "#ff0000");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-POP-014, T-POP-015
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_popup_keyboard_replay_and_go_to_sentence() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    let cue_start = time_pos(&h.state());
    // 食べました: 食べる, 食べ物?, 食… several entries
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    let s = h.state();
    let entries = s["popups"][0]["entries"].as_u64().unwrap_or(0);
    assert!(entries >= 2, "{s}");
    h.key("Tab");
    h.state_until("the second entry", |s| s["popups"][0]["entry"] == 1);
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Tab", "mods": ["Shift"] }));
    h.state_until("back to the first", |s| s["popups"][0]["entry"] == 0);

    // R with the popup open: the cue again, pausing at its end (SUB-013)
    h.key("KeyR");
    let s = h.state_until("replaying", |s| s["paused"] == false);
    assert_eq!(
        s["popups"].as_array().map(Vec::len),
        Some(1),
        "the popup stays"
    );
    // the cue is 2.0–2.5 s: mpv stops on its last frame
    let s = h.state_until("paused at the end of the cue", |s| {
        s["paused"] == true && time_pos(s) >= cue_start + 0.3
    });
    assert!(time_pos(&s) <= 2.5, "stopped at the end of the cue: {s}");
    // closing resumes and the stop is gone: playback goes past the cue
    h.key("Escape");
    h.state_until("past the end of the cue", |s| {
        s["popups"].as_array().is_some_and(Vec::is_empty) && time_pos(s) > 5.2
    });
    // "go to the sentence": the popups close and playback is back at the cue
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 1, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.cmd(serde_json::json!({ "cmd": "popup_button", "button": "goto" }));
    h.state_until("back at the second cue, playing", |s| {
        s["popups"].as_array().is_some_and(Vec::is_empty)
            && s["paused"] == false
            && (4.9..5.6).contains(&time_pos(s))
    });
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-LIB-001, T-DIC-001 on Wayland, where winit takes no drops: the app's own
// data device, with a drag from another client as a file manager makes it
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn files_dragged_from_another_client_open_and_import() {
    let mut desk = Desktop::start();
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    let mut source = drag::DragSource::connect(&desk.wayland_socket());
    // a video: it opens, and is copied (the source offers a move too)
    let video = fixture("-weird: name & spaces ü 日本.mkv");
    let outcome = source.drag(&[&video], (640.0, 400.0));
    assert_eq!(
        outcome.accepted.as_deref(),
        Some("text/uri-list"),
        "{outcome:?}"
    );
    assert!(
        outcome.sent && outcome.finished && !outcome.cancelled,
        "{outcome:?}"
    );
    h.wait("file-loaded");
    let s = h.state();
    assert!(s["title"].as_str().unwrap_or("").contains("weird"), "{s}");
    assert!(std::path::Path::new(&video).exists(), "copied, not moved");
    // a dictionary: imported from the page
    let outcome = source.drag(&[&fixture("dicts/mini-ja.zip")], (640.0, 400.0));
    assert!(outcome.finished, "{outcome:?}");
    h.wait("dictionary-imported");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-REL-001, T-DIC-010: quitting during an import cancels it; the library is
// closed, nothing is registered and nothing is left to repair or clean up
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn quitting_during_an_import_leaves_nothing_behind() {
    let mut desk = Desktop::start();
    let zip = desk.large_dictionary(300_000);
    let (mut app, mut h) = desk.launch();
    h.drop_files(&[&zip]);
    h.state_until("the import running", |s| {
        s["dictionaries"]["import"]["state"] == "running"
            && s["dictionaries"]["import"]["done"].as_u64().unwrap_or(0) > 0
    });
    let quitting = std::time::Instant::now();
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let took = quitting.elapsed();
    eprintln!("quit during the import: {took:?}");
    assert!(took < Duration::from_secs(5), "the exit waited {took:?}");
    assert!(
        !desk.data_file("library.redb.bak-repair").exists(),
        "the library was left open"
    );
    // the next start: still nothing to repair, nothing registered, no
    // staging folder left
    let (mut app, mut h) = desk.launch();
    h.state();
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    assert!(!desk.data_file("library.redb.bak-repair").exists());
    assert!(
        desk.registered_dictionaries().is_empty(),
        "{:?}",
        desk.registered_dictionaries()
    );
    let left: Vec<_> = std::fs::read_dir(desk.data_file("dicts"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.file_name()).collect())
        .unwrap_or_default();
    assert!(left.is_empty(), "{left:?}");
}

/// A Japanese subtitle file the fake online service gives.
const ONLINE_SRT: &str =
    "1\n00:00:00,500 --> 00:00:04,000\n食べました\n\n2\n00:00:05,000 --> 00:00:08,000\n猫です\n";

fn online_fake() -> nikomiru_online::fake::FakeOnline {
    let fake = nikomiru_online::fake::FakeOnline::start().unwrap();
    {
        let mut d = fake.data();
        d.entries = vec![(1, "av long".into(), true)];
        d.files.insert(
            1,
            vec![("av long.ja.srt".into(), ONLINE_SRT.as_bytes().to_vec())],
        );
    }
    fake
}

/// The files kept under `subtitles/<hash>/` of the data folder.
fn kept_subtitles(desk: &Desktop) -> Vec<std::path::PathBuf> {
    let root = desk.data_file("subtitles");
    let mut out = Vec::new();
    for dir in std::fs::read_dir(&root).into_iter().flatten().flatten() {
        for f in std::fs::read_dir(dir.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            out.push(f.path());
        }
    }
    out
}

// T-MET-007, T-MET-008
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn subtitles_come_online_for_a_video_without_them() {
    let fake = online_fake();
    let mut desk = Desktop::start();
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[online]\nauto_subtitles = true\njimaku_api_key = \"jimaku-key\"\njimaku_url = \"{}\"\n",
        fake.jimaku_url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_long.mkv"));
    h.wait("file-loaded");
    let s = h.state_until("the online subtitles", |s| s["subtitles"]["cues"] == 2);
    let source = s["subtitles"]["source"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(source.contains("/subtitles/"), "{s}");
    let kept = kept_subtitles(&desk);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0].file_name().unwrap(), "av_long.ja.srt");
    assert!(
        fake.requests()
            .iter()
            .all(|r| r.header("authorization") == Some("jimaku-key"))
    );
    // the next opening finds them without the network
    fake.clear_requests();
    h.open(&fixture("av_long.mkv"));
    h.wait("file-loaded");
    h.state_until("the kept subtitles", |s| s["subtitles"]["cues"] == 2);
    assert!(fake.requests().is_empty(), "{:?}", fake.requests());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-MET-009, PRV-001
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn subtitles_are_searched_and_used_on_the_online_page() {
    let fake = online_fake();
    let mut desk = Desktop::start();
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[online]\njimaku_api_key = \"jimaku-key\"\njimaku_url = \"{}\"\n",
        fake.jimaku_url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_long.mkv"));
    h.wait("file-loaded");
    h.wait("first-frame");
    // automatic subtitles are off: nothing was asked
    assert!(fake.requests().is_empty(), "{:?}", fake.requests());
    h.cmd(serde_json::json!({ "cmd": "online", "action": "open" }));
    let s = h.state_until("the page", |s| s["online_page"]["open"] == true);
    assert_eq!(s["online_page"]["query"]["title"], "av long", "{s}");
    h.cmd(serde_json::json!({ "cmd": "online", "action": "search" }));
    let s = h.state_until("the results", |s| {
        s["online_page"]["results"]["files"]
            .as_array()
            .is_some_and(|f| !f.is_empty())
    });
    let first = &s["online_page"]["results"]["files"][0];
    assert_eq!(
        (first["provider"].as_str(), first["name"].as_str()),
        (Some("Jimaku"), Some("av long.ja.srt"))
    );
    h.cmd(serde_json::json!({ "cmd": "online", "action": "use", "index": 0 }));
    h.state_until("loaded, the page closed", |s| {
        s["subtitles"]["cues"] == 2 && s["online_page"]["open"] == false
    });
    assert_eq!(kept_subtitles(&desk).len(), 1);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-MET-011, T-SET-008: only the services chosen are asked, set in the settings
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn only_the_subtitle_services_chosen_are_searched() {
    let fake = online_fake();
    let mut desk = Desktop::start();
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[online]\nproviders = [\"jimaku\"]\n\
         jimaku_api_key = \"jimaku-key\"\njimaku_url = \"{}\"\n\
         opensubtitles_api_key = \"os-key\"\nopensubtitles_url = \"{}\"\n",
        fake.jimaku_url(),
        fake.opensubtitles_url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_long.mkv"));
    h.wait("file-loaded");
    let asked_os = |fake: &nikomiru_online::fake::FakeOnline| {
        fake.requests().iter().any(|r| r.target.starts_with("/os/"))
    };
    let search = |h: &mut support::Harness| {
        h.cmd(serde_json::json!({ "cmd": "online", "action": "open" }));
        h.cmd(serde_json::json!({ "cmd": "online", "action": "search" }));
        h.state_until("the results", |s| {
            s["online_page"]["busy"] == false && !s["online_page"]["results"].is_null()
        });
        h.cmd(serde_json::json!({ "cmd": "online", "action": "close" }));
    };
    search(&mut h);
    assert!(!fake.requests().is_empty());
    assert!(!asked_os(&fake), "{:?}", fake.requests());
    // the services are a tab of the settings
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "services" }));
    let s = h.state_until("the tab", |s| s["services_page"]["open"] == true);
    assert_eq!(s["settings_tab"], "services");
    assert_eq!(
        s["services_page"]["providers"],
        serde_json::json!(["jimaku"])
    );
    h.cmd(serde_json::json!({ "cmd": "services", "providers": ["opensubtitles", "jimaku"] }));
    h.state_until("saved", |s| {
        s["services_page"]["status"]["ok"] == true
            && s["services_page"]["providers"] == serde_json::json!(["opensubtitles", "jimaku"])
    });
    let file = desk.path("config/nikomiru/config.toml");
    let saved = nikomiru_core::Config::from_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved.online.providers, ["opensubtitles", "jimaku"]);
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    search(&mut h);
    assert!(asked_os(&fake), "{:?}", fake.requests());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-016, T-PLY-018
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn an_mpv_conf_is_previewed_applied_saved_and_exported() {
    let mut desk = Desktop::start();
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let conf = desk.path("mpv.conf");
    std::fs::write(
        &conf,
        "# a user's mpv.conf\nbrightness=10\ndeband\nscript=evil.lua\nvideo-zoom=0.25\n",
    )
    .unwrap();
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("first-frame");
    let mpv = |h: &mut support::Harness, p: &str| {
        h.cmd(serde_json::json!({ "cmd": "mpv_get", "property": p }))
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    h.cmd(serde_json::json!({ "cmd": "player", "action": "open" }));
    h.state_until("the page", |s| s["player_page"]["open"] == true);
    h.cmd(serde_json::json!({ "cmd": "player", "action": "import", "path": conf }));
    let s = h.state_until("the preview", |s| !s["player_page"]["preview"].is_null());
    let lines = s["player_page"]["preview"]["lines"]
        .as_array()
        .unwrap()
        .clone();
    let status = |text: &str| {
        lines
            .iter()
            .find(|l| l["text"] == text)
            .map(|l| l["status"].as_str().unwrap_or_default().to_string())
            .unwrap_or_default()
    };
    assert_eq!(status("brightness=10"), "Control", "{lines:?}");
    assert_eq!(status("video-zoom=0.25"), "Raw", "{lines:?}");
    assert!(status("script").starts_with("Ignored"), "{lines:?}");
    // nothing changes before it is applied
    let number = |v: String| v.parse::<f64>().unwrap_or(f64::NAN);
    assert_eq!(number(mpv(&mut h, "brightness")), 0.0);
    h.cmd(serde_json::json!({ "cmd": "player", "action": "preview-apply" }));
    h.state_until("applied", |s| s["player_page"]["set"]["brightness"] == "10");
    support::until(Duration::from_secs(10), "mpv takes the options", || {
        (number(mpv(&mut h, "brightness")) == 10.0 && number(mpv(&mut h, "video-zoom")) == 0.25)
            .then_some(())
    });
    assert_eq!(mpv(&mut h, "deband"), "yes");
    // saved in config.toml: the whole set replaced (PLY-016), `ao` gone
    let file = desk.path("config/nikomiru/config.toml");
    support::until(Duration::from_secs(10), "the settings saved", || {
        let text = std::fs::read_to_string(&file).ok()?;
        let c = nikomiru_core::Config::from_toml(&text).ok()?;
        (c.player.mpv_options.get("brightness").map(String::as_str) == Some("10")).then_some(c)
    });
    // a preset, and an export mpv reads
    h.cmd(serde_json::json!({ "cmd": "player", "action": "save-preset", "name": "anime" }));
    h.state_until("the preset", |s| {
        s["player_page"]["presets"] == serde_json::json!(["anime"])
    });
    let preset = std::fs::read_to_string(desk.path("config/nikomiru/mpv/anime.conf")).unwrap();
    assert!(preset.starts_with("# Nikomiru "), "{preset}");
    let out = desk.path("exported.conf");
    h.cmd(serde_json::json!({ "cmd": "player", "action": "export", "path": out }));
    let text = support::until(Duration::from_secs(10), "the export", || {
        std::fs::read_to_string(&out).ok()
    });
    for line in ["brightness=10", "deband=yes", "video-zoom=0.25"] {
        assert!(text.lines().any(|l| l == line), "{line} in {text}");
    }
    assert!(!text.contains("script") && !text.contains("ao="), "{text}");
    // the brightness unset: mpv's own value again
    h.cmd(serde_json::json!({ "cmd": "player", "action": "load-preset", "name": "anime" }));
    h.state_until("the preset's preview", |s| {
        !s["player_page"]["preview"].is_null()
    });
    h.cmd(serde_json::json!({ "cmd": "player", "action": "preview-cancel" }));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PLY-016: the user's own mpv.conf, while Nikomiru sets no option
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_users_mpv_conf_is_offered_on_the_player_page() {
    let mut desk = Desktop::start();
    // no video plays: no `ao=null` needed, and Nikomiru sets no option
    desk.write_config("");
    let folder = desk.path("config/mpv");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("mpv.conf"), "brightness=5\nscript=x.lua\n").unwrap();
    let (mut app, mut h) = desk.launch();
    h.cmd(serde_json::json!({ "cmd": "player", "action": "open" }));
    let s = h.state_until("the offer", |s| !s["player_page"]["preview"].is_null());
    let page = &s["player_page"];
    assert!(
        page["preview"]["source"]
            .as_str()
            .unwrap_or_default()
            .ends_with("config/mpv/mpv.conf"),
        "{page}"
    );
    assert_eq!(page["status"]["ok"], true, "{page}");
    assert_eq!(
        page["import_folder"].as_str(),
        Some(folder.to_string_lossy().as_ref())
    );
    h.cmd(serde_json::json!({ "cmd": "player", "action": "preview-apply" }));
    h.state_until("applied", |s| s["player_page"]["set"]["brightness"] == "5");
    // now Nikomiru has its own set: the page opens on it, with no offer
    h.cmd(serde_json::json!({ "cmd": "player", "action": "close" }));
    h.cmd(serde_json::json!({ "cmd": "player", "action": "open" }));
    let s = h.state_until("the page", |s| s["player_page"]["open"] == true);
    assert!(s["player_page"]["preview"].is_null(), "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-018: subtitles written 1.2 s early are put back on the audio
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn subtitles_are_aligned_with_the_audio() {
    let mut desk = Desktop::start();
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let early = desk.path("early.srt");
    std::fs::write(
        &early,
        "1\n00:00:00,800 --> 00:00:01,300\n食べました\n\n2\n00:00:03,800 --> 00:00:04,300\n日本語\n\n3\n00:00:06,800 --> 00:00:07,300\nラーメン\n",
    )
    .unwrap();
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.cmd(serde_json::json!({ "cmd": "drop", "paths": [early] }));
    h.state_until("the early subtitles", |s| {
        s["subtitles"]["source"]
            .as_str()
            .is_some_and(|k| k.contains("early.srt"))
            && s["subtitles"]["cues"] == 3
    });
    h.cmd(serde_json::json!({ "cmd": "align" }));
    let s = h.state_until("aligned", |s| s["subtitles"]["delay_ms"] != 0);
    let delay = s["subtitles"]["delay_ms"].as_i64().unwrap();
    assert!((delay - 1_200).abs() <= 100, "{s}");
    assert!(
        s["toast"].as_str().unwrap_or_default().contains("ms"),
        "{s}"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-064: another offset from a line on, tried, kept, found at the next
// opening, and undone
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn subtitles_are_placed_in_sections() {
    let mut desk = Desktop::start();
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let srt = desk.path("cut.srt");
    std::fs::write(
        &srt,
        "1\n00:00:01,000 --> 00:00:02,000\n食べました\n\n2\n00:00:03,000 --> 00:00:04,000\n日本語\n\n3\n00:00:05,000 --> 00:00:06,000\nラーメン\n",
    )
    .unwrap();
    let (mut app, mut h) = desk.launch();
    let open = |h: &mut support::Harness| {
        h.open(&fixture("av_basic.mkv"));
        h.wait("file-loaded");
        h.state_until("the video's own", |s| s["subtitles"]["cues"] == 3);
        h.cmd(serde_json::json!({ "cmd": "drop", "paths": [&srt] }));
        h.state_until("the subtitles", |s| {
            s["subtitles"]["source"]
                .as_str()
                .is_some_and(|k| k.contains("cut.srt"))
                && s["subtitles"]["cues"] == 3
        })
    };
    let sections = |h: &mut support::Harness, action: &str, index: u64, ms: i64| {
        h.cmd(serde_json::json!({
            "cmd": "sections", "action": action, "index": index, "ms": ms,
        }));
    };
    open(&mut h);
    h.key("Space");
    h.paused_settled("the pause");
    sections(&mut h, "open", 0, 0);
    // three lines are too few to be sure of anything: nothing moves
    sections(&mut h, "find", 0, 0);
    let s = h.state_until("the search ended", |s| {
        s["subtitles"]["sections_busy"] == false && s["subtitles"]["sections_open"] == true
    });
    assert_eq!(
        s["subtitles"]["starts"],
        serde_json::json!([1000, 3000, 5000])
    );
    // from the second line on, 1.5 s later
    sections(&mut h, "go", 0, 0);
    h.state_until("the first line", |s| (time_pos(s) - 1.0).abs() < 0.1);
    h.cmd(serde_json::json!({ "cmd": "key", "code": "ArrowRight", "mods": ["Ctrl"] }));
    h.state_until("the second line", |s| (time_pos(s) - 2.82).abs() < 0.1);
    sections(&mut h, "split", 0, 0);
    h.state_until("two sections", |s| {
        s["subtitles"]["sections"] == serde_json::json!([[1000, 0], [3000, 0]])
    });
    sections(&mut h, "offset", 1, 1_500);
    let s = h.state_until("moved", |s| {
        s["subtitles"]["starts"] == serde_json::json!([1000, 4500, 6500])
    });
    assert_eq!(s["subtitles"]["sections_trying"], true, "{s}");
    if let Ok(dir) = std::env::var("NIKOMIRU_SHOTS") {
        desk.capture(&std::path::Path::new(&dir).join("sections.png"));
    }
    // only tried: an export waits
    let out = desk.path("out.srt");
    h.cmd(serde_json::json!({ "cmd": "subtitle-export", "path": out }));
    h.state_until("the export refused", |s| {
        s["toast"].as_str().is_some_and(|t| t.contains("exporting"))
    });
    assert!(!out.exists());
    sections(&mut h, "keep", 0, 0);
    h.state_until("kept", |s| s["subtitles"]["sections_trying"] == false);
    // opened again: as kept
    let s = open(&mut h);
    assert_eq!(
        s["subtitles"]["starts"],
        serde_json::json!([1000, 4500, 6500]),
        "{s}"
    );
    assert_eq!(s["subtitles"]["sections_trying"], false, "{s}");
    sections(&mut h, "restore", 0, 0);
    h.state_until("the originals", |s| {
        s["subtitles"]["starts"] == serde_json::json!([1000, 3000, 5000])
    });
    let s = open(&mut h);
    assert_eq!(
        s["subtitles"]["starts"],
        serde_json::json!([1000, 3000, 5000]),
        "{s}"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SUB-017: a second track under the first, following its offset
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_secondary_subtitle_follows_the_main_one() {
    let mut desk = Desktop::start();
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    let s = h.state_until("the main subtitles", |s| s["subtitles"]["cues"] == 3);
    let main = s["subtitles"]["source"].as_str().unwrap().to_string();
    let other = if main == "track:1" {
        "track:2"
    } else {
        "track:1"
    };
    h.cmd(serde_json::json!({ "cmd": "secondary", "key": other, "obscure": "blur" }));
    h.state_until("the secondary", |s| s["secondary"]["cues"] == 3);
    // its own obscuring, the main one's offset
    h.key("KeyX");
    let s = h.state_until("the offset followed", |s| {
        s["subtitles"]["delay_ms"] != 0 && s["secondary"]["delay_ms"] == s["subtitles"]["delay_ms"]
    });
    assert_eq!(s["subtitles"]["obscure"], "none", "{s}");
    assert_eq!(s["secondary"]["source"], other, "{s}");
    // shown with the main cue
    h.wait("cue-shown");
    let s = h.state_until("both shown", |s| {
        s["secondary"]["visible"]
            .as_array()
            .is_some_and(|v| !v.is_empty())
    });
    assert_eq!(s["secondary"]["obscure"], "blur", "{s}");
    // off again
    h.cmd(serde_json::json!({ "cmd": "secondary", "key": "off" }));
    h.state_until("no secondary", |s| s["secondary"]["source"].is_null());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-MET-005: a key goes to a real keyring when asked, leaves the file, comes
// back at the next start, and returns to the file when the keyring is off
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and gnome-keyring-daemon"]
fn the_keys_live_in_the_keyring() {
    const KEY: &str = "a-key-for-jimaku";
    let mut desk = Desktop::start();
    desk.start_keyring();
    desk.write_config(&format!("[online]\njimaku_api_key = \"{KEY}\"\n"));
    let file = desk.path("config/nikomiru/config.toml");
    let saved_with = |h: &mut support::Harness, keyring: bool| {
        h.cmd(serde_json::json!({
            "cmd": "settings",
            "tab": "general",
            "save": format!("[general]\nkeyring = {keyring}\n"),
        }));
        let s = h.state_until("saved", |s| !s["settings_status"].is_null());
        assert_eq!(s["settings_status"]["ok"], true, "{s}");
    };
    let (mut app, mut h) = desk.launch();
    saved_with(&mut h, true);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains(KEY), "{text}");
    assert!(text.contains("keyring = true"), "{text}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let (mut app, mut h) = desk.launch();
    saved_with(&mut h, false);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains(KEY), "{text}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-SET-002, T-SET-004, T-SET-005: the settings apply at once, the interface
// scale leaves the subtitles' size alone, the user's file keeps its comments
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_settings_apply_without_a_restart() {
    let mut desk = Desktop::start();
    desk.write_config(
        "# my settings\n[general]\nui_language = \"en\"\ntheme = \"dark\" # at night\n\
         [player]\nmpv_options = { ao = \"null\" }\n",
    );
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    let px = |s: &serde_json::Value| s["look"]["subtitle_px"].as_f64().unwrap_or(0.0);
    let s = h.state_until("the subtitles drawn", |s| px(s) > 0.0);
    let before = px(&s);
    assert_eq!(s["look"]["dark"], true, "{s}");
    assert_eq!(s["look"]["language"], "en", "{s}");
    assert_eq!(s["look"]["zoom"], 1.0, "{s}");
    // light, in Italian, at 150 %
    h.cmd(serde_json::json!({
        "cmd": "settings",
        "tab": "general",
        "save": "[general]\ntheme = \"light\"\nui_language = \"it\"\nui_scale = 150\n",
    }));
    // the look changes at once, the status comes once the file is written
    let s = h.state_until("the new look", |s| {
        s["look"]["zoom"] == 1.5 && !s["settings_status"].is_null()
    });
    assert_eq!(s["look"]["dark"], false, "{s}");
    assert_eq!(s["look"]["language"], "it", "{s}");
    assert_eq!(s["settings_status"]["ok"], true, "{s}");
    // the subtitles keep their size on the screen
    assert!((px(&s) - before).abs() < 1.0, "{before} → {}", px(&s));
    // and grow at once with their own setting
    h.cmd(serde_json::json!({
        "cmd": "settings",
        "tab": "subtitles",
        "save": "[subtitles]\nfont_size = 54\n",
    }));
    h.state_until("bigger subtitles", |s| (px(s) - before * 1.5).abs() < 1.5);
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let text = std::fs::read_to_string(desk.path("config/nikomiru/config.toml")).unwrap();
    assert!(text.starts_with("# my settings\n"), "{text}");
    assert!(text.contains("theme = \"light\" # at night\n"), "{text}");
    assert!(text.contains("ui_scale = 150"), "{text}");
    assert!(text.contains("font_size = 54"), "{text}");
}

// T-ANK-040, T-ANK-041: Shift+click makes the card by hand
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn an_advanced_card_takes_two_lines_and_the_picture_chosen() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "advanced" }));
    let s = h.state_until("the dialog", |s| s["advanced"].is_object());
    assert_eq!(s["advanced"]["sentence"], "食べました", "{s}");
    assert_eq!(
        s["advanced"]["clip"],
        serde_json::json!([1880, 2700]),
        "{s}"
    );
    // the line after joins the sentence and the clip
    h.cmd(serde_json::json!({ "cmd": "advanced", "edit": "next" }));
    let s = h.state_until("two lines", |s| s["advanced"]["last"] == 1);
    let sentence = s["advanced"]["sentence"].as_str().unwrap().to_string();
    assert!(sentence.starts_with("食べました\n"), "{s}");
    assert!(s["advanced"]["clip"][1].as_i64().unwrap() > 2700, "{s}");
    h.cmd(serde_json::json!({ "cmd": "advanced", "edit": "frame-start" }));
    h.cmd(serde_json::json!({ "cmd": "advanced", "edit": "audio-off" }));
    h.state_until("chosen", |s| s["advanced"]["audio"] == false);
    // Esc closes the dialog, not the popup
    h.key("Escape");
    h.state_until("the dialog closed", |s| s["advanced"].is_null());
    assert!(!h.state()["popups"].as_array().unwrap().is_empty());
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0, "item": "advanced" }));
    h.state_until("the dialog again", |s| s["advanced"].is_object());
    for edit in ["next", "frame-start", "audio-off", "create"] {
        h.cmd(serde_json::json!({ "cmd": "advanced", "edit": edit }));
    }
    let created = h.wait("card-created");
    let note_id = created["note_id"].as_u64().unwrap();
    let anki = fake.collection();
    let note = anki.notes.iter().find(|n| n.id == note_id).unwrap();
    let field = |name: &str| {
        note.fields
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    assert!(
        field("Sentence").starts_with("<b>食べました</b><br>"),
        "{}",
        field("Sentence")
    );
    assert_eq!(field("SentenceAudio"), "");
    assert!(
        field("Picture").starts_with("<img src="),
        "{}",
        field("Picture")
    );
    drop(anki);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-LIB-013: on a first start the library shows the first steps, each done
// as it is done; hidden, they stay hidden
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_first_steps_show_until_hidden() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    let (mut app, mut h) = desk.launch();
    let s = h.state_until("the first steps", |s| s["first_steps"].is_array());
    assert_eq!(
        s["first_steps"],
        serde_json::json!([true, false, false]),
        "{s}"
    );
    if let Some(dir) = std::env::var_os("NIKOMIRU_SCREENSHOTS") {
        std::thread::sleep(Duration::from_millis(300));
        desk.capture(&std::path::Path::new(&dir).join("first-steps.png"));
    }
    h.cmd(serde_json::json!({ "cmd": "hide_first_steps" }));
    h.state_until("hidden", |s| s["first_steps"].is_null());
    let config = desk.path("config/nikomiru/config.toml");
    support::until(Duration::from_secs(10), "saved", || {
        std::fs::read_to_string(&config)
            .ok()
            .filter(|t| t.contains("first_steps = false"))
    });
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    let (mut app, mut h) = desk.launch();
    h.state_until("the library", |s| s["library_page"]["open"] == true);
    std::thread::sleep(Duration::from_millis(500));
    assert!(h.state()["first_steps"].is_null());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-PLY-014: the pointer over the progress bar shows the time there
// and, once made, the frame
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_progress_bar_shows_a_thumbnail_under_the_pointer() {
    let mut desk = Desktop::start();
    desk.write_config("[player]\nmpv_options = { ao = \"null\" }\n");
    let (mut app, mut h) = desk.launch();
    // a 16:9 video that `cargo xtask fixtures` always makes (not --perf)
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("first-frame");
    h.cmd(serde_json::json!({ "cmd": "mouse_moved" }));
    let s = h.state_until("the bar", |s| {
        s["controls_visible"] == true && s["bar_progress"].is_array()
    });
    let r: Vec<f64> = s["bar_progress"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let (x, y) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    h.cmd(serde_json::json!({ "cmd": "pointer", "x": x, "y": y }));
    let s = h.state_until("the thumbnail", |s| s["thumbnail"]["size"].is_array());
    assert_eq!(s["thumbnail"]["size"], serde_json::json!([256, 144]), "{s}");
    // about the middle of the file
    let at = s["thumbnail"]["at_ms"].as_f64().unwrap();
    let duration = s["duration"].as_f64().unwrap() * 1000.0;
    assert!(
        (at - duration / 2.0).abs() < duration / 10.0,
        "{at} of {duration}"
    );
    if let Some(dir) = std::env::var_os("NIKOMIRU_SCREENSHOTS") {
        h.cmd(serde_json::json!({ "cmd": "pointer", "x": x, "y": y }));
        std::thread::sleep(Duration::from_millis(300));
        desk.capture(&std::path::Path::new(&dir).join("bar-thumbnail.png"));
    }
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-ANK-042: a card whose picture is its sentence, moving
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_card_takes_its_sentence_as_an_animated_picture() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n\
         [anki]\nurl = \"{}\"\nimage_format = \"webp-animated\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    let created = h.wait("card-created");
    let note_id = created["note_id"].as_u64().unwrap();
    let anki = fake.collection();
    let note = anki.notes.iter().find(|n| n.id == note_id).unwrap();
    let picture = note
        .fields
        .iter()
        .find(|(n, _)| n == "Picture")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let name = picture
        .strip_prefix("<img src=\"")
        .and_then(|p| p.split('"').next())
        .unwrap_or_else(|| panic!("{picture}"));
    assert!(name.ends_with(".webp"), "{name}");
    let bytes = &anki.media[name];
    assert_eq!(&bytes[8..12], b"WEBP");
    assert!(bytes.windows(4).any(|w| w == b"ANIM"), "a still picture");
    drop(anki);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-ANK-043: a card whose picture is its sentence, as a video with sound
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_card_has_a_video_of_its_sentence() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n\
         [anki]\nurl = \"{}\"\nimage_format = \"webm\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    let created = h.wait("card-created");
    let note_id = created["note_id"].as_u64().unwrap();
    let anki = fake.collection();
    let note = anki.notes.iter().find(|n| n.id == note_id).unwrap();
    let picture = note
        .fields
        .iter()
        .find(|(n, _)| n == "Picture")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let name = picture
        .strip_prefix("<video src=\"")
        .and_then(|p| p.split('"').next())
        .unwrap_or_else(|| panic!("{picture}"));
    assert!(name.ends_with(".webm"), "{name}");
    assert_eq!(anki.media[name][..4], [0x1a, 0x45, 0xdf, 0xa3]);
    drop(anki);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-REV-001: a card made in Nikomiru's review, then reviewed there
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_card_made_for_the_review_comes_back_in_its_tab() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[anki]\ndestination = \"nikomiru\"\n",
    );
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    let created = match h
        .try_cmd(serde_json::json!({ "cmd": "wait", "event": "card-created", "timeout_ms": 20000 }))
    {
        Ok(v) => v,
        Err(e) => panic!("{e}\nstate: {}\nlog:\n{}", h.state(), desk.log()),
    };
    let id = created["note_id"].as_u64().unwrap();
    let files: Vec<std::path::PathBuf> = std::fs::read_dir(desk.data_file("review"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(files.len(), 2, "its sentence and picture: {files:?}");

    h.cmd(serde_json::json!({ "cmd": "library", "action": "open" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "review" }));
    let review = |s: &serde_json::Value| s["library_page"]["review"].clone();
    let s = h.state_until("the review read", |s| {
        review(s)["cards"][0]["id"] == id && review(s)["busy"] == false
    });
    let r = review(&s);
    assert_eq!(r["cards"][0]["expression"], "食べる");
    assert_eq!(r["cards"][0]["sentence"], "食べました");
    assert!(r["cards"][0]["glossaries"].as_u64().unwrap() > 0);
    assert_eq!(r["counts"]["new"], 1);
    assert_eq!(
        (r["picture"].clone(), r["audio"].clone()),
        (true.into(), true.into())
    );
    // for review by eye, with NIKOMIRU_SCREENSHOTS as in screenshots_of_the_interface
    let shots = std::env::var_os("NIKOMIRU_SCREENSHOTS").map(std::path::PathBuf::from);
    let shot = |name: &str| {
        if let Some(dir) = &shots {
            std::thread::sleep(Duration::from_millis(300));
            desk.capture(&dir.join(name));
        }
    };
    shot("review-front.png");
    h.cmd(serde_json::json!({ "cmd": "library", "action": "reveal" }));
    h.state_until("revealed", |s| review(s)["revealed"] == true);
    shot("review-back.png");
    // Good on a new card: back in ten minutes, the only card left
    h.cmd(serde_json::json!({ "cmd": "library", "action": "answer", "id": 3 }));
    h.state_until("learning", |s| {
        review(s)["cards"][0]["phase"] == "Learning" && review(s)["busy"] == false
    });
    // Good again: it graduates, nothing is left today
    h.cmd(serde_json::json!({ "cmd": "library", "action": "answer", "id": 3 }));
    let s = h.state_until("done", |s| {
        review(s)["cards"].as_array().is_some_and(Vec::is_empty) && review(s)["busy"] == false
    });
    assert_eq!(review(&s)["counts"]["total"], 1);
    // T-REV-008 the statistics read again, with the two answers
    h.cmd(serde_json::json!({ "cmd": "library", "action": "open" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "statistics" }));
    let s = h.state_until("the statistics", |s| {
        s["library_page"]["stats"]["review"]["today"][0] == 2
    });
    let stats = &s["library_page"]["stats"]["review"];
    assert_eq!(
        (stats["new"].clone(), stats["young"].clone()),
        (0.into(), 1.into())
    );
    shot("review-stats.png");
    h.cmd(serde_json::json!({ "cmd": "library", "action": "review" }));
    h.state_until("the review again", |s| review(s)["busy"] == false);
    // Undo shows it again, as it was
    h.cmd(serde_json::json!({ "cmd": "library", "action": "undo" }));
    h.state_until("undone", |s| {
        review(s)["cards"][0]["id"] == id && review(s)["cards"][0]["reps"] == 1
    });
    // T-REV-009 the list of the cards, and Start over
    h.cmd(serde_json::json!({ "cmd": "library", "action": "cards" }));
    assert_eq!(review(&h.state())["list"], 1);
    shot("review-cards.png");
    h.cmd(serde_json::json!({ "cmd": "library", "action": "study" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "reset-card" }));
    h.state_until("new again", |s| {
        review(s)["cards"][0]["phase"] == "New" && review(s)["cards"][0]["reps"] == 0
    });
    // Delete, twice: the card and its files go
    h.cmd(serde_json::json!({ "cmd": "library", "action": "delete-card" }));
    h.state_until("asked", |s| review(s)["confirm_delete"] == true);
    h.cmd(serde_json::json!({ "cmd": "library", "action": "delete-card" }));
    h.state_until("deleted", |s| {
        review(s)["counts"]["total"] == 0 && review(s)["busy"] == false
    });
    for file in &files {
        assert!(!file.exists(), "{}", file.display());
    }
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-A11Y-001: from the library to a card and back with the keyboard alone
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_keyboard_alone_goes_from_the_library_to_a_card_and_back() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let root = desk.path("videos");
    let link = root.join("Show/Show - 01.mkv");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(fixture("av_basic.mkv"), &link).unwrap();
    let (mut app, mut h) = desk.launch();
    // the setting up, not part of the tour: the folder in the library
    h.state_until("the page", |s| s["library_page"]["series"].is_array());
    h.cmd(serde_json::json!({ "cmd": "library", "action": "import", "path": root }));
    h.state_until("the series", |s| {
        s["library_page"]["series"]
            .as_array()
            .is_some_and(|a| a.len() == 1)
    });
    // Enter on the first card, which has the keyboard: the series
    h.key("Enter");
    h.state_until("its episodes", |s| {
        s["library_page"]["open_series"]["episodes"].is_array()
    });
    // Enter on its first episode
    h.key("Enter");
    h.wait("file-loaded");
    h.wait("cue-shown");
    // Enter looks up the subtitle shown; → and ← move the lookup
    h.key("Enter");
    let s = h.state_until("the popup", |s| s["popups"][0]["query"].is_string());
    assert_eq!(s["popups"][0]["query"], "食べました", "{s}");
    // one word: → goes on by character
    h.key("ArrowRight");
    h.state_until("a character later", |s| {
        s["popups"][0]["query"] == "べました"
    });
    h.key("ArrowLeft");
    h.state_until("back", |s| s["popups"][0]["query"] == "食べました");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    // Ctrl+Enter makes the card
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Enter", "mods": ["Ctrl"] }));
    h.wait("card-created");
    assert_eq!(fake.collection().notes.len(), 1);
    // Ctrl+, opens the settings; Tab and the arrows are theirs there
    h.cmd(serde_json::json!({ "cmd": "key", "code": "Comma", "mods": ["Ctrl"] }));
    h.state_until("the settings", |s| s["settings_open"] == true);
    h.key("Tab");
    h.key("ArrowLeft");
    let s = h.state();
    assert!(
        !s["popups"].as_array().unwrap().is_empty(),
        "the popup waits: {s}"
    );
    // Esc: the settings, then the popup, then back to the library
    h.key("Escape");
    h.state_until("the settings closed", |s| s["settings_open"] == false);
    h.key("Escape");
    h.state_until("the popup closed", |s| {
        s["popups"].as_array().is_some_and(Vec::is_empty)
    });
    h.key("Escape");
    h.state_until("the library", |s| s["library_page"]["open"] == true);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

/// The objects of the accessibility tree on the bus at `address`, from the
/// registry's root: their AT-SPI role (`AtspiRole`) and name.
fn accessible_tree(address: &str) -> Vec<(u32, String)> {
    use nikomiru_app::dbus::{Connection, Message, Value};
    let mut conn = Connection::open(address).unwrap();
    let mut call = |bus: &str, path: &str, iface: &str, member: &str, body: Vec<Value>| {
        conn.call(Message::call(bus, path, iface, member).with_body(body))
            .map(|r| r.body)
            .unwrap_or_default()
    };
    let mut todo = vec![(
        "org.a11y.atspi.Registry".to_string(),
        "/org/a11y/atspi/accessible/root".to_string(),
    )];
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    while let Some((bus, path)) = todo.pop() {
        if seen.len() > 3000 || !seen.insert((bus.clone(), path.clone())) {
            continue;
        }
        let role = match &call(&bus, &path, "org.a11y.atspi.Accessible", "GetRole", vec![])[..] {
            [Value::U32(r)] => *r,
            _ => 0,
        };
        let name = match &call(
            &bus,
            &path,
            "org.freedesktop.DBus.Properties",
            "Get",
            vec![
                Value::Str("org.a11y.atspi.Accessible".into()),
                Value::Str("Name".into()),
            ],
        )[..]
        {
            [Value::Variant(v)] => match v.as_ref() {
                Value::Str(n) => n.clone(),
                _ => String::new(),
            },
            _ => String::new(),
        };
        out.push((role, name));
        if let [Value::Array(_, children)] = &call(
            &bus,
            &path,
            "org.a11y.atspi.Accessible",
            "GetChildren",
            vec![],
        )[..]
        {
            for child in children {
                if let Value::Struct(f) = child
                    && let [Value::Str(b), Value::Path(p)] = &f[..]
                {
                    todo.push((b.clone(), p.clone()));
                }
            }
        }
    }
    out
}

// T-A11Y-001: the player's controls as a screen reader finds them
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon, at-spi2-core and `cargo xtask fixtures`"]
fn a_screen_reader_finds_every_control_named() {
    let mut desk = Desktop::start();
    let a11y = desk.start_accessibility();
    // in English, whatever the system's language
    desk.write_config(
        "[general]\nui_language = \"en\"\n[player]\nmpv_options = { ao = \"null\" }\n",
    );
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.key("Space");
    h.state_until("paused", |s| s["paused"] == true);
    std::thread::sleep(Duration::from_millis(800));
    let tree = accessible_tree(&a11y);
    // AtspiRole: check box, combo box, push button, radio button, slider
    const CONTROLS: [u32; 5] = [7, 11, 43, 44, 51];
    let unnamed: Vec<&(u32, String)> = tree
        .iter()
        .filter(|(role, name)| CONTROLS.contains(role) && name.trim().is_empty())
        .collect();
    assert!(
        unnamed.is_empty(),
        "controls without a name: {unnamed:?}\n{tree:?}"
    );
    let names: Vec<&str> = tree.iter().map(|(_, n)| n.as_str()).collect();
    for name in [
        "← Library",
        "Play",
        "Position",
        "Mute",
        "Volume",
        "Subtitles",
        "Settings",
        "Anki settings",
        "Dictionaries",
        "Open file…",
        "Fullscreen",
        "Video",
    ] {
        assert!(names.contains(&name), "{name} is missing: {tree:?}");
    }
    let button = |name: &str| tree.iter().any(|(r, n)| *r == 43 && n == name);
    assert!(button("Play") && button("Settings"), "{tree:?}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-MET-001, T-MET-003, T-PRV-001
// a series identified on AniList, its cover kept, and
// Jimaku asked by its AniList id; a title that is not exact lets the user choose
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_series_is_identified_online_and_its_subtitles_found_by_id() {
    use nikomiru_online::fake::{FakeOnline, FakeSeries};
    let fake = FakeOnline::start().unwrap();
    {
        let mut d = fake.data();
        d.series = vec![
            FakeSeries {
                anilist_id: 154_587,
                mal_id: 52_991,
                romaji: "Sousou no Frieren".into(),
                english: Some("Frieren: Beyond Journey's End".into()),
                native: Some("葬送のフリーレン".into()),
                episodes: Some(28),
            },
            FakeSeries {
                anilist_id: 182_255,
                mal_id: 59_978,
                romaji: "Sousou no Frieren 2nd Season".into(),
                english: None,
                native: None,
                episodes: None,
            },
        ];
        d.cover = include_bytes!("../../docs/images/popup.png").to_vec();
        // Jimaku knows it by another name
        d.entries = vec![(9, "Frieren".into(), true)];
        d.entry_anilist.insert(9, 154_587);
        d.files.insert(
            9,
            vec![("Frieren - 01.ja.srt".into(), ONLINE_SRT.as_bytes().to_vec())],
        );
    }
    let mut desk = Desktop::start();
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n\
         [online]\njimaku_api_key = \"jimaku-key\"\njimaku_url = \"{}\"\nanilist_url = \"{}\"\n",
        fake.jimaku_url(),
        fake.anilist_url()
    ));
    let root = desk.path("videos");
    for name in [
        "Sousou no Frieren/Sousou no Frieren - 01.mkv",
        "Frieren/Frieren - 01.mkv",
    ] {
        let link = root.join(name);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(fixture("av_basic.mkv"), &link).unwrap();
    }
    let (mut app, mut h) = desk.launch();
    h.state_until("the page", |s| s["library_page"]["series"].is_array());
    h.cmd(serde_json::json!({ "cmd": "library", "action": "import", "path": root }));
    let s = h.state_until("two series", |s| {
        s["library_page"]["series"]
            .as_array()
            .is_some_and(|a| a.len() == 2)
    });
    let id_of = |s: &serde_json::Value, title: &str| {
        s["library_page"]["series"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["title"] == title)
            .unwrap()["id"]
            .as_u64()
            .unwrap()
    };
    let (frieren, other) = (id_of(&s, "Sousou no Frieren"), id_of(&s, "Frieren"));
    // nothing went online by itself
    assert!(fake.requests().is_empty(), "{:?}", fake.requests());

    // exactly its title: identified at once, with its cover
    h.cmd(serde_json::json!({ "cmd": "library", "action": "series", "id": frieren }));
    h.state_until("its episodes", |s| {
        s["library_page"]["open_series"]["episodes"].is_array()
    });
    h.cmd(serde_json::json!({ "cmd": "library", "action": "identify", "id": frieren }));
    let s = h.state_until("identified", |s| {
        s["library_page"]["series_info"]["anilist_id"] == 154_587
    });
    assert_eq!(s["library_page"]["series_info"]["episodes"], 28, "{s}");
    assert_eq!(
        s["library_page"]["series_info"]["native"], "葬送のフリーレン",
        "{s}"
    );
    let cover = desk
        .path("cache/nikomiru/covers")
        .join(format!("online-series-{frieren}.jpg"));
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !cover.is_file() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(cover.is_file(), "{}", cover.display());

    // not exact: the user chooses
    h.cmd(serde_json::json!({ "cmd": "library", "action": "series", "id": other }));
    h.state_until("its episodes", |s| {
        s["library_page"]["open_series"]["id"] == other
            && s["library_page"]["open_series"]["episodes"].is_array()
    });
    h.cmd(serde_json::json!({ "cmd": "library", "action": "identify", "id": other }));
    let s = h.state_until("the choices", |s| {
        s["library_page"]["identify"]["choices"]
            .as_array()
            .is_some_and(|c| c.len() == 2)
    });
    assert_eq!(
        s["library_page"]["series_info"],
        serde_json::Value::Null,
        "{s}"
    );
    h.cmd(serde_json::json!({ "cmd": "library", "action": "choose" }));
    h.state_until("none chosen", |s| s["library_page"]["identify"].is_null());

    // an episode of the identified series: Jimaku is asked by its AniList id
    h.cmd(serde_json::json!({ "cmd": "library", "action": "series", "id": frieren }));
    let s = h.state_until("its episodes", |s| {
        s["library_page"]["open_series"]["id"] == frieren
            && s["library_page"]["open_series"]["episodes"].is_array()
    });
    let path = s["library_page"]["open_series"]["episodes"][0]["path"]
        .as_str()
        .unwrap()
        .to_string();
    h.cmd(serde_json::json!({ "cmd": "library", "action": "play", "path": path }));
    h.wait("file-loaded");
    fake.clear_requests();
    h.cmd(serde_json::json!({ "cmd": "online", "action": "open" }));
    h.state_until("the page", |s| s["online_page"]["open"] == true);
    h.cmd(serde_json::json!({ "cmd": "online", "action": "search" }));
    let s = h.state_until("the results", |s| {
        s["online_page"]["results"]["files"]
            .as_array()
            .is_some_and(|f| !f.is_empty())
    });
    assert_eq!(
        s["online_page"]["results"]["files"][0]["name"], "Frieren - 01.ja.srt",
        "{s}"
    );
    assert!(
        fake.requests()
            .iter()
            .any(|r| r.target.contains("anilist_id=154587")),
        "{:?}",
        fake.requests()
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-PORT-001 (NFR-PORT-01): the same smoke test on X11, through Xwayland
#[test]
#[ignore = "L6: needs kwin_wayland with Xwayland, dbus-daemon and `cargo xtask fixtures`"]
fn on_x11_a_video_plays_and_a_word_is_looked_up() {
    let mut desk = Desktop::start_x11();
    desk.import_dictionaries(&["mini-ja"]);
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("first-frame");
    h.wait("cue-shown");
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    let s = h.state();
    assert_eq!(s["popups"][0]["query"], "食べました", "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-E2E-WORDS-001: the subtitles' words get their readings from the
// dictionaries, and a word made into a card is underlined at once
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_words_of_a_subtitle_get_readings_and_a_card_an_underline() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    nikomiru_anki::lapis::create(&nikomiru_anki::Client::new(&fake.url(), "").unwrap()).unwrap();
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[subtitles]\nfurigana = true\n\
         [anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    // the popup pauses on the cue
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    let s = h.state_until("the readings", |s| {
        s["subtitles"]["marks"][0]["readings"].is_array()
    });
    // 食べました: た over 食, nothing mined yet, no colours
    let marks = &s["subtitles"]["marks"][0];
    assert_eq!(marks["readings"], serde_json::json!([[0, 3, "た"]]), "{s}");
    assert_eq!(marks["mined"], serde_json::json!([]), "{s}");
    assert_eq!(marks["unknown"], serde_json::json!([]), "{s}");
    h.state_until("checked", |s| s["popups"][0]["cards"][0] == "add");
    h.cmd(serde_json::json!({ "cmd": "card", "level": 0, "entry": 0 }));
    h.wait("card-created");
    let s = h.state_until("the underline", |s| {
        s["subtitles"]["marks"][0]["mined"] == serde_json::json!([[0, 15]])
    });
    assert_eq!(s["subtitles"]["marks"][0]["readings"][0][2], "た", "{s}");
    if let Some(dir) = std::env::var_os("NIKOMIRU_SCREENSHOTS") {
        std::thread::sleep(Duration::from_millis(300));
        desk.capture(&std::path::Path::new(&dir).join("words.png"));
        h.key("Escape");
        h.key("KeyL");
        h.state_until("the list", |s| s["sub_list_open"] == true);
        std::thread::sleep(Duration::from_millis(500));
        desk.capture(&std::path::Path::new(&dir).join("words-list.png"));
        h.key("KeyL");
    }
    // turned off in the settings, without a restart
    h.cmd(serde_json::json!({
        "cmd": "settings",
        "tab": "subtitles",
        "save": "[subtitles]\nfurigana = false\nmark_mined = false\n",
    }));
    h.state_until("no marks", |s| s["subtitles"]["marks"][0].is_null());
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

/// Paused on the first line, 食べました, whatever the machine's speed,
/// with its popup open.
fn on_first_line(h: &mut support::Harness) {
    h.wait("cue-shown");
    h.key("Space");
    h.state_until("paused", |s| s["paused"] == true);
    let first = |s: &serde_json::Value| s["subtitles"]["visible"][0]["index"] == 0;
    for _ in 0..4 {
        if first(&h.state()) {
            break;
        }
        h.cmd(serde_json::json!({ "cmd": "key", "code": "ArrowLeft", "mods": ["Ctrl"] }));
        std::thread::sleep(Duration::from_millis(300));
    }
    // the step stops just before the line: a moment of play into it
    if !first(&h.state()) {
        h.key("Space");
        h.state_until("the first line", first);
        h.key("Space");
        h.state_until("paused again", |s| s["paused"] == true);
    }
    assert!(first(&h.state()), "{}", h.state());
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
}

// T-KNW-001, T-KNW-002, T-KNW-003, T-KNW-007, T-KNW-009: a word not
// known is underlined, makes its line i+1, counts in the score and is listed;
// once known, it is in the Statistics tab (T-KNW-010); marked known in the popup, its underline goes, and
// it stays known after a restart
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn a_word_marked_known_loses_its_colour_for_good() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[subtitles]\nword_colors = true\n",
    );
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    on_first_line(&mut h);
    // 食べました is one word, not known: the line has one new word
    let s = h.state_until("the colours", |s| {
        s["subtitles"]["marks"][0]["unknown"] == serde_json::json!([[0, 15]])
    });
    assert_eq!(s["subtitles"]["marks"][0]["plus_one"], true, "{s}");
    // T-KNW-007: every line counted, nothing known yet
    let s = h.state_until("the score", |s| s["subtitles"]["score"]["known"].is_u64());
    let score = &s["subtitles"]["score"];
    assert_eq!(
        (score["known"].as_u64(), score["clear"].as_u64()),
        (Some(0), Some(0)),
        "{s}"
    );
    assert!(score["lines"].as_u64() >= Some(2), "{s}");
    // T-KNW-009: the words of the subtitle listed, 食べる among them
    let eat = |s: &serde_json::Value| {
        s["subtitles"]["words"]
            .as_array()
            .and_then(|w| w.iter().find(|w| w["expression"] == "食べる").cloned())
    };
    let word = eat(&s).unwrap_or_else(|| panic!("{s}"));
    assert_eq!(
        (&word["count"], &word["status"]),
        (&serde_json::json!(1), &serde_json::json!("unknown"))
    );
    h.cmd(serde_json::json!({ "cmd": "word_status", "level": 0, "entry": 0, "status": "known" }));
    h.state_until("known", |s| s["subtitles"]["marks"][0].is_null());
    h.state_until("known in the list", |s| {
        eat(s).is_some_and(|w| w["status"] == "known")
    });
    // the first line has no new word left
    h.state_until("the score again", |s| {
        s["subtitles"]["score"]["clear"] == 1 && s["subtitles"]["score"]["known"] == 1
    });
    // T-KNW-010: one word known today, in the Statistics tab
    h.cmd(serde_json::json!({ "cmd": "library", "action": "statistics" }));
    // statistics read at start may be there already: the new ones replace them
    let s = h.state_until("the statistics", |s| {
        s["library_page"]["stats"]["words"].is_object()
    });
    assert_eq!(
        s["library_page"]["stats"]["words"],
        serde_json::json!({
            "known": 1, "learning": 0, "ignored": 0, "anki_known": 0, "known_today": 1
        }),
        "{s}"
    );
    h.cmd(serde_json::json!({ "cmd": "library", "action": "close" }));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    // the next time, still known
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    on_first_line(&mut h);
    // the line is split again: give it a moment, then still no mark
    std::thread::sleep(Duration::from_millis(500));
    let s = h.state();
    assert_eq!(s["subtitles"]["visible"][0]["index"], 0, "{s}");
    assert!(s["subtitles"]["marks"][0].is_null(), "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-KNW-008: the episodes of a series scored before they play, from the
// subtitle file next to each; one without any has no score
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_episodes_are_scored_before_they_play() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[subtitles]\nword_colors = true\n",
    );
    let root = desk.path("videos");
    let show = root.join("Show");
    std::fs::create_dir_all(&show).unwrap();
    std::os::unix::fs::symlink(fixture("av_basic.mkv"), show.join("Show - 01.mkv")).unwrap();
    std::os::unix::fs::symlink(fixture("av_noaudio.mp4"), show.join("Show - 02.mkv")).unwrap();
    std::fs::write(
        show.join("Show - 01.ja.srt"),
        "1\n00:00:02,000 --> 00:00:02,500\n食べました\n\n\
         2\n00:00:05,000 --> 00:00:05,500\n食べました\n",
    )
    .unwrap();
    let (mut app, mut h) = desk.launch();
    h.state_until("the page", |s| s["library_page"]["series"].is_array());
    h.cmd(serde_json::json!({ "cmd": "library", "action": "import", "path": root }));
    let s = h.state_until("the series", |s| {
        s["library_page"]["series"]
            .as_array()
            .is_some_and(|a| a.len() == 1)
    });
    let id = s["library_page"]["series"][0]["id"].as_u64().unwrap();
    h.cmd(serde_json::json!({ "cmd": "library", "action": "series", "id": id }));
    let s = h.state_until("the scores", |s| {
        let episodes = &s["library_page"]["open_series"]["episodes"];
        episodes.is_array() && episodes[0]["score"].is_object() && episodes[1]["score"].is_null()
    });
    let score = &s["library_page"]["open_series"]["episodes"][0]["score"];
    assert_eq!(
        score,
        &serde_json::json!({ "words": 2, "known": 0, "lines": 2, "clear": 0 }),
        "{s}"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-KNW-011, T-KNW-012: with 食べる known, the first line has no new word:
// it is hidden while it plays, and the pause at the end of a line skips it
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn help_comes_only_on_lines_with_a_new_word() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[subtitles]\nword_colors = true\n\
         known_lines = \"hidden\"\nauto_pause = true\nauto_pause_new_only = true\n",
    );
    let (mut app, mut h) = desk.launch_with(&["--", &fixture("av_basic.mkv")]);
    h.wait("first-frame");
    h.key("Space");
    h.state_until("the pause", |s| s["paused"] == true);
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("list.txt");
    std::fs::write(&list, "食べる\n").unwrap();
    h.cmd(serde_json::json!({ "cmd": "words", "action": "import", "path": list }));
    // every line split, 食べる known
    h.state_until("the score", |s| {
        s["subtitles"]["score"]["known"]
            .as_u64()
            .is_some_and(|n| n >= 1)
    });
    // back to the start: the first stop is the second line's end (5.5 s)
    let mut s = h.state();
    for _ in 0..3 {
        if s["auto_pause_end"] == 5_500 && time_pos(&s) < 1.5 {
            break;
        }
        h.key("ArrowLeft");
        std::thread::sleep(Duration::from_millis(300));
        s = h.state();
    }
    assert_eq!(s["auto_pause_end"], 5_500, "{s}");
    h.key("Space");
    // the first line plays hidden
    let s = h.state_until("the first line playing", |s| {
        s["subtitles"]["visible"][0]["index"] == 0 && s["paused"] == false
    });
    assert_eq!(s["subtitles"]["obscure"], "hidden", "{s}");
    // and the stop comes at the second line's end, which has new words
    let s = h.state_until("the stop", |s| s["paused"] == true && time_pos(s) > 2.0);
    assert!((time_pos(&s) - 5.5).abs() < 0.15, "{s}");
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-LKP-062: the accent of a word of a real subtitle, from a pitch
// dictionary, over it
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_words_carry_the_colour_of_their_accent() {
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja", "mini-pitch"]);
    desk.write_config(
        "[player]\nmpv_options = { ao = \"null\" }\n[subtitles]\npitch_colors = true\n",
    );
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    on_first_line(&mut h);
    // 食べる: a verb with its downstep on the second mora
    h.state_until("the accent", |s| {
        s["subtitles"]["marks"][0]["pitch"] == serde_json::json!([[0, 15, "kifuku"]])
    });
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-KNW-005, T-KNW-006: the known words of a deck read from Anki at
// start; a word list imported over them; the words exported
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn known_words_come_from_anki_and_from_a_list() {
    use nikomiru_anki::fake::FakeAnki;
    let fake = FakeAnki::start().unwrap();
    let client = nikomiru_anki::Client::new(&fake.url(), "").unwrap();
    nikomiru_anki::lapis::create(&client).unwrap();
    let note = nikomiru_anki::Note {
        deck: "Lapis".into(),
        model: "Lapis".into(),
        fields: vec![("Expression".into(), "食べる".into())],
        tags: Vec::new(),
        scope: nikomiru_anki::DuplicateScope::Deck,
    };
    let id = client.add_note(&note, true).unwrap();
    if let Some(n) = fake.collection().notes.iter_mut().find(|n| n.id == id) {
        n.interval = 30;
    }
    let mut desk = Desktop::start();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(&format!(
        "[player]\nmpv_options = {{ ao = \"null\" }}\n[subtitles]\nword_colors = true\n\
         known_decks = [\"Lapis\"]\n[anki]\nurl = \"{}\"\n",
        fake.url()
    ));
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    on_first_line(&mut h);
    // 食べる is mature in Anki: known, not marked
    h.state_until("known from Anki", |s| s["subtitles"]["marks"][0].is_null());
    // a list says it is not known after all
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("list.csv");
    std::fs::write(&list, "食べる,たべる,unknown\n猫\n").unwrap();
    h.cmd(serde_json::json!({ "cmd": "words", "action": "import", "path": list }));
    h.state_until("unknown again", |s| {
        s["subtitles"]["marks"][0]["unknown"] == serde_json::json!([[0, 15]])
    });
    let out = dir.path().join("words.csv");
    h.cmd(serde_json::json!({ "cmd": "words", "action": "export", "path": out }));
    let written = support::until(Duration::from_secs(5), "the export", || {
        std::fs::read_to_string(&out).ok()
    });
    assert_eq!(
        written,
        "expression,reading,status\n猫,,known\n食べる,たべる,unknown\n"
    );
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}

// T-A11Y-002: every page's controls named for a screen reader: the popup,
// each tab of the settings, the library and its statistics
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon, at-spi2-core and `cargo xtask fixtures`"]
fn a_screen_reader_finds_every_page_named() {
    let mut desk = Desktop::start();
    let a11y = desk.start_accessibility();
    desk.import_dictionaries(&["mini-ja"]);
    desk.write_config(
        "[general]\nui_language = \"en\"\n[player]\nmpv_options = { ao = \"null\" }\n",
    );
    let (mut app, mut h) = desk.launch();
    h.open(&fixture("av_basic.mkv"));
    h.wait("file-loaded");
    h.wait("cue-shown");
    const CONTROLS: [u32; 5] = [7, 11, 43, 44, 51];
    let mut unnamed: Vec<String> = Vec::new();
    // each page with a control it must show, so that its tree is there
    let look = |page: &str, expected: &str, unnamed: &mut Vec<String>| {
        std::thread::sleep(Duration::from_millis(700));
        let tree = accessible_tree(&a11y);
        if !tree.iter().any(|(_, name)| name == expected) {
            unnamed.push(format!("{page}: no {expected:?} in {tree:?}"));
        }
        let n = tree
            .iter()
            .filter(|(role, name)| CONTROLS.contains(role) && name.trim().is_empty())
            .count();
        if n > 0 {
            unnamed.push(format!("{page}: {n} unnamed in {tree:?}"));
        }
    };
    h.cmd(serde_json::json!({ "cmd": "click_grapheme", "layer": "main", "cue_index": 0, "grapheme_index": 0 }));
    h.wait("popup-rendered");
    look("popup", "↻ Replay", &mut unnamed);
    h.key("Escape");
    for (tab, expected) in [
        ("general", "Save"),
        ("player", "Apply"),
        ("subtitles", "Reset"),
        ("services", "Show the keys and the password"),
        ("dictionaries", "Import…"),
        ("lookup", "Save"),
        ("audio", "Add a source"),
        ("anki", "Test the connection"),
        ("shortcuts", "Add a key to Play/pause"),
        ("advanced", "Copy"),
        ("about", "GPL-3.0-only"),
    ] {
        h.cmd(serde_json::json!({ "cmd": "settings", "tab": tab }));
        h.state_until("the tab", |s| s["settings_tab"] == tab);
        look(tab, expected, &mut unnamed);
    }
    h.cmd(serde_json::json!({ "cmd": "settings", "tab": "close" }));
    h.cmd(serde_json::json!({ "cmd": "library", "action": "open" }));
    h.state_until("the library", |s| s["library_page"]["open"] == true);
    look("library", "Add folder…", &mut unnamed);
    h.cmd(serde_json::json!({ "cmd": "library", "action": "statistics" }));
    h.state_until("the statistics", |s| s["library_page"]["stats"].is_object());
    look("statistics", "Export CSV…", &mut unnamed);
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
    assert!(unnamed.is_empty(), "{}", unnamed.join("\n\n"));
}
