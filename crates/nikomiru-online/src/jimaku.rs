// SPDX-License-Identifier: GPL-3.0-only

//! The Jimaku client (MET-003, ADR 0008 §4): entries searched by title, their
//! files, the downloads; the key goes only to the Jimaku host.
//!
//! Translated from Fushi `packages/fushi_engine/lib/media/video/jimaku_client.dart`
//! (commit `ac8034e`).

use reqwest::Url;
use serde_json::Value;

use crate::error::OnlineError;
use crate::http::{Http, checked_url};
use crate::language::{subtitle_episode, subtitle_language, subtitle_season};
use crate::{Candidate, FileKind, Locator, Provider, ProviderId, SearchRequest};

/// The real service.
pub const BASE: &str = "https://jimaku.cc/api";

/// The entries whose files are listed for one search: the first ones are
/// nearly always the work looked for.
const ENTRIES: usize = 2;

const NAME: &str = "Jimaku";

/// A Jimaku entry: one work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its id.
    pub id: u64,
    /// Its name: romaji, else English, else Japanese.
    pub name: String,
    /// The season its names state: each season of a series is an entry of
    /// its own on Jimaku.
    pub season: EntrySeason,
}

/// The season of a Jimaku entry, from its names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntrySeason {
    /// No season stated: the first, or the only one.
    Plain,
    /// The season stated: `2nd Season`, `Season 2`, `S2`, `第2期`, `II`.
    Stated(u32),
    /// Films, OVAs, specials, a part or a final season without a number.
    Other,
}

impl EntrySeason {
    /// The season of an entry named `names` (romaji, English, Japanese).
    pub fn of(names: &[&str]) -> Self {
        let seasons: Vec<Self> = names.iter().map(|n| season_of_name(n)).collect();
        seasons
            .iter()
            .find(|s| matches!(s, Self::Stated(_)))
            .or_else(|| seasons.iter().find(|s| **s == Self::Other))
            .copied()
            .unwrap_or(Self::Plain)
    }

    /// Whether an entry of this season holds the season `wanted`.
    pub fn holds(self, wanted: u32) -> bool {
        match self {
            Self::Plain => wanted == 1,
            Self::Stated(s) => s == wanted,
            Self::Other => false,
        }
    }
}

/// The words of an entry's name that make it something else than a season.
const NOT_A_SEASON: [&str; 10] = [
    "ova", "ovas", "oad", "oads", "movie", "movies", "film", "special", "specials", "recap",
];

