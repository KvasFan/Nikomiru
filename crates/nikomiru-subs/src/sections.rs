// SPDX-License-Identifier: GPL-3.0-only

//! Alignment with the audio in sections (SUB-064): a subtitle made for
//! another cut of the episode (a Blu-ray against a broadcast with sponsors
//! and advertisements) needs a different offset after each cut. The offsets
//! are found over the whole track, a cue at a time, as the path that matches
//! the audio best when each change of offset has a cost; the cues as read
//! are never changed, a [`Section`] list says how to place them.

use serde::{Deserialize, Serialize};

use crate::align::{Alignment, BIN_MS, MIN_CONFIDENCE, MIN_MARGIN, NEAR_MS, varies};

/// The largest offset of a section: a few advertisement breaks added up.
pub const MAX_SHIFT_MS: i64 = 300_000;

/// The audio read: more than any episode, a long film's worth.
pub const MAX_AUDIO_MS: i64 = 3 * 3_600_000;

/// The most sections kept for a subtitle.
pub const MAX_SECTIONS: usize = 100;

/// The silence after a cue that is expected to be quieter than it.
const GAP_MS: i64 = 2_000;

/// What a change of offset costs, in bins of agreement.
const CHANGE_COST: f32 = 300.0;

/// Fewer spans of speech than this do not make a section.
const MIN_SPANS: usize = 6;

/// A short stretch finds a good place by chance among the thousands tried:
/// the correlation asked of a section is this over the square root of its
/// seconds, when that is more than [`MIN_CONFIDENCE`].
const CHANCE: f64 = 4.5;

/// The part of the speech that must be in sections sure on their own.
const MIN_SURE: f64 = 0.7;

/// Cues from a time on, moved by an offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    /// The start of its first cue, as in the file.
    pub from_ms: i64,
    /// Added to its cues: positive moves them later.
    pub offset_ms: i64,
}

/// What an alignment in sections found.
#[derive(Debug, Clone, PartialEq)]
pub enum SectionsResult {
    /// The sections, in order; with one, the offset is the same everywhere.
    /// The confidence is that of the least sure one.
    Found(Vec<Section>, f64),
    /// Nothing sure enough; the best match of the whole track.
    Unsure(Alignment),
    /// No cues, or no sound.
    NoData,
}

/// Whether `sections` can be used: in order of time, not too many, offsets
/// within what a search can give and a user can add.
pub fn valid(sections: &[Section]) -> bool {
    sections.len() <= MAX_SECTIONS
        && sections.windows(2).all(|w| w[0].from_ms < w[1].from_ms)
        && sections
            .iter()
            .all(|s| s.offset_ms.unsigned_abs() <= 4 * MAX_SHIFT_MS.unsigned_abs())
}

/// The section of a cue that starts at `start_ms` in the file; before the
/// first section, the first one.
pub fn section_of(sections: &[Section], start_ms: i64) -> Option<usize> {
    if sections.is_empty() {
        return None;
    }
    let after = sections.partition_point(|s| s.from_ms <= start_ms);
    Some(after.saturating_sub(1))
}

/// The times of `cues` (in order of start) placed by `sections`. Their order
/// stays: where a part of the original is missing from the video, its last
/// cues would come after the next section's first one, and are cut there.
pub fn place(cues: &[(i64, i64)], sections: &[Section]) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = cues
        .iter()
        .map(|&(start, end)| {
            let by = section_of(sections, start).map_or(0, |i| sections[i].offset_ms);
            (start + by, end + by)
        })
        .collect();
    let mut next = i64::MAX;
    for (start, end) in out.iter_mut().rev() {
        if *start > next {
            *start = next;
            // its moment is not in the video: nothing to show
            *end = next + 1;
        }
        next = *start;
    }
    out
}

/// A stretch of speech: overlapping cues are one.
#[derive(Debug, Clone, Copy)]
struct Span {
    /// The start of its first cue, as in the file.
    start_ms: i64,
    start: i64,
    end: i64,
    /// Where the quiet after it ends.
    quiet: i64,
}

fn spans(cues: &[(i64, i64)]) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for &(start_ms, end_ms) in cues {
        let (start, end) = (start_ms.div_euclid(BIN_MS), end_ms.div_euclid(BIN_MS));
        if end <= start {
            continue;
        }
        match out.last_mut() {
            Some(last) if start <= last.end => last.end = last.end.max(end),
            _ => out.push(Span {
                start_ms,
                start,
                end,
                quiet: 0,
            }),
        }
    }
    let starts: Vec<i64> = out.iter().map(|s| s.start).collect();
    for (i, span) in out.iter_mut().enumerate() {
        let limit = span.end + GAP_MS / BIN_MS;
        span.quiet = starts.get(i + 1).map_or(limit, |&n| n.min(limit));
    }
    out
}

