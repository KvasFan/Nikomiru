// SPDX-License-Identifier: GPL-3.0-only

//! The openings and endings of an episode, from AniSkip (PLY-025): times
//! its users gave, by MyAnimeList id and episode. Asked only when the user
//! turned it on; what is sent is those two numbers, and for an entry of
//! another season than the one identified, the title to AniList or Jikan.

use reqwest::Url;
use serde_json::Value;

use crate::error::OnlineError;
use crate::http::{Http, checked_url};
use crate::jimaku::EntrySeason;
use crate::metadata::{MetadataSource, SeriesInfo, normalize};

/// The real AniSkip.
pub const ANISKIP: &str = "https://api.aniskip.com/v2";

const NAME: &str = "AniSkip";

/// What a part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipKind {
    /// The opening.
    Opening,
    /// The ending.
    Ending,
}

/// A part of the episode, as someone measured it in their file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkipTime {
    /// What it is.
    pub kind: SkipKind,
    /// Its start, in milliseconds.
    pub start_ms: i64,
    /// Its end.
    pub end_ms: i64,
    /// The length of that file: another cut has other times.
    pub length_ms: i64,
}

/// The episode asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkipQuery {
    /// The series as identified (MET-001).
    pub series: SeriesInfo,
    /// The season of the episode.
    pub season: u32,
    /// Its number in the season.
    pub episode: u32,
}

/// The times of an answer; malformed ones are skipped.
pub fn parse(json: &Value) -> Result<Vec<SkipTime>, OnlineError> {
    let Some(results) = json["results"].as_array() else {
        return Err(OnlineError::Protocol {
            provider: NAME.into(),
            reason: "no list of results".into(),
        });
    };
    let ms = |v: &Value| {
        v.as_f64()
            .filter(|s| (0.0..=86_400.0).contains(s))
            .map(|s| (s * 1000.0).round() as i64)
    };
    Ok(results
        .iter()
        .filter_map(|r| {
            let time = SkipTime {
                kind: match r["skipType"].as_str()? {
                    "op" => SkipKind::Opening,
                    "ed" => SkipKind::Ending,
                    _ => return None,
                },
                start_ms: ms(&r["interval"]["startTime"])?,
                end_ms: ms(&r["interval"]["endTime"])?,
                length_ms: ms(&r["episodeLength"])?,
            };
            (time.start_ms < time.end_ms).then_some(time)
        })
        .collect())
}

/// An AniSkip client.
#[derive(Debug, Clone)]
pub struct AniSkip {
    http: Http,
    base: Url,
}

impl AniSkip {
    /// A client of the AniSkip at `base`.
    pub fn new(http: Http, base: &str) -> Result<Self, OnlineError> {
        Ok(Self {
            http,
            base: checked_url(base)?,
        })
    }

    /// The openings and endings known for an episode, of files of any
    /// length; none when nobody measured it.
    pub fn times(&self, mal_id: u64, episode: u32) -> Result<Vec<SkipTime>, OnlineError> {
        let base = self.base.as_str().trim_end_matches('/');
        // a length of 0 asks for every file's
        let url = checked_url(&format!(
            "{base}/skip-times/{mal_id}/{episode}?types=op&types=ed&episodeLength=0"
        ))?;
        let answer = self.http.get(&url, &[("Accept", "application/json")])?;
        if answer.status == 404 {
            return Ok(Vec::new());
        }
        parse(&answer.ok(NAME)?.json(NAME)?)
    }
}

/// Whether a title says it is the second half (or later) of a season, whose
/// episodes are counted from one again.
fn later_part(info: &SeriesInfo) -> bool {
    info.titles().any(|t| {
        let words: Vec<String> = t
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        words.windows(2).any(|w| match (w[0].as_str(), &w[1]) {
            ("part" | "cour", n) => n.parse::<u32>().map_or(n == "ii", |n| n > 1),
            (n, word) => {
                word == "cour"
                    && n.trim_end_matches(char::is_alphabetic)
                        .parse::<u32>()
                        .is_ok_and(|n| n > 1)
            }
        })
    })
}

fn season(info: &SeriesInfo) -> EntrySeason {
    let names: Vec<&str> = std::iter::once(info.romaji.as_str())
        .chain(info.english.as_deref())
        .chain(info.native.as_deref())
        .collect();
    EntrySeason::of(&names)
}

/// Whether `episode` can be one of `info`'s.
fn has_episode(info: &SeriesInfo, episode: u32) -> bool {
    episode > 0 && info.episodes.is_none_or(|n| episode <= n)
}

