# Nikomiru — Test plan

| Field | Value |
|---|---|
| Status | Draft v0.1 |
| Date | 2026-10-19 |
| Related documents | [SPECIFICATION.md](SPECIFICATION.md) · [ROADMAP.md](ROADMAP.md) |

## 1. Principles

1. **Every requirement has at least one test.** The test carries the requirement ID (`T-SUB-012` verifies `SUB-012`). Coverage is checked by `cargo xtask trace` (§8).
2. **Pure logic without a display.** Text, subtitles, dictionaries, Anki and library are tested without the UI toolkit (egui, winit, OpenGL) or mpv (SPECIFICATION ARC-010). Most of the tests are concentrated here.
3. **Deterministic and offline.** The default suite does not use the network, does not depend on the real clock (injectable clock in `nikomiru-core`) and does not depend on files outside the repository. Tests with network, real data or real Anki are separate and optional (§2, levels L5–L7).
4. **Fushi is the oracle.** Where a Fushi test exists, its input and output vectors are ported as conformance tests (§5). Every Fushi bug cited in SPECIFICATION becomes a regression test.
5. **Every Nikomiru bug produces a test** before the fix (§7).
6. **Test tools follow the license policy** (SPECIFICATION §3.5), even though they are not distributed.

---

## 2. Levels

| Level | What | Where | When it runs |
|---|---|---|---|
| L1 Unit | Functions and types, specific cases | `#[cfg(test)]` in the crate | Every push |
| L2 Property | Invariants with generated inputs (`proptest`) | `#[cfg(test)]`, `tests/` | Every push (256 cases); nightly 100k cases |
| L3 Snapshot | Structured outputs compared with approved files (`insta`): the popup's view model, Anki field HTML, ffmpeg argv, the AccessKit trees of the views (roles and names, through `egui_kittest`) | `tests/snapshots/` | Every push |
| L4 Integration | Crates against real local dependencies: ffmpeg, filesystem, redb, fake AnkiConnect (`nikomiru_anki::fake`, [ADR 0007](adr/0007-mining-to-anki.md)) | `crates/*/tests/` | Every PR |
| L5 mpv integration | Headless libmpv (`vo=null`, `ao=null`) on the generated fixtures | `crates/nikomiru-player/tests/` | Every PR |
| L6 GUI end-to-end | Real app driven by the **test harness** (§2.1), under Xvfb (X11) and headless Weston or virtual KWin (Wayland), with Mesa llvmpipe | `tests/e2e/` | Every PR (smoke); nightly (full) |
| L7 External | Real Anki desktop with AnkiConnect; real online services (AniList, Jimaku); real user data (JMdict, …) | `#[ignore]`, name starting with `l7_`, + `cargo xtask test --anki-e2e / --live / --realdata` | Nightly or by hand |
| L8 Performance | `criterion` benchmarks and harness metrics, with thresholds (§6.15) | `benches/`, `tests/e2e/perf_*` | Nightly |
| L9 Manual | Exploratory milestone and release checklists (§9) | this document | End of milestone, release |

### 2.1 GUI test harness

- Cargo feature `test-harness` of `nikomiru-app`, **never enabled in release builds** (verified by T-SEC-004). It enables `nikomiru-ui/test-harness`.
- Start: `nikomiru --test-harness <socket>`. The test listens on the socket and the application connects to it. Protocol: JSON lines on a Unix socket; each command `{"cmd": …}` gets one answer, `{"ok":true,"result":…}` or `{"ok":false,"error":"…"}`.
- The L6 tests live in `tests/e2e/`, a test target of `nikomiru-app` with `required-features = ["test-harness"]`, so `CARGO_BIN_EXE_nikomiru` is the harness build. Each test starts its own `kwin_wayland --virtual` on a private D-Bus bus without service activation, with isolated XDG folders and a private `XDG_RUNTIME_DIR`: no real portal, audio server or user file is reached, and mpv's audio output is `null` (without an audio server, probing PipeWire can hang mpv's core on a quick second load). A desktop kills the app a failed test leaves running. `cargo xtask ci --full` runs them.
- Commands:
  - `open {path}`, `wait {event, timeout_ms}`, `key {code, mods}` (`code` is a W3C key name such as `Space`, `mods` a list of `Ctrl`, `Shift`, `Alt`; the key goes through the window's key handler, as a real one does), `drop {paths}` (paths; the first goes through the window's drop handler);
  - `click_grapheme {layer, cue_index, grapheme_index}` (through the overlay's click command, with the popup's fallback place), `popup_button {replay | goto}`;
  - `lookup {text}`: a root popup for `text`, opened as a click on a subtitle word opens one but with no cue behind it (fallback place); `popup_content {level}`: the view model of that popup as JSON (POP-009), `null` while it looks up;
  - `state {}`: player state, open popups (with the card button of each entry, `add`, `exists`, `last`, `busy` or `unknown`, and the entry whose card menu is open), visible cues, toasts, dictionaries page;
  - `anki {action, config?}`: the Anki settings page — `open`, `close`, and its buttons `test`, `create-lapis`, `save` with the saved settings changed by `config` (a TOML `[anki]` body); `state` shows the page (`anki_page`: open, busy, status, decks, note types, fields);
  - `locate {path}`: answers the file dialog of "Locate the file" (ANK-052);
  - `card {level, entry, item?}`: an entry's card button, or with `item` (`overwrite`, `open-in-anki`, `add-anyway`) an item of its menu, through the view's commands (ANK-030);
  - `dict_css {id, css}`: a dictionary's CSS saved through the command of its editor's Save button;
  - `mpv_get {property}`: read-only, for metrics; read on the harness thread, never on the UI thread, which renders the video;
  - `quit {}`;
  - planned: `hover_grapheme {…}`, `click {selector}` (through the AccessKit tree).
- Events: `file-loaded`, `first-frame` (the first position after the load), `cue-shown {index, time_pos}`, `popup-rendered {level, query, headwords}` (after the buffer swap of the first frame that draws the popup), `dictionary-imported`, `screenshot-saved {path}`, `card-created {note_id}` (a card made or overwritten in Anki), `error {code}` (`code` is the Fluent id of the error, ERR-001); planned: `library-ready` (M5). `wait` drops the events before the one it waits for and fails on an `error`.
- Screenshots for review and for the repository page come from the L6 test `screenshots_of_the_interface`, in the locale of `NIKOMIRU_SCREENSHOTS_LANG` if set: with `NIKOMIRU_SCREENSHOTS=<folder>` it drives the app with the project's media and test dictionaries and saves the off-screen desktop with `spectacle` (KWin started with `KWIN_SCREENSHOT_NO_PERMISSION_CHECKS`).
- The harness runs its commands on the UI thread through the same entry points as the user's input (the key and drop handlers, the view's commands, the close path), not through internal shortcuts that skip the logic under test.

---

## 3. Tools

| Tool | License | Use |
|---|---|---|
| `cargo test`, `cargo-nextest` | MIT/Apache · Apache-2.0 OR MIT | Running the tests |
| `proptest` | MIT OR Apache-2.0 | L2 and structured fuzzing |
| `insta`, `cargo-insta` | Apache-2.0 | L3 |
| `egui_kittest` | MIT OR Apache-2.0 | Tests of the egui views through AccessKit, with no renderer |
| `wiremock` | MIT/Apache-2.0 | Fake online services (M7). AnkiConnect has its own fake, `nikomiru_anki::fake` (feature `test-support`): a `std::net` server that answers from a script, records the requests and can close a connection before replying or never reply |
| `tempfile` | MIT OR Apache-2.0 | Isolated XDG directories for each test |
| `criterion` | Apache-2.0 OR MIT | L8 |
| `cargo-llvm-cov` | Apache-2.0 OR MIT | Coverage (NFR-MAINT-02) |
| `cargo-deny`, `cargo-about` | MIT OR Apache-2.0 | Licenses (T-LIC-*) |
| Xvfb, Weston, Mesa llvmpipe | MIT/X11 | Headless display for L6 |
| `desktop-file-validate` (desktop-file-utils) | GPL-2.0-or-later | T-APP-002 |
| KWin (`kwin_wayland --virtual`) | GPL-2.0-or-later | Off-screen Wayland compositor for L6 and for the S1, S1q and S5 measurements (ADR 0001, ADR 0003, ADR 0006); **only as an external program** |
| ffmpeg, ffprobe, libmpv | LGPL/GPL | Generating and checking the fixtures |
| Anki desktop + AnkiConnect | AGPL-3.0 / GPL | **Only as external programs** in L7: they are neither linked nor distributed |

**Excluded**: `cargo-fuzz`/`libfuzzer-sys`, because the license includes NCSA (not on the list). Coverage-guided fuzzing with `afl` (AFL++, Apache-2.0) can be adopted only after a `cargo deny` check. Until then, fuzzing is done with `proptest` on arbitrary bytes and structured inputs (T-FUZZ-*).

---

## 4. Fixtures

All fixtures are **created by the project** (GPL-3.0) or **generated**. No third-party dictionary, video or subtitle enters the repository.

### 4.1 Generated media (`cargo xtask fixtures`)

They are generated with ffmpeg `lavfi` in `target/fixtures/`, with the `+bitexact` flag and without metadata. The tests check properties (durations, tracks, tones), not exact bytes.

| File | Content | Used by |
|---|---|---|
| `av_basic.mkv` | 12 s, 1280×720@30 `testsrc2`, `mpeg4` video (native encoder). **Audio 1** `jpn`: silence with 1 kHz tones at [2.0–2.5], [5.0–5.5], [8.0–8.5] s. **Audio 2** `eng`: 660 Hz tones at the same instants. **Subtitle 0** SRT `jpn` with cues aligned to the tones (`食べました`, `日本語を勉強しています。`, `ラーメンが好き`). **Subtitle 1** ASS `jpn` with styles, `\an8` and `\pos`. 3 chapters | PLY, SUB, ANK, STA |
| `av_noaudio.mp4` | 5 s of video only | ANK-035, PLY-012 |
| `av_vfr.mkv` | Variable frame rate (`setpts`) | PLY-001 (frame step) |
| `av_long.mkv` | 10 min, 320×180, tones every 30 s | STA-001, PLY-007, LIB-006 |
| `av_hd60_h264.mkv`, `av_hd60_hevc10.mkv` | 5 min 1920×1080@60 `testsrc2` (`libx264`, `libx265` 10-bit; only with `cargo xtask fixtures --perf`, nightly, cached) | T-PERF-03 |
| `-weird: name & spaces ü 日本.mkv` | Copy of `av_basic.mkv` | EXT-002, T-SEC-005 |
| `http:fake.mkv` | Copy of `av_basic.mkv` | EXT-002 (`file:` prefix) |
| `corrupt_*.mkv` | `av_basic.mkv` truncated or with random bytes | PLY-012, NFR-REL-02 |

### 4.2 Subtitles (versioned in `tests/fixtures/subs/`)

`basic.srt` · `bom_crlf.srt` · `tags_braces.srt` (`{\an8}`, `<i>`, `<font>`) · `out_of_order.srt` · `negative_duration.srt` · `overlap.srt` · `shift_jis.srt` · `euc_jp.srt` · `utf16le_bom.srt` · `gb18030.srt` · `cp1252.srt` · `settings.vtt` · `notes_styles.vtt` · `ruby.vtt` · `styles.ass` · `no_playres.ass` · `drawing.ass` (`\p1`) · `layers.ass` · `karaoke.ass` · `malformed_*.{srt,vtt,ass}`.

### 4.3 Dictionaries

- `tests/fixtures/dicts/mini-ja/` (handwritten JSON source; the zip is created by `xtask`):
  - about 80 terms chosen for the cases of §5 and §6.5: verbs of all classes (v1, v5k/k-s/g/s/t/n/b/m/r/u, vk, vs-i), i-adjectives and na-adjectives, compound nouns (食べ物, 日本語), ため, 取り扱い/取扱い, kana variants;
  - `tag_bank`, structured content (table, ruby, 2×2 px image `img/a.png`, `?query=` link), a `formOf` redirect, a term with `<script>`, `on*` attributes and a remote `<img>` (for T-SEC-001).
- `mini-freq` (rank-based) · `mini-freq-occ` (`frequencyMode: occurrence-based`, string values) · `mini-pitch` (pitch with `nasal`/`devoice` + ipa) · `mini-kanji` · `mini-norules` (no rules in any entry).
- Malicious ZIPs, generated: `evil-traversal.zip` (`../x`) · `evil-absolute.zip` (`/etc/x`) · `evil-symlink.zip` · `evil-bomb.zip` (ratio > 1000:1) · `evil-huge-entry.zip` (declared size > 512 MiB) · `evil-badjson.zip` · `wrapped-dir.zip` (legitimate, inside a folder: accepted) · `unicode-path.zip` (extra field 0x7075) · `zip64.zip`.
- Large synthetic dictionary (`xtask fixtures --large`): 300k terms, about 150 MB of JSON, PRNG with a fixed seed. Variants: 5 term + 3 freq + 1 pitch for T-PERF-04, plus `queries.txt` with 10k inflected sentences for the lookup benchmark (ADR 0002).

### 4.4 Anki

`tests/fixtures/anki/*.json`: handwritten AnkiConnect v6 responses for every action of ANK-005, including errors (duplicate, unsupported action, wrong API key).

### 4.5 Real data (optional, L7)

Variable `NIKOMIRU_REALDATA=/path`, with files provided by the user: `jmdict_english.zip`, `jmnedict.zip`, a frequency dictionary, a pitch accent dictionary, `android.db`, a real episode with ASS. If the variable is missing, the `#[ignore = "realdata"]` tests are skipped.

---

## 5. Conformance with Fushi

### 5.1 Vector sources

| Area | Fushi file (commit `ac8034e`) | Nikomiru test |
|---|---|---|
| Word scanning | `native/fushidicts/tests/word_scan_test.cpp`, `fushi/test/lookup/apostrophe_word_scan_bug2056_test.dart`, `reader_cue_gap_word_scan_bug3453_test.dart` | T-LKP-001…004 |
| Preprocessors | `native/fushidicts/tests/text_processor_test.cpp` | T-LKP-010…012 |
| Deinflection and popup | `native/fushidicts/tests/popup_json_deinflection_test.cpp`, `simple_dict_deinflection_test.cpp`, `en_inflection_lookup_test.cpp`, `fushi/test/dictionary/deinflection_grammar_tags_test.dart` | T-LKP-020…024 |
| Mixed orthography, Kansai | `native/fushidicts/tests/ja_mixed_orthography_lookup_test.cpp`, `ja_kansai_ta_boundary_test.cpp` | T-LKP-031, T-LKP-033 |
| Frequencies and pitch accent | `native/fushidicts/tests/freq_pitch_import_query_test.cpp`, `freq_pitch_merge_query_test.cpp`, `lookup_freq_pitch_enrichment_test.cpp`, `ipa_import_query_test.cpp` | T-LKP-035, T-LKP-040…043 |
| Korean (future) | `native/fushidicts/tests/korean_hangul_lookup_test.cpp` | T-LKP-012 |
| Import robustness | `native/fushidicts/tests/import_failure_boundary_test.cpp`, `import_memory_bound_test.cpp`, `hash_truncated_table_guard_test.cpp`, the `zip_*` tests, `media_import_query_test.cpp`, `simple_dict_css_test.cpp` (§5.3) | T-DIC-001, T-DIC-011…015 |
| Kanji, formats, titles | `native/fushidicts/tests/kanji_import_query_test.cpp`, `format_v2_upstream_sync_test.cpp`, `dict_name_uaf_e2e_test.cpp`, `yomitan_redirect_lookup_test.cpp` | T-LKP-032, T-LKP-034, T-LKP-037, T-DIC-003 |
| Sentence extraction | `fushi/test/lookup/sentence_extraction_test.dart` | T-TXT-007 |
| Character count | `fushi/test/stats/study_char_count_test.dart`, `study_char_count_parity_test.dart` | T-STA-003 |
| Interval coverage | `fushi/test/stats/interval_coverage_test.dart` | T-STA-001 |
| Subtitle parsers | `fushi/test/media/audiobook/srt_parser_test.dart`, `vtt_parser_test.dart`, `ass_parser_test.dart`, `subtitle_markup_test.dart` | T-SUB-001…004 |
| File names and resume | `fushi/test/media/video/video_filename_parser_test.dart`, `video_episode_start_policy_test.dart` | T-LIB-003, T-LIB-007 |
| AnkiConnect | `packages/fushi_anki/test/ankiconnect_service_test.dart` | T-ANK-001…005 |
| Return link | `packages/fushi_anki/test/card_source_link_test.dart`, `fushi/test/anki/card_source_link_uid_test.dart` | T-ANK-050, T-ANK-051 |
| Lapis | `fushi/test/anki/lapis_preset_test.dart` | T-ANK-012, T-ANK-013 |

### 5.2 Procedure

