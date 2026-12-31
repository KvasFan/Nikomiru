// SPDX-License-Identifier: GPL-3.0-only

//! L4: the audio levels of a real file through ffmpeg, and the offset of its
//! cues moved (T-SUB-018).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use nikomiru_media::process::{Cancel, JobError};
use nikomiru_media::tools::{Search, probe};
use nikomiru_media::voice;
use nikomiru_subs::align::{AlignResult, BIN_MS, align};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/fixtures")
        .join(name)
}

// T-SUB-018: av_basic.mkv has a tone under each of its three cues
#[test]
#[ignore = "L4: needs `cargo xtask fixtures`"]
fn the_tones_of_av_basic_put_its_moved_cues_back() {
    let tools = probe(&Search::from_env("")).unwrap();
    let video = fixture("av_basic.mkv");
    let levels = voice::speech(&tools.ffmpeg, &video, Some(1), 60_000, &Cancel::new()).unwrap();
    // 12 s of audio, loud under the cues, silent between them
    assert!((118..=122).contains(&levels.len()), "{}", levels.len());
    // the cues written 1.2 s early, then 0.7 s late
    for (cues, offset) in [
        ([(800, 1_300), (3_800, 4_300), (6_800, 7_300)], 1_200),
        ([(2_700, 3_200), (5_700, 6_200), (8_700, 9_200)], -700),
    ] {
        match align(&cues, &levels) {
            AlignResult::Aligned(a) => {
                assert!((a.offset_ms - offset).abs() <= BIN_MS, "{offset}: {a:?}");
            }
            other => panic!("{offset}: {other:?}"),
        }
    }
    // a file without audio: ffmpeg fails, with its reason
    let none = voice::speech(
        &tools.ffmpeg,
        &fixture("av_noaudio.mp4"),
        None,
        60_000,
        &Cancel::new(),
    );
    assert!(matches!(none, Err(JobError::Failed { .. })), "{none:?}");
    // cancelled
    let cancel = Cancel::new();
    cancel.cancel();
    let cancelled = voice::speech(&tools.ffmpeg, &video, Some(1), 60_000, &cancel);
    assert!(
        matches!(cancelled, Err(JobError::Cancelled { .. }) | Ok(_)),
        "{cancelled:?}"
    );
}

/// The dialogue of the first text subtitle of `video`: the lines of the
/// style most used, so that signs and songs do not count.
fn dialogue(ffmpeg: &Path, video: &Path) -> Vec<(i64, i64)> {
    let out = std::process::Command::new(ffmpeg)
        .args(["-nostdin", "-v", "error", "-i"])
        .arg(video)
        .args(["-map", "0:s:0", "-f", "ass", "-"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let cues = nikomiru_subs::parse(nikomiru_subs::Format::Ass, &text).cues;
    let mut used = std::collections::BTreeMap::<Option<&str>, usize>::new();
    for cue in &cues {
        *used.entry(cue.style.as_deref()).or_default() += 1;
    }
    let most = used.iter().max_by_key(|(_, n)| **n).and_then(|(s, _)| *s);
    cues.iter()
        .filter(|c| c.style.as_deref() == most)
        .map(|c| (c.start_ms, c.end_ms))
        .collect()
}

// T-SUB-064, by hand: `NIKOMIRU_REAL_EPISODES` is a file that names episodes
// with text subtitles, a path a line; nothing is written. Sound of the same
// episode is put in at two moments, as sponsors and advertisements are.
#[test]
#[ignore = "L7: needs real episodes"]
fn l7_real_episodes_with_breaks_are_aligned_in_sections() {
    use nikomiru_subs::sections::{SectionsResult, find, place};
    let list = std::fs::read_to_string(std::env::var("NIKOMIRU_REAL_EPISODES").unwrap()).unwrap();
    let tools = probe(&Search::from_env("")).unwrap();
    let show = |r: &SectionsResult| match r {
        SectionsResult::Found(s, c) => {
            let s: Vec<_> = s.iter().map(|s| (s.from_ms / 1000, s.offset_ms)).collect();
            format!("{c:.2} {s:?}")
        }
        other => format!("{other:?}"),
    };
    for (i, video) in list.lines().enumerate() {
        let video = Path::new(video);
        let cues = dialogue(&tools.ffmpeg, video);
        let all = voice::speech(&tools.ffmpeg, video, None, 3_600_000, &Cancel::new());
        let Ok(levels) = all else { continue };
        let len = levels.len();
        println!(
            "{i}: {} cues, {} s, as is: {}",
            cues.len(),
            len / 10,
            show(&find(&cues, &levels))
        );
        println!(
            "   one offset: {:?}",
            align(&cues, &levels[..len.min(12_000)])
        );
        // 10 s at a quarter, 70 s at three fifths
        let (a, b) = (len / 4, len * 3 / 5);
        let mut cut = levels[..a].to_vec();
        cut.extend(&levels[b..b + 100]);
        cut.extend(&levels[a..b]);
        cut.extend(&levels[len / 3..len / 3 + 700]);
        cut.extend(&levels[b..]);
        let started = std::time::Instant::now();
        let found = find(&cues, &cut);
        let took = started.elapsed();
        let mut line = show(&found);
        if let SectionsResult::Found(s, _) = &found {
            let placed = place(&cues, s);
            let base = find(&cues, &levels);
            let own = match &base {
                SectionsResult::Found(s, _) if s.len() == 1 => s[0].offset_ms,
                _ => 0,
            };
            let right = cues
                .iter()
                .zip(&placed)
                .filter(|((s, _), (p, _))| {
                    let bin = s / BIN_MS;
                    let by =
                        i64::from(bin >= a as i64) * 10_000 + i64::from(bin >= b as i64) * 70_000;
                    (p - s - by - own).abs() <= 300
                })
                .count();
            line.push_str(&format!(" right {right}/{}", cues.len()));
        }
        println!("   with breaks: {line} in {took:?}");
    }
}