/// Running sums, to add up any stretch at once; outside, nothing.
struct Sums(Vec<f64>);

impl Sums {
    fn new(values: impl Iterator<Item = f32>) -> Self {
        let mut total = 0.0;
        let mut sums = vec![0.0];
        sums.extend(values.map(|v| {
            total += f64::from(v);
            total
        }));
        Self(sums)
    }

    fn len(&self) -> i64 {
        self.0.len() as i64 - 1
    }

    fn between(&self, from: i64, to: i64) -> f64 {
        let at = |i: i64| self.0[usize::try_from(i.clamp(0, self.len())).unwrap_or(0)];
        at(to) - at(from)
    }
}

/// How well `span` agrees with the sound `shift` bins later: loud during it,
/// quieter after it. A span outside the audio agrees with nothing.
fn agreement(sound: &Sums, span: &Span, shift: i64) -> f32 {
    if span.start + shift < 0 || span.end + shift > sound.len() {
        return -0.2 * (span.end - span.start) as f32;
    }
    let speech = sound.between(span.start + shift, span.end + shift);
    let quiet = sound.between(span.end + shift, span.quiet + shift);
    (speech - quiet) as f32
}

/// The sound, to add up and to correlate.
struct Sound {
    sums: Sums,
    squares: Sums,
}

/// The correlation of the spans with the sound at `shift`, −1…1, over the
/// bins they and the quiet after them cover.
fn correlation(sound: &Sound, spans: &[Span], shift: i64) -> Option<f64> {
    let (mut n, mut speech, mut both, mut all, mut squares) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for s in spans {
        let (from, end) = (s.start + shift, s.end + shift);
        let to = s.quiet + shift;
        if from < 0 || to > sound.sums.len() {
            continue;
        }
        n += (to - from) as f64;
        speech += (end - from) as f64;
        both += sound.sums.between(from, end);
        all += sound.sums.between(from, to);
        squares += sound.squares.between(from, to);
    }
    let cov = n * both - speech * all;
    // the spans are 1 or 0: their squares are themselves
    let var = (n * speech - speech * speech) * (n * squares - all * all);
    (var > 1e-6).then(|| cov / var.sqrt())
}

/// How sure `shift` is for `spans`: its correlation, and how far it stands
/// above the best one elsewhere.
fn sureness(sound: &Sound, spans: &[Span], shift: i64) -> Alignment {
    let near = NEAR_MS / BIN_MS;
    let limit = MAX_SHIFT_MS / BIN_MS;
    // `shift` is on the grid's edge at most: a bin either way may fit better
    let here = (shift - 1..=shift + 1)
        .filter_map(|s| correlation(sound, spans, s))
        .fold(f64::NEG_INFINITY, f64::max);
    let here = if here.is_finite() { here } else { 0.0 };
    // a place where most spans are outside the audio agrees by chance
    let inside = |s: i64| {
        let n = spans
            .iter()
            .filter(|x| x.start + s >= 0 && x.quiet + s <= sound.sums.len())
            .count();
        2 * n >= spans.len()
    };
    let elsewhere = (-limit..=limit)
        .filter(|s| (s - shift).abs() > near && inside(*s))
        .filter_map(|s| correlation(sound, spans, s))
        .fold(f64::NEG_INFINITY, f64::max);
    Alignment {
        offset_ms: shift * BIN_MS,
        confidence: here,
        margin: if elsewhere.is_finite() {
            here - elsewhere
        } else {
            here
        },
    }
}

/// The offset of each span on the path that agrees best with the sound.
fn path(sound: &Sums, spans: &[Span]) -> Vec<i64> {
    let limit = MAX_SHIFT_MS / BIN_MS;
    let shifts = usize::try_from(2 * limit + 1).unwrap_or(1);
    let mut score = vec![0.0f32; shifts];
    // for each span: where the best path stood, and who came from there
    let mut jumps: Vec<(usize, Vec<bool>)> = Vec::with_capacity(spans.len());
    let best_of = |score: &[f32]| {
        let zero = shifts / 2;
        score.iter().enumerate().fold(
            (zero, score[zero]),
            |b, (i, &v)| {
                if v > b.1 { (i, v) } else { b }
            },
        )
    };
    for (k, span) in spans.iter().enumerate() {
        let (from, top) = best_of(&score);
        let mut jumped = vec![false; shifts];
        for (i, value) in score.iter_mut().enumerate() {
            if k > 0 && top - CHANGE_COST > *value {
                *value = top - CHANGE_COST;
                jumped[i] = true;
            }
            *value += agreement(sound, span, i as i64 - limit);
        }
        jumps.push((from, jumped));
    }
    let mut at = best_of(&score).0;
    let mut out = vec![0; spans.len()];
    for (k, (from, jumped)) in jumps.iter().enumerate().rev() {
        out[k] = at as i64 - limit;
        if jumped[at] {
            at = *from;
        }
    }
    out
}

