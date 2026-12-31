// SPDX-License-Identifier: GPL-3.0-only

//! Dictation (SUB-067): a line is listened to, written by the user and
//! compared with the subtitle. The line can be written with its kanji, in
//! kana, or in part one and in part the other: each of its words is right
//! either way. Pure logic.

use std::ops::Range;

use nikomiru_dict::segment::Word;
use nikomiru_media::speech::comparable;

/// The longest answer compared, in characters.
pub const MAX_ANSWER: usize = 400;

/// A line asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dictation {
    /// The start and end of the line in the video, in milliseconds.
    pub span: (i64, i64),
    /// The line as the subtitle has it.
    pub line: String,
    /// What the user wrote, once handed in; empty to see the line only.
    pub answer: Option<String>,
    /// How it compares, once handed in with some text.
    pub result: Option<Comparison>,
}

impl Dictation {
    /// The line of `span`, not answered yet.
    pub fn new(span: (i64, i64), line: String) -> Self {
        Self {
            span,
            line,
            answer: None,
            result: None,
        }
    }

    /// Compares the answer with what is known of the words by now.
    pub fn compare(&mut self, line: Option<&[Word]>, answer: Option<&[Word]>) {
        let Some(text) = self.answer.as_deref().filter(|a| !a.trim().is_empty()) else {
            return;
        };
        self.result = Some(compare(&self.line, line, text, answer));
    }
}

/// How an answer compares with its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// From 0 to 100; 100 only when nothing differs.
    pub score: u8,
    /// The line in pieces, each with whether it was written right.
    pub pieces: Vec<(String, bool)>,
}

/// A piece of the line and the ways to write it.
#[derive(Debug)]
struct Unit {
    range: Range<usize>,
    ways: Vec<Vec<char>>,
}

/// What a line has in brackets: who speaks, a sound, a reading. It is not
/// asked for.
fn aside(line: &str) -> Vec<Range<usize>> {
    const PAIRS: [(char, char); 6] = [
        ('（', '）'),
        ('(', ')'),
        ('［', '］'),
        ('[', ']'),
        ('【', '】'),
        ('〔', '〕'),
    ];
    let mut out = Vec::new();
    let mut open: Option<(usize, char)> = None;
    for (at, c) in line.char_indices() {
        match open {
            Some((start, close)) if c == close => {
                out.push(start..at + c.len_utf8());
                open = None;
            }
            Some(_) => {}
            None => {
                open = PAIRS
                    .iter()
                    .find(|(o, _)| *o == c)
                    .map(|(_, close)| (at, *close));
            }
        }
    }
    out
}

/// Whether there is something to write in `line`.
pub fn can_be_written(line: &str) -> bool {
    units(line, None).iter().any(|u| !u.ways[0].is_empty())
}

/// The readings of the words of `text`: the bytes of each kanji run and its
/// kana.
fn readings(text: &str, words: &[Word]) -> Vec<(Range<usize>, String)> {
    let mut out = Vec::new();
    for w in words {
        let (Some(h), Some(surface)) = (&w.headword, text.get(w.range.clone())) else {
            continue;
        };
        let mut at = w.range.start;
        for s in nikomiru_text::furigana::distribute_inflected(&h.expression, &h.reading, surface) {
            let end = at + s.text.len();
            if !s.reading.is_empty() {
                out.push((at..end, s.reading));
            }
            at = end;
        }
    }
    out
}

/// The line's pieces: a kanji run with its reading, or a character.
fn units(line: &str, words: Option<&[Word]>) -> Vec<Unit> {
    let aside = aside(line);
    let readings = words.map(|w| readings(line, w)).unwrap_or_default();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = line[at..].chars().next() {
        if let Some(r) = aside.iter().find(|r| r.start == at) {
            out.push(Unit {
                range: r.clone(),
                ways: vec![Vec::new()],
            });
            at = r.end;
            continue;
        }
        let read = readings
            .iter()
            .find(|(r, _)| r.start == at && r.end > at && line.is_char_boundary(r.end));
        let (end, ways) = match read {
            Some((r, reading)) => (
                r.end,
                vec![comparable(&line[r.clone()]), comparable(reading)],
            ),
            None => {
                let end = at + c.len_utf8();
                (end, vec![comparable(&line[at..end])])
            }
        };
        out.push(Unit {
            range: at..end,
            ways,
        });
        at = end;
    }
    out
}