1. For each file in the table, the cases (input, configuration, expected output) are extracted into `tests/conformance/<area>.json`. Each case has a `provenance` field: Fushi file, test name, commit.
2. One Rust test per area reads the JSON and runs all the cases. A failing case shows its `provenance` in the message.
3. Cases that depend on **intentionally different** behaviors (SPECIFICATION §6.6.8) have `"divergence": "<requirement ID>"` and an updated expected output.
4. The dictionaries of Fushi's C++ tests are built in code: they are rewritten as Yomitan dictionaries in the `dictionaries` section of `tests/conformance/lookup.json`, which the runner zips and imports like any other dictionary.
5. The import-robustness cases (`tests/conformance/import.json`, run by `crates/nikomiru-dict/tests/conformance_import.rs`) describe their zip entry by entry: raw names, extra fields, ZIP64 sentinels, broken deflate streams, lying sizes. The runner writes the zip field by field, imports it and checks the error, or the title, types, counts, styles, media and terms; a damaged dictionary file must open or fail without a panic or a hang.
6. A case that fails because of a bug in a file that another work track owns gets `"known_failure": {"owner", "note"}`: the runner expects it to fail and fails as soon as it passes, so the mark goes with the fix. The open ones are listed in §5.3.
7. A Fushi case that cannot be expressed (source scans, internal APIs, Fushi's storage files, MDX) stays in the file with `"skip": true` and a note saying why, or where it went.

### 5.3 Coverage of fushidicts

Every test file of `native/fushidicts/tests` at `ac8034e`, and the Dart tests of §5.1 for the M3 areas. The prefixes are the case ids in the conformance files; skipped cases are counted apart.

| Fushi file | Nikomiru test, or why it does not apply |
|---|---|
| `word_scan_test.cpp` | `text.json` `scan-*` (9) |
| `text_processor_test.cpp` | `text.json` `tp-*` (35) |
| `korean_hangul_lookup_test.cpp` | `text.json` `ko-*` (46, 2 skipped: their lookups are the next ones), `lookup.json` `khl-*` (2) |
| `en_apostrophe_lookup_test.cpp` | `lookup.json` `eal-*` (6, 1 skipped: an asset guard) |
| `en_inflection_lookup_test.cpp` | `lookup.json` `eil-*` (43, 6 skipped: Fushi's `term_rules.flag` file) |
| `simple_dict_deinflection_test.cpp` | `lookup.json` `sdd-*` (8) |
| `popup_json_deinflection_test.cpp` | `lookup.json` `pjd-*` (4, 1 skipped: an engine state no lookup produces) |
| `popup_json_reading_merge_test.cpp` | `lookup.json` `prm-*` (2, 2 skipped: the MDX empty-reading merge) |
| `ja_mixed_orthography_lookup_test.cpp` | `lookup.json` `jmo-*` (10) |
| `ja_kansai_ta_boundary_test.cpp` | `lookup.json` `jkb-*` (25) |
| `yomitan_redirect_lookup_test.cpp` | `lookup.json` `yrl-*` (8) |
| `freq_pitch_import_query_test.cpp` | `lookup.json` `fpi-*` (1) |
| `freq_pitch_merge_query_test.cpp` | `lookup.json` `fpm-*` (3, 2 skipped: one dictionary registered in one role only) |
| `lookup_freq_pitch_enrichment_test.cpp` | `lookup.json` `lfe-*` (6) |
| `ipa_import_query_test.cpp` | `lookup.json` `iiq-*` (1) |
| `pitch_duplicate_notation_test.cpp` | `lookup.json` `pdn-*` (2) |
| `kanji_import_query_test.cpp` | `lookup.json` `kiq-*` (4) |
| `format_v2_upstream_sync_test.cpp` | `lookup.json` `fv2-*` (7: kanji stats, glossary round trip, pitch pattern, score, frequency order, the last a divergence (DIC-003); 4 skipped: the completion marker, the separate Bloom file, `primary_reading` and the frequency options) |
| `dict_name_uaf_e2e_test.cpp` | `lookup.json` `dnu-titles` |
| `dict_name_lifetime_test.cpp` | Not self-contained (a dictionary folder on its command line); `dict_name_uaf_e2e_test.cpp` is its successor |
| `import_failure_boundary_test.cpp` | `lookup.json` `ifb-kanji-malformed-*` (2), `import.json` `ifb-invalid-utf8-title`, `import_l4.rs` `an_import_that_cannot_write_fails_and_leaves_nothing` (the write limit, in a child process); the memory mapping, errno and MDX cases do not apply (skipped) |
| `import_memory_bound_test.cpp` | `import.json` `imb-*` (4: members byte for byte, a corrupt member, banks and media; the low-RAM mode does not exist); C is MDict (skipped) |
| `hash_truncated_table_guard_test.cpp` | `import.json` `htg-*` (4): the damaged file is the redb dictionary file |
| `media_import_query_test.cpp` | `import.json` `miq-media` |
| `zip64_central_dir_test.cpp` | `import.json` `z64-*` (2) |
| `zip_high_ratio_bank_test.cpp` | `import.json` `zhr-*` (5; 3 divergences, DIC-011: the 200:1 ratio limit and the 512 MiB cap) |
| `zip_malformed_deflate_test.cpp` | `import.json` `zmd-*` (4) |
| `zip_unicode_path_extra_test.cpp` | `import.json` `zup-*` (8; 1 divergence, DIC-011: a field overrunning its block refuses the archive) |
| `zip_wrapper_directory_test.cpp` | `import.json` `zwd-*` (8) |
| `simple_dict_css_test.cpp` | `import.json` `sdc-styles`: the Yomitan counterpart, `styles.css` kept byte for byte; the `.css` next to an MDX file does not apply |
| `win_utf8_import_test.cpp` | `import.json` `wui-non-ascii-paths`: non-ASCII zip, folder and title (the Windows ANSI path bug itself does not apply) |
| `ffi_guard_coverage_test.cpp`, `decompressor_null_guard_test.cpp` | Do not apply: source scans of Fushi's C ABI and of its libdeflate calls; Nikomiru has no C ABI and inflates with `flate2` |
| `import_breadcrumb_test.cpp` | Does not apply: Fushi's crash breadcrumb file; a crashed import leaves its `.importing` folder, removed at the next start (DIC-013, T-DIC-013) |
| `mdd_*_test.cpp`, `mdx_*_test.cpp` (8 files) | Out of scope: MDict (DIC-004, post-1.0) |
| `fushi/test/lookup/apostrophe_word_scan_bug2056_test.dart` | `text.json` `q2056-*` (62, 2 skipped: source guards) |
| `fushi/test/lookup/reader_cue_gap_word_scan_bug3453_test.dart` | `text.json` `q3453-*`, `sent-3453-*` (7, 1 skipped: the reader's drag selection) |
| `fushi/test/dictionary/deinflection_grammar_tags_test.dart` | `lookup.json` `dgt-*` (5, 7 skipped: Fushi's stored extras, its second result builder, an engine state no lookup produces, source guards) |
| `fushi/test/lookup/sentence_extraction_test.dart` | `text.json` `sent-*` (9, 2 skipped: a negative click offset and a source guard) |

No known failure is left: the importer reads the names from the central directory itself, by the rules of DIC-011, since the `zip` crate applies the Unicode Path field by rules of its own.

---

## 6. Case catalog

Format: **ID** · what is checked · data and expected result · level. Each section lists the main cases; every requirement of the milestone MUST have at least its own `T-<ID>`.

### 6.1 Architecture and licenses

| ID | Check | Expected | L |
|---|---|---|---|
| T-LIC-001 | `cargo deny check licenses bans sources advisories` | Exit code 0. The Class B exceptions match SPECIFICATION §3.2 **exactly**: `xtask` compares the markdown table with `deny.toml` | L4 |
| T-LIC-002 | Canary: temporary crate that depends on `xxhash-rust` (BSL-1.0) | `cargo deny` fails | nightly |
| T-LIC-003 | `cargo about generate` | `THIRD_PARTY_LICENSES.html` generated, with all the crates in the graph | L4 |
| T-ARC-010 | Crate dependency rules (`cargo metadata`) | No logic crate depends on the UI toolkit (egui, winit, glutin, glow, AccessKit) or `libmpv2`; only `nikomiru-ui` and `nikomiru-app` depend on the toolkit; no retired toolkit (Dioxus, cxx-qt) | L4 |
| T-ARC-011 | `#![forbid(unsafe_code)]` present in the required crates; every `unsafe` has `// SAFETY:`; no `unsafe` outside the allowed modules (`nikomiru-player`, `nikomiru-app::linux` and `nikomiru-app::window`); no C++ in the crates | `xtask` check | L4 |
| T-ARC-020 | `SPDX-License-Identifier: GPL-3.0-only` header in every `.rs` file | `xtask check-headers` | L4 |
| T-ARC-001 | Player API | After `file-loaded`, at least one event arrives for each observed property of ARC-001 | L5 |
| T-ARC-002 | LoadToken: events from a previous load | They are discarded and do not change the state (fake event source) | L1 |
| T-ARC-003 | No synchronous reads from the UI thread | `PlayerHandle` exposes no synchronous getters (compile-time check with a `trybuild`-like test in `xtask`); lint: no call to `get_property` outside `nikomiru-player` | L4 |
| T-ARC-004 | `time-pos` throttling | With 240 updates/s, the UI receives ≤ 30/s; the last value always arrives | L1 |
| T-ERR-001 | Translated errors | Every variant of the public errors has a Fluent key in every language (test that enumerates the variants) | L1 |
| T-ERR-002 | No `unwrap`/`expect` on external input | Clippy `unwrap_used`, `expect_used` = error in library crates; T-FUZZ-* without panics | L4 |
| T-EXT-001 | Discovery of ffmpeg and encoders | Order: setting → `NIKOMIRU_FFMPEG` → `PATH` (fake scripts in temporary directories); a fake `-encoders` without `aac` → AAC format disabled with a warning, fallback to Opus | L4 |
| T-EXT-002 | Arguments as a vector and `file:` prefix | argv snapshot; no invocation goes through `sh -c` (see also T-SEC-005) | L3 |
| T-EXT-003 | Timeout and cancellation | Fake ffmpeg that sleeps 120 s → killed at the timeout; with cancellation, the process ends within 1 s and the partial files are removed | L4 |
| T-PRV-001 | No unrequested network traffic | Without a network feature asked for, no request reaches a spy proxy and no internet socket is held (the hostile dictionary of T-SEC-001), and the fake online services receive nothing until the user asks (the identification of T-MET-001); under `strace -f`, a session that opens a video, looks a word up and browses the library and the settings makes no `connect`, `sendto` or `sendmsg` to an internet address but AnkiConnect's on loopback (no DNS either) | L6 |
| T-PRV-002 | Clean logs | Flows with sentinel text in the subtitles and a sentinel API key: neither of the two appears in the log files | L4 |
| T-MAINT-001 | Code quality | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `#![deny(missing_docs)]` in library crates | CI |
| T-MAINT-002 | Coverage | `cargo xtask coverage` (`cargo llvm-cov` with the L4 tests, the tests and fakes not counted, the profiles of killed children dropped) ≥ 80% of lines for `nikomiru-text`, `nikomiru-subs`, `nikomiru-dict`, `nikomiru-anki`; on 2026-10-26: 96.2%, 96.8%, 92.3%, 95.5% | CI |
| T-PORT-001 | Wayland and X11 | The L6 suite runs on Wayland (the off-screen KWin); the smoke test (a video, its first frame, a word looked up) also on X11 alone, through the same KWin's Xwayland | L6 |
| T-PORT-002 | Offline build | After `cargo fetch`, `cargo build --offline --workspace` succeeds (a step of `cargo xtask ci --full`; the PKGBUILD builds with `--frozen`) | CI |
| T-PORT-003 | Windows build | Every crate, its binary and its unit tests pass clippy for `x86_64-pc-windows-gnu` (a step of `cargo xtask ci`, skipped without the target); by hand, the unit tests built for Windows pass under wine (ADR 0009) | CI |

### 6.2 Text (`nikomiru-text`)

| ID | Check | Expected | L |
|---|---|---|---|
| T-LKP-011-a | Katakana → hiragana | `カタカナ` → `かたかな`; `ラーメン` → `らあめん`; `ヵヶ` unchanged | L1 |
| T-LKP-011-b | NFKC | `ｶﾀｶﾅ` → `カタカナ`; `１２３` → `123` | L1 |
| T-LKP-011-c | Collapsing | The variants of `すっっごい` include `すっごい` and **not** `すごい` (BUG-1777) | L1 |
| T-LKP-011-d | Iteration marks | `時々` → `時時`; `こゝろ` → `こころ` | L1 |
| T-LKP-011-e | Digits and numerals | `３` → `三` | L1 |
| T-LKP-010 | Deduplicated variants with minimal steps | Property: for every input, each variant appears only once, with the minimum number of steps; the original input has 0 steps | L2 |
| T-TXT-001 | Hiragana → katakana → hiragana round trip | Property: identity on hiragana-only strings (documented cases excluded) | L2 |
| T-TXT-007 | Sentence extraction | Fushi vectors (§5.1). E.g. `彼は「こんにちは」と言った。次の文。` with a click on `言` → `彼は「こんにちは」と言った。` | L1 |
| T-LKP-050 | Furigana | (`食べ物`, `たべもの`) → `[食\|た][べ][物\|もの]`; (`お茶`, `おちゃ`) → `[お][茶\|ちゃ]`; (`日本`, `にっぽん`) → `[日本\|にっぽん]` | L1 |
| T-ANK-022 | `{furigana-plain}` | `食[た]べ 物[もの]` | L1 |
| T-STA-003 | Character count | `日本語abc 123です` → 7 (3 + 1 + 1 + 2); `가나다` → 3; cases with apostrophes and combining marks from the Fushi vectors | L1 |

### 6.3 Subtitles (`nikomiru-subs`, `nikomiru-media`)

| ID | Check | Expected | L |
|---|---|---|---|
| T-SUB-001 | SRT | `basic`, `bom_crlf`, `tags_braces` (text without `{…}`, italic markup preserved), `out_of_order` (sorted by start) | L1 |
| T-SUB-002 | VTT | `settings.vtt` (line/position/align in the markup), `notes_styles.vtt` (NOTE and STYLE ignored), `ruby.vtt` (`plain_text` without `<rt>`) | L1 |
| T-SUB-003 | ASS | `no_playres.ass` → 384×288; `\N` → line break; `\p1` lines excluded from the clickable text; sorting by Layer | L1 |
| T-SUB-004 | Text / markup separation | `plain_text` never contains tags or overrides (property over all fixture files) | L2 |
| T-SUB-005 | Encodings | Each file in `shift_jis`, `euc_jp`, `utf16le_bom`, `gb18030`, `cp1252` produces the expected text; a forced encoding takes precedence | L4 |
| T-SUB-006 | External files | `Ep01.mkv` ↔ `Ep01.ja.srt` yes, `Ep01.jpn.ass` yes, `Ep011.srt` no, `ep01.SRT` yes. By another name: `[Group] Show - 02 [1080p].mkv` opens with `Show 02.ja.srt` drawn and `Subs/Show_E02.en.srt` in the menu, not the files of episode 3; `Movie (2016).mkv` with `Subs/Movie (2016)/Japanese.srt` and `English.srt`, the Japanese one drawn (L6); the folder rules in L1 | L1/L6 |
| T-SUB-007 | Extraction of embedded tracks (`av_basic.mkv`) | 2 tracks extracted in a single invocation; 3 cues with the expected text; second request served from the cache (no ffmpeg process started) | L4 |
| T-SUB-008 | Automatic selection | The 4 rules in the order given in SPECIFICATION | L1 |
| T-SUB-009 | Clickable overlay | `av_basic.mkv` in L6: the Japanese embedded track is extracted and drawn; `click_grapheme` on the second grapheme selects byte offset 3 and pauses | L6 |
| T-SUB-010 | Style | Without "respect ASS styles" no ASS font, size, colour or alignment reaches the overlay; with it, the style's values and the inline colours do | L1 |
| T-SUB-011 | Offset | `delay_ms = +500`, cue [1000, 2000]: active at `pos` = 1600, not at 1400. Jumping to that cue takes the player to 1000 + 500 − 180 = **1320** | L1 |
| T-SUB-012 | Navigation | Cues [1000–1100], [1150–2000], [5000–6000], `delay_ms = 0`. From `pos` = 5500 (inside the third), "previous" → max(1150 − 180, 1000) = **1000** (never before the start of the cue that precedes the target). From 1200, "next" → 5000 − 180 = **4820**. Without subtitles → seek of ±3 s. From the keyboard, with the previous cue more than 10 s away → time seek | L1 |
| T-SUB-013 | Cue replay from the popup | Pause at the cue `end` (± one frame), with `av_basic.mkv` in L5 | L5 |
| T-SUB-014 | Blur | Sigma = max(12, 0.45 · font_size); absent while paused and with the popup open (state machine) | L1/L3 |
| T-SUB-015 | List that follows playback | In the gaps between cues, it stays on the previous cue; search filters without losing the position | L1 |
| T-SUB-016 | Alignment to the playhead | `pos` = 4900, next [5000–6000] → `delay_ms` decreases by 100 | L1 |
| T-SUB-017 | Secondary subtitle | kittest: at the top, or above the main one at the bottom; smaller; no grapheme to click, a click on it looks nothing up; hidden on its own. L6: an embedded track chosen as the secondary, blurred while the main one is not, following the main offset (X), off again | L3/L6 |
| T-SUB-018 | Alignment with the audio | Cues and levels on the grid (Fushi's vectors: a cue past the end left out, silence as 0); 20 minutes of speech-like audio and its cues moved by 0, +1.2, −3.4, +9.9, −14.8 s → the offset ±100 ms; audio unrelated to the cues → not applied; the PCM levels and the ffmpeg arguments; L4: the tones of `av_basic.mkv` put its cues moved by +1.2 and −0.7 s back; L6: an SRT written 1.2 s early, dropped on `av_basic.mkv`, aligned from the menu → offset +1200 ± 100 ms | L1/L4/L6 |
| T-FUZZ-001…003 | SRT / VTT / ASS parsers on arbitrary bytes | No panic; for every cue produced, `start ≤ end` | L2 |

### 6.3b Advanced ASS (M13)

| ID | Name | Description | Level |
|---|---|---|---|
| T-SUB-019 | Advanced ASS | Each tag read, broken tags ignored, `plain_text` unchanged; opacity, position, rotation, scale, colour and size at chosen moments; karaoke by syllable; overlay: a quarter turn stands the text up and it is clicked where it is drawn, a move is halfway at half time, scaling keeps the anchor, clips, no effects with ASS styles off | L1/L3 |
| T-SUB-021 | The subtitles' look | Defaults, choices and wrong values in `config.toml` (L1); kittest: the colours, outline width, shadow and box chosen for a cue with no ASS style, the defaults, none of them for a cue drawn with its ASS style; the main subtitle at the bottom or the top at the distance chosen, a cue with `\an` where it says | L1, L3 |
| T-SUB-022 | Revealing on hover off | The pointer reveals nothing; a pause and an open popup still do | L1 |
| T-SUB-023 | The list's size | kittest: bigger text makes taller rows and a wider time column; the width chosen, never more than 60 % of the window | L3 |
| T-SUB-024 | The subtitles' font | `font` read and kept (L1); a named family gets its own face first and the interface's after it, nothing of its own when it is not installed (L1, the system's fonts); kittest: a cue drawn in the family chosen, an ASS style's font when respected | L1, L3 |
| T-SUB-025 | Fonts attached to the video | ffprobe's JSON read, fonts told from other attachments, the ffmpeg arguments (L1); a video with a font attached (made by the test from a system font): the font written once and the same bytes, found in the cache the second time, not written for a video without one (L4); a font file registered joins the families and changes the subtitles' family names, so the cues are laid out again (L1) | L1, L4 |
| T-SUB-026 | Pause at the end of each line | The stop chosen from the lines' ends: the next one; kept while playing up to it, even in its last moments and when an end-position event precedes the pause event (AK-BUG-007); the next line's once paused on it; kept by a pause in the middle; an earlier line's after a seek back; none after the last line (L1). L6: `av_basic.mkv` with `auto_pause = true` stops at 2.5 s, Space plays to 5.5 s with its sound (`audio-pts` moves on, AK-BUG-003), Shift+P removes the stop and playback goes past the third line | L1, L6 |
| T-SUB-027 | Moving the subtitles | kittest: while moving, a click looks nothing up; a press without a move keeps the bottom at 75; dragged to 100 points from the top of a 720-point picture, the top at 150, drawn where it was dropped; outside the mode a drag sets nothing. L6: the mode on and off (Esc) in the screenshots | L3, L6 |
| T-SUB-028 | Graphic subtitles read as text | PGS segments as cues: times, a clear screen, a fade, two objects, a cut tail, damaged data; a picture turned over and cut into lines, the furigana left out, two speakers apart; SRT written and read back; full-width ASCII (L1); the extraction's arguments (L3); pictures read line by line on several threads, neighbours joined, a cancel, errors (L3); a PGS track copied out of a video by ffmpeg and read with its times (L4); a Japanese PGS track chosen by itself, read and clicked (L6) | L1/L3/L4/L6 |

### 6.4 Dictionaries: import and management

| ID | Check | Expected | L |
|---|---|---|---|
| T-DIC-001 | Import of `mini-ja` | The counts of terms, meta, kanji, tags and media match the source; `styles.css` preserved | L4 |
| T-DIC-002 | Tag bank and `sequence` | The `v5k` tag has category and notes; `sequence` preserved | L4 |
| T-DIC-003 | `mini-freq-occ` | String values read; inverted ordering (higher = better) | L4 |
| T-DIC-004 | Other formats | StarDict, DSL and MDict made by the tests, of each variant, read to their terms; a DSL from its file to a lookup of a conjugated form; RIPEMD-128 and Adler-32 against published vectors; broken, cut and damaged files refused; HTML reduced to text | L1/L4 |
| T-DIC-LIVE-* | Real dictionaries | With `NIKOMIRU_REAL_DICT`: one real dictionary of each format, imported and looked up | L7 |
| T-DIC-010 | Cancellation | Cancelling halfway → no dictionary registered, no leftover files. A cancel inside one large bank (60k entries, while it is read, parsed or written) or in the final step stops the import in < 1 s; the parser, the writes and the final step stop at their next check | L1, L4 |
| T-DIC-011 | Malicious ZIPs (§4.3) | Each one is rejected with its specific error; no file written outside `dicts/<id>.importing`. `wrapped-dir`, `unicode-path` and `zip64` are accepted. The zips of `import.json` (§5.3): wrapper folders, macOS files, directory entries, Unicode Path fields, ZIP64 sentinels, broken deflate streams, lying sizes, a damaged dictionary file | L4 |
| T-DIC-012 | Limits | A glossary > 10 MiB makes the import fail cleanly | L4 |
| T-DIC-013 | Crash during import | Child process killed with SIGKILL halfway → on restart, no partial dictionary; the `.importing` folder is deleted | L4 |
| T-DIC-014 | Disk full | Small tmpfs filesystem → `ERR_STORAGE_FULL`, full cleanup; a file size limit reached halfway (`ulimit -f`, child process) → failed import, full cleanup | L4 (Linux) |
| T-DIC-015 | Type detection | Vectors: term, kanji, freq, pitch, term+kanji | L1 |
| T-DIC-016 | Same revision / new revision | Rejection / update offer with atomic replacement. The registration checks the registry again: the same dictionary imported twice at once is registered once; an update whose old dictionary was deleted meanwhile is added; an old folder that cannot be removed does not fail the update (the lookup cache is dropped, the next start removes the folder) | L4 |
| T-DIC-021 | Deletion | The file is closed and deleted; the registry is updated; the lookup cache is invalidated | L4 |
| T-DIC-022 | Concurrent registry edits | 8 threads edit the registry at once while one dictionary is deleted → no edit is lost and the deleted one does not come back | L4 |
| T-DIC-030 | Dictionaries by type | Each dictionary is under its main type (terms, kanji, frequencies, pitch accent, in this order), with a reference row under each of its other types; title, revision, language, entries, size and import date shown; a reference has no controls | L1 |
| T-DIC-031 | Order by drag and drop | A row dragged by its handle over the upper or lower half of a row of its type (a reference too) shows the marker there and moves just above or below it; next to itself or over another type nothing is marked or sent; in the order only the dragged dictionary moves, and ▲/▼ step over the rows of its type; the order decides the glossaries (L4) | L1, L4 |
| T-DIC-032 | Disabled dictionary | It is not queried (spy store) and does not consume the budget | L1 |
| T-DIC-035 | Per-dictionary style subset | The style subset of dictionary A does not affect dictionary B (view-model snapshot); the check of a stylesheet reports the rules applied, the properties left out and the rules ignored (L1); the page's editor shows that report, saves, reverts and clears the user's CSS of a term dictionary (L1); the registry keeps it across an update and a restart and drops the cached lookup (L4); saved on the page, it restyles the popup after the dictionary's `styles.css`, and stays after a restart (L6) | L1/L3/L4/L6 |

### 6.5 Lookup

| ID | Check | Expected | L |
|---|---|---|---|
| T-LKP-001 | Scan start | Click on `l` in `hello world` → `hello world`; click on `語` in `日本語を` → `語を` | L1 |
| T-LKP-002 | Delimiters and spaces | Stops at `。` and `「`; `listen to` stays joined (BUG-1773); `don't` stays joined (BUG-2056) | L1 |
| T-LKP-003 | Normalization | Truncated to 2000 characters; a line break and an emoji become a space each; punctuation stripped at the ends | L1 |
| T-LKP-004 | Candidates | At most 16 code points; no cut inside a Latin word; no prefix that ends with a space | L1/L2 |
| T-LKP-020…024 | Deinflection (`mini-ja` + real `ja.json` tables) | `食べました` → `食べる`; `行かなかった` → `行く`; `読んでいる` → `読む` with the trace shown as `-て « -いる`; `書いた` → `書く`; `高くない` → `高い`; depth never > 10 (property) | L1/L4 |
| T-LKP-023 | Empty rules | `mini-norules`: `食べました` finds `食べる` (BUG-2543) | L4 |
| T-LKP-030 | Longest match | `食べ物を食べる` from the start → first result `食べ物` | L4 |
| T-LKP-031 | Mixed orthography | `取扱い` finds `取り扱い` (vectors from `ja_mixed_orthography_lookup_test.cpp`) | L4 |
| T-LKP-032 | Redirects | `formOf` followed one level deep; an entry with a redirect label and a real definition stays (BUG-2566) | L4 |
| T-LKP-033 | Merging and Kansai exception | `ためになる` → `ため` and not `た` + transformation (BUG-3212) | L4 |
| T-LKP-034 | Sorting | Vectors for each of the 8 criteria, isolated with minimal fixtures; dictionary priority decides only when criteria 1–5 are tied | L1 |
| T-LKP-035 | Budget | `max_results = 2` with 3 headwords and 10 glossaries → 2 complete groups (BUG-1472) | L1 |
| T-LKP-036 | Grouping | Same (expression, reading) from 2 dictionaries → 1 group, glossaries in dictionary order; frequencies and pitch accents deduplicated | L1 |
| T-LKP-037 | Kanji | `食` → entry with on/kun readings, meanings, strokes | L4 |
| T-LKP-038 | Cache | Disabling a dictionary invalidates the cached results | L1 |
| T-LKP-040 | Harmonic frequency | [100, 400] → 160; [50] → 50; no value → 9999999; values ≤ 0 ignored | L1 |
| T-LKP-041 | Morae and pitch accent | `きょう` → [`きょ`, `う`]; nasal and devoicing from `mini-pitch` present in the rendering model | L1 |
| T-LKP-042 | Categories | `はし`: pos 0 → heiban; pos 1 → atamadaka; `おとうと` (4 morae): pos 4 → odaka, pos 2 → nakadaka; verb with pos 2 → kifuku | L1 |
| T-LKP-043 | Pitch accent deduplication | 2 dictionaries with an identical payload → 1 row "pitch accent · 2" | L1 |
| T-LKP-060 | Segmentation | `日本語を勉強します` → [`日本語`, `を`, `勉強`, `します`] with `mini-ja`; punctuation and unknown text in one piece; the popup's cache untouched. In the session: each text asked once, an answer of older dictionaries dropped; ← → step by word | L4, L1 |
| T-LKP-051 | Furigana on the subtitles | `食べた` under `食べる`/`たべる` → `[食|た][べた]`; written in kana → no reading; the overlay draws the readings over their graphemes, a cue's own ruby wins | L1, L3 |
| T-LKP-052 | The furigana's size | kittest: a cue with ruby taller at 50 % than at 30 %, and at 80 % than at 50 % | L3 |
| T-LKP-061 | Words already mined | The headwords of `mined_cards`; a word whose headword has a card is underlined, also inflected; a card just made underlines at once; the subtitle list underlines them too and asks once for the words of the rows in view | L1, L3 |
| T-FUZZ-004 | Deinflector and lookup on arbitrary Unicode strings | No panic; time per query ≤ 50 ms | L2 |

### 6.6 Popup

| ID | Check | Expected | L |
|---|---|---|---|
| T-POP-001/004/005 | Pause/resume state machine | (playing) click → pause and `paused_for_lookup`; close → resume. (paused) click → no change; close → stays paused. Click on another word with the popup open → replacement, stays paused. Nested: resume only when the stack is empty | L1 |
| T-POP-002 | Highlighting | Overlay snapshot: exactly `best_length` graphemes marked starting from the clicked one, even with composite graphemes (emoji, combining marks) | L3 |
| T-POP-003 | Hover | Shift + movement ≥ 8 px → lookup; no new lookup on the same character; leaving for 320 ms → close and resume (fake clock) | L1 |
| T-POP-006 | Positioning and size | Property: for every word rectangle and every window ≥ 320×240, the popup does not cover the word and fits inside the window (L2). A popup is as wide as the configured maximum (`[popup]`) and as tall as its content up to it; sizes out of range in `config.toml` are brought within it, and values that are not numbers take the default (L1). Dragging the border (L1, `egui_kittest`): the edge away from the word and the side edges follow the pointer, the popup keeps its side of the word (also once small enough for the other side) and stays centred on it; dragged past the window it stops at the window's edges and at the configured bounds; the next popups take the dragged size, and a size that was not dragged keeps its value. Property (L2): a popup kept on either side, at any size, does not cover the word and fits inside the window | L1, L2 |
| T-POP-007 | Header | View-model and AccessKit snapshot of the entry `食べました` → headword `食べる` with furigana, trace chip, frequencies, pitch accent, tags | L3 |
| T-POP-008 | Per-dictionary blocks | View-model snapshot: numeric tags hidden; a part-of-speech tag repeated on consecutive senses is omitted; collapsed state respected | L3 |
| T-POP-009 | Structured content | View-model snapshot for table, ruby, list, details. Disallowed tags (`script`, `iframe`, `style`) and `on*` attributes removed; disallowed style properties removed | L3 |
| T-POP-010 | Images | A PNG from the media table is decoded to its pixels, once per path; a nonexistent path, an SVG or a damaged file → alternative text only; a large image is scaled down to 1280 pixels; `..` → rejected; the drawn size keeps the aspect and the flow's width | L1 |
| T-POP-011 | Internal links | The link text excludes `<rt>` (BUG-2456); a click on a link asks for a nested lookup next to it, or for the browser; only `http(s)` addresses are opened (L1); an external link reaches the `OpenURI` portal (spy portal on a private bus, L4) | L1, L4 |
| T-POP-012 | Nesting | Depth 8 at most; Esc closes only the last one; a click on the parent closes the children. A drag across glossary text (one paragraph, or a line of runs with ruby, chips and links, the readings left out) looks the selection up in a child popup next to it and stays lit while that popup is open; a click still follows a link; the summary of a `details` does not select; a drag on text does not scroll the popup (`egui_kittest`) | L1 |
| T-POP-013 | Kanji entry | A kanji's own card: its readings, meanings, strokes and dictionary readable in the AccessKit tree (kittest) | L3 |
| T-POP-014 | Keyboard | Tab, Enter, Ctrl+Enter, Esc, Alt+wheel (harness); with the Anki page over a popup, Ctrl+Enter makes no card and Esc closes the page, then the popup | L6 |
| T-POP-015 | Replay and go to sentence | From the popup: "replay" restarts from the start of the cue and stops at the end; "go" closes the popup and takes the player to the start of the cue (harness) | L6 |

### 6.7 Security

| ID | Check | Expected | L |
|---|---|---|---|
| T-SEC-001 | `mini-ja` entry `危険` with `<script>`, `on*` attributes, a remote `<img>` and a `javascript:` link, through the real import, lookup and popup content builder | Only allowlisted view-model nodes are produced: exactly the span's text and colour and a lookup link, every link a lookup or `http(s)`, every image a path inside the dictionary with decoded pixels, every style within the bounds of DIC-035 (L1); drawn with `egui_kittest` it opens nothing until the link is clicked, and the click is a lookup (L3); in the real app (`lookup`, `popup_content`) the same view model, and no network request (spy proxy, no internet socket held, L6) | L1/L3/L6 |
| T-SEC-002 | Malicious ZIPs | See T-DIC-011 | L4 |
| T-SEC-003 | Disk writes | During the whole L6 suite, no file created outside the isolated XDG directories and the test's export directories: the app's `$HOME` is an empty folder of its own, found empty when each test's desktop closes | L6 |
| T-SEC-004 | Release build | `cargo tree -e normal,build,features -p nikomiru-app` without `test-harness`, `test_harness` or `test-support`; the release binary contains none of the harness's strings and starts, opens a file and quits on SIGTERM (L6) | L4 |
| T-SEC-005 | Argument injection into ffmpeg | `-weird: name & spaces ü 日本.mkv` and `http:fake.mkv` are treated as local files; argv captured with a snapshot | L4 |
| T-SEC-006 | Network isolation of the interface | No network-capable image loader is in the UI's graph (no egui_extras `http`); a remote image source injected into a glossary generates no network requests (spy proxy) | L6 |
| T-SEC-007 | Hostile `nikomiru://` links | Absolute paths, `file:`, duplicate or unknown parameters, > 16 KiB → rejected without effects (see T-ANK-051) | L1 |
| T-SEC-008 | Config permissions | `config.toml` created with permissions 0600 | L4 |

**Security review in M8**: besides the tests, a manual review of every point where external data enters (zips, dictionary JSON, subtitles, HTTP responses, `nikomiru://` links, arguments from the second instance) and of every `unsafe` block. The results go into `docs/security-review-1.0.md`.

### 6.8 Player, shortcuts, single instance

| ID | Check | Expected | L |
|---|---|---|---|
| T-PLY-001 | Commands on `av_basic.mkv` | play/pause; seek ±3 s (expected `time-pos` ± 0.1 s); speed clamped to 0.25–4.0; volume clamped to 0–150; frame step on `av_vfr.mkv` | L5 |
| T-PLY-002 | Hold to speed up | keydown `E` → speed 2.0; key auto-repeats are ignored; keyup → back to the previous speed | L1 |
| T-PLY-003 | Audio tracks | 2 tracks listed with their language; switching track updates `aid` | L5 |
| T-PLY-004 | Control bar | State machine with a fake clock: hides after 2 s without movement during playback; stays visible while paused, with the mouse over the subtitles (moved onto them: subtitles that come back under a resting pointer do not count) and with a popup open | L1 |
| T-PLY-005 | Fixed options | After initialization, every option of PLY-005 has the expected value (`mpv_get`) | L5 |
| T-PLY-006 | Raw mpv options | `deband=yes` applied; `key without equals` → error at line 1; the application order is respected (raw options win) | L1/L5 |
| T-PLY-007 | Resume | `start = 5` → after `file-loaded`, `time-pos` ∈ [4.9, 5.5] and `start` goes back to `none` | L5 |
| T-PLY-008 | After loading | `sid = no`, `sub-visibility = no`; `aid` adopted | L5 |
| T-PLY-009 | Reuse | Two consecutive `load` calls use the same `Mpv` instance (instance counter) | L5 |
| T-PLY-010 | Speed | After a speed change, `af` does not contain `scaletempo` | L5 |
| T-PLY-019 | Chapters shown | The current one is the last started; marks at their share of the duration; L6: the fixture's chapters reach the bar | L1/L6 |
| T-PLY-011b | A frame the GPU decoded | With VA-API on H.264, when `av_hd60_h264.mkv` is there: `S` saves a PNG and a card has its picture | L6 |
| T-PLY-015 | Screenshot with subtitles | `Shift+S`: a PNG other than `S`'s of the same frame, the right way up, with the bar left out | L1/L6 |
| T-PLY-011 | Screenshot | `S` → PNG/JPEG file in `$XDG_PICTURES_DIR/Nikomiru` with the video dimensions, without subtitles; a taken name gets ` (2)`…, and 16 screenshots at once get 16 names | L1/L5 |
| T-PLY-012 | Errors | Nonexistent file, `corrupt_*.mkv` → typed error; the player stays usable for the next file | L5 |
| T-PLY-013 | Screensaver | During playback the inhibition is active; when paused for > 1 min it is released (spy portal) | L4 |
| T-PLY-014 | Progress bar thumbnails | Steps: 4.8 s for 24 min, never under 2 s, clamped to the file; the newest step asked, once, not while running or made; an answer for an older file dropped; bytes that are no image give nothing; 120 kept. The worker answers every wish once, a replaced one with an error. ffmpeg's arguments; on `av_basic.mkv` a 256×144 PNG | L1/L4 |
| T-PLY-016 | `mpv.conf` presets | Round trip: option set → saved preset (a header, only what differs from the defaults) → loaded → identical option set, controls and raw options filled as before; a sample `mpv.conf` with comments, a flag, `--key=value`, quoted values, `profile=high-quality`, a `[section]`, a blocked option and an invalid line → the preview of every line (kittest), Apply and Cancel. Presets saved for every value of every control are read by a real mpv without a message (`mpv --no-config --include=<file> --idle=no --msg-level=all=warn`). The export dialog is `SaveFile` with a suggested name, the import dialog starts in the folder given (portal spy). The page shows the set in use as `mpv.conf` text, only what differs from the defaults; a control changed rewrites the text, text typed fills the controls and stays as typed (comments, an empty value) until the text is left (kittest). L6: a user's `mpv.conf` imported, nothing set in mpv before it is applied, then the values in mpv (`mpv_get`), `config.toml`, a preset and an export; `$XDG_CONFIG_HOME/mpv/mpv.conf` offered in the preview while Nikomiru sets no option, not once it does | L1/L3/L4/L5/L6 |
| T-PLY-017 | Blocked options | Every entry of the blocked table, in the raw options and in a preset, is rejected with its reason and never reaches mpv (spy). `script=x.lua`, `input-ipc-server=<tmp>/s`, `log-file=<tmp>/l`, `include=<tmp>/i.conf` → no file created and no socket opened (inotify on the temporary folder, see T-SEC-003); `sub-font=…` and `gpu-api=…` → ignored with a warning | L1/L5 |
| T-PLY-018 | Render and audio settings | Every control is an option a preset may hold; the reset of a group unsets only its options, other options kept (kittest); during playback `brightness`, `deband` and a raw option change in mpv without reloading the file (`mpv_get`, L6); every value offered is accepted by mpv (L5) | L1/L3/L5/L6 |
| T-PLY-020 | Time left | `1:05 / 24:00` played, `-22:55 / 24:00` left, never below `-0:00` | L1 |
| T-AUD-010 | Condensed episode/series audio | Merge overlapping spans and gaps under 1 s, clamp to duration, map each line's chapter to the retained timeline. L4: real Opus and MP3, duration, chapter starts/text, selected audio frequency, no overwrite, failure/cancellation cleanup; series exports saved external subtitles and embedded Japanese tracks and reports a silent episode's failure. L6: a current-episode export keeps its captured subtitles/offset when another file opens. | L1/L4/L6 |
| T-PLY-022 | Speed through subtitle gaps | Off by default; values 2–4 and General tab save/reset. Gap detection counts overlapping lines and positive/negative offset; gaps under 3 s, opening/closing stretches and dialogue edges stay normal. Repeated updates send no duplicate commands; late speed events cannot replace the original speed. L6: pause and disable restore the speed; manual and hold-to-speed commands keep the original choice; changing files saves only the chosen speed; normal playback returns before the next line, whose automatic pause still works (AK-BUG-006: queued audio at 4×). | L1/L6 |
| T-PLY-023 | Videos from web pages | Parse selected separate/multiplexed HTTP streams and headers; reject non-HTTP media, playlists, live and DRM; stable source uid. A fake yt-dlp writes preferred-language subtitles fetched from a local HTTP server, fixed argument vector, explicit proxy, missing executable and cancellation of superseded work, no request at startup. L6: URL on the command line and by drop, local playback after error/cancellation, separate audio attached, subtitles clicked, card with audio and image, original URL stored and source link reopened after restart. Optional L7: real installed yt-dlp and a public video. | L1/L4/L6/L7 |
| T-PLY-021 | The picture's fit | `panscan` and `keepaspect` for each fit, before each file; the same keys in the raw options and the presets ignored; the video's rect contained, past the window or stretched; kittest: with `cover` the bottom stack inside the window, its text sized after the picture as drawn | L1, L3 |
| T-KEY-001…004 | Shortcuts | Remapping saved and reloaded; binding by scan code (with a simulated AZERTY layout, the physical key of evdev `KEY_Q` still triggers the action bound to it); conflict in the same context, or with a global action, rejected; single-key shortcuts disabled in a text field. kittest: the editor adds a key pressed, refuses one another action has, removes one, resets an action, gives up on Esc | L1/L3/L6 |
| T-KEY-005 | Auto-repeat | Only the actions that step repeat; `S` held with 10 repeats saves one screenshot | L1/L6 |
| T-APP-002 | `.desktop` file | `desktop-file-validate` without errors; `MimeType` contains `x-scheme-handler/nikomiru` and the video types; `Exec=nikomiru %U`; the entry `cargo xtask install` writes names its program quoted as the specification asks (`\\$` for `$` in quotes, four backslashes for one) | L1/L4 |
| T-APP-004 | The default video player | The video types come from the desktop entry; a copy no package installed gets an entry with its own path, quoted, and the icon (L1); the button of Settings → General asks for it (L1); by hand, `xdg-mime query default video/mp4` after the button with a data folder of the test | L1 |
| T-APP-001 | Single instance | Second start with a file → the file opens in the first instance; the second process exits with 0 | L6 |
| T-E2E-001 | M1 flow | open → play → seek → close → reopen → resumes from the saved position | L6 |

### 6.9 Anki

| ID | Check | Expected | L |
|---|---|---|---|
| T-ANK-001 | Request shape | JSON snapshot of each action; `key` absent if empty, present in every `multi` child otherwise; every request says `Connection: close` (the fake records the headers); against a fake that, like 25.11.9.0, closes the connection a moment after a reply that does not say so, three `addNote` in a row all succeed (a client that keeps connections fails, BUG-065); with every proxy variable on a dead port (a child process) the requests still arrive | L3/L4 |
| T-ANK-002 | Error mapping | Non-200, non-JSON, missing `result`/`error`, duplicate message → the right typed error; an address that is not AnkiConnect's names no user name or password | L4 |
| T-ANK-003 | Retry | `deckNames` whose connection closes before the reply → retried once (the fake counts 2 requests); a reply timeout is not retried. `addNote` with the response lost after sending → `CommitUnknown`, only **1** request; so are a 502/504 status and a reply that is not AnkiConnect's, while a 403 is an HTTP error. A connection that cannot be made (a server that drops it during the TLS handshake counts the attempts) → one more attempt for any action, `addNote` included; nothing listening (port 1) → refused | L4 |
| T-ANK-004 | Error messages | Every error of ANK-004 has its message in English and Italian, and none quotes the API key (T-ERR-001, T-PRV-002) | L1 |
| T-ANK-005 | Actions | Only the actions of ANK-005, each with documented parameters only (snapshots of T-ANK-001) | L3 |
| T-ANK-006 | Refresh | `version`, `deckNames`, `modelNames`, `modelFieldNames` of the selected model; a selection whose list position changed is kept by name; a missing one is reported | L4 |
| T-ANK-010 | Lapis files | SHA-256 of the three vendored files as in `PROVENANCE.md`; 22 fields in order; template `Mining`; every field the templates name (`{{#…}}`, `{{text:…}}`…, by whole name) is one of the 22 or Anki's own, and each of the 22 is named | L1 |
| T-ANK-011 | "Create Lapis deck" | Model absent → `createModel` + `createDeck`; model present → only `createDeck`; failed check → `LapisSetupMissing`; second run → `already exists` | L4 |
| T-ANK-012/013 | Default mapping and Lapis recognition | Vectors from `lapis_preset_test.dart` | L1 |
| T-ANK-020 | Templates | Unknown placeholder → empty; literal text kept (`x`); from a `{` to the next `}` is one placeholder (`{{expression}}` → `}`), as the regex; the mapping of one note type does not change another's | L1 |
| T-ANK-021…025 | Placeholders | HTML snapshots for `{glossary}` (label only on the first sense of each dictionary and a repeated part of speech left out, on an entry of five senses from two dictionaries; scoped `<style>`, `data-sc-*` attributes, the hostile `mini-ja` entry reduced to the allowlist), `{frequencies}`, `{pitch-accent-positions}`, `{pitch-accent-categories}`, compared with Fushi's output on `mini-ja`; every value escaped | L3 |
| T-ANK-024 | `{sentence}` | Valid offset → `<b>` at the exact position even if the word appears twice; an offset that is not a character boundary, out of the text or on another word → first occurrence; lines joined by `<br>`; `<` in the cue escaped | L1 |
| T-ANK-026 | Empty fields | Empty first field → dedicated error; fields that do not exist in the note type are not sent | L1 |
| T-ANK-027 | Tags | User tags `mine nikomiru` → `["mine", "nikomiru", "video"]`, deduplicated and in order; with the series tag (`Sousou_no_Frieren`) | L1 |
| T-ANK-030 | Duplicates | `canAddNotesWithErrorDetail` with the same options as `addNote`, one request for all the entries of a popup; only the duplicate text means ✓; on "unsupported action" → fallback to `findNotes`; after a transport error, 30 s pause (fake clock), started also by a card with an unknown outcome and ended by any answer ("Open in Anki"); a URL that is not loopback (`0.0.0.0`, which Linux connects here) is never checked, while a card goes through | L4 |
| T-ANK-031 | Reference cue | The cue the lookup started from, else the current one, else the one at the position | L1 |
| T-ANK-032 | Audio interval | Cue [10000, 12000], padding 120/200, previous cue ending at 9950, next cue starting at 12100, `delay` +300 → **[10250, 12400]** | L1 |
| T-ANK-033 | Sentence audio | ffmpeg argv snapshot. On `av_basic.mkv`, cue 2 with track `jpn`: the produced file lasts D ± 50 ms and contains the 1 kHz tone (ffmpeg `astats`); with track `eng` the tone is at 660 Hz (check of `ff-index`, Fushi BUG-345); an external audio track is cut from its own file | L3/L4 |
| T-ANK-034 | Image | Long side 1000 px, JPEG; level 3 = original resolution; the frame asked at the click is the picture; without it (the player failed, or was not asked) the card is made without a picture | L4/L5 |
| T-ANK-042 | Animated picture | Arguments: the clip, at most 10 s, never before 0, the level's size and frame rate, the encoder of each format; on `av_basic.mkv` an animated WebP (`ANIM` chunk) and an AVIF sequence (`ftypavis`), 640×360, about 10 frames for 0.82 s; without its encoder an animated format falls back to its still one | L1, L4 |
| T-ANK-040 | Advanced mining | kittest: the dialog sends the lines added, the picture, the audio, the preview and Create. L3: the frame at a time taken whole by ffmpeg, the seek before the input. L4: the picture at the start of the sentence, no audio (a video without audio makes a card), no picture. L6: Shift+click (harness) opens the dialog over the popup, Esc closes it alone, the card has the picture and no audio | L3/L4/L6 |
| T-ANK-043 | Video of the sentence | Arguments: the clip, at most 30 s, the active track or an external one, silent without one; the field is a `<video>` with no autoplay; on `av_basic.mkv` a WebM of VP9 640×360 and Opus | L1, L4 |
| T-ANK-044 | Cards for later | `card.json` read back whole, in order, with names checked (L1); with `anki-later` against the fake AnkiConnect: a card is kept with its media and nothing reaches Anki; Send sends the cards in the order they were made with their media and fields, records them in `mined_cards` and removes their folders; a duplicate stays with its reason and the next card is still sent; Remove deletes a folder; a folder with broken JSON, a media name with `/` or a missing file is listed as damaged and never sent. The button `✓` with only Add anyway in its menu; an overwrite still goes to Anki at once. kittest: the list, Remove and Send to Anki, disabled with only damaged cards | L1/L3/L4 |
| T-ANK-041 | Merged sentences | The cues joined a line each, the word still bold at its place (`<br>` in `{sentence}`); the clip from the first cue's start to the last one's end, at most 30 s | L1/L6 |
| T-ANK-035 | Without audio | `av_noaudio.mp4` → mining cancelled with a message; no `addNote` request; the same for a track ffmpeg cannot cut and for an empty clip | L4 |
| T-ANK-036 | Media | Stable content-based name; always base64 `data`; the name AnkiConnect returns goes into the fields; if `addNote` fails with a known error → `deleteMediaFile` only for the names that did not exist before the attempt; after `CommitUnknown` nothing is deleted; after every attempt `cache/mining` is empty, and at start its files older than ten minutes are removed | L4 |
| T-ANK-037 | Overwrite | `updateNoteFields` with all fields (unmapped ones = `''`, a mapped one changed), `addTags`, `notesInfo` again; different note type → rejection; "editor open" → its message and the new media deleted; `addTags` failing or the reply to `updateNoteFields` lost → unknown outcome, media kept. L6: a card finished after its popup closed is the last card | L4/L6 |
| T-ANK-038 | Open in Anki | `guiBrowse nid:<id>` for the last card; for a word, `findNotes` with `dupe:` for each note type, within the deck | L4 |
| T-ANK-039 | Record | A created card adds its `mined_cards` record; an overwrite replaces it | L4 |
| T-ANK-050/051 | Return link | Round trip; rejection vectors from `card_source_link_test.dart` | L1/L2 |
| T-ANK-052 | Opening the link | `nikomiru://source?…` passed to the second instance → video opened at `startMs`, paused, cue highlighted (harness) | L6 |
| T-ANK-053 | Timestamp | Vectors from Fushi `handlebar_clip_timestamp_test.dart`: 754000/758000 → `00:12:34 - 00:12:38`, 1999/2999 → `00:00:01 - 00:00:02`, end ≤ start → empty | L1 |
| T-ANK-054 | Undo the last card | `deleteNotes` against the fake AnkiConnect, in the request snapshot, and the note gone (L4); the record deleted with a tombstone, which the other device's merge and apply honour (L2); the item only in the menu of `✓↩` (L1) | L1/L2/L4 |
| T-ANK-055 | AnkiDroid | The AnkiConnect requests answered on an in-memory collection with AnkiDroid's limits, through the client: decks, note types, `createModel`, media, duplicates by deck, `addNote` and "add anyway", `updateNoteFields`, `addTags`, `notesInfo` with a missing note, `deleteNotes`, `guiBrowse`; a missing note type and an unknown action as typed errors (L1); with AnkiDroid 2.25.3 on an Android 15 emulator: the permission asked, the Lapis note type and deck created, cards mined from a video with their audio and picture in AnkiDroid's media and the app's copies deleted (L7, by hand with `adb`) | L1, L7 |
| T-ANK-056 | A card updated in part | Templates that hold one part alone (L1); against the fake AnkiConnect: a note made elsewhere and selected in the browser changes only in the fields asked, undo gives back notes and media exactly, a value added after; refused with none, several or an unknown selection, a note type without fields, a note changed since it was shown; a refused write and a lost answer (L4); L6: from the menu of `✓↩` with one more line, then undone | L1/L4/L6 |
| T-E2E-ANKI-001 | Real Anki | A running Anki with AnkiConnect on a throwaway profile, its address in `NIKOMIRU_ANKI_URL` (`cargo xtask test --anki-e2e`; the L6 desktop runs Nikomiru) → "Create Lapis deck" twice (the second: already there) → a card from `av_basic.mkv` → `notesInfo` shows the expected fields, the media files exist in `collection.media`. To run against Anki ≤ 26.07 with AnkiConnect 25.11.9.0 and Anki ≥ 26.08 with 26.10.x | L7 |

### 6.10 Library and word audio

| ID | Check | Expected | L |
|---|---|---|---|
| T-LIB-001 | Opening a file | From the command line and with simulated drag & drop (`drop {paths}` in the harness); on Wayland a real drag from another client (a layer-shell surface and KWin's fake input) of a video and of a dictionary, copied and never moved; the XDG FileChooser request and its answer, chosen or cancelled, against a spy portal on a private bus (L4); the desktop's dialog by hand (§9.1) | L4, L6 |
| T-LIB-002 | Folder import | Temporary tree with 2 series, season subfolders and non-video files: per-series mode → 2 series with the correct episodes; per-folder mode → one collection per subfolder plus the root one; hidden entries skipped, a link to a video kept under its own name, a link to a folder not followed. L6: launched without a file, the Library page; a folder imported from it, its series, covers and episodes, one played | L1/L6 |
| T-LIB-003 | File names | Vectors from `video_filename_parser_test.dart`. E.g.: `[SubsPlease] Sousou no Frieren - 01 (1080p) [ABCD1234].mkv` → series `Sousou no Frieren`, ep. 1; `Show.S02E05.1080p.mkv` → s2 e5; `Season 2/03.mkv` → s2 e3; `第2季/03.mkv` → s2 e3. The grouping vectors of `groupVideosIntoPlaylists` and of the siblings (`Show 1 … Show 12`, numbers only completed, a year or an OVA giving nothing), season folders as seasons of one series | L1 |
| T-LIB-004 | Rescan | Progress, subtitles and offsets preserved; a renamed series keeps its name; a deleted series is not recreated; mode change reversible without losses; a file moved on disk found again by name, size and time | L1 |
| T-LIB-005 | Home | "Continue watching" sorted by `last_played_at`, with episodes watched before and opened again, without removed ones, and videos opened on their own take no place in it; cover generated at 10% of the duration and served from the cache on the second request (no program runs); kittest: a card of "Continue watching" plays, a series card opens it, scan again, add folder | L1/L3/L4 |
| T-LIB-006 | Progress saving | With the fake clock, ≤ 1 write/s; no write before the resume seek; synchronous write on exit | L1 |
| T-LIB-007 | Resume rule | (90% → 0), (2.9 s remaining → 0), (previous episode → 0), (50% → saved position) | L1 |
| T-LIB-008 | Completion | `completed_at` set the first time 90% is passed and never overwritten; state watched / in progress / new | L1 |
| T-LIB-009 | Next episode | At the end, a 5 s countdown to the next episode of the series, cancelled with Esc; the next end starts it, from its beginning | L1/L6 |
| T-LIB-010 | Per-series preferences | An episode without its own values inherits audio, subtitle and offset from the series; a value set on the episode wins; a choice made while watching goes to the series. L6: the offset set on episode 1 is that of episode 2 | L1/L6 |
| T-LIB-011 | Library edits | Renaming, merging, splitting, moving episodes: progress and preferences preserved, also after a scan; kittest: the page's rename, split, remove, delete | L1/L3 |
| T-LIB-012 | Removal | The file on disk stays; a removed episode stays out after a scan | L1 |
| T-LIB-013 | First steps | The card with its three steps, each with its button while not done (Dictionaries, Add folder, Anki), "Hide" sends its command (kittest); on a first start with a dictionary imported the first step is done, "Hide" writes `first_steps = false` and after a restart the steps stay hidden (L6) | L3/L6 |
| T-LIB-014 | Watched by hand | Ticked episodes marked watched keep their position and first time, unwatched start again from 0 and the mark is exported (L2); a mark as unwatched merged with a watch from before it, in either order, leaves the video new, and a watch after it counts (L2, also in the merge properties); the two buttons send their command for the ticked episodes (kittest) | L2/L3 |
| T-DAT-001/002 | Migrations | A fixture v1 DB → migrated with a `.bak-v1` backup; the videos of schema 1 kept through the migration to schema 2 (0.2), twice; a DB with a future schema → opened read-only | L1 |
| T-DAT-003 | uid | Stable `sanitize`; two files with the same name in different folders → ` (2)` | L1 |
| T-AUD-001 | Source list | Order and enabled state saved and read back (`config.toml`, L1); kittest: sources added, moved, turned off, an empty one not saved | L1/L3 |
| T-AUD-002 | URL template | The template filled as `encodeURIComponent`; Yomitan JSON response → its files, relative addresses resolved; direct `audio/mpeg` response → the audio; 404 → "no audio"; connection refused → the host paused for 45 s; HTTP outside loopback refused (L1, and L4 against the fake). L6: a word of the popup played from a fake source | L1/L4/L6 |
| T-AUD-003 | Local DB | Fixtures written by SQLite itself (`cargo xtask fixtures`, Python's `sqlite3`): exact pair, then expression only, sub-source priority (default and set), a blob on an overflow chain of 1 KiB pages, the same answers without indexes, other files refused; files cut short and 300 with random bytes changed give errors, never a panic or a hang; the large synthetic database of `xtask/scripts/android_db_large.py` (300 000 entries) at p95 < 20 ms when present. kittest: a database chosen for a row of the Word audio tab, its sub-sources saved in order. L6: the word of the popup played from the fixture database, the menu in the order of the settings | L1/L3/L4/L6 |
| T-AUD-004 | Source menu | Parallel queries, configuration order, deduplication; kittest: ♪ plays, a right click opens the menu, an item plays, no ♪ without a source. L6: the menu of an entry, an item played from the cache | L3/L6 |
| T-AUD-005 | Separate audio instance | Playing a word does not change `time-pos`, `pause` or `volume` of the main player | L5 |
| T-AUD-006 | Autoplay | On → the audio starts when the popup opens (L6, the video still paused); off → only with ♪ | L1/L6 |
| T-AUD-007 | No third-party default URL | The default configuration contains no remote sources | L1 |
| T-AUD-008 | Cache | Above 500 MiB, LRU eviction | L1 |
| T-AUD-009 | No source | With no source on, the popup offers the settings instead of ♪ | L3 |

### 6.11 Statistics

| ID | Check | Expected | L |
|---|---|---|---|
| T-STA-001 | Coverage | Watch 0–10 s, seek to 5 s, watch until 15 s → **15 s** in total. Speed 2.0: a jump of 2.4 s in 1 s of real time is not a seek (threshold 1 × 2 × 1.25 + 0.5 = 3.0 s). Plus the vectors from `interval_coverage_test.dart` | L1 |
| T-STA-002 | Per-cue credits | 1000 ms cue: 900 ms watched → no credit, 1000 ms → credit; next session → no double counting ; the credits are per subtitle file. L6: the characters of the cues played | L1/L6 |
| T-STA-004 | Sessions | Pause > 120 s → new session; session spanning 15:00 → 2 segments ; by video; the local day and hour from the time zone of the C library | L1 |
| T-STA-005 | Statistics page | The totals by day and by series and the CSV of the sessions (a header, the oldest first, text quoted), a session deleted (L1); kittest: today, 7 days and all time, the range chosen, a session deleted. L6: a video watched and a word looked up, then Esc: the Statistics of the library has the session, its time, characters and lookup | L1/L3/L6 |
| T-STA-006 | Daily goal and days in a row | Over the end of a month, today still open, every part of the goal needed, no goal, a clock set back (L1); today against the goal, the days in a row and a goal changed in the tab (L3); L6: the goal read from the settings (`watching_fills_the_statistics`) | L1, L3, L6 |

### 6.12 Settings, i18n, accessibility

| ID | Check | Expected | L |
|---|---|---|---|
| T-SET-001 | Config | An unknown key is preserved and reported; an invalid value → default plus a warning; saving keeps the comments, order and layout of a file edited by hand; writing is atomic (SIGKILL during the writes → a whole file) | L1/L4 |
| T-SET-002 | Immediate application | Change of theme, language, interface scale or subtitle size without restart; `config.toml` keeps its comments (harness, `the_settings_apply_without_a_restart`) | L6 |
| T-SET-003 | Contrast, system theme | For every text/background pair of the light and dark theme tokens, with several accents, over a black and a white video, ratio ≥ 4.5:1 (computed in a unit test from the palette). The system theme: the portal's `color-scheme` read (`ReadOne`, or `Read` of an older portal) and followed through `SettingChanged`, against a private `dbus-daemon`; no portal, no preference | L1/L4 |
| T-SET-004 | Language | `LANG=it_IT.UTF-8` → Italian; `LANG=ja_JP.UTF-8` → Japanese; `LANG=de_DE.UTF-8` → fallback to English; the choice in the settings wins | L1 |
| T-SET-005 | Interface scale | 75% and 200%: the UI scale changes, the subtitle size does not (harness) | L6 |
| T-SET-006 | Per-section reset | Only the keys of that section go back to the default values; keys, logins and audio sources stay. kittest: Reset then Save sends the defaults of the tab's keys | L1/L3 |
| T-SET-008 | Settings tabs | kittest: each tab's page shows the tabs and leaves for the one clicked; the search page's "Services and keys…" leads to the Subtitle services tab. L6: the tab opened from the harness, shown last, closed | L3/L6 |
| T-SET-009 | The look of Adwaita | The main action's text reads at 4.5:1 on its fill for GNOME's blue and for light, dark, grey and green accents, and GNOME's blue is darkened for it (L1); the old default accent in `config.toml`, in any case, becomes the new one and another accent stays (L1); the pages, the popups and the settings in both themes, by eye on the screenshots of `screenshots_of_the_interface` (L6) | L1/L6 |
| T-SET-010 | The look of Fushi 3 | Every text, the accent and the primary action's text read at 4.5:1 on the page, the rail, the card, the dialog, the tonal container and the primary fill, for several accents in both themes and in the named palettes (L1); the main action's text reads on its fill in both themes for any accent (L1); the library's tabs, the rail's items and the settings' tabs keep their names for screen readers and lead where the tabs led (L2); the icons' grid is centred and square (L1); the library with its compact and expanded rail, the cards, the settings and the popups in both themes, by eye on the screenshots of `screenshots_of_the_interface` (L6) | L1/L2/L6 |
| T-SET-007 | Proxy | The online requests go through the proxy of `[network] proxy` (the fake online server as the proxy, the service on a port where nothing listens); an invalid proxy is refused; AnkiConnect never uses a proxy (T-ANK-001) | L4 |
| T-I18N-001 | Keys | Every Fluent key exists in `en`, `it` and `ja` with the same `{ $var }` arguments (L1); every key is used and every key the code asks for exists, keys built from a prefix aside (`cargo xtask check-i18n`, in `ci`) | L1/L4 |
| T-I18N-002 | No strings in code | `cargo xtask check-i18n`: no text literal shown by a widget in the views of `nikomiru-ui` (explicit exception list: examples to type, names of standards) | L4 |
| T-I18N-003 | Japanese | Only names, codes and sizes read the same as in English; Japanese has one plural form, with the same arguments | L1 |
| T-A11Y-001 | Focus and accessibility | The player's controls as a screen reader finds them: an AT-SPI bus and registry started in the L6 desktop (at-spi2-core, GSettings in memory), the tree walked with the project's D-Bus client; every button, slider, combo box, check box and radio button has a name, and the bar's are all there | L6 |
| T-A11Y-002 | Every page named | Through AT-SPI as T-A11Y-001: the popup, the eleven tabs of the settings, the library and its statistics; every control named, and each page with a control it must show | L6 |
| T-E2E-A11Y-001 | Keyboard only | Library → episode → lookup (Enter, ← →) → mining (Ctrl+Enter) → settings (Ctrl+,, Tab and the arrows theirs) → back (Esc three times), with keys only: the harness gives egui the keys no shortcut took on a page, as the window does | L6 |
| T-E2E-WORDS-001 | Words in the subtitles | `mini-ja`, furigana on: `食べました` gets `た` over `食`; a card made from it underlines the word at once; both turned off in the settings, without a restart | L6 |
| T-E2E-PLY-014 | Bar thumbnail | The pointer in the middle of the progress bar of `av_hd60_h264.mkv` → a 256×144 thumbnail of a step about the middle of the file | L6 |
| T-E2E-ANK-043 | Video of the sentence | `image_format = "webm"`: a card from `av_basic.mkv` has a WebM in its Picture field | L6 |
| T-E2E-ANK-042 | Moving picture | `image_format = "webp-animated"`: a card from `av_basic.mkv` has an animated WebP in its Picture field | L6 |

### 6.13 Online (M7)

| ID | Check | Expected | L |
|---|---|---|---|
| T-MET-001 | AniList | Fake GraphQL response → series identified only if there is an exact and unique result; otherwise chosen by the user (L1, L4); the series' page asks, offers the choices, forgets (kittest); identified from the library with its cover, a title not exact chosen by the user, nothing online unasked (L6) | L1/L3/L4/L6 |
| T-MET-002 | Jikan | At most 1 request/s; after a 429, no request until the pause ends; the cache answers a title asked again (fake clock) | L4 |
| T-MET-003 | Jimaku | The key in `Authorization`, only to the Jimaku host; search by `query` with `anime=true`, then `anime=false`; every file of the first two entries; answers read leniently (Fushi's vectors); zip opened by names only (no `../`, no hidden files), the episode taken out of a season pack; RAR listed, never downloaded; 401 and 429 (`Retry-After`) named; HTTPS only outside loopback; language and episode of subtitle names (Fushi's vectors) | L1/L4 |
| T-MET-003c | Jimaku by season | Re:Zero `S04E02` of a series identified as the first season: only the 4th season's entry, its `S04E02` chosen automatically; the third season numbered 51… matched to 1…; the first season asked once by `anilist_id`; a title searched again without its punctuation; entry seasons from their names (`2nd Season Part 2`, `Season 4`, `OVAs`, `Final Season`, `II`, `第2期`) | L1/L4 |
| T-MET-003b | Jimaku by AniList id | An identified series: Jimaku is asked `anilist_id=` first, then by title (L4); from the library to the online page (L6) | L4/L6 |
| T-MET-004 | OpenSubtitles | By hash and size, then by title, season and episode, the parameters sorted; `languages` always; the download link fetched without the key; the login when a user name is set, a wrong one refused; the quota used up (406); the hash: the size plus the first and last 64 KiB | L1/L4 |
| T-MET-005 | API keys | Saved with permissions 0600 (see T-SEC-008); never in a debug print or the logs (see T-PRV-002), nor the proxy's password. The keyring: off, it is never asked. On: the file loses a key only once the keyring gives it back (a keyring that fails or forgets leaves it there); a key in the file wins and moves at the start; what the settings dropped leaves the keyring; a keyring that fails or hangs at the start costs no key, whatever is saved after it (L1). A real GNOME Keyring on the test's bus: the key leaves the file, comes back at the next start, returns to the file when turned off (L6) | L1/L6 |
| T-MET-006 | AniDB file identification | ed2k vectors (empty, short, AniDB's 9,728,000 zero bytes in both variants), answers and escaping (L1); against a fake UDP AniDB: login, `FILE` with the masks, spaced packets, logout, unknown files and the other variant, wrong account, ban, outdated client, renewed session, no account or client sends nothing (L4); the series page button only with an account and the services page saving it (L3); L6: a folder with an unrelated name identified from its file through AniDB's title on a fake AniList, and an unknown file reported | L1, L3, L4, L6 |
| T-MET-007 | Automatic subtitles | Ranking and choice (the language, unknown on Jimaku as Japanese; the episode; never machine translated or RAR; a season pack); every provider failing is an error. L6: a video without subtitles gets them from the fake Jimaku, loaded and kept | L1/L4/L6 |
| T-MET-008 | Downloaded subtitles | `<hash>/<video name>.<language>.<ext>`, ` (2)` when taken, odd characters replaced; offered like files next to the video whatever their name; L6: the next opening loads them with no request | L1/L6 |
| T-MET-009 | Online subtitles page | kittest: the fields from the file name, Search, the providers' errors, Use (not on a RAR), no keys on it, "Services and keys…", the page closing when a file is loaded. L6: open, search, use; with automatic subtitles off, opening a video asks nothing (PRV-001) | L3/L6 |
| T-MET-011 | Subtitle services | `[online] providers` read in its order, once each, unknown names left out; the service preferred first among equal files, the language still first (L1). kittest: a service moved up, one left out, the keys on each row, Save sends them in order, a service left out listed last. L6: with `providers = ["jimaku"]` a search asks only the fake Jimaku; saved from the tab as `["opensubtitles", "jimaku"]`, `config.toml` has them and the next search asks OpenSubtitles too | L1/L3/L6 |
| T-MET-010 | File names | Fushi's vectors (groups, `SxxEyy`, `第N話`, `EP`, `#`, ` - N`, trailing numbers, Netflix-style dotted names, titles only in brackets, tilde secondary titles, explicit `{[s=…;e=…]}` blocks) and the season of the folder | L1 |
| T-MET-LIVE-* | Real services | Smoke tests with keys from environment variables | L7 |
| T-SRV-001 | Servers in the settings | kittest: add, rename, check, remove; none by default; removal logs out and keeps progress, statistics and cards | L3 |
| T-SRV-002 | Jellyfin login | Fake server: the header's fields, the token and user id saved, the password nowhere in the config or logs; 401 asks again | L2 |
| T-SRV-003 | Plex login | Fake plex.tv: PIN, polling that stops at the token, at the limit and on cancel; addresses local first | L2 |
| T-SRV-004 | Secrets | The token never in a log, an `mpv_property`, or the arguments of a process; a redirect to another host loses it; no request with no server, or with a server whose page is closed (with T-PRV-001) | L2/L6 |
| T-SRV-005 | Connections | The table of addresses: HTTP accepted on loopback, private, link-local and CGNAT, refused elsewhere unless ticked; the proxy skipped on private addresses | L1 |
| T-SRV-006 | Library | Fake servers with 250 items: paging, series → seasons → episodes, movies, marks, search, the libraries chosen; the cover cache's limit; kittest of the tab | L2/L3 |
| T-SRV-007 | Identity | The uid; a new id makes a new video; a rescan leaves server videos alone; the database opens with and without `server_items` | L1/L2 |
| T-SRV-008 | Playback | E2E against a fake server serving the fixtures: first frame, seek, next episode, a thumbnail, a card's clip and frame | L6 |
| T-SRV-009 | Relay | `Range` forwarded and answered with 206, the token added, a wrong path 404, methods other than `GET`/`HEAD` refused, the limit of connections, a client that leaves stops the upstream, the relay gone once the video closes | L2 |
| T-SRV-010 | Subtitles | External ones listed and cached, embedded through the relay; the online search with title, season and episode and no file hash | L2/L6 |
| T-SRV-011 | Progress | The later position wins, both ways; the reports' moments; a failed report dropped and playback unaffected; played at 90% | L2/L6 |
| T-SRV-012 | Cards | The link reopens the scene; with the server gone, its message and nothing else | L6 |
| T-SRV-013 | Errors | Each failure's message; truncated, oversized and wrong JSON never panic (L2, `crates/nikomiru-online/tests/servers_fuzz.rs`); the server failing during playback keeps the position | L2/L5 |
| T-SRV-LIVE-* | Real servers | With `NIKOMIRU_JELLYFIN_URL`, `_USER`, `_PASSWORD`: the API, then the app playing an episode; the library needs a series whose first episode has a subtitle file beside it, and an episode over 5 minutes, since Jellyfin keeps no position in a shorter one. Plex: by hand | L7 |

### 6.13b Backup and sync (M12)

| ID | Name | Description | Level |
|---|---|---|---|
| T-BAK-001 | Backup | The archive's contents and manifest; dictionaries only if asked; a backup during playback opens as a consistent library | L2/L6 |
| T-BAK-002 | Secrets | No key, password or token in the archive unless ticked; 0600 either way | L2 |
| T-BAK-003 | Restore | A round trip gives the same library; the state before kept; a newer schema refused, an older one migrated; zip-slip paths and oversized entries refused | L2 |
| T-BAK-004 | WebDAV | Fake server: `PROPFIND`, `MKCOL`, `PUT`, `GET`, Basic authentication, the addresses of SRV-005; no request until set up (T-PRV-001) | L2 |
| T-BAK-005 | What syncs | Only what is listed; settings and keys never in a device file | L2 |
| T-BAK-006 | Devices | Each writes only its own file; a newer format skipped, a damaged file skipped with the library untouched | L2 |
| T-BAK-007 | Merge | Properties: idempotent, commutative, associative, position by last played, the latest watched after a mark as unwatched, unions | L2 |
| T-BAK-008 | Deletions | A deleted session does not return; a tombstone goes after 180 days | L2 |
| T-BAK-009 | When | By hand; at start and close only if ticked; playback never waits; a failure changes nothing | L2/L6 |
| T-BAK-010 | Errors | Each failure's message; truncated and random answers never panic | L2 |
| T-BAK-011 | Backups made by themselves | Due, listed newest first, a later-dated one ignored, pruned without touching other files (L2); weekly and four by default, bounds and unknown values (L1); at start against the fake WebDAV setup: one made without keys or dictionaries, the oldest pruned, none more the same day (L4); the choices and **Restore… <date>** (kittest) | L1/L2/L3/L4 |
| T-BAK-012 | Encrypted sync | Sealed and opened only with the passphrase, a new salt and nonce each time, nothing in clear, header and tail authenticated, plain files read as before (L2); the passphrase is a secret left out of backups (L1); against the fake WebDAV: device file and media sealed, a device with the passphrase reads them, one without it or with another counts them as locked (L4); the field saved with the rest (kittest) | L1/L2/L3/L4 |
| T-BAK-LIVE-* | Real server | With `NIKOMIRU_WEBDAV_URL`, `_USER`, `_PASSWORD`: the folder, then the app syncing with another device's file | L7 |

### 6.13c Texthooker (M14)

| ID | Name | Description | Level |
|---|---|---|---|
| T-HOK-001 | WebSocket | Loopback `ws` only; a fake hooker's lines arrive; nothing connects unless the page is open | L1/L4/L6 |
| T-HOK-002 | Lines | Plain and JSON; cleaning and the limit; a repeat counts once; the last 500 stay | L1 |
| T-HOK-003 | Clipboard | Only text with Japanese characters is kept | L1 |
| T-HOK-004 | Lookup | A click gives the line and the byte of the character; the popup opens over the page | L3/L6 |
| T-HOK-005 | Cards | A card from a line has the sentence and no media | L6 |
| T-HOK-LIVE-* | Real hooker | A real visual novel through Textractor or LunaTranslator | L7 |

### 6.13d Books (M16)

| ID | Name | Description | Level |
|---|---|---|---|
| T-BOK-001 | EPUB | The spine's order, relative and escaped paths, none out of the archive; broken books say why; L6: from a file to its pages | L1/L6 |
| T-BOK-002 | Text | Paragraphs, furigana apart, scripts and styles gone, broken markup harmless | L1 |
| T-BOK-003 | Titles | The first heading | L1 |
| T-BOK-004 | Books page | Added, listed by last read, removed with the file left; the same book found again | L1/L3/L6 |
| T-BOK-005 | Reading | The place in characters, chapters one by one, reopened where left | L1/L3/L6 |
| T-BOK-006 | Lookup | A click gives the paragraph and the byte of the character; the popup opens over the page | L3/L6 |
| T-BOK-007 | Cards | The sentence, and no media | L6 |
| T-BOK-008 | Statistics | Closing adds a session | L6 |
| T-BOK-009 | Vertical writing | Columns, hanging marks, stances; a click finds its character; a book's direction; the word marked | L1/L3/L6 |
| T-BOK-010 | Pictures | Paragraphs of their own, relative paths, one missing left out, pictures alone refused, a page in vertical writing | L1 |
| T-BOK-LIVE-* | Real books | With `NIKOMIRU_REAL_EPUB`: a real EPUB read | L7 |

### 6.13e Audiobooks (M16)

| ID | Name | Description | Level |
|---|---|---|---|
| T-ABK-001 | Files | An `.m4a` opens and plays | L6 |
| T-ABK-002 | LRC | Lines, several stamps, offsets, word stamps, huge numbers; L6: found beside the file | L1/L2/L6 |
| T-ABK-003 | Reading along | The list opens with the file, and a click opens the popup | L6 |
| T-ABK-004 | Cards | The sound of the line, no picture | L6 |
| T-SUB-020 | LRC | See T-ABK-002 | L1 |

### 6.13f Manga (M16)

| ID | Name | Description | Level |
|---|---|---|---|
| T-ABK-005 | Its book | Lines found in order across paragraphs and chapters whatever their punctuation and spaces, a line not in the book, a short line found again later (L1); Read along only with something playing, Listen from here, stopping (L3); an audiobook and its EPUB: the lines found, the page following to the second chapter, Listen from here playing the first line again (L6) | L1/L3/L6 |
| T-MNG-001 | Files | Pages in natural order, junk left out, what is not a CBZ, a page past the limit; a folder, with sub-folders and a link that loops; dotted/document-like folder names retain their directory source and stay on the Manga shelf; real-app add, close, restart and reopen retain the saved page | L1/L6 |
| T-MNG-002 | Reading | Pages turn, the place is kept, the statistics count no characters; two pages from the right, a selection on the left one, the cover and a spread alone; real native-key dispatch of Left/Right and Page Up/Down in the scan-folder reader, and Left/Right in horizontal Pages mode | L3/L6 |
| T-MNG-003 | Reading the text | A drag becomes shares of the page, kept on it; the crop; grey, square, in range; tokens to text | L1/L3/L6 |
| T-MNG-004 | The model | Offered, not fetched until asked; a file whole or not at all; the wrong file refused; not fetched twice | L1/L3 |
| T-MNG-005 | The text | Clicked like a book's | L3/L6 |
| T-MNG-006 | Cards | The sentence and the part of the page | L6 |
| T-MNG-LIVE-001 | The real model | Fetched from Hugging Face by the app's code, then run on pictures named by the environment | L7 |
| T-SUB-LIVE-028 | Graphic subtitles and the real model | Pictures named by the environment, written as PGS and read as the app reads them: the text and the time taken | L7 |
| T-SUB-029 | DVD graphic subtitles read as text | The palette of an `.idx` header; sub-pictures out of a program stream with their times, places and two fields, one cut across packets; no palette; one that never ends, a cut stream, damaged data, MPEG-1 packets (L1); the extraction's and ffprobe's arguments, the private data from its hex dump (L3); VobSub pictures read as PGS's (L3); a VobSub track from an `.idx`/`.sub` pair put in a video, copied out with its times and its palette; ffmpeg's own VobSub encoder read back (L4); a Japanese VobSub track chosen by itself, read and clicked (L6) | L1/L3/L4/L6 |
| T-SUB-030 | Progressive graphic OCR | Current/future cues before earlier cues, bounded cumulative batches, cancellation and failed batches without partial cache (L1/L4); stale progress rejected and incomplete scores/exports suppressed; partial text appears before the whole track and keeps lookup/mining (L6) | L1/L4/L6 |
| T-SUB-031 | External VobSub | Preferred/default language, multiple/sparse private stream ids, index-authoritative timestamps, malformed and oversized indices/offsets (L1); companion matching and two-file cache invalidation (L1/L4); open/drop both members, actual OCR lookup, missing/changed companions and stale results (L6) | L1/L4/L6 |
| T-SUB-034 | Export current SRT | Delay, negative/empty/overflow intervals, overlaps/line breaks, complete-only and bounds (L1); accessible menu/list action (L3); actual complete OCR SRT and no partial output (L6) | L1/L3/L6 |
| T-SUB-033 | Graphic OCR controls | Accessible preparation/progress/cancel control (L3); delayed actual OCR progress, complete reset and explicit cancel bitmap fallback with stale text/cache rejection (L6) | L3/L6 |
| T-SUB-032 | DVB OCR | Decoder selection and explicit bitmap encoder/palette/cache identity (L1); actual DVB→DVD extraction, timing and nonempty decoded pictures, cancellation cleanup (L4); embedded DVB offered/read as text and looked up (L6) | L1/L4/L6 |
| T-SUB-LIVE-029 | DVD subtitles and the real model | T-SUB-LIVE-028's pictures scaled to a DVD's 480 rows and four colours, written as VobSub and read: the text and the time taken | L7 |

### 6.13g Review in Nikomiru (2.4.0)

| ID | Name | Description | Level |
|---|---|---|---|
| T-REV-001 | Cards in the review | With `destination = "nikomiru"`: a card from `av_basic.mkv` with its word's place, meanings as text, sentence audio and a still picture for an animated format, in the review folder; the check finds it; an overwrite keeps its id and drops the clip no longer used; "Open in Anki" refuses; AnkiConnect never asked (L4). A glossary's HTML as lines of text (L1). The review's media in a backup and back after a restore (L1) | L1/L4 |
| T-REV-002 | Storage | Kept, overwritten with the schedule kept, deleted; ids apart from Anki's; no migration | L1 |
| T-REV-003 | Schedule | The first answers against FSRS-5's numbers; at 90 % the interval is the stability; a card answered Good comes back further each time; the buttons of a review in order; retention and the longest interval kept; the day turns at 04:00 local time; the settings' bounds | L1 |
| T-REV-004 | The Review tab | The queue: learning first, new cards counted by day, learning ahead, the next card's time, undo. The intervals written short. The word cut out of its sentence. The tab: the word, then the answer and the four grades, keys 1–4, the buttons (L3) | L1/L3 |
| T-REV-005 | Delete | The card and its record in `mined_cards` go, the files another card uses stay (L1) | L1 |
| T-REV-006 | Sync | The merge of review cards stays idempotent, commutative and associative; a card goes to another library with its schedule, the one answered last wins, a deletion follows and stays (L1). Only media names of Nikomiru's form are believed (L1); the media folder apart from the devices' (L4). Two devices and the fake WebDAV: the files go up and come down, a file whose content lies is refused, a deletion takes the files from both (L4) | L1/L4 |
| T-REV-007 | The answers | An answer noted with its time, card, grade and phase; an undo takes it out (L1); answers travel with the sync (L1) | L1 |
| T-REV-008 | Statistics | Today's answers, the days of the chart (one 40 days ago left out), the share remembered in review (a new card's answer left out), new, learning, young and mature cards, the cards due ahead with the overdue ones today (L1); the part drawn on the tab (L3) | L1/L3 |
| T-REV-009 | The cards | Listed newest first; Start over makes a card new, keeps its answers and counts it among the new ones again; a card that is not there (L1). The search on word, reading and sentence (L1). The list, its rows, a new card that cannot start over, Start over and Delete each asked twice, the search, back to the study (L3) | L1/L3 |
| T-E2E-REV-001 | A card reviewed | A card made from a popup with `destination = "nikomiru"`, shown on the Review tab, answered Good twice, the statistics read again, undone, listed, started over, deleted twice with its files | L6 |

### 6.13h Web pages (2.6.0)

| ID | Name | Description | Level |
|---|---|---|---|
| T-WEB-001 | Fetching | A page at an address and an HTML file, in Shift_JIS, saved in UTF-8 with their address and read as a book; the same page saved once; a saved page read as it is; plain HTTP refused off this computer, a missing page an error (L4). The address in the first line, which it cannot close (L1) | L1/L4 |
| T-WEB-002 | Reading | The main text, menus, headers, footers, figures and pictures left out, ruby kept, the title and the site; without main or article, the body; a page of no text refused (L1) | L1 |
| T-WEB-003 | Kept | The pages saved in a backup and back after a restore (L1) | L1 |
| T-INS-001 | The assistant opens | At the first start without dictionaries, once, closed by Esc (L6, `the_setup_assistant_opens_at_the_first_start`); the items, an installed dictionary marked, Install and Close (kittest); its screenshot | L3, L6 |
| T-INS-002 | Dictionaries | The catalogue (HTTPS, the defaults); the plan leaves out what is installed or done (L1); a file checked by its SHA-256, a wrong one refused and nothing kept (L4, local host); the worker downloads `mini-ja.zip` of the fixtures for the session to import (L4) | L1, L4 |
| T-INS-003 | The pack read by range | A manifest, its parts kept only when they hold together, plain HTTP refused; a range split over the parts then the whole pack; a ZIP64 directory from the tail (L1); against a local host holding a pack made by the test in parts: only the library is asked, never part 0's dictionaries (L4); the labels of a `fushi.db` written by SQLite; which library is which, by the labels or by size (L1, L4); Fushi's real pack read by range (L7, by hand) | L1, L4, L7 |
| T-INS-004 | A library downloaded | Resumed from a `.part`, asking only what is missing; a part that fails asked of the whole pack; a CRC-32 that does not match refused and nothing kept; a compressed entry refused before any request; a file that is not an audio database refused (L4) | L4 |
| T-INS-005 | Cards | kittest: Lapis found and chosen in one click, made when missing; Anki away: try again or "Anki, later"; the review chosen | L3 |
| T-INS-006 | Progress | The events move the rows, an import waiting keeps the assistant busy (L1); Stop keeps the `.part` (L4) | L1, L4 |
| T-INS-007 | Selected support tools | Platform/dependency catalog, offline inventory, bounds/hash/archive hostility, cancellation and rollback, actual executable probes and immediate worker reconfiguration (L1/L4); pinned upstream bundles (opt-in L7); selected-only setup UI (L3), configured paths persisted across application restarts (L6) | L1, L3, L4, L6, L7 |
| T-SUB-035 | Selected subtitle SRT | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M46) | L1, L3, L6 |
| T-SUB-036 | Copy subtitle transcripts | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M47) | L1, L3, L6 |
| T-SUB-037 | WebVTT subtitle export | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M48) | L1, L3, L6 |
| T-SUB-038 | Bilingual study transcript | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M49) | L1, L3, L6 |
| T-SUB-039 | Subtitle study time window | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M50) | L1, L3, L6 |
| T-KNW-034 | Vocabulary frequency ranges | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M51) | L1, L3, L6 |
| T-KNW-035 | Vocabulary coverage summary | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M52) | L1, L3, L6 |
| T-KNW-036 | Dictionary lookup from study vocabulary | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M53) | L1, L3, L6 |
| T-KNW-037 | Subtitle word concordance | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M54) | L1, L3, L6 |
| T-KNW-038 | Study frequency dictionary export | Requirement edge cases, invalidation, bounded snapshots and accessible explicit actions; actual application/file checks where relevant (M55) | L1, L3, L6 |
| T-KNW-039 | Exact vocabulary search | Boundaries, empty/invalid cases, scope identity and accessible explicit actions (M56) | L1, L3, L6 |
| T-SUB-040 | Subtitle reading-speed filters | Boundaries, empty/invalid cases, scope identity and accessible explicit actions (M57) | L1, L3, L6 |
| T-SUB-041 | Subtitle study statistics | Boundaries, empty/invalid cases, scope identity and accessible explicit actions (M58) | L1, L3, L6 |
| T-SUB-042 | Bilingual SRT export | Boundaries, empty/invalid cases, scope identity and accessible explicit actions (M59) | L1, L3, L6 |
| T-SUB-043 | Navigate matching subtitle lines | Boundaries, empty/invalid cases, scope identity and accessible explicit actions (M60) | L1, L3, L6 |
| T-KNW-040 | Reusable session study filters | Boundaries, empty/invalid cases, scope identity and accessible explicit actions (M61) | L1, L3, L6 |
| T-KNW-001 | Word statuses | Kept by headword and reading, the last one set, no migration; the newer mark wins, ties alike everywhere; synced to another device, set back to unknown later (L1); a card makes a word learning; the four statuses in a popup entry, a click sends the new one, the one it has sends nothing (L3); marked known from the popup and still known after a restart (L6) | L1/L3/L6 |
| T-KNW-002 | Words coloured by status | Unknown and learning words marked, known and ignored not, the colours in the place of the mined underline (L1); underlines drawn in the overlay and both reader writing directions (L3); a word not known underlined in real subtitles, EPUB and web-page text, learning then known updates the marks; off leaves reader analysis empty (L6) | L1/L3/L6 |
| T-KNW-003 | Lines with one new word | One word not known makes the line i+1, two do not (L1); `+1` in the subtitle list (L3); a real line with one new word (L6) | L1/L3/L6 |
| T-KNW-004 | Readings over unknown words only | The readings of a known word left out, a learning word's kept (L1) | L1 |
| T-KNW-005 | Known words from Anki | The word of a field without HTML and readings; mature known, studied learning, new and suspended nothing (L1); the words read from Anki replaced as a whole; under a status set by hand (L1); against the fake AnkiConnect, the cards of one deck only, a word in two cards takes the most (L4); a mature card's word not marked at start (L6) | L1/L4/L6 |
| T-KNW-006 | Word lists | Plain and `word,reading,status` lines, a heading, comments, a status not known skipped; the list written read back the same; many statuses in one transaction; a word without a reading counts for every reading (L1); a list imported over Anki's word, the words exported (L6) | L1/L6 |
| T-KNW-007 | Comprehension score | Words known and lines with no new word counted each time they come, ignored words and lines without words left out, learning not known, the count waits for every line (L1); the score under the list's title (L3); a real subtitle counted, nothing known, then one line clear once its word is known (L6) | L1/L3/L6 |
| T-KNW-008 | Scores of the episodes | Player-equivalent external/embedded selection, saved identity fallback, language priority and Off/graphic exclusion (L1); repeated text split once, statuses rescore retained counts, old dictionary/settings/series epochs rejected (L1); compact probing/extraction caches and changed-video invalidation, process cancellation/partial cleanup, dictionary-service shutdown with queued jobs (fake L4); real SRT and ASS extraction/parser (L4); episode labels (L3); before-playback embedded scores match playback, preferred embedded text beats a later-language file, saved ASS/Off/no text and shared statuses in the GUI (L6) | L1/L3/L4/L6 |
| T-KNW-009 | Word list | Each word counted every time it comes, the most frequent first, with its status and card, none while a line is not split (L1); listed, narrowed to the words not known and by the search, all shown ticked and set known at once, one ticked and ignored (L3); a real subtitle's word listed, known in the list once set (L6) | L1/L3/L6 |
| T-KNW-010 | Word statistics | By status, Anki's words apart, the words known counted from the day they were set known (L1); the Words part of the tab (L3); one word known today in the tab (L6) | L1/L3/L6 |
| T-KNW-011 | Known lines obscured | The new words of a line counted once, learning not new (L1); a line whose word is known plays hidden (L6) | L1/L6 |
| T-KNW-012 | Pause after new words | The stop at a line whose word becomes known goes for the next line with a new word, and playback stops there (L6) | L6 |
| T-KNW-013 | Lines filtered | All lines, those with a new word, those with one; no filter without the colours (L3) | L3 |
| T-KNW-014 | Chapter comprehension | Repeated paragraphs count each occurrence; statuses rescore without segmentation; completed counts survive cache eviction, dictionary/chapter changes discard them; analysis bounds and batches (L1); real EPUB in both directions and a web page, score updates from the popup (L6) | L1/L6 |
| T-KNW-015 | Chapter words | Shared bulk-status widget in the reader; chapter navigation resets selection/search and keeps reading position (L3); real dictionary headwords, frequency and statuses in EPUB and web pages (L6) | L3/L6 |
| T-KNW-016 | Whole-book comprehension | Text-only EPUB/HTML parsing, actual read limits, paragraph/text/spine bounds, no manga/image reads and cancellation (L1); one request, bounded retained counts, status rescoring and stale generation/path/id rejection (L1); explicit list action without opening the reader, hidden with colours off and disabled while counting (L3); real dictionary segmentation across chapters, refresh, changed identity and error outcomes (L4); whole-book versus chapter counts, preserved progress, retained status updates, saved-page refresh and errors without a partial score or study writes (L6) | L1/L3/L4/L6 |
| T-KNW-017 | Series-card comprehension | Weighted token/line aggregation, explicit coverage for missing/error sources, one in-flight episode, refresh, stale/duplicate callbacks, settings/dictionary/removal invalidation and cache/episode bounds (L1); explicit accessible card action without opening it (L3); real external/embedded subtitles aggregated before playback and shared status rescoring, refresh and disabled colours (L6) | L1/L3/L6 |
| T-KNW-033 | Export comprehension summaries | Exact totals/percentages, book/series coverage, deterministic order, neutralisation and empty denominators (L1); accessible enabled/disabled scoped report actions (L3); actual book/series report snapshots with current statuses and preserved progress/history (L6) | L1/L3/L6 |
| T-KNW-032 | Manage count caches | Owned-name/symlink boundaries, usage, startup temporary cleanup and clear/repopulate (L1/L4); accessible usage/refresh/clear actions (L3); actual worker clear preserves history/statuses/unrelated cache files (L6) | L1/L3/L4/L6 |
| T-KNW-031 | Episode vocabulary | Complete-count access, epoch invalidation and shared status rescoring (L1); accessible episode action/shared browser without playback commands (L3); actual pre-playback list and status update with no history writes (L6) | L1/L3/L6 |
| T-KNW-030 | Export history | Full ordered TSV beyond display cap, original timestamps and sanitised fields (L1/L4); accessible action, actual catalogue-worker file and history/status preservation (L3/L6) | L1/L3/L4/L6 |
| T-KNW-029 | Copy vocabulary | Platform clipboard commands contain exactly filtered/ordered or hidden-selected TSV rows; selections/statuses unchanged, empty actions disabled (L3); bounded sanitised format shares T-KNW-022 | L3 |
| T-KNW-028 | Vocabulary ordering | Frequency ties, ascending/descending/lexical/reading fallback and filter combinations (L1); accessible order selector, preserved selections and export order (L3) | L1/L3 |
| T-KNW-027 | Precise vocabulary filters | Status/card/search intersection and hidden selections (L1/L3); accessible controls, shown export follows filters while selected export retains hidden ticks (L3) | L1/L3 |
| T-KNW-026 | Normalised study search | Width/kana/decomposed dakuten/case/multiple terms and empty queries (L1); vocabulary reading search, historical filtering and original subtitle cue/byte identities (L3) | L1/L3 |
| T-KNW-025 | Persistent analysis caches | Restart hit, same-metadata changed bytes, dictionary/language identity, corrupt/oversized/invalid-index entries, cancellation and deterministic byte/count eviction (L1/L4); actual book worker cache/refresh and shared-status parity (L4/L6) | L1/L4/L6 |
| T-KNW-024 | Choose by comprehension | Exact ratio order, stable ties/unscored placement, threshold and zero-token cases, rescoring (L1); accessible controls and book/series filtering without analysis commands (L3) | L1/L3 |
| T-KNW-023 | Manage encounter history | Clear/reopen/new encounters, epoch merge commutativity/idempotence/associativity, stale device/direct apply and old-file compatibility (L1); bounded ordered details and searchable accessible inspect/clear controls (L3/L4) | L1/L3/L4 |
| T-KNW-022 | Export analysis words | UTF-8 TSV/header/frequencies/status/card, control characters, formula fields and size bound (L1); filter/selection snapshots produce the expected export commands (L3); atomic write uses core filesystem checks | L1/L3 |
| T-KNW-021 | Series study words | Summed occurrences/readings, current statuses and coverage; no partial list, refresh closure (L1); card list action and shared bulk marking without opening a series (L3) | L1/L3 |
| T-KNW-020 | Whole-book study words | Counts across paragraphs, live shared statuses, refresh invalidation (L1); accessible list action and search/bulk-status controls using retained complete counts (L3) | L1/L3 |
| T-KNW-019 | Cancel analysis | Linked shutdown/request tokens (L1); cancel while loading/counting, stale callbacks and immediate restart, no next series episode (L1); accessible cancel action (L3) | L1/L3 |
| T-KNW-018 | New words met per episode | Distinct keys/readings per media, earliest timestamp, reopen persistence and historical status independence (L1); sync union, idempotence/commutativity and old device files (L1); active-playback collector excludes paused/prefetched/known/learning/ignored text and duplicates (L1); statistics labels (L3); actual playback records a word once, passive analysis and paused seeking do not, replay/restart retains it and status changes preserve history (L6) | L1/L3/L6 |
| T-LKP-062 | Pitch accent colours | The accents of the words marked only when asked (L1); drawn with the status underlines (L3); 食べる from a pitch dictionary, a verb with a downstep, kifuku over its word in a real subtitle (L6) | L1/L3/L6 |
| T-E2E-WEB-001 | A web page read | An address typed on the Books page opens as a book, a word of it is looked up, and it stays in the list, saved once | L6 |