/// The sections of `cues` (as in the file, in order of start) against how
/// much each [`BIN_MS`] of the whole track sounds like speech.
pub fn find(cues: &[(i64, i64)], speech: &[f32]) -> SectionsResult {
    let spans = spans(cues);
    if spans.is_empty() || !varies(speech) {
        return SectionsResult::NoData;
    }
    let sound = Sound {
        sums: Sums::new(speech.iter().copied()),
        squares: Sums::new(speech.iter().map(|v| v * v)),
    };
    let shifts = path(&sound.sums, &spans);
    // runs of one offset, a bin of difference being the same one
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..shifts.len() {
        match runs.last_mut() {
            Some(run) if (shifts[i] - shifts[run.0]).abs() <= 1 => run.1 = i + 1,
            _ => runs.push((i, i + 1)),
        }
    }
    let mut sections: Vec<Section> = Vec::new();
    let mut confidence = f64::INFINITY;
    let mut best: Option<Alignment> = None;
    let mut sure_spans = 0;
    // the spans at the start that no sure section holds yet go to the next
    let mut from = None;
    for (first, end) in runs {
        let part = &spans[first..end];
        let found = sureness(&sound, part, shifts[first]);
        if best.is_none_or(|b| found.confidence > b.confidence) {
            best = Some(found);
        }
        let start_ms = part[0].start_ms;
        let bins: i64 = part.iter().map(|s| s.quiet - s.start).sum();
        let chance = CHANCE / ((bins * BIN_MS) as f64 / 1000.0).sqrt();
        let sure = part.len() >= MIN_SPANS
            && found.confidence >= MIN_CONFIDENCE.max(chance)
            && found.margin >= MIN_MARGIN;
        if !sure {
            if sections.is_empty() {
                from.get_or_insert(start_ms);
            }
            continue;
        }
        sure_spans += part.len();
        let start_ms = from.take().unwrap_or(start_ms);
        confidence = confidence.min(found.confidence);
        // the same offset on both sides of an unsure run is one section
        if sections
            .last()
            .is_none_or(|s| (s.offset_ms - found.offset_ms).abs() > BIN_MS)
        {
            sections.push(Section {
                from_ms: start_ms,
                offset_ms: found.offset_ms,
            });
        }
    }
    let sure = sure_spans as f64 >= MIN_SURE * spans.len() as f64;
    if sections.is_empty() || !sure || !valid(&sections) {
        return best.map_or(SectionsResult::NoData, SectionsResult::Unsure);
    }
    SectionsResult::Found(sections, confidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Random(u64);
    impl Random {
        fn below(&mut self, n: i64) -> i64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (self.0 >> 33) as i64 % n
        }
    }

    /// 24 minutes of dialogue: lines of irregular length at irregular moments.
    fn lines() -> Vec<(i64, i64)> {
        let mut r = Random(7);
        let mut t = 4_000;
        let mut out = Vec::new();
        while t < 23 * 60_000 {
            let start = t + 200 + r.below(3_500);
            let end = start + 700 + r.below(2_800);
            out.push((start, end));
            t = end;
        }
        out
    }

    /// The broadcast of an episode: each cut `(at, inserted)` puts other
    /// sound (or, negative, takes a part of the original away) at `at`.
    /// Speech is missed or added here and there, as music and effects do.
    fn broadcast(lines: &[(i64, i64)], cuts: &[(i64, i64)]) -> Vec<f32> {
        let mut r = Random(99);
        let total = 24 * 60_000 + cuts.iter().map(|c| c.1).sum::<i64>();
        let mut levels: Vec<f32> = (0..total / BIN_MS)
            .map(|_| -1.1 + r.below(8) as f32 * 0.05)
            .collect();
        let mut loud = |from: i64, to: i64| {
            for b in from.max(0) / BIN_MS..to.max(0) / BIN_MS {
                if let Some(l) = levels.get_mut(b as usize) {
                    *l = 1.0;
                }
            }
        };
        let mut r = Random(1234);
        let to_video = |t: i64| {
            let mut by = 0;
            for &(at, inserted) in cuts {
                if inserted < 0 && t >= at && t < at - inserted {
                    return None;
                }
                if t >= at {
                    by += inserted;
                }
            }
            Some(t + by)
        };
        for &(s, e) in lines {
            // one line in eight is whispered, others have sound around them
            if r.below(8) > 0
                && let Some(at) = to_video(s)
            {
                loud(at, at + e - s);
            }
            if r.below(5) == 0
                && let Some(at) = to_video(e + 300)
            {
                loud(at, at + 200 + r.below(1_500));
            }
        }
        let mut by = 0;
        for &(at, inserted) in cuts {
            let mut t = at + by;
            by += inserted;
            while t < at + by {
                let end = t + 500 + r.below(4_000);
                loud(t, end.min(at + by));
                t = end + 100 + r.below(900);
            }
        }
        levels
    }

    fn found(cues: &[(i64, i64)], levels: &[f32]) -> Vec<Section> {
        match find(cues, levels) {
            SectionsResult::Found(s, confidence) => {
                assert!(confidence > 0.3, "{confidence}");
                s
            }
            other => panic!("{other:?}"),
        }
    }

    // T-SUB-064
    #[test]
    fn a_broadcast_with_two_breaks_has_three_sections() {
        let lines = lines();
        let cuts = [(90_000, 10_000), (11 * 60_000, 75_000)];
        let sections = found(&lines, &broadcast(&lines, &cuts));
        let offsets: Vec<i64> = sections.iter().map(|s| s.offset_ms).collect();
        assert_eq!(offsets.len(), 3, "{sections:?}");
        for (got, want) in offsets.iter().zip([0, 10_000, 85_000]) {
            assert!((got - want).abs() <= BIN_MS, "{sections:?}");
        }
        // every cue within a bin or two of its line, but at the very cuts
        let placed = place(&lines, &sections);
        let wrong = lines
            .iter()
            .zip(&placed)
            .filter(|((s, _), (p, _))| {
                let by: i64 = cuts.iter().filter(|c| *s >= c.0).map(|c| c.1).sum();
                (p - s - by).abs() > 2 * BIN_MS
            })
            .count();
        assert!(wrong <= 4, "{wrong} of {} cues", lines.len());
    }

    // T-SUB-064
    #[test]
    fn a_part_missing_from_the_video_hides_its_cues() {
        let lines = lines();
        let sections = found(&lines, &broadcast(&lines, &[(9 * 60_000, -60_000)]));
        assert_eq!(sections.len(), 2, "{sections:?}");
        assert!((sections[1].offset_ms + 60_000).abs() <= BIN_MS);
        let placed = place(&lines, &sections);
        assert!(placed.windows(2).all(|w| w[0].0 <= w[1].0), "in order");
        assert!(placed.iter().all(|(s, e)| e > s));
    }

    // T-SUB-064
    #[test]
    fn one_offset_is_one_section_and_noise_is_none() {
        let lines = lines();
        let audio = broadcast(&lines, &[]);
        let moved: Vec<_> = lines
            .iter()
            .map(|(s, e)| (s + 42_000, e + 42_000))
            .collect();
        let sections = found(&moved, &audio);
        assert_eq!(sections.len(), 1, "{sections:?}");
        assert!((sections[0].offset_ms + 42_000).abs() <= BIN_MS);
        // another episode's sound
        for seed in 1..12 {
            let mut r = Random(seed);
            let mut t = 0;
            let mut other = vec![-1.0; 24 * 600];
            while t < other.len() {
                let end = (t + 4 + r.below(30) as usize).min(other.len());
                other[t..end].fill(1.0);
                t = end + 2 + r.below(35) as usize;
            }
            let found = find(&lines, &other);
            assert!(
                matches!(found, SectionsResult::Unsure(_)),
                "{seed}: {found:?}"
            );
        }
        assert_eq!(find(&[], &audio), SectionsResult::NoData);
        assert_eq!(find(&lines, &[-40.0; 900]), SectionsResult::NoData);
    }

    // T-SUB-064
    #[test]
    fn cues_are_placed_by_the_section_they_start_in() {
        let s = |from_ms, offset_ms| Section { from_ms, offset_ms };
        let cues = [(1_000, 2_000), (5_000, 9_000), (10_000, 11_000)];
        assert_eq!(place(&cues, &[]), cues);
        assert_eq!(
            place(&cues, &[s(5_000, 500), s(10_000, 3_000)]),
            [(1_500, 2_500), (5_500, 9_500), (13_000, 14_000)]
        );
        // the last section comes before the cues it follows: they are cut
        assert_eq!(
            place(&cues, &[s(0, 0), s(10_000, -6_000)]),
            [(1_000, 2_000), (4_000, 4_001), (4_000, 5_000)]
        );
        assert!(valid(&[s(0, 0), s(1, 5)]));
        assert!(!valid(&[s(1, 0), s(1, 5)]));
        assert!(!valid(&[s(1, i64::MAX)]));
    }
}