/// The next rows of an edit distance, from `row` over the characters of
/// `way`: at `j`, the least changes that make them of `typed[..j]`.
fn over(row: &[usize], way: &[char], typed: &[char]) -> Vec<usize> {
    let mut row = row.to_vec();
    // characters written that belong to nothing
    for j in 1..row.len() {
        row[j] = row[j].min(row[j - 1] + 1);
    }
    for c in way {
        let mut next = vec![row[0] + 1; row.len()];
        for j in 1..row.len() {
            next[j] = (row[j - 1] + usize::from(*c != typed[j - 1]))
                .min(row[j] + 1)
                .min(next[j - 1] + 1);
        }
        row = next;
    }
    row
}

/// The least changes between the line and `typed`, the length of the line as
/// written that way, and whether each piece is right.
fn align(units: &[Unit], typed: &[char]) -> (usize, usize, Vec<bool>) {
    const FAR: usize = usize::MAX / 4;
    let mut start = vec![FAR; typed.len() + 1];
    start[0] = 0;
    let mut rows = vec![over(&start, &[], typed)];
    for unit in units {
        let last = &rows[rows.len() - 1];
        let row = unit
            .ways
            .iter()
            .map(|way| over(last, way, typed))
            .reduce(|a, b| a.iter().zip(&b).map(|(x, y)| *x.min(y)).collect())
            .unwrap_or_else(|| last.clone());
        rows.push(row);
    }
    let distance = rows[units.len()][typed.len()];
    let mut right = vec![true; units.len()];
    let (mut j, mut length) = (typed.len(), 0);
    for (i, unit) in units.iter().enumerate().rev() {
        // back over the characters that belong to nothing, unless the piece
        // ends right there
        loop {
            let whole = unit
                .ways
                .iter()
                .find(|w| typed[..j].ends_with(w) && rows[i][j - w.len()] == rows[i + 1][j]);
            if let Some(way) = whole {
                j -= way.len();
                length += way.len();
                break;
            }
            if j > 0 && rows[i + 1][j - 1] + 1 == rows[i + 1][j] {
                j -= 1;
                continue;
            }
            right[i] = false;
            // the way and the place before it that give the least changes
            let from = unit.ways.iter().find_map(|way| {
                (0..=j).rev().find_map(|k| {
                    let mut one = vec![FAR; typed.len() + 1];
                    one[k] = rows[i][k];
                    (over(&one, way, typed)[j] == rows[i + 1][j]).then_some((k, way.len()))
                })
            });
            let (k, len) = from.unwrap_or((j, 0));
            j = k;
            length += len;
            break;
        }
    }
    (distance, length, right)
}

/// `answer` with the kanji of its words in kana, so that another spelling of
/// the same word is right too.
fn in_kana(answer: &str, words: &[Word]) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (range, reading) in readings(answer, words) {
        if range.start < at {
            continue;
        }
        out.push_str(&answer[at..range.start]);
        out.push_str(&reading);
        at = range.end;
    }
    out.push_str(&answer[at..]);
    out
}

/// Compares what the user wrote with the line. The words of both, once the
/// dictionaries split them, let kanji and kana stand for each other.
pub fn compare(
    line: &str,
    line_words: Option<&[Word]>,
    answer: &str,
    answer_words: Option<&[Word]>,
) -> Comparison {
    let units = units(line, line_words);
    let mut answers = vec![comparable(answer)];
    if let Some(words) = answer_words {
        answers.push(comparable(&in_kana(answer, words)));
    }
    let score = |(distance, length, _): &(usize, usize, Vec<bool>), typed: usize| {
        let longest = (*length).max(typed).max(1);
        let score = 100 - (distance * 100 / longest).min(100);
        // a long line with one mistake is not perfect
        if *distance > 0 { score.min(99) } else { score }
    };
    let mut best: Option<(usize, Vec<bool>)> = None;
    for typed in &mut answers {
        typed.truncate(MAX_ANSWER);
        let found = align(&units, typed);
        let score = score(&found, typed.len());
        if best.as_ref().is_none_or(|(b, _)| score > *b) {
            best = Some((score, found.2));
        }
    }
    let (score, right) = best.unwrap_or_default();
    let mut pieces: Vec<(String, bool)> = Vec::new();
    for (unit, right) in units.iter().zip(right) {
        let text = &line[unit.range.clone()];
        match pieces.last_mut() {
            Some((last, r)) if *r == right => last.push_str(text),
            _ => pieces.push((text.to_string(), right)),
        }
    }
    Comparison {
        score: score as u8,
        pieces,
    }
}

#[cfg(test)]
mod tests {
    use nikomiru_dict::segment::Headword;

    use super::*;

