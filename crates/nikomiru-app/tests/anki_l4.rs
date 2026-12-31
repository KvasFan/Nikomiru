// SPDX-License-Identifier: GPL-3.0-only

//! L4: the `anki` worker against the fake AnkiConnect, with real dictionaries
//! and a real ffmpeg, a frame drawn by ffmpeg instead of mpv (T-ANK-003,
//! T-ANK-030, T-ANK-034…T-ANK-038).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime};

use nikomiru_anki::fake::{Behaviour, FakeAnki};
use nikomiru_anki::{Client, lapis};
use nikomiru_app::anki::{Anki, Parts, STALE_MEDIA};
use nikomiru_core::config::AnkiConfig;
use nikomiru_core::{Cancel, ManualClock};
use nikomiru_library::{DictionaryManager, Library};
use nikomiru_ui::i18n::Translator;
use nikomiru_ui::mining::{
    AnkiService, BrowseTarget, CardAction, CheckRequest, FrameChoice, LaterCard, LaterSent,
    MineFailure, MineRequest, Mined, PendingFrame,
};
use serde_json::json;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/fixtures")
        .join(name)
}

struct Setup {
    _dir: tempfile::TempDir,
    fake: FakeAnki,
    anki: Anki,
    clock: Arc<ManualClock>,
    library: Arc<Library>,
    /// The folder of the media.
    mining: PathBuf,
    /// The folder of the review's media.
    review: PathBuf,
}

fn setup(config: impl FnOnce(&mut AnkiConfig)) -> Setup {
    setup_in(tempfile::tempdir().unwrap(), config)
}

fn setup_in(dir: tempfile::TempDir, config: impl FnOnce(&mut AnkiConfig)) -> Setup {
    let fake = FakeAnki::start().unwrap();
    lapis::create(&Client::new(&fake.url(), "").unwrap()).unwrap();
    fake.clear_requests();
    let library = Arc::new(Library::open(&dir.path().join("library.redb")).unwrap());
    let clock = Arc::new(ManualClock::new(SystemTime::UNIX_EPOCH));
    let manager = DictionaryManager::open(
        Arc::clone(&library),
        dir.path().join("dicts"),
        clock.clone(),
        "ja",
    )
    .unwrap();
    for name in ["mini-ja", "mini-freq"] {
        manager
            .import(
                &fixture(&format!("dicts/{name}.zip")),
                None,
                &Cancel::new(),
                |_| {},
            )
            .unwrap();
    }
    let mut anki = AnkiConfig {
        url: fake.url(),
        ..AnkiConfig::default()
    };
    config(&mut anki);
    let mining = dir.path().join("cache/mining");
    let review = dir.path().join("review");
    let service = Anki::start(Parts {
        config: anki,
        ffmpeg: String::new(),
        translator: Translator::from_setting("en", |_| None),
        dictionaries: Some(Arc::new(manager)),
        max_results: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(10)),
        cache_dir: mining.clone(),
        library: Some(Arc::clone(&library)),
        review_dir: review.clone(),
        later_dir: dir.path().join("later"),
        clock: clock.clone(),
    });
    Setup {
        _dir: dir,
        fake,
        anki: service,
        clock,
        library,
        mining,
        review,
    }
}

fn request(video: &str, audio: Option<i64>, action: CardAction) -> MineRequest {
    MineRequest {
        composition: Default::default(),
        picture: None,
        query: "食べました".into(),
        entry: 0,
        expression: "食べる".into(),
        reading: "たべる".into(),
        matched: "食べました".into(),
        sentence: "食べました".into(),
        offset: Some(0),
        video: fixture(video),
        audio_input: fixture(video),
        audio_stream: audio,
        clip: Some((1_880, 2_700)),
        position_ms: 2_000,
        uid: Some("video/av_basic".into()),
        title: "av_basic".into(),
        action,
        frame: FrameChoice::Click,
        audio: true,
    }
}

/// The frame of the click, drawn by ffmpeg where the session has mpv save it.
fn frame(s: &Setup) -> PendingFrame {
    let path = s
        .mining
        .join(format!("{}.png", nikomiru_anki::link::new_source_id()));
    let target = path.clone();
    PendingFrame::new(
        path,
        Box::new(move |_| {
            std::fs::create_dir_all(target.parent().unwrap()).map_err(|e| e.to_string())?;
            let status = std::process::Command::new("ffmpeg")
                .args(["-nostdin", "-loglevel", "error", "-y", "-f", "lavfi", "-i"])
                .arg("color=c=red:s=320x180")
                .args(["-frames:v", "1"])
                .arg(&target)
                .status()
                .map_err(|e| e.to_string())?;
            status
                .success()
                .then_some(())
                .ok_or_else(|| "ffmpeg".into())
        }),
    )
}