/// Seasons written as Roman numerals at the end of a name (`Overlord II`).
const ROMAN: [&str; 9] = ["II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];

fn season_of_name(name: &str) -> EntrySeason {
    let lower = name.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words.iter().any(|w| NOT_A_SEASON.contains(w)) || lower.contains("final season") {
        return EntrySeason::Other;
    }
    // `2nd Season Part 2`: the part is a half of the season
    let mut tokens: Vec<&str> = name.split_whitespace().collect();
    let mut part = false;
    if let [.., word, number] = tokens.as_slice()
        && ["part", "cour"].contains(&word.to_lowercase().as_str())
        && number.chars().all(|c| c.is_ascii_digit())
    {
        tokens.truncate(tokens.len() - 2);
        part = true;
    }
    if let Some(last) = tokens.last()
        && let Some(i) = ROMAN.iter().position(|r| r == last)
    {
        return EntrySeason::Stated(i as u32 + 2);
    }
    match nikomiru_text::filename::parse_name(&tokens.join(" ")).season {
        Some(s) => EntrySeason::Stated(s),
        None if part => EntrySeason::Other,
        None => EntrySeason::Plain,
    }
}

/// A title with its punctuation made spaces: Jimaku finds nothing for
/// `Re - ZERO, Starting Life in Another World`, and finds it without.
fn loose(title: &str) -> String {
    title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A file of an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Its name.
    pub name: String,
    /// Its address.
    pub url: String,
    /// Its size.
    pub size: Option<u64>,
}

fn protocol(reason: &str) -> OnlineError {
    OnlineError::Protocol {
        provider: NAME.into(),
        reason: reason.into(),
    }
}

/// The entries of a search answer; malformed ones are skipped.
pub fn parse_entries(json: &Value) -> Result<Vec<Entry>, OnlineError> {
    let Value::Array(items) = json else {
        return Err(protocol("the search answer is not a list"));
    };
    Ok(items
        .iter()
        .filter_map(|e| {
            let id = e.get("id")?.as_u64()?;
            let text = |k: &str| {
                e.get(k)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            };
            let names: Vec<&str> = ["name", "english_name", "japanese_name"]
                .into_iter()
                .filter_map(text)
                .collect();
            let name = names
                .first()
                .map_or_else(|| format!("#{id}"), |n| (*n).to_string());
            Some(Entry {
                id,
                name,
                season: EntrySeason::of(&names),
            })
        })
        .collect())
}

/// The files of a files answer; malformed ones are skipped.
pub fn parse_files(json: &Value) -> Result<Vec<File>, OnlineError> {
    let Value::Array(items) = json else {
        return Err(protocol("the files answer is not a list"));
    };
    Ok(items
        .iter()
        .filter_map(|f| {
            Some(File {
                name: f.get("name")?.as_str()?.to_string(),
                url: f.get("url")?.as_str()?.to_string(),
                size: f.get("size").and_then(Value::as_u64),
            })
        })
        .collect())
}

/// A Jimaku client.
#[derive(Debug)]
pub struct Jimaku {
    http: Http,
    base: Url,
    key: String,
}

impl Jimaku {
    /// A client of the Jimaku at `base` with the API key `key`.
    pub fn new(http: Http, base: &str, key: &str) -> Result<Self, OnlineError> {
        if key.trim().is_empty() {
            return Err(OnlineError::NoKey {
                provider: NAME.into(),
            });
        }
        Ok(Self {
            http,
            base: checked_url(base)?,
            key: key.trim().to_string(),
        })
    }

    fn endpoint(&self, path: &str) -> Result<Url, OnlineError> {
        let base = self.base.as_str().trim_end_matches('/');
        Url::parse(&format!("{base}/{path}"))
            .map_err(|_| OnlineError::BadUrl(format!("{base}/{path}")))
    }

    fn headers(&self) -> [(&str, &str); 2] {
        [
            ("Authorization", self.key.as_str()),
            ("Accept", "application/json"),
        ]
    }

    /// The entries for `query`: anime first, then live action (Jimaku filters
    /// on `anime`, `true` by default: Fushi's BUG-1694).
    pub fn search_entries(&self, query: &str) -> Result<Vec<Entry>, OnlineError> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        for anime in ["true", "false"] {
            let mut url = self.endpoint("entries/search")?;
            url.query_pairs_mut()
                .append_pair("query", query.trim())
                .append_pair("anime", anime);
            let answer = self.http.get(&url, &self.headers())?.ok(NAME)?;
            let entries = parse_entries(&answer.json(NAME)?)?;
            if !entries.is_empty() {
                return Ok(entries);
            }
        }
        Ok(Vec::new())
    }

    /// The entries for a title: as it is, then with its punctuation made
    /// spaces.
    fn search_title(&self, title: &str) -> Result<Vec<Entry>, OnlineError> {
        let entries = self.search_entries(title)?;
        let plain = loose(title);
        if entries.is_empty() && plain != title.trim() {
            return self.search_entries(&plain);
        }
        Ok(entries)
    }

    /// The entries whose files are listed for `request`: the series
    /// identified first, then its title (MET-003). Each season is an entry of
    /// its own, and the AniList id is often the first season's: when no entry
    /// holds the season asked for, they are searched by the names of the
    /// entry found and by the title, and those of the season taken.
    fn entries(&self, request: &SearchRequest) -> Result<Vec<Entry>, OnlineError> {
        let holds = |entries: &[Entry]| match request.season {
            None => !entries.is_empty(),
            Some(s) => entries.iter().any(|e| e.season.holds(s)),
        };
        let mut entries = match request.anilist_id {
            Some(id) => self.search_anilist(id)?,
            None => Vec::new(),
        };
        if !holds(&entries) {
            let mut queries: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
            queries.push(request.title.clone());
            for query in queries {
                for found in self.search_title(&query)? {
                    if !entries.iter().any(|e| e.id == found.id) {
                        entries.push(found);
                    }
                }
                if holds(&entries) {
                    break;
                }
            }
        }
        Ok(match request.season {
            Some(s) if holds(&entries) => entries
                .into_iter()
                .filter(|e| e.season.holds(s))
                .take(ENTRIES)
                .collect(),
            _ => entries.into_iter().take(ENTRIES).collect(),
        })
    }

    /// The entries of the AniList series `id` (MET-003).
    pub fn search_anilist(&self, id: u64) -> Result<Vec<Entry>, OnlineError> {
        let mut url = self.endpoint("entries/search")?;
        url.query_pairs_mut()
            .append_pair("anilist_id", &id.to_string());
        let answer = self.http.get(&url, &self.headers())?.ok(NAME)?;
        parse_entries(&answer.json(NAME)?)
    }

    /// The files of an entry.
    pub fn files(&self, entry: u64) -> Result<Vec<File>, OnlineError> {
        let url = self.endpoint(&format!("entries/{entry}/files"))?;
        let answer = self.http.get(&url, &self.headers())?.ok(NAME)?;
        parse_files(&answer.json(NAME)?)
    }

    /// A file address the key may go to: on the Jimaku host.
    fn file_url(&self, url: &str) -> Result<Url, OnlineError> {
        let parsed = checked_url(url)?;
        let same = parsed.host_str() == self.base.host_str()
            && parsed.port_or_known_default() == self.base.port_or_known_default();
        if same {
            Ok(parsed)
        } else {
            Err(OnlineError::BadUrl(url.to_string()))
        }
    }
}