### 6.14 Reliability and fuzzing

| ID | Check | Expected | L |
|---|---|---|---|
| T-REL-001 | SIGKILL during: import, config write, progress saving, mining (child process); a normal quit during an import (L6) | On restart, consistent state: no corrupt DB, no partial dictionary, no orphan media registered; a quit during an import cancels it, exits at once and leaves no repair, record or staging folder | L4, L6 |
| T-REL-002 | Anki closed during mining | "Connection refused" error, no panic, no orphan media | L4 |
| T-REL-003 | A long session keeps its memory | Two hours in the off-screen KWin (`NIKOMIRU_SOAK_MINUTES`): a 10-minute file in a loop, a word looked up every 20 s, the settings and another file every 5 minutes; the anonymous memory at the end, resident or swapped (`RssAnon` + `VmSwap`: the RSS falls when the kernel reclaims pages), at most 64 MiB above its highest point of the first 10 minutes. By hand before a release (`l7_soak_…`), not in the L6 suite. Found by it (2026-10-28): each change of file left a few MiB in glibc's arenas, freed by mpv's decoder threads but kept by malloc (jemalloc's profiler saw no live allocation grow); the app now calls `malloc_trim` at each file loaded | L7 |
| T-FUZZ-005 | Yomitan term bank JSON | No panic; typed error | L2 |
| T-FUZZ-006 | Structured content → view model | No panic; the output contains only nodes from the allowlist | L2 |
| T-FUZZ-007 | Parser for `nikomiru://` links and for the TOML config | No panic | L2 |

### 6.15 Performance

They run nightly on REF (SPECIFICATION §7). The result is a failure if the threshold is exceeded **or** if the result is more than 15% worse than the baseline in `perf-baseline.json`.

| ID | Measure | Method | Threshold |
|---|---|---|---|
| T-PERF-01 | Cold start until `library-ready` | Harness, median of 5 runs (the page cache is not dropped: that needs root) | ≤ 1.5 s |
| T-PERF-02 | From `open` to `first-frame` | Harness | ≤ 1.0 s |
| T-PERF-03 | Dropped frames and CPU during playback | `frame-drop-count`, `vo-delayed-frame-count` (mpv; the harness's `mpv_property`) and `/proc/<pid>/stat` for 5 min on `av_hd60_*` with the overlay visible. By hand on REF with `cargo xtask perf-playback` (release build, `hwdec=auto-safe`; a window opens on the session it runs in): the off-screen KWin of L6 draws with the CPU, and its numbers would say nothing of a real GPU | 0 dropped; CPU ≤ 25% of one core |
| T-PERF-04 | Lookup in the engine | `cargo xtask bench` (release test `nikomiru-dict/tests/perf.rs`): synthetic dictionary ×5 + freq ×3 + pitch, 10k queries from a sentence corpus, percentiles of the single lookups | p95 ≤ 10 ms, p99 ≤ 25 ms |
| T-PERF-05 | Import of 300k entries | `cargo xtask bench`: total time and `VmHWM` of each import, in its own process | ≤ 60 s; ≤ 1 GiB |
| T-PERF-06 | From `click_grapheme` to `popup-rendered` | Harness, 100 clicks | p95 ≤ 100 ms |
| T-PERF-07 | Cue display delay | `cue-shown.time_pos − cue.start` | ≤ 50 ms |
| T-PERF-08 | Mining | From Ctrl+Enter to `card-created`, fake AnkiConnect, real ffmpeg | ≤ 3 s |
| T-PERF-09 | Idle RSS | 30 s after `library-ready` | ≤ 400 MB |
| T-PERF-10 | A line split into words | `cargo xtask bench`: 500 lines of the corpus of T-PERF-04, on its dictionaries | p95 ≤ 50 ms |

---

## 7. Bugs and regressions

- Every Nikomiru bug has a report `docs/bugs/AK-BUG-NNN.md` (symptom, steps to reproduce, cause, fix) and a test `ak_bug_nnn_<description>` marked `// AK-BUG-NNN`, written **before** the fix and verified to fail.
- The Fushi bugs cited in SPECIFICATION (`BUG-xxxx`) have a test `fushi_bug_xxxx_<description>` marked `// FUSHI-BUG-xxxx`.
- Priority: P1 = crash, data loss or wrong Anki card; P2 = main feature degraded; P3 = cosmetic issues or rare cases. No release with open P1 bugs.

---

## 8. Traceability (`cargo xtask trace`)

1. Reads the requirement IDs from SPECIFICATION.md: cells and paragraphs that start with `[A-Z]{2,4}-\d{3}` or `NFR-[A-Z0-9]+-\d{2}`.
2. Reads from ROADMAP.md, for each milestone, the **Requirements** line (expanding the ranges such as `PLY-001…PLY-010`) and the **Status**.
3. Looks for the markers `// T-<ID>[-<suffix>]` in the tests (`crates/**`, `tests/**`, `xtask/**`). A marker is a comment that **starts** with one or more IDs (`// T-POP-001, T-POP-004 state machine`); an ID cited in the middle of a comment does not count. NFRs map to the tests listed in the "Measure" column of SPECIFICATION §7 (e.g. `NFR-PERF-04` → `T-PERF-04`, `NFR-REL-02` → `T-FUZZ-*`). A marker that matches no requirement is valid only if the case is in the §6 catalog (e.g. `T-LIC-001`, `T-ARC-020`, `T-TXT-007`).
4. Produces `target/trace.md` (requirement → test → milestone) and **fails** if:
   - a requirement of a `done` milestone has no test;
   - a test cites a requirement that does not exist;
   - a requirement appears in two milestones.

---

## 9. Manual tests

They are recorded in `docs/qa/<version>.md`: who, date, environment (distribution, compositor, GPU, driver, mpv/ffmpeg/Mesa versions), result of each item.

### 9.1 Player (end of M1)

- [ ] Opening from the dialog, from drag & drop and from the command line, with Unicode file names and spaces.
- [ ] Fullscreen on a secondary monitor; exit with Esc.
- [ ] HiDPI 200%: sharp video, sharp overlay, no misaligned edges.
- [ ] hwdec active (check `hwdec-current`) on Intel, AMD and NVIDIA.
- [ ] System suspend and resume during playback.
- [ ] Audio on PipeWire with a device change during playback.

### 9.2 Subtitles (end of M2)

- [ ] Real Shift_JIS SRT, fansub ASS with styles and karaoke (the text stays readable even if the effects are not supported), MKV with 2 embedded tracks.
- [ ] Offset with Z/X and alignment with Ctrl+Shift+arrows on a subtitle that is 2 s out of sync.
- [ ] Blur: unreadable during playback, revealed on mouse hover.

### 9.3 Lookup (end of M3): comparison with Fushi

Import **the same** dictionaries into Nikomiru and into Fushi (JMdict English, a frequency dictionary, a pitch accent dictionary) and compare the first headword for each query. **The oracle is Fushi's result.** The "Indicative" column is only a rough guide.

| # | Query | Indicative | # | Query | Indicative |
|---|---|---|---|---|---|
| 1 | 食べました | 食べる | 26 | 高くて | 高い |
| 2 | 食べなかった | 食べる | 27 | 美しく | 美しい |
| 3 | 食べられる | 食べる | 28 | 寒そう | 寒い |
| 4 | 食べさせられた | 食べる | 29 | 寝ちゃった | 寝る |
| 5 | 食べたい | 食べる | 30 | 見ない | 見る |
| 6 | 食べて | 食べる | 31 | 見せて | 見せる |
| 7 | 食べよう | 食べる | 32 | 起きろ | 起きる |
| 8 | 食べれば | 食べる | 33 | 言わせる | 言う |
| 9 | 行った | 行く | 34 | 知らなかった | 知る |
| 10 | 行かない | 行く | 35 | 頑張って | 頑張る |
| 11 | 行きましょう | 行く | 36 | 思い出した | 思い出す |
| 12 | 書いている | 書く | 37 | 呼ばれた | 呼ぶ |
| 13 | 泳いだ | 泳ぐ | 38 | 歩いて | 歩く |
| 14 | 話します | 話す | 39 | 静かな | 静か |
| 15 | 待って | 待つ | 40 | 日本語を | 日本語 |
| 16 | 死んだ | 死ぬ | 41 | 食べ物 | 食べ物 |
| 17 | 遊ばない | 遊ぶ | 42 | 時々 | 時々 |
| 18 | 読んだ | 読む | 43 | 綺麗 | 綺麗 |
| 19 | 帰ろう | 帰る | 44 | きれい | 綺麗 |
| 20 | 買わなきゃ | 買う | 45 | ラーメン | ラーメン |
| 21 | 来なかった | 来る | 46 | ｶﾀｶﾅ | カタカナ |
| 22 | しなければ | する | 47 | ありがとうございます | ありがとうございます |
| 23 | 高かった | 高い | 48 | 取扱い | 取り扱い |
| 24 | 高くない | 高い | 49 | ためになる | ため |
| 25 | 高ければ | 高い | 50 | 読んでいた | 読む |

Criterion: 50/50 identical, or every difference explained by an intentional divergence (SPECIFICATION §6.6.8) and noted.

### 9.4 Mining (end of M4)

- [ ] 10 cards from 2 real episodes: in Anki desktop, audio and image play, the word is bold in the sentence, the furigana is correct.
- [ ] After syncing to AnkiDroid: audio and image work.
- [ ] The link in the card reopens the scene in Nikomiru (with Nikomiru closed and with Nikomiru open).
- [ ] Duplicate: the button shows ✓; "add anyway" creates the second card; "overwrite" replaces the last one.
- [ ] With Anki closed: clear message, no freeze.

### 9.5 Release (M8)

Sections 9.1–9.4, plus:

- [ ] Clean install from the package (AUR and Flatpak) on GNOME Wayland, KDE Wayland and X11.
- [ ] First start without configuration: language from the system, first-start guide (dictionaries, Anki).
- [ ] "About" shows the version and `THIRD_PARTY_LICENSES`.
- [ ] Upgrade from a previous version: DB migration with backup.
- [ ] A 2-hour session without abnormal memory growth (T-REL-003 measures it off-screen; this is the same on a real desktop).

---

## 10. CI pipeline

| Stage | When | Content | Blocking |
|---|---|---|---|
| Fast | Every push | `cargo xtask ci`: fmt, clippy `-D warnings`, `cargo deny`, `check-headers`, `trace`, L1+L2+L3 (`cargo nextest`), doctest | Yes |
| Full | Every PR | Fast stage + `cargo xtask fixtures` + L4 + L5 + L6 smoke (Xvfb and headless Weston or virtual KWin) + coverage (NFR-MAINT-02) | Yes |
| Nightly | Every night | L2 with 100k cases, fuzzing (T-FUZZ-*) for 10 minutes each, full L6, L8 with baseline, T-LIC-002, L7 where secrets or data are available | Opens an issue if it fails |
| Release | Tag `v*` | Full + nightly + checklist §9.5 + `THIRD_PARTY_LICENSES.html` | Yes |

The CI image contains: Rust stable (the version in `rust-toolchain.toml`), `libmpv-dev` ≥ 0.37, `ffmpeg` ≥ 6 with `libx264`/`libx265` (only to generate the performance fixtures), the libraries winit and glutin load at run time (Mesa EGL/GL, libwayland-client, libxkbcommon, the X11 client libraries), fontconfig and a CJK font (Noto Sans CJK), Xvfb, Weston (or KWin), `cargo-deny`, `cargo-about`.


**L6 tests never run on the developer's graphical session.** A covered window does not receive the compositor's frame callbacks and does not render (ADR 0001). An off-screen compositor is always used: headless Weston, virtual KWin or Xvfb.

## M62–M71 continuation

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-KNW-041 | Named persistent study presets | Save up to sixteen named vocabulary filter presets in configuration; validate names and bounded queries, explicitly apply/delete, preserve ticks and report save failures. | L1, L3 |
| T-KNW-042 | Vocabulary script filters | Filter headwords by kanji, kana or Latin presence with explicit Unicode ranges; compose with other filters and retain both session and persistent presets. | L1, L3 |
| T-KNW-043 | Vocabulary expression length | Inclusive non-whitespace Unicode scalar length bounds compose with filters, selections and both preset types; reversed bounds show no rows. | L1, L3 |
| T-SUB-044 | Subtitle duration filters | Inclusive millisecond duration bounds compose with time/speed/search/concordance; cache and all shown exports use the same predicate. | L1, L3 |
| T-SUB-045 | Listening text masking | Explicitly hide subtitle-list text and reveal individual or shown cues; hidden text is absent from rendering and accessible labels; source changes reset reveals. | L1, L3 |
| T-KNW-044 | Vocabulary from subtitle study scopes | Explicitly capture shown/selected complete segmented cue vocabulary; retain headword counts, rescore statuses, invalidate on source/dictionary replacement and return to full scope. | L1, L3 |
| T-SUB-046 | Bilingual HTML study sheets | Export a bounded standalone escaped bilingual HTML snapshot with translations behind details, no external resources and atomic native saving. | L1, L3 |
| T-SUB-047 | Subtitle range selection | Shift-select ranges in shown order and invert shown ticks, preserve hidden selections, clear range anchors on source changes. | L1, L3 |
| T-KNW-045 | Vocabulary study batches | Select next N unticked shown words in chosen order (1–1000, default 20); clear/invert shown only and retain hidden ticks. | L1, L3 |
| T-SUB-048 | Finite subtitle repetition | Repeat an explicitly chosen cue two, three or five times then pause; cancel on manual playback/source/delay actions and prevent gap-speed/auto-pause conflicts. | L1, L3 |

## M72–M81 continuation

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-SUB-049 | Subtitle text-length bounds | Inclusive non-whitespace Unicode scalar bounds compose with all existing subtitle scopes, cached rows and shown exports; reset only their own limits. | L1, L3, L6 |
| T-SUB-050 | Unique subtitle captions | Optionally keep the first caption with identical whitespace-collapsed case-sensitive text within the already-filtered shown scope; preserve hidden ticks and original export indices. | L1, L3, L6 |
| T-SUB-051 | Single or multiline captions | Filter captions by one or multiple nonempty text lines; combine with search and all other scope controls without changing source text. | L1, L3, L6 |
| T-KNW-046 | Vocabulary reading filters | Filter headwords by a distinct nonempty reading or its absence; compose with other filters and include the choice in session and persistent presets. | L1, L3, L6 |
| T-KNW-047 | Vocabulary coverage targets | Optionally keep the most frequent currently matching words needed to reach an inclusive 1–100 percent occurrence target, including boundary ties; use exact wide arithmetic before applying display order and save the choice in presets. | L1, L3, L6 |
| T-SUB-052 | Persistent subtitle study presets | Save/apply/delete up to sixteen named bounded subtitle query and filter snapshots in configuration. Exclude selections, masking/reveals and source identities; preserve ticks, report persistence outcomes and support restart. | L1, L3, L6 |
| T-KNW-048 | Vocabulary HTML study sheets | Export complete shown/selected headword snapshots as bounded standalone escaped HTML, with readings behind details and occurrence/status/card fields; freeze before atomic native saving. | L1, L3, L6 |
| T-SUB-053 | Context around word examples | Expand exact subtitle concordances by zero, one or two neighbouring original cues on each side; identify exact hits, deduplicate overlaps, compose other filters and preserve source/revision invalidation. | L1, L3, L6 |
| T-SUB-054 | Subtitle study keyboard actions | Offer configurable shortcuts for previous/next matching line, current-line reveal and current-line selection. Respect typing focus and page coverage, preserve pause and use the same current rendered scope as buttons. | L1, L3, L6 |
| T-SUB-055 | Finite cue practice queues | Capture a bounded complete shown/selected queue of original cues, repeat each 2/3/5 times then pause after the final cue. Reject stale/invalid scopes without partial playback, show remaining cues and cancel on manual controls, primary source/timing changes or explicit stop. | L1, L3, L6 |

## M82–M91 continuation

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-SUB-056 | Exact subtitle search | Offer whole-caption normalised exact matching alongside contains search; compose with all filters, cached scopes, exports and persistent subtitle presets. | L1, L3, L6 |
| T-SUB-057 | Subtitle study row ordering | Offer source order, duration ascending/descending and text length. Filter/deduplicate before sorting; keep current-row highlighting, matching-time navigation, range selection and chronological exports/queues correct. Save order in presets. | L1, L3, L6 |
| T-SUB-058 | Editable subtitle study time bounds | Enter bounded nonnegative seconds, minutes:seconds or hours:minutes:seconds with up to millisecond precision. Explicit Apply validates both bounds atomically, empty means unbounded, invalid/reversed input changes no scope. | L1, L3, L6 |
| T-SUB-059 | Cue translation preview | Explicitly preview overlap-aligned secondary text for an original primary cue in a read-only window; use independent delays and complete bounded tracks, preserve primary masking and invalidate on primary/secondary source or delay changes. | L1, L3, L6 |
| T-KNW-049 | Practice vocabulary from readings | Optionally hide headwords until explicit per-word/shown reveal in shared vocabulary lists. Readings provide clues only when distinct. Mask accessible names and disable lookup/example actions until revealed; source/data changes reset reveals, explicit exports remain original snapshots. | L1, L3, L6 |
| T-KNW-050 | Undo word-status changes | Retain one bounded transient snapshot of the last actual single/bulk word-status change. Undo only when dictionary generation and expected current statuses still match, restore atomically through the library writer and expose the action in shared study views. | L1, L3, L6 |
| T-SUB-060 | Pauses between practice passes | Offer a session-only pause of zero to ten seconds between finite passes/cues. Wait without blocking the UI, display waiting state and cancel pending resumes on explicit stop, manual controls or source/timing changes. | L1, L3, L6 |
| T-SUB-061 | Skip and restart practice cues | Allow explicit skip to the next captured cue and restart of the current cue with its original finite pass count. Preserve the remaining queue, reject stale sources, and pause when skipping the final cue. | L1, L3, L6 |
| T-KNW-051 | Vocabulary sentence concordance export | Export bounded complete exact headword/reading examples for shown/selected primary vocabulary as TSV with original caption text and effective timings. Index segmentation once, deduplicate per-cue hits, reject stale/partial scopes and freeze before atomic native saving. | L1, L3, L6 |
| T-KNW-052 | Portable study presets | Export/import only vocabulary/subtitle named filter presets as versioned bounded JSON. Validate the entire file, duplicate names, choices and merged capacities before any mutation; merge by name without deleting unrelated presets, respect read-only configuration and use the serial writer. | L1, L3, L6 |

## M92–M101 continuation

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-KNW-053 | Finite vocabulary recall sessions | Start a frozen recall session from shown or selected vocabulary, at most one thousand unique identities and bounded text. Hide answers until explicit reveal, skip explicitly, keep selection scope/order and leave playback/global word statuses unchanged. | L1, L3, L6 |
| T-KNW-054 | Bounded self-rated recall | Offer Again/Good only after reveal, requeue Again at most three attempts per card, retain finite history/counters and show completion summaries. Ratings affect the recall round only. | L1, L3, L6 |
| T-KNW-055 | Recall keyboard controls | Provide configurable reveal/Again/Good shortcuts in a dedicated recall context; preserve typing focus, settings coverage and dictionary popup priority, close recall with Back and prevent accidental playback shortcuts. | L1, L3, L6 |
| T-KNW-056 | Dictionary lookup from recall | Explicitly look up a revealed recall headword without an unrelated cue; show results above library/recall views and preserve queue progress. Hidden answers do not appear in disabled action names. | L1, L3, L6 |
| T-KNW-057 | Sentence hints for recall | Optionally capture up to three short distinct exact segmented examples per card from the complete current primary subtitle. Bound all source/work/output, prepare hints atomically and reveal them explicitly without seeking or changing the frozen word queue. | L1, L3, L6 |
| T-KNW-058 | Restart recall in varied orders | Explicitly restart the captured cards in original, reversed or seeded shuffled order. Preserve identities/hints, reset round progress and guarantee each initial card appears exactly once before self-rating repeats. | L1, L3, L6 |
| T-KNW-059 | Portable recall resume files | Save/load a bounded versioned recall session containing captured cards, order and self-rating history. Validate the whole file by replaying finite history before replacing a round; resume with the current answer hidden and never import global word statuses or media paths. | L1, L3, L6 |
| T-KNW-060 | Recall results export | Freeze one TSV row per captured word with attempts, ratings and completion state, neutralising spreadsheet fields and enforcing output bounds before atomic native saving. Exporting changes no round or library state. | L1, L3, L6 |
| T-KNW-061 | Focused recall follow-up rounds | At completion explicitly create a fresh round from cards rated Again or skipped cards, preserving captured hints/identities. Show unavailable categories disabled and retain finite bounds without modifying global statuses. | L1, L3, L6 |
| T-KNW-062 | Local recall summary history | Explicitly record a completed round summary in bounded local configuration history, once per round, without word text or changes to library learning-time statistics. Show recent summaries, allow explicit removal/clear and report asynchronous persistence failures. | L1, L3, L6 |
| T-KNW-063 | Words looked up | Counted once within 30 s, apart by language, bounded, forgotten; no table made by reading (L2); two devices joined without counting twice, the forgotten ones kept so (L2); the list, its range and its buttons (L3); L6: a word looked up in a video is in the statistics with the video's name (`watching_fills_the_statistics`) | L2, L3, L6 |


## M102 text reading

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-BOK-011 | Loose text documents | UTF-8/BOM/CRLF, literal markup, empty/invalid/control input and byte/paragraph limits; normal/analysis parity and cancellation. | L1, L6 |
| T-BOK-012 | Markdown reading | Nested inline syntax, links/image labels without network, headings/lists/code, literal HTML and safe ruby with byte-correct ranges. | L1, L3, L6 |
| T-BOK-013 | Paste and read | Editor explicit submission, bounded managed source save/read, duplicate reuse, invalid version and partial-write failure; restart and backup retention. | L1, L3, L6 |
| T-BOK-014 | Identity and reader integration | Equal-title/length different-content isolation, moved-file identity, saved positions, lookup/mining/word analysis and replacement failures without playback changes. | L1, L6 |


## M103 Mokuro

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-MNG-007 | Mokuro import | Maintained fixture shape, page/region order, source identity, normal page progress, empty art pages and fail-atomic missing images; bounded nested sequences. | L1, L6 |
| T-MNG-008 | Imported region selection | Actual scaled targets, exact stored text and JPEG crop without OCR, paired-page identity, lookup/mining and stale-result isolation. | L1, L3, L6 |
| T-MNG-009 | Untrusted local volume | Traversal/absolute/network/duplicate/symlink image paths; versions, metadata/dimension mismatch, decoded size and clipped/invalid boxes; HTML stays data. | L1, L6 |


## M104 phrases

| Test | Requirement | Checks | Levels |
| --- | --- | --- | --- |
| T-PHR-001 | Phrase records | Validation, duplicate refusal, isolated status/update/delete, bounds and restart persistence in real redb. | L1, L6 |
| T-PHR-002 | Phrase notebook | Explicit draft submission, typing focus, search/edit/delete/source reopening and frozen formula-neutralised TSV; readonly/errors. | L1, L3, L6 |
| T-PHR-003 | Isolation | Reader/caption capture snapshots, global word statuses unchanged, source positions, restart and backup retention; no unintended seek. | L1, L6 |

## M105 cloze

| Test | Requirements | Evidence | Level |
|---|---|---|---|
| T-CLO-001 | CLO-001, CLO-002 | Literal masks, repeated/composed Unicode, distinct scripts/readings, duplicates/bounds and safe distractors; accessible concealed UI and explicit answer. | L1, L3 |
| T-CLO-002 | CLO-003 | Finite progress/summary, explicit submit/advance/skip/cancel and undo; typing focus and unchanged phrases/words/schedules in the actual app. | L1, L6 |
| T-CLO-003 | CLO-003 | Finite progress/summary, explicit advance/skip/cancel and one-step undo independent of schedules. | L1, L6 |
| T-CLO-004 | CLO-004 | Real redb enrol/rating/stale comparison/undo, existing FSRS outputs, due queues and persistence/backup; actual-app scheduled restart. | L1, L6 |

## M106 sentence bank

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-SEN-001 | Explicit bounded indexing | Real dictionary inflection/identity/ranges, sentence boundaries, bounded packs and cancellation; failed batches retain the previous snapshot. | L1, L6 |
| T-SEN-002 | Exact offline examples | Distinct expression/readings and language, repeated hits, bounded stable results and stale-reply rejection; actual cross-book/primary-track results without status/playback changes. | L1, L3, L6 |
| T-SEN-003 | Sources and persistence | Original Japanese byte offsets, missing/replaced source navigation, safe shown TSV, explicit batch deletion, restart and backup retention. | L1, L6 |

## M107 batch mining

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-BMG-001 | Explicit bounded selection | Exact identity deduplication, selected contexts/original offsets, bounds and source changes; actual selected vocabulary and lookup capture. | L1, L3, L6 |
| T-BMG-002 | Preview before export | Effective mappings and visible planned media, whole-batch validation, no add/media extraction before Start and stale-preview rejection. | L1, L3, L6 |
| T-BMG-003 | Sequential execution | One export at a time, duplicate skips, per-item outcomes, stop-after-current cancellation and coexistence with single/pending mining. | L1, L6 |
| T-BMG-004 | Safe recovery | Durable operation identity, exact-tag reconciliation, unknown commit without resend, certain retry, restart and backup retention against fake Anki fault modes. | L1, L4, L6 |

## M108 mining profiles and composer

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-MCP-001 | Named profiles | Bounded config roundtrip, legacy defaults, invalid/duplicate names, credential isolation and explicit apply/delete/restart; missing Anki models. | L1, L3, L6 |
| T-MCP-002 | Field pins | Explicit edit/pin/unpin scope, literal HTML/braces escaping, fresh media/source per card, unknown/empty fields before uploads and pending roundtrip. | L1, L4, L6 |
| T-MCP-003 | Sense selection | Stable exact record fingerprints, selected-only definitions/images, empty/stale refusal before mutation; visible dictionary-labelled controls. | L1, L3, L6 |
| T-MCP-004 | Draft ownership | Changed popup/source/profile cannot dispatch stale frames/context; ordinary advanced clip controls and double-submit isolation. | L1, L6 |

## M109 guided lookup and translation peek

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-GDL-001 | Optional paused lookup | Default-off config, exact segmented unknown identity/UTF-8 offsets, skip known/learning/ignored/unrecognised, no candidate and single pause transition; actual paused popup/status isolation. | L1, L3, L6 |
| T-GDL-002 | Kanji and ownership | Separate first-kanji rule/manual shortcut, original character query, stale source/dictionary/cue/pause/config cancellation and explicit-popup priority. | L1, L6 |
| T-GDL-003 | Held secondary peek | Physical key release despite modifier/focus/binding changes; no latch on repeats, focus loss/page/popup/source clears and saved obscuring unchanged; actual secondary rendering. | L1, L3, L6 |
| T-GDL-004 | Configuration/isolation | Accessible translated settings/actions, legacy/restart config, no hold persistence, unchanged word statuses/playback/source selection and no translation/provider request. | L1, L6 |

## M110 document imports

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-DOC-001 | HTMLZ | Real ZIP/HTML/ruby reading order; unsafe/duplicate paths, ambiguous roots, compressed/decoded quotas, inert links/scripts and invalid import isolation. | L1, L6 |
| T-DOC-002 | RTF | Real control/group parsing, scoped legacy/Unicode/fallback/surrogate cases, escaped/binary/ignored destinations, malformed nesting and invalid decoding; Japanese reader lookup. | L1, L4, L6 |
| T-DOC-003 | DOCX | Actual WordprocessingML namespaces, body/run/table order, headings/Unicode/entities, revisions/field results, external parts, invalid/duplicate/undeclared attributes, text outside the root and ZIP/XML/depth limits. | L1, L6 |
| T-DOC-004 | PDF | Actual installed Poppler extraction with page/Unicode identity, no-text/encrypted/invalid/missing cases; fake-process over-limit/timeout/cancellation/argument safety, inherited pipes after wrapper exit, explicit setup package-manager hooks and installed-helper adoption/configuration across restart. | L1, L4, L6 |
| T-DOC-005 | Integration | Original source indices and content invalidation; mining/phrase/index/score/restart using the same support adapter, accessible translated controls, failed imports retaining the open book and whole regression CI. | L1, L3, L6 |

## M111 reader modes, annotations and search

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-RDR-001 | Annotations | Real redb validation, duplicates, bounds, edit/delete, restart, read-only and backup retention; unchanged word/phrase/progress tables; actual reader creation over word/sentence/paragraph. | L1, L6 |
| T-RDR-002 | Display and staleness | Current/stale classification after source replacement, no seek to stale locations, drawn highlights, validated reopen, formula-safe TSV of shown rows. | L1, L3, L6 |
| T-RDR-003 | Library search | NFC/case-folded literal matching, Japanese byte offsets, per-book/total result limits, cache invalidation by size/mtime/identity, unreadable books, cancellation and stale replies; actual cross-book result opening. | L1, L6 |
| T-RDR-005 | Zoom with Ctrl and the wheel | The text size kept in its range and steps (L1); Ctrl and the wheel size a vertical book's text at once without turning, the wheel alone turning; a manga page enlarged about the pointer, moved by the wheel instead of turning, its balloon still clicked, back to whole and turning again (L3) | L1, L3 |
| T-RDR-004 | Reading modes | Deterministic page groups and sentence ranges, explicit page/sentence turns, lookup offsets, saved mode across restart and accessible translated controls. | L1, L3, L6 |

## M112 podcasts and lyrics

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-POD-001 | Feeds | Real RSS/namespaces, GUID/enclosure identities, duplicate items, bounds, DTD/entity/malformed refusal, refresh merge retaining downloads and failed refresh isolation; real redb records/backup. | L1, L4, L6 |
| T-POD-002 | Offline audio | Fake host whole/range answers, interrupted transfer resume from `.part`, 200-instead-of-206 restart, length mismatch, cancellation, size/type bounds, atomic rename; actual playback/resume of a downloaded episode. | L1, L4, L6 |
| T-POD-003 | Transcripts/lyrics | SRT/VTT transcript sidecars, unsupported/missing transcripts, explicit local LRC import; actual lookup, line replay and card audio clip for an episode and a song with LRC. | L1, L4, L6 |
| T-POD-004 | Page/persistence | Accessible translated page controls, stale replies, explicit external links, restart and backup retention. | L1, L3, L6 |

## M113 shortcut maps

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-KEY-008 | Export | Versioned JSON of every action's physical chords, roundtrip through import with no change, atomic file. | L1, L6 |
| T-KEY-009 | Import preview | Bounds, other format/newer version/malformed refusal, normalization/duplicates, unknown actions, invalid chords, conflicts and changed-action listing; absent actions kept. | L1, L3 |
| T-KEY-010 | Apply/reset | Apply only without conflicts/invalid chords, live bindings and config after restart, Cancel and Reset, text-focus priority of imported single keys. | L1, L3, L6 |

## M114 rich MDict

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-DIC-036 | Rich definitions | Allowlisted tags/styles, dropped scripts/attributes/CSS, entry/bword/http/sound/other links, nesting/node bounds, redirects; safe popup model. | L1, L3 |
| T-DIC-037 | `.mdd` resources | Real generated `.mdx`+`.mdd` (v1.2/v2.0, zlib), numbered parts, referenced-only media, unsafe paths, missing `.mdd`, malformed `.mdd` failing atomically. | L1, L4 |
| T-DIC-038 | Audio and cards | Popup image and sound link from an imported MDict, click-only playback, card with image and `[sound:]` media; actual app import/lookup/card. | L1, L4, L6 |

## M115 study-language profiles

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-LNG-001 | Profiles | Config bounds/roundtrip/invalid fallback, automatic/explicit dictionary selection, whole-word segmentation, readings switch, live switch without restart. | L1, L3, L6 |
| T-LNG-002 | Isolation | Real redb per-language statuses/Anki words/stats with legacy Japanese keys, review language table and queues, filtered phrases/cloze/bank. | L1, L6 |
| T-LNG-003 | English end to end | Generated English Yomitan dictionary, deinflected lookup, segmentation, book statuses/counts, card/review and restart, Japanese data unchanged. | L4, L6 |
| T-LNG-004 | Settings | Accessible translated controls and saved profiles. | L1, L3 |

## M116 Emby

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-SRV-014 | Emby login | Fake Emby identity/header/prefix checks, Jellyfin refused as Emby, wrong password, token-only record; accessible Emby choice. | L3, L4 |
| T-SRV-015 | Emby library/playback | Per-user views/items with paging, search, cover, direct-play refusal, subtitles, reports and played mark; actual relay playback with resume and stop report. | L4, L6 |
| T-SRV-016 | Emby expiry | Expired token as Unauthorized; actual app message. | L4 |
| T-SRV-017 | Audiobookshelf login | A wrong password refused, the token and user kept (L4 against the fake Audiobookshelf); Audiobookshelf chosen on the page sends its login (kittest) | L3/L4 |
| T-SRV-018 | Audiobookshelf books | Podcasts left out, books as series with author, search, a book's files in order without the excluded one, each with its part of the position (L1, L4) | L1/L4 |
| T-SRV-019 | Audiobookshelf listening | A file through the relay; a report 5 s into the second file is 15 s into the 30 s book; the last file heard finishes it (L4); in the real app the second file opens 2 s in from the book's 12 s, through the relay with the token never in mpv's path or the log, and closing sends the book's place (L6) | L4/L6 |
| T-SRV-020 | Kavita login | A wrong password refused, the API key kept; a later session asks for its token with the key (L4 against the fake Kavita) | L4 |
| T-SRV-021 | Kavita chapters | Chapters in volume and number order with title, pages read and pages (L1); novels left out, series by library and search, a chapter's three pages fetched with the key, not playable (L4); in the real app a chapter's pages fetched and opened in the manga reader (L6) | L1/L4/L6 |
| T-SRV-022 | Kavita page reached | The page reported with library, series, volume and chapter, and the last page when marked read (L4); in the real app the chapter opens at the server's page 1 and the next page turned reaches the server as 2, the key never in the log (L6) | L4/L6 |

## M117 ports

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-PORT-004 | Touch gestures | Recognizer: swipe thresholds, direction, timing, vertical drags, second finger and cancel; video seek and reader turns from injected touch events; actual app with injected touches. | L1, L3, L6 |
| T-PORT-005 | Per-platform tracking | `docs/qa/ports.md` states each platform's evidence and open native checks; Windows cross build still checked by CI (T-PORT-003). | review |
| T-PORT-006 | Android build | `nikomiru-android` and the crates under it pass clippy for `aarch64-linux-android` with the NDK (a step of `cargo xtask ci`, skipped without the target or the NDK) | CI |
| T-PORT-007 | Android preview | The APK from `cargo xtask android` installs on an Android 15 emulator; the setup assistant and the library show; the app's chooser lists the shared storage and adds a folder; a video plays with its subtitles and the screen kept on; the app goes to the background and back (L7, by hand with `adb`); the chooser lists folders first, filters by pattern and takes a click (L1, kittest) | L1, L3, L7 |
| T-PORT-008 | Android: FFmpeg, keyring, narrow window | On the Android 15 emulator: `ffmpeg -version` from the app's `files/bin` link, the encoders found at the start (only AV1 and VP9 missing), embedded subtitles listed, a frame scaled exactly as on Linux; `keyring = true` moves a key from the file to `keyring.json`, sealed, and it comes back after a restart; the narrow bar, its menu and the narrow settings (L7, by hand); no `/home` path in the APK's libraries | L7 |
| T-PORT-009 | Android as the desktop | Kittest: the setup page and the reader's header cut nothing off at 512 points, a popup stays off its word under the system's bars, books given from outside go to the reader, the edit bar's buttons, a WAV from raw samples (L1). On the Android 15 emulator, by hand with `adb` (L7): the keyboard, its composition, the edit bar and the clipboard; Back through every level; "Open with" for a video (`file:` and `content:`), an EPUB, a CBZ, a PDF and a dictionary, a web address shared; a web video through yt-dlp; subtitles from speech with whisper.cpp; shadowing with the microphone's permission; full screen; the app sent to the background and back; library, player, reader and settings at 720×1280, 1080×2400, 904×2316, 1768×2208, 1600×2560, 2400×1080, 1280×720, 2560×1600 and 1920×1080 with their densities, changed while the app runs | L1, L7 |
| T-PORT-010 | macOS | The folders in `Library` (L1); `cargo xtask ci` checks the app for `aarch64-apple-darwin` with clippy; on the runner, `packaging/macos/build.sh` refuses a bundle that needs a library outside it or carries a path of the build machine, and `packaging/macos/smoke.sh` opens a clip as the Finder does, looks for the OpenGL context and for errors in the log, and ends the app | L1 |
| T-PLY-024 | A narrow window | At 200 % on the 1280-pixel test screen (640 points) the bar is narrow, its "⋯" opens a menu with Settings, Anki, Open file and Fullscreen, and Settings from it opens the settings (`touch::a_narrow_bar_puts_the_rest_in_a_menu`) | L6 |
| T-PLY-025 | Openings and endings | Chapter names that are and are not one, and their length; AniSkip's answer read, the nearest file within 5 s; entered once and only by playback (L1); the entry of the right season or none (L1); the answer kept by question and age (L2); configuration (L1); L6 with a fake AniSkip: nothing asked while off, then the button, by itself once, the way back, off for one video and nothing asked again (`skip::the_opening_is_skipped_only_when_known_and_wanted`) | L1/L2/L6 |

## M118 palettes and shaders

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-THM-001 | Palettes | Contrast of every text/popup pair for each palette, light/dark and five accents (7:1 main texts in High contrast), config fallback, accessible choice. | L1, L3 |
| T-THM-002 | Pack | Generated archive: hash/size refusal, only known `.glsl` names, bounds, atomic publish and removal; real pinned download as an L7 test. | L1, L7 |
| T-THM-003 | Presets | Preset file lists, raw override, missing pack; actual app with a local test pack setting and clearing `glsl-shaders`, refusal fallback. | L1, L6 |

## M119 updates

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-UPD-001 | Signed manifests | Generated minisign key/signatures: valid, tampered manifest, wrong key, malformed signature, other channel/format, bounds and HTTPS rules. | L1, L4 |
| T-UPD-002 | No rollback | Older/equal releases and replayed older manifests refused; accepted floor kept. | L1, L6 |
| T-UPD-003 | Ownership | Flatpak, package and read-only installs only link outside; accessible translated About controls. | L1, L3 |
| T-UPD-004 | Install | Fake host: interrupted resumable download, size/hash refusal, unsafe archive names, failed `--version`, atomic swap with the previous folder kept; actual app check/download/install of a test release into a portable test root. | L1, L4, L6 |

## M121…M125 speech, translation, explanation, shadowing and text from the picture

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-INS-008 | whisper.cpp and its model | The pinned catalog entry for every platform, its renamed libraries landing on allowed names once; models pinned at fixed Hugging Face revisions, a partial folder not installed (L1); a `.tar.gz` with library links installs the library under its load name and writes no link, a link where a wanted file should be or the library twice fail (L4) | L1, L4 |
| T-SUB-062 | Subtitles from the speech | ffmpeg's 16 kHz mono WAV of the chosen stream, whisper-cli's arguments, progress lines (L1); the Advanced settings saved (L3); L6: a stand-in whisper-cli reads the video, its SRT is kept with the video's subtitles as `<video>.whisper.ja.srt` and shown, with no request to any service | L1, L3, L6 |
| T-SUB-063 | Lines edited by hand | Edits kept by subtitle key and place, replaced, forgotten, refused when invalid (L2); times typed and shown to the millisecond, edits applied by place and the lines reordered, the shown track edited only with a key and its offset kept (L1); the loader applies the library's edits to the same lines under another name and not once the file changed (L4); ✎, the fields, an invalid end, Save and As in the file send their commands (kittest) | L1/L2/L3/L4 |
| T-SUB-064 | Subtitles in sections | Offsets found over breaks in speech-like audio, none in noise; cues placed, cut where a part is missing, their order kept (L1); shown, folded with the offset, edited, read again, restored (L1); kept by subtitle key, refused when invalid (L2); L4: the speech measure on `av_basic.mkv`; L6: split, moved, an export refused, kept, found at the next opening, restored (`subtitles_are_placed_in_sections`); L7: real episodes with simulated breaks | L1/L2/L4/L6/L7 |
| T-SUB-065 | At the end of each line | A line repeated the times asked and once only, another line anew, the wait on a fake clock, ended by the user (L1); L6: `av_basic.mkv` with one repetition, the text hidden first and 2 s of wait: hidden, then again with its text, on to the next line by itself, and still paused after a key (`a_line_is_listened_to_repeated_and_left`) | L1, L6 |
| T-SUB-066 | The listening practice in the player | A line asked for again from its middle or its end, a text asked for, the seconds left (L1); the panel's text and buttons for each phase, the choices from its menu (L3); L6: the panel appears with the practice and goes with Stop, "Again" stops at the same place, Shift+P brings it back, the choice is saved (`a_line_is_written_before_it_is_seen`) | L1, L3, L6 |
| T-SUB-067 | Dictation | Kanji, kana, katakana, mixed and other spellings right; pieces missed, extra characters, brackets, other languages, odd answers (L1); written with Enter, compared, Enter goes on, an empty field for the next line, every text readable with the light theme (L3); L6: hidden while paused, `食べました` right as `たべました`, a second line with mistakes, two lines counted (`a_line_is_written_before_it_is_seen`) | L1, L3, L6 |
| T-TRN-001 | DeepL translation | Free/Pro address from the key, target from the interface language, bounded line (L1); against a fake DeepL: the key in its header, the line and target in the body, wrong key, used-up quota, no key sends nothing (L4); the key saved from Settings (L3); L6: the panel's line translated into English | L1, L3, L4, L6 |
| T-TRN-002 | Line tools | Answers stamped with their line, a new line dropping old answers (L1); the panel's buttons, answers, disabled tools without a line and the clickable line (L3); L6: the panel holds the current cue and its neighbour | L1, L3, L6 |
| T-AIX-001 | Claude explanation | Request with model, effort, language, context and fallbacks only where taken; text blocks joined, thinking skipped, refusal reported (L1); against a fake Messages API: key, version and beta headers, wrong key, no key sends nothing (L4); L6: the line and its neighbour asked, the explanation shown | L1, L3, L4, L6 |
| T-AIX-002 | Privacy of the online tools | The keys kept out of `Debug`, backups and `config.toml` with the other secrets (L1); L6: nothing sent before Translate or Explain | L1, L6 |
| T-SHD-001 | Shadowing | Recording length bounds, the microphone as `<format>:<device>` never an option, the score on comparable text (L1); L6: ffmpeg's test microphone recorded while paused, read by the stand-in whisper-cli and scored 80 % | L1, L6 |
| T-SHD-002 | Hearing yourself | "Play my recording" offered with the result (L3) | L3 |
| T-OCR-001 | Text from the picture | The dragged area as shares of the picture, clipped to it (L1); L6: a part of the frame read, made the panel's line and a Texthooker line, then looked up with a click | L1, L6 |

## M127 shelves, manga lookups and furigana

| Test | Requirement | Checks | Levels |
|---|---|---|---|
| T-VID-001 | Shelves and the video history | The library's history: videos opened on their own, the last first, never an unplayed one or a series' episode, back once played again, an episode taken out staying out (L1); the shelves sort the series, the history, links, books, manga and web pages, each on its own tab, with the tools in one menu (L3); L6: screenshots of every shelf | L1, L3, L6 |
| T-VID-002 | Saved links | Kept once, the last first, bounded, written only when there are some (L1); Play opens a link, a web video of the history kept with one click (L3) | L1, L3 |
| T-BOK-015 | Reading shelves | A tab's Read opens the book on the reading page and its actions open the right dialog (L3); L6: the books, manga and web-page tests through the reading page | L3, L6 |
| T-MNG-013 | How far pages are read ahead | Pages forgotten farthest first, behind before ahead, the shown kept (L1); the settings bounded, defaulted and reset with the General tab (L1); L6: with 2 pages ahead, three pages read, then one more on a turn and not the next | L1, L6 |
| T-MNG-014 | Where a manga's dictionary opens | Only in a manga, a handle; dragged and let go, its place kept as shares of the window; the next lookup opens there; a moved panel shrinks and grows from its visible edges independently of the word, including a smaller app window; ↺ restores the configured size and the word's side (L3); L7 screenshot of a dictionary kept at the top right | L3, L7 |
| T-MNG-012 | The text written on the page | A balloon's characters placed in its lines, columns from the right, at one size most lines hold, spread at most a fifth apart; the detector's line map split into parts given to their blocks, specks and lone contrary marks set aside; lines measured from marks and from ink, strokes kept together, furigana and specks covered not written, a missed column between two added, a frame's line not; a block read line by line keeps each line's text; every pixel of ink covered by boxes that leave most of the page (L1); a click looks up the character written under it, and the switch is offered (L3); L7: a screenshot of the real models' text over two balloons, and of a word looked up and marked on it, with `NIKOMIRU_SCREENSHOTS`; L7 `l7_a_real_manga_is_read_ahead` over the pages of a real volume (`NIKOMIRU_REAL_MANGA`, `_PAGE`, `_PAGES`), each block's text, lines and covers printed for measuring against the picture; a balloon's first column left unmarked and a last column of dots are lines inside the block's box, a dotted line a column away is read while furigana touching their line and an outline are not (AK-BUG-008, L2); two columns marked as one split where white parts them, い kept whole (AK-BUG-009, L2); unsure lines set right by the whole reading, the surer character kept, what only one reading has left out, readings a third apart not mixed, the probabilities kept through the clean-up, an ellipsis three dots to a cell, no cover over a line read as nothing, a short column's strip measured again over its own length, doubtful text judged by its letters (L1) | L1, L3, L7 |
| T-MNG-011 | Pages read ahead | The detector's blocks kept, once each, on the page, in reading order; a found block's columns guessed from its shape; a page read is cached by picture and models (L1); the page shown and the next read ahead and clicked, the one after read on the turn (L6); L7: the real detector and reader read a page of two vertical balloons drawn in Noto CJK | L1, L6, L7 |
| T-MNG-010 | One click on a manga's text | A point of a page names its character, from line boxes or the block shared out (L1); a click on a region asks for the word under it (L3); L6: a real drag over a CBZ page is read and its first word looked up at once, a Mokuro word looked up with one click; L7: the real model reads a balloon drawn in Noto CJK | L1, L3, L6, L7 |
| T-WEB-004 | Furigana on their base | Indented markup leaves no stray spaces and keeps each reading on its base, `</rt>` left out (L1); a base ending its row keeps its reading over its own glyphs on that row (L3) | L1, L3 |