/// A frame the player could not save.
fn no_frame(s: &Setup) -> PendingFrame {
    PendingFrame::new(
        s.mining.join("never.png"),
        Box::new(|_| Err("the player stopped".into())),
    )
}

fn mine_with(s: &Setup, r: MineRequest, frame: Option<PendingFrame>) -> Result<Mined, MineFailure> {
    let (tx, rx) = mpsc::channel();
    s.anki
        .mine(r, frame, Box::new(move |result| tx.send(result).unwrap()));
    let result = rx.recv_timeout(Duration::from_secs(60)).unwrap();
    // nothing of the attempt is left behind (ADR 0007 §20)
    let left: Vec<PathBuf> = std::fs::read_dir(&s.mining)
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    assert!(left.is_empty(), "{left:?}");
    result
}

fn mine(s: &Setup, r: MineRequest) -> Result<Mined, MineFailure> {
    mine_with(s, r, Some(frame(s)))
}

fn check(s: &Setup, words: &[(&str, &str)]) -> Option<Vec<bool>> {
    let (tx, rx) = mpsc::channel();
    let entries = words
        .iter()
        .map(|(e, r)| ((*e).to_string(), (*r).to_string()))
        .collect();
    s.anki.check(
        CheckRequest { entries },
        Box::new(move |r| tx.send(r).unwrap()),
    );
    rx.recv_timeout(Duration::from_secs(30)).unwrap()
}

fn browse(s: &Setup, target: BrowseTarget) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    s.anki
        .browse(target, Box::new(move |r| tx.send(r).unwrap()));
    rx.recv_timeout(Duration::from_secs(30)).unwrap()
}

fn send_later(s: &Setup) -> LaterSent {
    let (tx, rx) = mpsc::channel();
    s.anki.send_later(Box::new(move |r| tx.send(r).unwrap()));
    rx.recv_timeout(Duration::from_secs(60)).unwrap()
}

fn later(s: &Setup) -> Vec<LaterCard> {
    let (tx, rx) = mpsc::channel();
    s.anki.later(Box::new(move |r| tx.send(r).unwrap()));
    rx.recv_timeout(Duration::from_secs(30)).unwrap()
}

fn forget_later(s: &Setup, id: &str) -> Vec<LaterCard> {
    let (tx, rx) = mpsc::channel();
    s.anki
        .forget_later(id.to_string(), Box::new(move |r| tx.send(r).unwrap()));
    rx.recv_timeout(Duration::from_secs(30)).unwrap()
}

/// A field of the only note.
fn field(s: &Setup, name: &str) -> String {
    let anki = s.fake.collection();
    let note = anki.notes.last().unwrap();
    note.fields
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.clone())
        .unwrap()
}