    fn words(text: &str, of: &[(&str, &str, &str)]) -> Vec<Word> {
        let mut at = 0;
        of.iter()
            .map(|(surface, expression, reading)| {
                let start = at + text[at..].find(surface).unwrap();
                at = start + surface.len();
                Word {
                    range: start..at,
                    headword: Some(Headword {
                        expression: (*expression).into(),
                        reading: (*reading).into(),
                        pitch: None,
                    }),
                }
            })
            .collect()
    }

    fn wrong(c: &Comparison) -> Vec<&str> {
        c.pieces
            .iter()
            .filter(|(_, right)| !right)
            .map(|(t, _)| t.as_str())
            .collect()
    }

    // T-SUB-067: kanji, kana, katakana and both together are right;
    // punctuation, spaces and what is in brackets are not asked for
    #[test]
    fn a_line_is_right_however_it_is_written() {
        let line = "（太郎）昨日、本を読んだよ！";
        let w = words(
            line,
            &[
                ("昨日", "昨日", "きのう"),
                ("本", "本", "ほん"),
                ("読んだ", "読む", "よむ"),
            ],
        );
        for answer in [
            "昨日本を読んだよ",
            "きのうほんをよんだよ",
            "昨日 ほんを読んだよ。",
            "キノウ本をよんだよ",
        ] {
            let c = compare(line, Some(&w), answer, None);
            assert_eq!((c.score, wrong(&c)), (100, vec![]), "{answer}");
            let all: String = c.pieces.iter().map(|(t, _)| t.as_str()).collect();
            assert_eq!(all, line);
        }
        // the words not split yet: only as the subtitle has it
        assert_eq!(compare(line, None, "昨日本を読んだよ", None).score, 100);
        assert!(compare(line, None, "きのうほんをよんだよ", None).score < 100);
    }

    // T-SUB-067: another spelling of the same word, once both are split
    #[test]
    fn another_spelling_of_the_word_is_right() {
        let (line, answer) = ("音楽を聴くこと", "音楽を聞く事");
        let l = words(
            line,
            &[("音楽", "音楽", "おんがく"), ("聴く", "聴く", "きく")],
        );
        let a = words(
            answer,
            &[
                ("音楽", "音楽", "おんがく"),
                ("聞く", "聞く", "きく"),
                ("事", "事", "こと"),
            ],
        );
        assert!(compare(line, Some(&l), answer, None).score < 100);
        assert_eq!(compare(line, Some(&l), answer, Some(&a)).score, 100);
    }

    // T-SUB-067: only the pieces missed are marked, wherever they are
    #[test]
    fn the_pieces_missed_are_marked() {
        let line = "猫が好きです";
        let w = words(line, &[("猫", "猫", "ねこ"), ("好き", "好き", "すき")]);
        let c = compare(line, Some(&w), "いぬが好きです", None);
        assert_eq!(wrong(&c), ["猫"]);
        assert!((60..90).contains(&c.score), "{c:?}");
        // a character left out
        let c = compare(line, Some(&w), "猫好きです", None);
        assert_eq!(wrong(&c), ["が"]);
        // one too many: every piece is there, but it is not perfect
        let c = compare(line, Some(&w), "猫がが好きです", None);
        assert_eq!(wrong(&c), Vec::<&str>::new());
        assert!(c.score < 100, "{c:?}");
        // nothing of it
        let c = compare(line, Some(&w), "ぴょん", None);
        assert_eq!(c.score, 0, "{c:?}");
        // other languages by the letter
        let c = compare("Don't stop, now.", None, "dont stob now", None);
        assert_eq!(wrong(&c), ["p"]);
        // a mistake in a long line still counts
        let long = "あ".repeat(150);
        assert_eq!(compare(&long, None, &long[3..], None).score, 99);
    }

    // T-SUB-067: music and sounds have nothing to write
    #[test]
    fn lines_with_nothing_to_write_are_not_asked() {
        for line in ["", "♪～", "（ドアの音）", "…！？"] {
            assert!(!can_be_written(line), "{line}");
        }
        assert!(can_be_written("（太郎）え？"));
        // brackets never closed are part of the line
        assert!(can_be_written("（太郎"));
    }

    // T-SUB-067: any answer is compared without a panic and within bounds
    #[test]
    fn odd_answers_are_compared() {
        let line = "猫が好き";
        let w = words(line, &[("猫", "猫", "ねこ"), ("好き", "好き", "すき")]);
        for answer in [
            "",
            "?",
            "🐈🐈",
            &"ねこ".repeat(2_000),
            "ねこがすきねこがすき",
        ] {
            let c = compare(line, Some(&w), answer, None);
            assert!(c.score < 100, "{answer}");
        }
        assert_eq!(compare("", None, "", None).pieces, []);
    }
}