impl Provider for Jimaku {
    fn id(&self) -> ProviderId {
        ProviderId::Jimaku
    }

    fn search(&mut self, request: &SearchRequest) -> Result<Vec<Candidate>, OnlineError> {
        let mut out = Vec::new();
        let entries = self.entries(request)?;
        let mut files = Vec::new();
        for entry in &entries {
            for file in self.files(entry.id)? {
                // an entry of another season: not its files that say so
                let other_season = request.season.is_some_and(|s| {
                    !entry.season.holds(s) && subtitle_season(&file.name).is_some_and(|f| f != s)
                });
                if !other_season {
                    files.push((entry, file));
                }
            }
        }
        let offset = absolute_offset(
            files.iter().map(|(_, f)| f.name.as_str()),
            request,
            !entries.is_empty()
                && entries
                    .iter()
                    .all(|e| request.season.is_some_and(|s| e.season.holds(s))),
        );
        for (entry, file) in files {
            out.push(Candidate {
                provider: ProviderId::Jimaku,
                locator: Locator::Url(file.url),
                language: subtitle_language(&file.name).map(str::to_string),
                episode: subtitle_episode(&file.name).map(|e| match offset {
                    Some(o) if e > o => e - o,
                    _ => e,
                }),
                kind: FileKind::of(&file.name),
                file_name: file.name,
                source: entry.name.clone(),
                machine_translated: false,
                size: file.size,
                order: out.len(),
            });
        }
        Ok(out)
    }

    fn download(&mut self, candidate: &Candidate) -> Result<Vec<u8>, OnlineError> {
        let Locator::Url(url) = &candidate.locator else {
            return Err(protocol("not a Jimaku file"));
        };
        let url = self.file_url(url)?;
        Ok(self.http.file(&url, &self.headers())?.ok(NAME)?.body)
    }
}

