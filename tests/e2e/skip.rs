// SPDX-License-Identifier: GPL-3.0-only

//! PLY-025: the opening and the ending, from AniSkip once it is turned on.

use std::time::Duration;

use nikomiru_online::fake::{FakeOnline, FakeSeries};
use serde_json::{Value, json};

use crate::support::{Desktop, exit_status, fixture};
use crate::time_pos;

// T-PLY-025
#[test]
#[ignore = "L6: needs kwin_wayland, dbus-daemon and `cargo xtask fixtures`"]
fn the_opening_is_skipped_only_when_known_and_wanted() {
    let fake = FakeOnline::start().unwrap();
    fake.data().series.push(FakeSeries {
        anilist_id: 11,
        mal_id: 22,
        romaji: "Show".into(),
        episodes: Some(12),
        ..FakeSeries::default()
    });
    let part =
        |kind: &str, start: f64, length: f64| (kind.to_string(), start, start + 90.0, length);
    fake.data().skips.insert(
        (22, 2),
        vec![
            part("op", 5.0, 600.0),
            // another cut of the episode
            part("ed", 480.0, 640.0),
        ],
    );
    let asked = || {
        fake.requests()
            .iter()
            .filter(|r| r.target.contains("skip-times"))
            .map(|r| r.target.clone())
            .collect::<Vec<_>>()
    };
    let mut desk = Desktop::start();
    let config = |on: bool| {
        format!(
            "[player]\nmpv_options = {{ ao = \"null\" }}\n\
             [online]\naniskip = {on}\naniskip_url = \"{}\"\nanilist_url = \"{}\"\n",
            fake.aniskip_url(),
            fake.anilist_url()
        )
    };
    desk.write_config(&config(false));
    let root = desk.path("videos");
    let video = root.join("Show/Show - 02.mkv");
    std::fs::create_dir_all(video.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(fixture("av_long.mkv"), &video).unwrap();
    let video = video.to_string_lossy().into_owned();

    // off, as it is by default: identified, and nothing asked
    let (mut app, mut h) = desk.launch();
    h.state_until("the page", |s| s["library_page"]["series"].is_array());
    h.cmd(json!({ "cmd": "library", "action": "import", "path": root }));
    let s = h.state_until("the series", |s| {
        s["library_page"]["series"]
            .as_array()
            .is_some_and(|a| a.len() == 1)
    });
    let id = s["library_page"]["series"][0]["id"].clone();
    h.cmd(json!({ "cmd": "library", "action": "series", "id": id }));
    h.state_until("its episodes", |s| {
        s["library_page"]["open_series"]["episodes"].is_array()
    });
    h.cmd(json!({ "cmd": "library", "action": "identify", "id": id }));
    h.state_until("identified", |s| {
        s["library_page"]["series_info"]["anilist_id"] == 11
    });
    h.open(&video);
    h.state_until("playing past the start", |s| time_pos(s) > 6.0);
    assert!(asked().is_empty(), "{:?}", asked());
    assert_eq!(h.state()["skip"]["marks"], json!([]));
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());

    // on: the opening is offered; the other cut's ending is not known
    desk.write_config(&config(true));
    let (mut app, mut h) = desk.launch();
    h.open(&video);
    let known = |s: &Value| s["skip"]["marks"] == json!([["opening", 5_000, 95_000]]);
    h.state_until("the opening", known);
    assert_eq!(
        asked(),
        ["/aniskip/v2/skip-times/22/2?types=op&types=ed&episodeLength=0"]
    );
    let s = h.state_until("the button", |s| s["skip"]["offered"] == 5_000);
    assert!(time_pos(&s) < 60.0, "not by itself: {s}");
    if let Ok(dir) = std::env::var("NIKOMIRU_SHOTS") {
        desk.capture(&std::path::Path::new(&dir).join("skip.png"));
    }
    h.cmd(json!({ "cmd": "skip", "action": "now" }));
    h.state_until("its end", |s| time_pos(s) >= 94.9);

    // by itself, once: back in it, it plays
    h.cmd(
        json!({ "cmd": "settings", "tab": "general", "save": "[player]\nskip_marks = \"auto\"\n" }),
    );
    h.cmd(json!({ "cmd": "settings", "tab": "close" }));
    for _ in 0..40 {
        h.key("ArrowLeft");
    }
    h.state_until("before the opening", |s| time_pos(s) < 5.0);
    let s = h.state_until("skipped by itself", |s| time_pos(s) >= 94.9);
    assert_eq!(s["skip"]["back"], 5_000, "{s}");
    h.cmd(json!({ "cmd": "skip", "action": "back" }));
    h.state_until("the opening plays", |s| {
        (6.0..60.0).contains(&time_pos(s)) && s["skip"]["offered"] == 5_000
    });

    // off for this video, also at the next opening, with nothing asked again
    h.cmd(json!({ "cmd": "skip", "action": "off" }));
    h.state_until("no button", |s| s["skip"]["offered"].is_null());
    h.open(&video);
    let s = h.state_until("open again", |s| s["skip"]["marks"] != json!([]));
    assert_eq!(s["skip"]["off"], true, "{s}");
    assert_eq!(asked().len(), 1, "the answer is kept: {:?}", asked());
    h.quit();
    assert!(exit_status(&mut app, Duration::from_secs(15)).success());
}