/// The MyAnimeList id of the season asked: each season is an entry of its
/// own. The series as identified when it is that season's; else the one
/// entry of the source that is, or none when it is not sure.
pub fn season_id(
    query: &SkipQuery,
    source: &mut dyn MetadataSource,
) -> Result<Option<u64>, OnlineError> {
    let own = &query.series;
    if season(own).holds(query.season) && !later_part(own) {
        return Ok(own.mal_id.filter(|_| has_episode(own, query.episode)));
    }
    let bases: Vec<String> = [Some(&own.romaji), own.english.as_ref(), own.native.as_ref()]
        .into_iter()
        .flatten()
        .map(|t| normalize(t))
        .filter(|t| !t.is_empty())
        .collect();
    let found: Vec<SeriesInfo> = source
        .search(&own.romaji)?
        .into_iter()
        .filter(|i| season(i).holds(query.season))
        .filter(|i| {
            i.titles()
                .map(normalize)
                .any(|t| bases.iter().any(|b| t.starts_with(b.as_str())))
        })
        .collect();
    let (parts, whole): (Vec<_>, Vec<_>) = found.into_iter().partition(later_part);
    let [one] = whole.as_slice() else {
        return Ok(None);
    };
    // with a second half, the episodes past the first are another entry's
    if !has_episode(one, query.episode) || (!parts.is_empty() && one.episodes.is_none()) {
        return Ok(None);
    }
    Ok(one.mal_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::Source;

    // T-PLY-025
    #[test]
    fn the_times_of_an_answer() {
        let json = serde_json::json!({
            "found": true, "statusCode": 200, "message": "ok",
            "results": [
                {"interval": {"startTime": 6.576, "endTime": 96.576}, "skipType": "op",
                 "skipId": "a", "episodeLength": 1566.565},
                {"interval": {"startTime": 1460, "endTime": 1550}, "skipType": "ed",
                 "skipId": "b", "episodeLength": 1561},
                {"interval": {"startTime": 1, "endTime": 2}, "skipType": "recap",
                 "skipId": "c", "episodeLength": 1561},
                {"interval": {"startTime": 90, "endTime": 10}, "skipType": "op",
                 "skipId": "d", "episodeLength": 1561},
                {"interval": {"startTime": -5, "endTime": 10}, "skipType": "op"},
            ],
        });
        assert_eq!(
            parse(&json).unwrap(),
            [
                SkipTime {
                    kind: SkipKind::Opening,
                    start_ms: 6_576,
                    end_ms: 96_576,
                    length_ms: 1_566_565
                },
                SkipTime {
                    kind: SkipKind::Ending,
                    start_ms: 1_460_000,
                    end_ms: 1_550_000,
                    length_ms: 1_561_000
                },
            ]
        );
        assert!(parse(&serde_json::json!({"found": true})).is_err());
    }

    struct Listed(Vec<SeriesInfo>, usize);

    impl MetadataSource for Listed {
        fn source(&self) -> Source {
            Source::AniList
        }
        fn search(&mut self, _: &str) -> Result<Vec<SeriesInfo>, OnlineError> {
            self.1 += 1;
            Ok(self.0.clone())
        }
    }

    fn entry(title: &str, mal: u64, episodes: Option<u32>) -> SeriesInfo {
        SeriesInfo {
            mal_id: Some(mal),
            romaji: title.into(),
            episodes,
            ..SeriesInfo::default()
        }
    }

    // T-PLY-025
    #[test]
    fn the_entry_of_the_right_season_or_none() {
        let ask = |list: &[SeriesInfo], series: &SeriesInfo, season, episode| {
            let mut source = Listed(list.to_vec(), 0);
            let query = SkipQuery {
                series: series.clone(),
                season,
                episode,
            };
            let id = season_id(&query, &mut source).unwrap();
            (id, source.1)
        };
        let first = entry("Kaze no Uta", 1, Some(12));
        let second = entry("Kaze no Uta 2nd Season", 2, Some(13));
        let half = entry("Kaze no Uta 2nd Season Part 2", 3, Some(12));
        let other = entry("Yama no Uta 2nd Season", 4, Some(12));
        let all = [first.clone(), second.clone(), half.clone(), other.clone()];
        // the entry identified, with nothing asked
        assert_eq!(ask(&all, &first, 1, 3), (Some(1), 0));
        assert_eq!(ask(&all, &second, 2, 3), (Some(2), 0));
        // counted on from an earlier season: not this entry's
        assert_eq!(ask(&all, &first, 1, 25), (None, 0));
        // another season: its own entry, never the first season's
        assert_eq!(ask(&all, &first, 2, 9), (Some(2), 1));
        assert_eq!(ask(&all, &first, 2, 14), (None, 1), "the second half's");
        assert_eq!(ask(&all, &first, 3, 1), (None, 1));
        assert_eq!(
            ask(&all, &second, 1, 1),
            (None, 1),
            "Plain has another name"
        );
        assert_eq!(ask(std::slice::from_ref(&half), &first, 2, 1), (None, 1));
        let unknown = entry("Kaze no Uta 2nd Season", 2, None);
        assert_eq!(ask(&[unknown.clone(), half], &first, 2, 1), (None, 1));
        assert_eq!(ask(&[unknown], &first, 2, 1), (Some(2), 1));
        // two that fit: neither
        let twin = entry("Kaze no Uta Season 2", 5, Some(12));
        assert_eq!(ask(&[second, twin], &first, 2, 1), (None, 1));
    }
}