/// What to take off the episodes of a later season's entry numbered from
/// the first season on (Re:Zero's third season is 51…66 on Jimaku, 1…16 in a
/// library): its first episode becomes 1. Only for an entry of the season
/// asked for, past the first, when none of its files is the episode asked for.
fn absolute_offset<'a>(
    names: impl Iterator<Item = &'a str>,
    request: &SearchRequest,
    of_the_season: bool,
) -> Option<u32> {
    let (Some(season), Some(wanted)) = (request.season, request.episode) else {
        return None;
    };
    if season < 2 || !of_the_season {
        return None;
    }
    let episodes: Vec<u32> = names.filter_map(subtitle_episode).collect();
    if episodes.contains(&wanted) {
        return None;
    }
    let first = episodes.into_iter().min()?;
    (first > 1).then(|| first - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // T-MET-003: Fushi `parseJimakuEntries`, `parseJimakuFiles`
    #[test]
    fn answers_are_read_leniently() {
        let entries = parse_entries(&json!([
            {"id": 1, "name": "Sousou no Frieren", "anilist_id": 154587},
            {"id": 2, "name": "", "english_name": "Frieren"},
            {"id": 3, "japanese_name": "葬送のフリーレン"},
            {"id": 4},
            {"name": "no id"},
            "junk"
        ]))
        .unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            ["Sousou no Frieren", "Frieren", "葬送のフリーレン", "#4"]
        );
        assert!(parse_entries(&json!({"error": "x"})).is_err());
        let files = parse_files(&json!([
            {"name": "a.srt", "url": "https://jimaku.cc/entry/1/download/a.srt", "size": 10},
            {"name": "b.srt"},
        ]))
        .unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].size, Some(10));
    }

    #[test]
    fn the_season_of_an_entry_comes_from_its_names() {
        use EntrySeason::{Other, Plain, Stated};
        for (names, season) in [
            (&["Re:Zero kara Hajimeru Isekai Seikatsu"][..], Plain),
            (
                &["Re:Zero kara Hajimeru Isekai Seikatsu 2nd Season"],
                Stated(2),
            ),
            (
                &[
                    "Re:Zero kara Hajimeru Isekai Seikatsu 2nd Season Part 2",
                    "Re:ZERO -Starting Life in Another World- Season 2 Part 2",
                ],
                Stated(2),
            ),
            (
                &[
                    "Re:Zero kara Hajimeru Isekai Seikatsu",
                    "Re:ZERO -Starting Life in Another World- Season 4",
                ],
                Stated(4),
            ),
            (&["Re:Zero kara Hajimeru Isekai Seikatsu OVAs"], Other),
            (&["Shingeki no Kyojin: The Final Season"], Other),
            (&["Kimetsu no Yaiba Movie: Mugen Ressha-hen"], Other),
            (&["Spy x Family Part 2"], Other),
            (&["Overlord II"], Stated(2)),
            (&["Overlord IV"], Stated(4)),
            (&["Oshi no Ko 第2期"], Stated(2)),
        ] {
            assert_eq!(EntrySeason::of(names), season, "{names:?}");
        }
        assert!(Plain.holds(1) && !Plain.holds(4));
        assert!(Stated(4).holds(4) && !Stated(4).holds(1));
        assert!(!Other.holds(1));
        assert_eq!(
            loose("Re - ZERO, Starting Life in Another World"),
            "Re ZERO Starting Life in Another World"
        );
    }

    #[test]
    fn a_later_season_numbered_from_the_first_starts_at_one() {
        let request = |season, episode| SearchRequest {
            season,
            episode,
            ..SearchRequest::default()
        };
        let third = ["Re Zero (2024) - 51.ass", "Re Zero (2024) - 52.ass"];
        let offset = |names: &[&str], r: &SearchRequest, of_the_season| {
            absolute_offset(names.iter().copied(), r, of_the_season)
        };
        assert_eq!(offset(&third, &request(Some(3), Some(1)), true), Some(50));
        // not an entry chosen for its season, nor the first season
        assert_eq!(offset(&third, &request(Some(3), Some(1)), false), None);
        assert_eq!(offset(&third, &request(Some(1), Some(1)), true), None);
        assert_eq!(offset(&third, &request(None, Some(1)), true), None);
        // the episode is there as it is
        assert_eq!(offset(&third, &request(Some(3), Some(51)), true), None);
        let fourth = ["Re_Zero.S04E01.#67.srt", "Re_Zero.S04E02.#68.srt"];
        assert_eq!(offset(&fourth, &request(Some(4), Some(2)), true), None);
    }

    #[test]
    fn the_key_stays_on_the_jimaku_host() {
        let http = Http::new("").unwrap();
        assert!(matches!(
            Jimaku::new(http.clone(), BASE, " "),
            Err(OnlineError::NoKey { .. })
        ));
        let j = Jimaku::new(http, BASE, "k").unwrap();
        assert!(
            j.file_url("https://jimaku.cc/entry/1/download/a.srt")
                .is_ok()
        );
        assert!(j.file_url("https://evil.example/a.srt").is_err());
        assert!(j.file_url("http://jimaku.cc/a.srt").is_err());
    }
}