// T-ANK-034
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn the_frame_of_the_click_is_the_picture_and_ffmpeg_stands_in_for_a_failed_one() {
    let s = setup(|_| {});
    mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    let picture = field(&s, "Picture");
    assert!(
        picture.starts_with(r#"<img src="nikomiru_"#) && picture.ends_with(r#".jpg">"#),
        "{picture}"
    );
    // the player could not give the frame: the same moment, from the file
    s.fake.collection().notes.clear();
    mine_with(
        &s,
        request("av_basic.mkv", Some(1), CardAction::Add),
        Some(no_frame(&s)),
    )
    .unwrap();
    assert!(
        field(&s, "Picture").starts_with(r#"<img src="nikomiru_"#),
        "{}",
        field(&s, "Picture")
    );
    // never asked of it: the card is still made, without a picture
    s.fake.collection().notes.clear();
    mine_with(&s, request("av_basic.mkv", Some(1), CardAction::Add), None).unwrap();
    assert_eq!(field(&s, "Picture"), "");
}

// T-ANK-040, T-ANK-041: the picture taken from the video at the start of
// the sentence, no audio, two lines; or no picture
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn an_advanced_card_has_the_picture_and_audio_chosen() {
    let s = setup(|_| {});
    let mut r = request("av_basic.mkv", Some(1), CardAction::Add);
    r.frame = FrameChoice::At(1_000);
    r.audio = false;
    r.sentence = "前の行\n食べました".into();
    r.offset = Some("前の行\n".len());
    // the frame of the click is not used: it goes too
    mine(&s, r).unwrap();
    let picture = field(&s, "Picture");
    assert!(picture.starts_with(r#"<img src="nikomiru_"#), "{picture}");
    assert_eq!(field(&s, "SentenceAudio"), "");
    assert_eq!(field(&s, "Sentence"), "前の行<br><b>食べました</b>");
    // a video without audio makes a card when its audio is left out
    s.fake.collection().notes.clear();
    let mut r = request("av_noaudio.mp4", None, CardAction::Add);
    r.audio = false;
    r.frame = FrameChoice::None;
    mine(&s, r).unwrap();
    assert_eq!(field(&s, "Picture"), "");
}

// T-ANK-035
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn without_audio_there_is_no_card() {
    let s = setup(|_| {});
    // no audio track
    let failure = mine(&s, request("av_noaudio.mp4", None, CardAction::Add)).unwrap_err();
    assert!(failure.message.contains("audio"), "{}", failure.message);
    // a track ffmpeg cannot cut
    let failure = mine(&s, request("av_noaudio.mp4", Some(1), CardAction::Add)).unwrap_err();
    assert!(failure.message.contains("audio"), "{}", failure.message);
    assert!(!s.fake.actions().contains(&"addNote".to_string()));
    assert!(s.fake.collection().media.is_empty());
    // a cue of no length gives no audio
    let mut empty = request("av_basic.mkv", Some(1), CardAction::Add);
    empty.clip = Some((2_000, 2_000));
    assert!(mine(&s, empty).is_err());
    assert!(s.fake.collection().notes.is_empty());
}

// T-ANK-033: an external audio track is cut from its own file
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn the_sentence_audio_comes_from_the_track_heard() {
    let s = setup(|_| {});
    let mut r = request("av_noaudio.mp4", Some(1), CardAction::Add);
    // av_basic.mkv stands for the external file: its stream 1 is audio
    r.audio_input = fixture("av_basic.mkv");
    mine(&s, r).unwrap();
    assert!(
        field(&s, "SentenceAudio").starts_with("[sound:nikomiru_"),
        "{}",
        field(&s, "SentenceAudio")
    );
}

// T-ANK-036, T-ANK-039
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn a_refused_note_takes_back_only_its_new_media() {
    let s = setup(|_| {});
    let made = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    assert!(s.library.mined_card(made.note_id).unwrap().is_some());
    let media: Vec<String> = s.fake.collection().media.keys().cloned().collect();
    assert_eq!(media.len(), 2, "{media:?}");
    // the same card again: a duplicate; the media were there, so they stay
    let failure = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap_err();
    assert!(failure.duplicate, "{}", failure.message);
    assert_eq!(
        s.fake
            .collection()
            .media
            .keys()
            .cloned()
            .collect::<Vec<_>>(),
        media
    );
    // another track: new audio, refused by Anki, deleted again
    s.fake.clear_requests();
    let failure = mine(&s, request("av_basic.mkv", Some(2), CardAction::Add)).unwrap_err();
    assert!(failure.duplicate);
    let actions = s.fake.actions();
    assert_eq!(
        actions.iter().filter(|a| *a == "deleteMediaFile").count(),
        1,
        "{actions:?}"
    );
    assert_eq!(s.fake.collection().media.len(), 2);
}

// T-ANK-036: the name Anki gives a file is the one in the fields
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn the_fields_name_the_media_as_anki_stored_them() {
    let s = setup(|_| {});
    s.fake.on(
        "storeMediaFile",
        Behaviour::Json(json!({"result": "nikomiru_renamed.m4a", "error": null})),
    );
    mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    let requests = s.fake.requests();
    let first = requests
        .iter()
        .find(|r| r["action"] == "storeMediaFile")
        .unwrap();
    let asked = first["params"]["filename"].as_str().unwrap();
    let anki = s.fake.collection();
    let fields = &anki.notes[0].fields;
    assert!(
        fields
            .iter()
            .any(|(_, v)| v.contains("nikomiru_renamed.m4a")),
        "{fields:?}"
    );
    assert!(!fields.iter().any(|(_, v)| v.contains(asked)), "{asked}");
}

// T-ANK-003, T-ANK-030
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn an_unknown_outcome_keeps_the_media_and_pauses_the_checks() {
    let s = setup(|_| {});
    // Anki adds the note, the reply is lost
    s.fake.on("addNote", Behaviour::ApplyThenClose);
    let failure = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap_err();
    assert!(
        failure.message.contains("did not confirm"),
        "{}",
        failure.message
    );
    let actions = s.fake.actions();
    assert_eq!(
        actions.iter().filter(|a| *a == "addNote").count(),
        1,
        "never twice"
    );
    assert!(
        !actions.contains(&"deleteMediaFile".to_string()),
        "{actions:?}"
    );
    {
        let anki = s.fake.collection();
        assert_eq!((anki.notes.len(), anki.media.len()), (1, 2));
    }
    // the checks wait 30 s
    s.fake.clear_requests();
    assert_eq!(check(&s, &[("食べる", "たべる")]), None);
    assert!(s.fake.requests().is_empty(), "paused");
    s.clock.advance(Duration::from_secs(31));
    assert_eq!(check(&s, &[("食べる", "たべる")]), Some(vec![true]));

    // a proxy's error, or a reply that is not AnkiConnect's: unknown as well
    for behaviour in [Behaviour::Status(502), Behaviour::Body("<html>".into())] {
        s.fake.collection().notes.clear();
        s.fake.clear_requests();
        s.fake.on("addNote", behaviour);
        let failure = mine(&s, request("av_basic.mkv", Some(2), CardAction::Add)).unwrap_err();
        assert!(
            failure.message.contains("did not confirm"),
            "{}",
            failure.message
        );
        assert!(!s.fake.actions().contains(&"deleteMediaFile".to_string()));
    }
    // a proxy that refuses: nothing reached Anki, the new media go
    s.fake.on("addNote", Behaviour::Status(403));
    s.fake.clear_requests();
    let mut other_clip = request("av_basic.mkv", Some(1), CardAction::Add);
    other_clip.clip = Some((1_000, 2_000));
    let failure = mine(&s, other_clip).unwrap_err();
    assert!(failure.message.contains("HTTP 403"), "{}", failure.message);
    assert_eq!(
        s.fake
            .actions()
            .iter()
            .filter(|a| *a == "deleteMediaFile")
            .count(),
        1
    );
}

// T-ANK-037
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn an_overwrite_writes_every_field_and_refuses_another_note_type() {
    let s = setup(|_| {});
    let made = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    let client = Client::new(&s.fake.url(), "").unwrap();
    client
        .update_note_fields(made.note_id, &[("Hint".into(), "old hint".into())])
        .unwrap();
    let audio = field(&s, "SentenceAudio");
    let again = mine(
        &s,
        request("av_basic.mkv", Some(2), CardAction::Overwrite(made.note_id)),
    )
    .unwrap();
    assert_eq!((again.note_id, again.overwritten), (made.note_id, true));
    assert_eq!(s.fake.collection().notes.len(), 1);
    assert_eq!(field(&s, "Hint"), "", "unmapped fields are emptied");
    assert_ne!(field(&s, "SentenceAudio"), audio, "the other track");
    assert_eq!(field(&s, "Expression"), "食べる");
    // a note of another type is not overwritten
    let other = client
        .add_note(
            &nikomiru_anki::Note {
                deck: "Default".into(),
                model: "Basic".into(),
                fields: vec![("Front".into(), "x".into())],
                tags: Vec::new(),
                scope: nikomiru_anki::DuplicateScope::Deck,
            },
            false,
        )
        .unwrap();
    let failure = mine(
        &s,
        request("av_basic.mkv", Some(1), CardAction::Overwrite(other)),
    )
    .unwrap_err();
    assert!(failure.message.contains("Basic"), "{}", failure.message);
}

// T-ANK-037: the media go back only while the note is as it was
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn an_overwrite_cut_short_keeps_the_media_the_note_may_use() {
    let s = setup(|_| {});
    let made = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    let overwrite = |track| {
        request(
            "av_basic.mkv",
            Some(track),
            CardAction::Overwrite(made.note_id),
        )
    };
    // Anki refuses the fields: the note is as it was, the new audio goes
    s.fake.on(
        "updateNoteFields",
        Behaviour::Json(
            json!({"result": null, "error": "close the affected editor and try again"}),
        ),
    );
    s.fake.clear_requests();
    let failure = mine(&s, overwrite(2)).unwrap_err();
    assert!(
        failure.message.contains("Close Anki"),
        "{}",
        failure.message
    );
    let actions = s.fake.actions();
    assert_eq!(
        actions.iter().filter(|a| *a == "deleteMediaFile").count(),
        1,
        "{actions:?}"
    );
    // the fields are written, the tags fail: the media stay
    s.fake.on("addTags", Behaviour::Status(503));
    s.fake.clear_requests();
    let failure = mine(&s, overwrite(2)).unwrap_err();
    assert!(
        failure.message.contains("did not confirm the overwrite"),
        "{}",
        failure.message
    );
    assert!(!s.fake.actions().contains(&"deleteMediaFile".to_string()));
    assert_eq!(s.fake.collection().media.len(), 3);
    // the reply to the fields is lost: they may be written, the media stay
    s.fake.collection().media.clear();
    s.fake.on("updateNoteFields", Behaviour::ApplyThenClose);
    s.fake.on("updateNoteFields", Behaviour::ApplyThenClose);
    s.fake.clear_requests();
    let failure = mine(&s, overwrite(1)).unwrap_err();
    assert!(
        failure.message.contains("did not confirm the overwrite"),
        "{}",
        failure.message
    );
    assert!(!s.fake.actions().contains(&"deleteMediaFile".to_string()));
}

// T-ANK-030, T-ANK-038
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn checks_find_cards_pause_after_a_failure_and_open_in_anki() {
    let s = setup(|_| {});
    assert_eq!(check(&s, &[("食べる", "たべる")]), Some(vec![false]));
    let made = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    assert_eq!(
        check(&s, &[("食べる", "たべる"), ("猫", "ねこ")]),
        Some(vec![true, false])
    );
    // a transport error: no checks for 30 s
    s.fake.then(Behaviour::Status(500));
    assert_eq!(check(&s, &[("食べる", "たべる")]), None);
    s.fake.clear_requests();
    assert_eq!(check(&s, &[("食べる", "たべる")]), None);
    assert!(s.fake.requests().is_empty(), "paused");
    // any answer ends the pause: Open in Anki on the note
    browse(&s, BrowseTarget::Note(made.note_id)).unwrap();
    assert_eq!(check(&s, &[("食べる", "たべる")]), Some(vec![true]));
    // or 30 s
    s.fake.then(Behaviour::Status(500));
    assert_eq!(check(&s, &[("食べる", "たべる")]), None);
    s.clock.advance(Duration::from_secs(31));
    assert_eq!(check(&s, &[("食べる", "たべる")]), Some(vec![true]));
    // Open in Anki on the word: through dupe: for every note type, in the deck
    s.fake.clear_requests();
    browse(
        &s,
        BrowseTarget::Word {
            expression: "食べる".into(),
            reading: "たべる".into(),
        },
    )
    .unwrap();
    let browsed = s.fake.collection().browsed.clone();
    assert_eq!(browsed[0], format!("nid:{}", made.note_id));
    assert_eq!(browsed[1], format!("nid:{}", made.note_id));
    let queries = s.fake.requests();
    let find = queries.iter().find(|r| r["action"] == "findNotes").unwrap();
    let query = find["params"]["query"].as_str().unwrap();
    let models = s.fake.collection().models.len();
    assert_eq!(query.matches("\"dupe:").count(), models, "{query}");
    assert!(query.ends_with(r#" "deck:Lapis""#), "{query}");
}

// T-ANK-030, PRV-001: an AnkiConnect elsewhere is asked only on a click
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn an_anki_on_another_computer_is_never_checked() {
    // 0.0.0.0 is not a loopback address, yet Linux connects it to this one
    let s = setup(|c| c.url = c.url.replace("127.0.0.1", "0.0.0.0"));
    assert_eq!(check(&s, &[("食べる", "たべる")]), None);
    assert!(s.fake.requests().is_empty());
    // the click goes through
    mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
}

// T-REV-001: cards made in Nikomiru's review, Anki never asked
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn cards_can_go_to_the_review_instead_of_anki() {
    let s = setup(|c| {
        c.destination = "nikomiru".into();
        // an animated picture is shown as a still one
        c.image_format = "webp-animated".into();
    });
    assert_eq!(check(&s, &[("食べる", "たべる")]), Some(vec![false]));
    let mined = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    assert_eq!(mined.deck, "Nikomiru's review");
    assert!(!mined.overwritten);
    let card = s.library.review_card(mined.note_id).unwrap().unwrap();
    assert_eq!(
        (card.expression.as_str(), card.reading.as_str()),
        ("食べる", "たべる")
    );
    assert_eq!(card.word, Some((0, "食べました".len() as u32)));
    assert_eq!((card.start_ms, card.end_ms), (1_880, 2_700));
    assert!(!card.glossaries.is_empty(), "the meanings as text");
    assert!(card.glossaries.iter().all(|(_, t)| !t.contains('<')));
    let audio = card.audio.clone().unwrap();
    let picture = card.picture.clone().unwrap();
    assert!(audio.ends_with(".m4a"), "{audio}");
    assert!(picture.ends_with(".webp"), "{picture}");
    assert!(s.review.join(&audio).exists() && s.review.join(&picture).exists());
    assert_eq!(check(&s, &[("食べる", "たべる")]), Some(vec![true]));
    assert!(
        s.library.mined_expressions().unwrap().contains("食べる"),
        "underlined in the subtitles (LKP-061)"
    );
    // an overwrite keeps the card's place, and drops what it no longer uses
    let mut again = request(
        "av_basic.mkv",
        Some(1),
        CardAction::Overwrite(mined.note_id),
    );
    again.clip = Some((1_880, 2_400));
    let overwritten = mine(&s, again).unwrap();
    assert!(overwritten.overwritten);
    assert_eq!(overwritten.note_id, mined.note_id);
    let card = s.library.review_card(mined.note_id).unwrap().unwrap();
    assert_eq!(card.end_ms, 2_400);
    let new_audio = card.audio.unwrap();
    assert_ne!(new_audio, audio);
    assert!(!s.review.join(&audio).exists(), "the old clip went");
    assert!(s.review.join(&new_audio).exists());
    assert!(s.review.join(&picture).exists(), "the same picture stays");
    assert!(browse(&s, BrowseTarget::Note(mined.note_id)).is_err());
    assert!(s.fake.requests().is_empty(), "Anki was never asked");
}

// T-ANK-044: cards kept for later, sent in order; a duplicate stays with
// its reason and the next one is still sent
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn cards_kept_for_later_go_to_anki_when_sent() {
    let s = setup(|c| c.destination = "anki-later".into());
    let first = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    assert_eq!((first.kept, first.note_id), (Some(1), 0));
    let second = mine(&s, request("av_basic.mkv", Some(2), CardAction::Add)).unwrap();
    assert_eq!(second.kept, Some(2));
    assert!(s.fake.requests().is_empty(), "{:?}", s.fake.actions());
    assert!(s.fake.collection().notes.is_empty());
    let kept = later(&s);
    assert_eq!(kept.len(), 2);
    assert!(kept.iter().all(|c| c.expression == "食べる" && !c.damaged));

    // the first goes; the second is the same word: a duplicate, kept
    let sent = send_later(&s);
    assert_eq!((sent.sent, sent.failed), (1, 1), "{sent:?}");
    assert_eq!(sent.cards.len(), 1);
    assert_eq!(sent.cards[0].id, kept[1].id);
    assert!(sent.cards[0].problem.is_some());
    assert_eq!(sent.first_problem, sent.cards[0].problem);
    let note_id = s.fake.collection().notes[0].id;
    assert_eq!(field(&s, "Sentence"), "<b>食べました</b>");
    assert!(field(&s, "SentenceAudio").starts_with("[sound:nikomiru_"));
    assert!(field(&s, "Picture").starts_with(r#"<img src="nikomiru_"#));
    assert!(field(&s, "Glossary").contains("to eat"));
    assert_eq!(s.fake.collection().media.len(), 2);
    assert!(s.library.mined_card(note_id).unwrap().is_some(), "ANK-039");

    // Add anyway is kept as such: it goes after the duplicate
    let anyway = mine(&s, request("av_basic.mkv", Some(1), CardAction::AddAnyway)).unwrap();
    assert_eq!(anyway.kept, Some(2));
    let sent = send_later(&s);
    assert_eq!((sent.sent, sent.failed), (1, 1), "{sent:?}");
    assert_eq!(s.fake.collection().notes.len(), 2);
    // the duplicate removed: nothing is left
    assert!(forget_later(&s, &kept[1].id).is_empty());
    let left: Vec<PathBuf> = std::fs::read_dir(s._dir.path().join("later"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert!(left.is_empty(), "{left:?}");

    // overwriting the last card still asks Anki at once
    let overwritten = mine(
        &s,
        request("av_basic.mkv", Some(1), CardAction::Overwrite(note_id)),
    )
    .unwrap();
    assert!(overwritten.overwritten && overwritten.kept.is_none());
    assert!(later(&s).is_empty());
}

// ADR 0007 §20: what an attempt cut short left is removed at the next start
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn old_media_are_swept_at_start() {
    let dir = tempfile::tempdir().unwrap();
    let mining = dir.path().join("cache/mining");
    std::fs::create_dir_all(&mining).unwrap();
    let (old, new) = (mining.join("old.png"), mining.join("new.png"));
    std::fs::write(&old, b"x").unwrap();
    std::fs::write(&new, b"x").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(SystemTime::now() - STALE_MEDIA - Duration::from_secs(60))
        .unwrap();
    let s = setup_in(dir, |_| {});
    // a job runs after the sweep
    check(&s, &[("食べる", "たべる")]);
    assert!(!old.exists());
    assert!(new.exists(), "it may be another window's");
}

// The jobs still queued when Nikomiru closes are not run
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn closing_drops_the_queued_jobs() {
    let Setup {
        _dir, fake, anki, ..
    } = setup(|_| {});
    let (entered, entered_rx) = mpsc::channel();
    let (gate, gate_rx) = mpsc::channel::<()>();
    let entries = vec![("食べる".to_string(), "たべる".to_string())];
    anki.check(
        CheckRequest {
            entries: entries.clone(),
        },
        Box::new(move |_| {
            entered.send(()).unwrap();
            let _ = gate_rx.recv();
        }),
    );
    entered_rx.recv_timeout(Duration::from_secs(30)).unwrap();
    let (ran, ran_rx) = mpsc::channel();
    for _ in 0..5 {
        let ran = ran.clone();
        anki.check(
            CheckRequest {
                entries: entries.clone(),
            },
            Box::new(move |_| ran.send(()).unwrap()),
        );
    }
    let closed = std::thread::spawn(move || {
        let start = Instant::now();
        drop(anki);
        start.elapsed()
    });
    // the job on the worker ends once the window is closing
    std::thread::sleep(Duration::from_millis(200));
    gate.send(()).unwrap();
    assert!(closed.join().unwrap() < Duration::from_secs(5));
    drop(ran);
    assert!(ran_rx.recv().is_err(), "a queued job ran");
    assert_eq!(
        fake.actions()
            .iter()
            .filter(|a| *a == "canAddNotesWithErrorDetail")
            .count(),
        1
    );
}

fn card(
    s: &Setup,
    job: nikomiru_ui::card_update::CardJob,
) -> Result<nikomiru_ui::card_update::CardReply, String> {
    let (tx, rx) = mpsc::channel();
    s.anki.card(job, Box::new(move |r| tx.send(r).unwrap()));
    rx.recv_timeout(Duration::from_secs(60)).unwrap()
}

fn found(
    s: &Setup,
    target: nikomiru_ui::card_update::CardTarget,
) -> Result<nikomiru_ui::card_update::CardFound, String> {
    use nikomiru_ui::card_update::{CardJob, CardReply};
    match card(s, CardJob::Find(target))? {
        CardReply::Found(found) => Ok(found),
        other => panic!("{other:?}"),
    }
}

/// A change of the `parts` of the note `found`, with another line.
fn change(
    s: &Setup,
    mut found: nikomiru_ui::card_update::CardFound,
    parts: &[nikomiru_ui::card_update::Part],
    append: bool,
) -> nikomiru_ui::card_update::CardJob {
    use nikomiru_ui::card_update::{CardJob, CardUpdate, Part};
    found.fields.retain(|f| parts.contains(&f.part));
    let mut r = request("av_basic.mkv", Some(1), CardAction::Add);
    r.sentence = "寿司を食べる\n<次>".into();
    r.clip = Some((4_880, 5_700));
    let update = CardUpdate {
        card: found,
        append,
        request: r,
    };
    let frame = parts.contains(&Part::Picture).then(|| frame(s));
    CardJob::Update(Box::new(update), frame)
}

// T-ANK-056: a card made elsewhere, selected in Anki's browser: only the
// fields asked for change, and undo gives back exactly what was there
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn a_part_of_a_card_is_made_again_and_undone() {
    use nikomiru_ui::card_update::{CardJob, CardReply, CardTarget, Part};
    let s = setup(|_| {});
    let made = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    let other = {
        let mut c = s.fake.collection();
        let mut note = c.notes[0].clone();
        note.id = made.note_id + 7;
        note.tags = vec!["elsewhere".into()];
        for (name, value) in &mut note.fields {
            match name.as_str() {
                "SentenceAudio" => *value = "[sound:theirs.mp3]".into(),
                "Picture" => *value = "<img src=\"theirs.png\">".into(),
                _ => {}
            }
        }
        c.notes.push(note.clone());
        c.media.insert("theirs.mp3".into(), vec![1]);
        c.selected = vec![note.id];
        note
    };
    let before = s.fake.collection().clone();
    let card_now = found(&s, CardTarget::Selected).unwrap();
    assert_eq!(card_now.note_id, other.id);
    assert_eq!(card_now.word, "食べる");
    for part in Part::ALL {
        assert!(card_now.fields.iter().any(|f| f.part == part), "{part:?}");
    }
    let CardReply::Changed(done) =
        card(&s, change(&s, card_now.clone(), &[Part::Audio], false)).unwrap()
    else {
        panic!()
    };
    {
        let c = s.fake.collection();
        assert_eq!(c.notes[0], before.notes[0], "the last card made is not it");
        let now = &c.notes[1];
        assert_eq!(now.tags, other.tags);
        for ((name, now), (_, was)) in now.fields.iter().zip(&other.fields) {
            if name == "SentenceAudio" {
                assert!(now.starts_with("[sound:") && now != was, "{now}");
            } else {
                assert_eq!(now, was, "{name}");
            }
        }
        assert_eq!(c.media.len(), before.media.len() + 1);
        assert!(c.media.contains_key("theirs.mp3"));
        // Anki's browser left the note while it was written, then came back
        assert_eq!(c.browsed, ["nid:0", &format!("nid:{}", other.id)]);
    }
    assert!(matches!(
        card(&s, CardJob::Undo(Box::new(done))).unwrap(),
        CardReply::Undone
    ));
    assert_eq!(s.fake.collection().notes, before.notes);
    assert_eq!(s.fake.collection().media, before.media);

    // the sentence and the picture, after what is there
    let CardReply::Changed(done) = card(
        &s,
        change(&s, card_now, &[Part::Sentence, Part::Picture], true),
    )
    .unwrap() else {
        panic!()
    };
    let value = |name: &str| {
        let c = s.fake.collection();
        let field = c.notes[1].fields.iter().find(|(n, _)| n == name);
        field.unwrap().1.clone()
    };
    assert!(
        value("Sentence").ends_with("<br>寿司を<b>食べる</b><br>&lt;次&gt;"),
        "{}",
        value("Sentence")
    );
    assert!(
        value("Picture").starts_with("<img src=\"theirs.png\"><br><img src="),
        "{}",
        value("Picture")
    );
    assert_eq!(value("SentenceAudio"), "[sound:theirs.mp3]");

    // edited in Anki since: undo writes nothing
    s.fake.collection().notes[1].fields[0].1 = "別".into();
    for (name, v) in &mut s.fake.collection().notes[1].fields {
        if name == "Sentence" {
            *v = "mine".into();
        }
    }
    let now = s.fake.collection().clone();
    let refused = card(&s, CardJob::Undo(Box::new(done))).unwrap_err();
    assert!(refused.contains("changed in Anki"), "{refused}");
    assert_eq!(s.fake.collection().notes, now.notes);
    assert_eq!(s.fake.collection().media, now.media);
}

// T-ANK-056: never the wrong note, and a failure leaves things as they were
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn a_card_is_not_changed_unless_it_is_the_one_shown() {
    use nikomiru_ui::card_update::{CardReply, CardTarget, Part};
    let s = setup(|_| {});
    let failed = found(&s, CardTarget::Selected).unwrap_err();
    assert!(failed.contains("Select one card"), "{failed}");
    let made = mine(&s, request("av_basic.mkv", Some(1), CardAction::Add)).unwrap();
    s.fake.collection().selected = vec![1, 2];
    let failed = found(&s, CardTarget::Selected).unwrap_err();
    assert!(failed.contains("2 cards"), "{failed}");
    s.fake.collection().selected.clear();
    s.fake.on(
        "guiSelectedNotes",
        Behaviour::Json(json!({"result": null, "error": "unsupported action"})),
    );
    let failed = found(&s, CardTarget::Selected).unwrap_err();
    assert!(failed.contains("cannot tell"), "{failed}");

    // changed between the preview and the write
    let shown = found(&s, CardTarget::Last(made.note_id)).unwrap();
    for (name, v) in &mut s.fake.collection().notes[0].fields {
        if name == "SentenceAudio" {
            *v = "edited".into();
        }
    }
    let before = s.fake.collection().clone();
    let failed = card(&s, change(&s, shown, &[Part::Audio], false)).unwrap_err();
    assert!(failed.contains("changed in Anki"), "{failed}");
    assert_eq!(s.fake.collection().notes, before.notes);
    assert_eq!(s.fake.collection().media, before.media, "its media go");

    // refused by Anki: as it was
    let shown = found(&s, CardTarget::Last(made.note_id)).unwrap();
    s.fake.on(
        "updateNoteFields",
        Behaviour::Json(json!({"result": null, "error": "no"})),
    );
    card(&s, change(&s, shown.clone(), &[Part::Audio], false)).unwrap_err();
    assert_eq!(s.fake.collection().notes, before.notes);
    assert_eq!(s.fake.collection().media, before.media);

    // the answer is lost and the fields are written: seen in the note
    s.fake.on("updateNoteFields", Behaviour::ApplyThenClose);
    s.fake.on("updateNoteFields", Behaviour::ApplyThenClose);
    let done = card(&s, change(&s, shown, &[Part::Audio], false)).unwrap();
    assert!(matches!(done, CardReply::Changed(_)), "{done:?}");

    // a note type without such fields
    let id = {
        let mut c = s.fake.collection();
        let mut note = c.notes[0].clone();
        note.id += 1;
        note.model = "Basic".into();
        note.fields = vec![("Front".into(), "a".into()), ("Back".into(), "b".into())];
        c.notes.push(note.clone());
        note.id
    };
    let failed = found(&s, CardTarget::Last(id)).unwrap_err();
    assert!(failed.contains("Basic"), "{failed}");
    let failed = found(&s, CardTarget::Last(id + 1)).unwrap_err();
    assert!(!failed.is_empty());
}
