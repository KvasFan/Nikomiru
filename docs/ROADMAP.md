# Nikomiru — Roadmap

| Field | Value |
|---|---|
| Status | Living roadmap; M102–M116 and M118…M125 implemented in development, M117 partial (native checks open), M126 proposed (ADR 0011), signed feed not yet published |
| Last updated | 2026-11-18 (original roadmap: 2026-10-19) |
| Related documents | [SPECIFICATION.md](SPECIFICATION.md) · [TEST.md](TEST.md) |

The roadmap splits the work into **milestones** (implemented continuations through M110, with original stabilization/manual checks still open). Each one has a goal, the requirements it covers (IDs from [SPECIFICATION.md](SPECIFICATION.md)), the deliverables and verifiable **exit criteria** (IDs from [TEST.md](TEST.md)).

Latest published release: **[v2.130.0](https://github.com/KvasFan/Nikomiru/releases/tag/v2.130.0)**, with Linux, Flatpak and Windows binaries ([QA](qa/2.130.0.md)). The [six-project comparison and candidate milestones](#comparison-with-fushi-migaku-jidoujisho-mizune-openkoto-and-lector-2026-11-15) record the remaining gaps after M101. Candidate scope is planning, not an implementation or release claim.

There are no dates: a milestone is closed when all its exit criteria pass, not when a deadline expires. The sizes (S/M/L/XL) only give an idea of the relative effort.

Possible status of a milestone: `not started` · `in progress` · `done`. When a milestone becomes `done`, `cargo xtask trace` requires every one of its requirements to have at least one test (see TEST §8).

## Overview

```
M0 Foundations + spikes ──► M1 Player ──► M2 Subtitles ──► M4 Anki mining ══► 0.1.0 (MVP)
        │                                   ▲                   ▲
        └──► M3 Dictionaries and lookup ────┴───────────────────┘
                (pure logic: can proceed in parallel with M1/M2)

0.1.0 ◄── M4b Online subtitles + mpv presets (D-14, D-15)
      ──► M5 Library + word audio (0.2.0) ──► M6 Statistics, settings, i18n (0.3.0)
      ──► M7 Online metadata (0.4.0) ──► M8 Stabilization ══► 1.0.0
                                         ▲
      M9 Words in the subtitles (D-17) ──┤ (merged while M8's manual
      M10 Moving pictures (D-18) ────────┘  checks wait: they ship with 1.0.0)

1.0.0 ──► M11 Jellyfin, Plex (1.1.0) ──► M12 Backup, WebDAV (1.2.0)
      ──► M13 Advanced ASS, screenshots (1.3.0) ──► M14 Clipboard, texthooker (1.4.0)
      ──► M15 MDict, StarDict, DSL (1.5.0) ──► M16 Books, manga, audiobooks (2.0.0)
      ──► M17 Review in Nikomiru (2.4.0, 2.5.0, 2.7.0, 2.8.0) ──► M18 Web pages (2.6.0)
      ──► M19 Setup assistant (2.17.0)
      ──► M20 Knowing words (2.20.0, 2.21.0) ──► M21 Comprehension score (2.22.0…2.24.0)
      ──► M22 Watching by what you know (2.25.0, 2.26.0) ──► M23 Condensed audio, gaps (2.27.0)
      ──► M24 Videos from the web (2.28.0) ──► the rest of the backlog (D-51)
      (Ports, from spike S6, run alongside: D-16)
```

| Milestone | Title | Size | Release | Status |
|---|---|---|---|---|
| M0 | Foundations and spikes | M | — | done |
| M1 | Minimal player | M | — | in progress |
| M2 | Own subtitle rendering | L | — | done |
| M3 | Dictionaries and lookup | XL | — | in progress |
| M4 | Mining to Anki | L | **0.1.0** (MVP alpha) | released (manual checks open) |
| M4b | Online subtitles and mpv presets (D-14) | M | **0.1.0** with M4 (D-15) | released (manual checks open) |
| M5 | Library and word audio | L | 0.2.0 | released (manual checks open) |
| M6 | Statistics, settings, i18n, advanced mining | M | 0.3.0 | released |
| M7 | Online metadata | M | 0.4.0 | released |
| Ports | macOS, Windows and Android (D-16), from spike S6 | L | after S6 | S6: Windows builds and plays under wine, [ADR 0009](adr/0009-ports.md) accepted |
| M8 | Stabilization and packages | M | **1.0.0** | released (manual checks open) |
| M9 | Words in the subtitles (D-17) | M | **1.0.0** with M8 | released (maintainer's check open) |
| M10 | Moving pictures (D-18) | M | **1.0.0** with M8 | released (maintainer's check open) |
| M11 | Jellyfin and Plex (D-19) | L | **1.5.0** (D-26) | released (Plex to check) |
| M12 | Backup, restore and WebDAV sync (D-19) | M | **1.5.0** (D-26) | released |
| M13 | Advanced ASS and screenshots with subtitles (D-19) | L | **1.5.0** (D-26) | released (check by hand open) |
| M14 | Clipboard lookup and texthooker (D-19) | M | **1.5.0** (D-26) | released (live check open) |
| M15 | MDict, StarDict and DSL dictionaries (D-19) | L | **1.5.0** (D-26) | released (DSL and MDict to check) |
| M16 | Books, manga and audiobooks (D-12, D-19) | XL | 2.0.0 | released; real books, manga and audiobooks still to check by hand |
| M17 | Review in Nikomiru (D-34, D-35, D-37, D-38) | M | **2.4.0**, 2.5.0, 2.7.0, 2.8.0 | released |
| M18 | Web pages (D-12, D-36) | S | **2.6.0** | released |
| M19 | Setup assistant (D-48) | M | **2.17.0** | done; the real Japanese library to download whole by hand |
| M20 | Knowing words (D-51, D-52, D-58) | L | **2.20.0**, **2.21.0**, 2.29.0 | reader colours implemented; real Anki manual check open |
| M21 | Choosing what to watch (D-51, D-53…D-55, D-58…D-62) | M | **2.22.0**, **2.23.0**, **2.24.0**, 2.29.0, 2.30.0…2.33.0 | chapter words, embedded episode scores and whole-book and series-card analysis plus playback word history implemented; manual comparisons open |
| M22 | Watching by what you know (D-51, D-56) | M | **2.25.0**, **2.26.0** | released |
| M23 | Listening away from the screen (D-51) | S | 2.27.0 | implementation complete; 2.27.0 prepared |
| M24 | Videos from the web (D-51, D-57) | M | 2.28.0 | implementation complete; live YouTube smoke check passed; manual check open |

---

## M0 — Foundations and spikes

**Goal**: set up the workspace and CI, and **remove the two biggest technical risks before writing features**.

**Requirements**: ARC-010, ARC-011, NFR-MAINT-01; license policy (SPECIFICATION §3, §3.5).

**Deliverables**

1. Workspace as in SPECIFICATION §5.1: empty crates with `lib.rs`, `GPL-3.0-only` SPDX headers, `#![forbid(unsafe_code)]` where required.
2. `rust-toolchain.toml`, centralized `[workspace.dependencies]`, `Cargo.lock` under version control, `clippy.toml` (`unwrap_used`, `expect_used` as errors in libraries).
3. `deny.toml` with Class A, Class B exceptions only for the crates listed in SPECIFICATION §3.2, `bans` (no duplicate versions of heavy crates without a reason) and `sources` (crates.io only).
4. `about.toml` and generation of `THIRD_PARTY_LICENSES.html`.
5. `xtask` with the commands:
   - `ci`: fmt, clippy, deny, test;
   - `fixtures`: generates the test media and dictionaries (TEST §4);
   - `check-headers`: checks the SPDX headers;
   - `trace`: requirements ↔ tests matrix;
   - `about`.
6. CI pipeline (service to be chosen when the repository is published) that only calls `cargo xtask ci` and `cargo xtask ci --full`.
7. **Spike S1 — video composition** (SPECIFICATION §5.2): Dioxus window with GtkOverlay(mpv GLArea + transparent webview), an HTML button over the video, a fake HTML subtitle that updates on every `time-pos`. After the 4K revision of ADR 0001, **spike S1q** repeats it with Qt 6 Quick: mpv rendered on Qt Quick's render thread, QML overlay, Rust through cxx-qt (D-10).
8. **Spike S2 — dictionary storage**: import of a synthetic 300k-entry dictionary into redb and lookup with a minimal deinflector.
9. For each spike, an ADR in `docs/adr/` (`0001-video-composition.md`, `0002-dictionary-storage.md`, `0003-qt-quick-ui.md`) with measurements, decision and chosen fallback. The spike code does not go into `crates/`: it is rewritten cleanly in later milestones.

**Exit criteria**

- [x] `cargo xtask ci` green on the empty workspace (T-LIC-001, T-ARC-010, T-ARC-011, T-ARC-020); the canary T-LIC-002 (`cargo xtask check-licenses --canary`) confirms that a forbidden license makes CI fail.
- [x] S1 meets **all** of these points on REF, both with Wayland (GNOME or KDE) and with X11:
  - 1080p60 H.264 and HEVC 10-bit for 5 minutes with hwdec, 0 dropped frames and CPU ≤ 25% of one core (T-PERF-03);
  - clicks and keys reach the UI over the video (with D-10: the QML overlay);
  - resizing, fullscreen and HiDPI 2× without artifacts;
  - 50 player opens and closes without RSS growth above 10%.

  If S1 fails, the ADR picks a fallback (B/C/D of SPECIFICATION §5.2.3) and this roadmap is updated before moving to M1.

  On 2026-10-19 the maintainer moved the X11 T-PERF-03 measurement to the M1 exit criteria, because it cannot be measured reliably with nested XWayland.

  Status as of 2026-10-19: S1 (Dioxus/GTK) met the criteria at 1080p on an idle machine but failed at 4K under CPU load: 14 renders/s and 912 dropped frames in 20 s ([ADR 0001](adr/0001-video-composition.md)). The maintainer chose Qt 6 Quick (D-10), and spike S1q meets the criteria ([ADR 0003](adr/0003-qt-quick-ui.md), accepted). Automatic measurements in a virtual KWin, unless stated otherwise:
  - [x] Wayland, T-PERF-03: at 1080p and at 4K under heavy CPU load, 0–2 dropped frames with H.264 and HEVC 10-bit (VA-API without copies); process CPU 14–15%.
  - [x] The developer's real session (KDE Wayland, 4K, 120 Hz, fractional scale 2.7): no dropped frames (2026-10-19).
  - [x] 50 opens and closes without RSS growth.
  - [x] REF, integrated GPU (Radeon 610M) at 1080p: 0 dropped frames with H.264 and HEVC 10-bit.
  - [x] X11 in the virtual KWin with EGL (`QT_XCB_GL_INTEGRATION=xcb_egl`, zero-copy VA-API): 0 dropped frames. The measurement on a real Xorg session stays in M1.
  - [x] By hand, on the real session: clicks and keys on the overlay, resizing and fullscreen without artifacts, sharpness at fractional scale (confirmed by the developer, 2026-10-19). The only remark, the `Cannot load libcuda.so.1` warning, is fixed by SPECIFICATION §5.2.2 point 10.
- [x] S2: import ≤ 60 s and ≤ 1 GiB of RAM (T-PERF-05); lookup p95 ≤ 10 ms (T-PERF-04). If it fails, the ADR adopts the custom format (DIC-020). — Passed: import of 300k entries in 2.3 s with 86 MiB; lookup p95 2.4 ms warm and 4.7 ms cold. redb is adopted ([ADR 0002](adr/0002-dictionary-storage.md)).
- [x] D-1 (Class B exceptions) and D-3 (GPL-3.0-only) approved by the maintainer (2026-10-19).
- [x] D-7 (5 Class B procedural macros that emerged from the real graph) and D-8 (CC0 exception for `base16`, brought in by the Dioxus `router` feature) approved by the maintainer (2026-10-19), together with D-9 (documents and comments in English). D-10 (Qt 6 Quick, driven from Rust through cxx-qt, instead of Dioxus; [ADR 0003](adr/0003-qt-quick-ui.md)) approved by the maintainer (2026-10-19): it supersedes D-7 and D-8.

**Progress notes** (2026-10-19)

- Deliverable 6 (CI pipeline) waits for the repository to be published: for now CI runs locally with `cargo xtask ci`.
- The automatic S1 and S1q measurements run in an off-screen virtual KWin (`spikes/s1-composition/run-virtual.sh`, `spikes/s1q-qt/run-virtual.sh`): on the session in use, the window opened behind the others and, being covered, did not draw (see ADR 0001).
- D-10 replaced Dioxus with Qt 6 Quick ([ADR 0003](adr/0003-qt-quick-ui.md)). The code of the spikes stayed in `spikes/` until 1.0.0 and is in the tag `v1.0.0`.

---

## M1 — Minimal player

**Goal**: open a file and watch it with full keyboard and mouse controls.

**Requirements**: LIB-001, LIB-006 (position saving per single file), PLY-001…PLY-010, PLY-012, PLY-013, PLY-017, ARC-001…ARC-004, KEY-001…KEY-004 (M1 shortcuts of SPECIFICATION §6.3), APP-001, EXT-001, ERR-001, ERR-002, PRV-001, PRV-002, DAT-001…DAT-003.

**Deliverables**

- `nikomiru-player`: `PlayerHandle`, `PlayerEvent`, mpv options (PLY-005/006), resume with `start` (PLY-007), reuse from one file to the next (PLY-009), parser for raw mpv options with the table of blocked options (PLY-017), the video's render context (first the Qt Quick video item of [ADR 0003](adr/0003-qt-quick-ui.md); with D-13 the libmpv render API driven from the egui frame, and a command thread).
- `nikomiru-app`: the application window (Qt until D-13; now winit + glutin with EGL + egui_glow) instead of the GTK compositor of ADR 0001, single instance via socket, opening from an argument or drag & drop.
- `nikomiru-ui`: player page with control bar (progress, time, volume, speed, audio tracks, fullscreen) and toasts (QML until D-13, now egui).
- Minimal `config.toml`, with atomic writes.
- `library.redb` with only the `videos` table.
- cxx-qt enters the workspace: `deny.toml` turns `unused-license-exception` back to `warn`.

**Exit criteria**

- [x] T-PLY-001…T-PLY-010, T-PLY-012, T-PLY-013, T-KEY-001…T-KEY-004, T-APP-001 green (T-PLY-011 goes with PLY-011 in M4).
- [x] GUI harness: opens a fixture, play/pause/seek from the keyboard, closes, reopens and resumes from the saved position (T-E2E-001).
- [x] T-PRV-001 under `strace` (2026-10-26: a whole session reaches for no address but AnkiConnect's on loopback).
- [ ] Manual checklist TEST §9, "Player" section, completed on Wayland and X11.
- [ ] T-PERF-03 on a real X11 session (Xorg), with EGL (glutin prefers EGL on X11, [ADR 0006](adr/0006-toolkit-comparison.md)): 1080p60 H.264 and HEVC 10-bit for 5 minutes with hwdec, 0 dropped frames and process CPU ≤ 25% of one core (moved from M0, [ADR 0001](adr/0001-video-composition.md)). If it fails, the maintainer decides between a documented tolerance on X11 and moving X11 support after 1.0.

---

## M2 — Own subtitle rendering

**Goal**: text subtitles drawn by Nikomiru, clickable per grapheme, synchronized and navigable.

**Requirements**: SUB-001…SUB-016, EXT-002, EXT-003, M2 shortcuts.

**Deliverables**

- `nikomiru-subs`:
  - basic SRT, VTT and ASS parsers;
  - model `Cue { start_ms, end_ms, plain_text, markup }`;
  - index for binary search;
  - offset;
  - encoding detection via iconv (FFI in `nikomiru-app::linux` or in a small dedicated `unsafe` module, ARC-011).
- `nikomiru-media`: ffmpeg and ffprobe runner with timeout and cancellation (EXT-002/003); extraction of embedded tracks with a cache.
- `nikomiru-ui`:
  - grapheme overlay (QML items; with D-13 drawn by egui);
  - default style and "respect ASS";
  - blur and hide;
  - list panel with search;
  - prev/next/replay navigation;
  - Z/X and alignment to the playhead.

**Exit criteria**

- [x] T-SUB-001…T-SUB-016 green, including the Fushi conformance vectors (TEST §5) for the parsers (67 of 84 cases apply to 1.0; the others are recorded divergences).
- [x] T-FUZZ-001…T-FUZZ-003 (parsers) without panics for 10 minutes each (12 million cases each, 15–18 minutes, 2026-10-19).
- [x] T-PERF-07: cue visible within ≤ 50 ms of its start.
- [x] Manual checklist "Subtitles" with at least 3 real files: Shift_JIS SRT, fansub ASS with styles, MKV with 2 embedded tracks ([docs/qa/m2-subtitles.md](qa/m2-subtitles.md), 2026-10-19).

---

## M3 — Dictionaries and lookup

**Goal**: import Yomitan dictionaries and do lookups with the same quality as Fushi, popup included.

**Requirements**: DIC-001…DIC-003, DIC-010…DIC-016, DIC-020, DIC-021, DIC-030…DIC-035, LKP-001…LKP-050, POP-001…POP-015, NFR-SEC-01.

**Work tracks** (`nikomiru-text` and `nikomiru-dict` do not depend on the UI and can start in parallel with M1):

1. **Spike S4 — dictionary popup in QML**: Yomitan structured content (ruby, table, list, details, image, links) rendered as QML items from the tag allowlist, the CSS subset of DIC-035, and the click-to-popup time (NFR-PERF-06); ADR `0005-popup-qml.md`.
2. `nikomiru-text`: preprocessors (LKP-010…012), kana conversion, iteration marks, kanji variants (table from Fushi), sentence extraction, furigana (LKP-050), character count (STA-003, needed in M6).
3. `nikomiru-dict`:
   - safe (DIC-011), atomic (DIC-013) and cancellable Yomitan import;
   - `DictStore` on redb;
   - deinflector on the `assets/transforms` tables;
   - scanning, merging, sorting and grouping;
   - frequencies, pitch accent, kanji;
   - LRU cache.
4. `nikomiru-ui`:
   - dictionary management;
   - popup (structured content turned into a view model from an allowlist of tags, the style subset of DIC-035, images from the dictionary's media; drawn with QML until D-13, now with egui);
   - nested popups;
   - pause/resume state machine (POP-001/004/005);
   - hover with Shift.
5. **UI on egui** (D-13, [ADR 0006](adr/0006-toolkit-comparison.md)). Qt 6 Quick, QML, cxx-qt and the C++ video item give way to egui 0.37 on winit + glutin (EGL first) + egui-winit + egui_glow. mpv draws the video with the libmpv OpenGL render API into the window's framebuffer, under the interface, on the UI thread; the player's commands move to a command thread so that this thread never waits for the core. The Rust logic (session, subtitles, popup state, dictionaries page, shortcuts, i18n) and the harness protocol (TEST §2.1) stay, and with them the L6 tests; the requirements are those of M1–M3. In order:
   - the window, the video and the control bar (the behaviour of M1);
   - the subtitle overlay and the subtitle list (M2);
   - the popup, with a typed view model and images decoded on the lookup thread, and the dictionaries page (M3);
   - the harness, drag and drop on Wayland, file dialogs through the XDG portal;
   - removal of Qt, cxx-qt and the C++ code; specification, test plan and packages updated (the Flatpak runtime becomes the freedesktop one).

**Status as of 2026-10-20**

- Done: Yomitan import (safe, atomic, cancellable; T-DIC-001…003, 010…015, T-SEC-002), redb storage with term heads in the indexes and a Bloom filter per dictionary, deinflector on the `assets/transforms` tables, lookup (merging, sorting with dictionary priority, budget in groups, redirects, mixed orthography, Kansai exception, frequencies, pitch accent, kanji, LRU cache), registry in `library.redb` (order, enabled, update by revision, deletion, cleanup after a crash), the popup (spike S4, [ADR 0005](adr/0005-popup-qml.md)) with pause/resume, nesting, placement and highlighting, `--import-dictionary` on the command line.
- Conformance: 168 text vectors, 243 lookup vectors and 39 import vectors from Fushi, green except 4 import vectors marked as known failures: Unicode Path fields that are malformed or that APPNOTE says to ignore (bit 11 set, unknown version, a record overrunning its block, an empty name), which the `zip` crate applies or refuses where Fushi keeps the raw name.
- Measured: T-PERF-04 p95 1.7 ms / p99 2.2 ms, T-PERF-05 ≤ 4.4 s and 261 MiB per 300k-entry dictionary, T-PERF-06 p95 21 ms; with Jitendex and JMdict, click → popup 20–64 ms in a release build (ADR 0005).
- Also done: the dictionaries page (import with progress and cancel, update offer, order, enable, rename, popup block state, delete), hover with Shift (POP-003), Tab/Shift+Tab/Alt+wheel between entries (POP-014; Enter and Ctrl+Enter wait for audio in M5 and cards in M4), replay and go to sentence (POP-015), `[lookup]` settings, library writes off the UI thread.
- Done on 2026-10-20: selection inside glossaries opens a nested popup (POP-012), the popup resized by its border with its maximum size in `config.toml` (POP-006), the dictionaries page grouped by type with drag and drop between positions (DIC-030, DIC-031) and the user's CSS per dictionary edited on it (DIC-035), registry edits in one transaction, imports cancelled promptly and waited for at exit, T-SEC-001 on the real popup.
- Done on 2026-10-26: the 4 Unicode Path known failures: the importer reads the names from the central directory by Fushi's rules; three pass, the fourth (an overrunning field) is a declared DIC-011 divergence. T-PERF-04 (p95 9.7 ms, p99 21.6 ms) and T-PERF-05 within their thresholds on 2026-10-26, T-PERF-06 in every `ci --full`.
- Open: the manual test with real dictionaries.
- UI on egui (D-13, 2026-10-20): decided after spike S5, which measured iced and egui against Qt Quick ([ADR 0006](adr/0006-toolkit-comparison.md)). Work track 5 done on 2026-10-20: window, video and control bar; subtitle overlay and list; popups from a typed view model with images decoded on the lookup thread; dictionaries page; file dialogs through the XDG portal; drag and drop on Wayland with the app's own data device (L6 with a real drag from another client); Qt, QML, cxx-qt and the C++ code removed. Still to check on the developer's session: fractional scale, Japanese IME, Orca, T-PERF-03 at 4K under load.

**Exit criteria**

- [x] T-DIC-*, T-LKP-*, T-POP-* green, including **all** the conformance vectors ported from the fushidicts tests (TEST §5.1): no known failure left, the divergences declared (2026-10-26).
- [x] T-PERF-04, T-PERF-05, T-PERF-06 within the thresholds.
- [x] T-SEC-001 (dictionary content produces only allowlisted view-model nodes) and T-SEC-002 (malicious ZIPs) green.
- [x] UI on egui (D-13): the L6 suite green on the egui build; no Qt, cxx-qt or C++ left in the workspace (T-ARC-010, T-ARC-011).
- [ ] UI on egui, by hand: T-PERF-03 at 4K HEVC 10-bit under load, on Wayland and on X11 with EGL; on the developer's session: fractional scale, Japanese IME (fcitx5, ibus), AccessKit with Orca, 50 opens and closes ([ADR 0006](adr/0006-toolkit-comparison.md)).
- [ ] Manual test with JMdict (English), JMnedict, a frequency dictionary (e.g. JPDB) and a pitch accent dictionary (e.g. NHK) imported by the user: the 50 words in the list of TEST §9.3 give the same headword in Nikomiru and in Fushi.

---

## M4 — Mining to Anki → release 0.1.0 (MVP)

**Goal**: from the popup, a complete Lapis card in one click.

**Requirements**: ANK-001…ANK-006, ANK-010…ANK-013, ANK-020…ANK-027, ANK-030…ANK-039, ANK-050…ANK-053, APP-002, PLY-011 (simple screenshot), Ctrl+Enter shortcut.

**Deliverables**

- `nikomiru-anki`: AnkiConnect client (retry and duplicates as in the specification), field composer, vendored Lapis templates (`assets/anki/lapis/` with `PROVENANCE.md`), `nikomiru://` links.
- `nikomiru-media`: sentence audio and image (mpv screenshot → ffmpeg).
- UI: Anki settings (connection, deck, note type, mapping editor, "Create Lapis deck", connection test), button states + / ✓ / ✓↩, menu for the existing card.
- `.desktop` with `x-scheme-handler/nikomiru`.
- **Repository page for the first release**: `README.md` restyled after [storytold/cadcraft](https://github.com/storytold/cadcraft), from top to bottom:
  - centered logo with light and dark variants (`<picture>` with `prefers-color-scheme`), centered `<h1>` title, a bold one-line tagline and a short centered paragraph;
  - one centered row of shields.io badges in `style=flat-square`: written in Rust, runs on Linux (Wayland · X11), license GPL-3.0-only, status alpha (accent colour for the status badge, two colours for the rest);
  - a full-width hero screenshot (player with clickable subtitles and the dictionary popup open) with a `<sub>` caption, then one centered line of section links separated by `·`;
  - "Screenshots": a two-column `<table>` (popup with pitch accent and frequencies, card created in Anki, subtitle list, settings) with `<sub>` captions;
  - "Why Nikomiru": a bullet list with bold lead-ins;
  - "What works today": an honest `| Area | Status |` table that matches the ROADMAP;
  - "Quick start" (build from source, AnkiConnect setup), "Architecture" (crates and SPECIFICATION §5), "Roadmap" (link), "Downloads" (per-format table; PKGBUILD and Flatpak arrive with 1.0, D-5), "License and credits" (GPL-3.0-only, derived from Fushi, Yomitan, hoshidicts and Lapis, `THIRD_PARTY_LICENSES.html`).

  Constraints: the logo and icons are original GPL-3.0-only works in `assets/brand/` (SPECIFICATION §3.4). Screenshots show only project-made media and the project's test dictionaries (`mini-ja`): no anime frames (copyright), no Creative Commons media, no content from third-party dictionaries. They are taken with the GUI harness in an off-screen compositor, so they can be regenerated for every release.

**Status as of 2026-10-21**

- Decided in [ADR 0007](adr/0007-mining-to-anki.md): the split between `nikomiru-anki` and the `anki` worker, AnkiConnect's legacy API over reqwest without proxy or pooled connections, retries by phase, a fake AnkiConnect of our own for the tests, Lapis 1.7.0 from the upstream tag, escaping and a Yomitan-shaped glossary, media always uploaded as base64, "session" as the run of the app, `mined_cards` as a new table.
- Done: the AnkiConnect client and its fake (T-ANK-001…005), Lapis 1.7.0 vendored and "Create Lapis deck" (ANK-010…013), the field composer with the Yomitan-shaped glossary, its images and the scoped CSS of the subset (ANK-020…027), the sentence audio and the card image (ANK-033, ANK-034; the player's commands with a reply, also for `S`, PLY-011), the + / ✓ / ✓↩ buttons with their menu and Ctrl+Enter, the `anki` worker (checks, mining, overwrite, rollback, Open in Anki), `mined_cards`, the `[anki]` settings and their page, `nikomiru://source` links with "Locate the file" (ANK-050…053), `assets/nikomiru.desktop` and `cargo xtask install` (APP-002). Every M4 requirement has its tests.
- Measured: T-PERF-08, Ctrl+Enter → `card-created` against the fake AnkiConnect with the real ffmpeg and mpv, 276 ms (limit 3 s).
- Open: T-E2E-ANKI-001 against a real Anki (`cargo xtask test --anki-e2e`, needs Anki with AnkiConnect, not installed on the development machine), the manual "Mining" checklist with real episodes and AnkiDroid, the tag.
- Release tasks done on 2026-10-25: the workspace at 0.1.0, the CHANGELOG, the repository page restyled with the logo (`assets/brand/`, approved with D-15) and screenshots from the GUI harness (`docs/images/`), `THIRD_PARTY_LICENSES.html` from `cargo xtask ci --full`.

**Exit criteria**

- [x] T-ANK-* green on the fake AnkiConnect ([ADR 0007](adr/0007-mining-to-anki.md)).
- [ ] T-E2E-ANKI-001 (real Anki in Xvfb with AnkiConnect, run nightly or by hand) green.
- [x] T-PERF-08 ≤ 3 s (276 ms against the fake AnkiConnect).
- [ ] Manual checklist "Mining": 10 cards created from 2 real episodes, checked in Anki desktop and after syncing to AnkiDroid (audio, image, bold word in the sentence, return link that reopens the scene).
- [x] **Release 0.1.0** (2026-10-25, tag `v0.1.0`): tag, CHANGELOG, `THIRD_PARTY_LICENSES.html`, build instructions, repository page restyled as described in the deliverables, with 0.1.0 screenshots.

---

## M4b — Online subtitles and mpv presets → 0.1.0 with M4 (D-15)

Decision D-14 (2026-10-25): what the maintainer needs right after mining, brought forward from M6 and M7. D-15 (approved 2026-10-25): neither M4 nor M4b was released, so 0.1.0 ships both.

**Requirements**: MET-003, MET-004, MET-005, MET-007…MET-011, SUB-017, SUB-018, SET-007, SET-008, PLY-016, PLY-018.

**The maintainer's notes for the release (2026-10-25)**

- Choosing the subtitle services belongs to the settings, not to the search page: MET-011 on the Subtitle services tab of the settings (SET-008).
- The `mpv.conf` configuration opens with the one in use loaded: PLY-016 (d).
- A video opens with the matching local subtitles of its folder, also when their names differ from its own: SUB-006.

**Deliverables**

- Crate `nikomiru-online` ([ADR 0008](adr/0008-online-subtitles.md)): Jimaku and OpenSubtitles clients behind one trait, the file-name parser (MET-010), language detection, the OpenSubtitles hash, ZIP archives, the ranking; a fake server for the tests.
- The `online` worker; the Online subtitles page ("Search online…" in the subtitle menu); automatic subtitles (MET-007); downloaded subtitles kept in the data folder and offered like files next to the video (MET-008).
- The settings as one page with tabs (⚙, SET-008): Player, Subtitle services (the services used and their order, keys, automatic subtitles, proxy; MET-011) and Anki.
- Settings → Player: the option set in use as `mpv.conf` text and as render and audio controls (PLY-018), and mpv option presets in `mpv.conf` format: save, load with a per-line preview, switch, import and export through the file dialogs, the user's own `mpv.conf` offered (PLY-016).
- Local subtitles of another name opened with the video: same episode, `Subs/` folders (SUB-006).
- Alignment of the subtitles with the audio (SUB-018): from the subtitle menu, and by itself after downloaded subtitles load.
- The secondary subtitle (SUB-017), e.g. a translation under the Japanese one.

**Exit criteria**

- [x] T-MET-003, T-MET-004, T-MET-007…T-MET-011 green on the fake server; T-PLY-016, T-PLY-018, T-SET-008, T-SUB-006 green (every `ci --full`, 2026-10-26).
- [ ] By hand with real keys (T-MET-LIVE-001): Japanese subtitles found and loaded automatically for 5 real episodes from 3 series.
- [ ] Alignment: on 5 real pairs (downloaded subtitle + embedded track) the residual error is ≤ 150 ms.

---

## M5 — Library and word audio → 0.2.0

**Requirements**: LIB-002…LIB-005, LIB-007…LIB-012, AUD-001…AUD-008, spike **S3** (decision D-2).

**Deliverables**

- `nikomiru-library`: folder import, file name parser (port of `video_filename_parser.dart` with its vectors), series and episodes, tombstones, per-series preferences, automatic advance.
- Home: "Continue watching", series grid, series detail, generated covers.
- Word audio: URL templates, Yomitan JSON response or direct audio, second audio-only libmpv instance, LRU cache.
- **Spike S3**: read-only access to a real `android.db` with `turso` (MIT). Criteria: query (expression, reading) p95 ≤ 20 ms; no license outside Class A/B in the graph. ADR `0004-local-audio-db.md` confirms D-2, or reopens it if the criteria are not met. Done: reopened, own reader proposed.

**Status as of 2026-10-25**

- Done: the library (LIB-002…LIB-012): schema 2 with series and folders, the import by series or by folder with Fushi's grouping vectors, scans that keep progress, choices and the user's edits, the covers, the Library page ("← Library" in the bar, Esc over the video, and at start without a file), the next episode with its countdown, the start rule, the watched state, the series' choices. The file-name parser moved to `nikomiru-text`.
- Done too: word audio from URL templates (AUD-001, AUD-002, AUD-004…AUD-008): sources in the settings (a Word audio tab), ♪ and its menu in the popup, playing by itself, a second audio-only mpv core, an LRU cache.
- Spike S3 done ([ADR 0004](adr/0004-local-audio-db.md), proposed): on a synthetic `android.db` of 300 000 entries `turso` is fast enough but its graph is outside the license policy; Nikomiru reads the SQLite file format itself, and AUD-003 works through it (a source of the Word audio tab can be an `android.db`, with its sub-sources in order).
- Open: the maintainer's decision on ADR 0004 (D-2 (d)); the import of a real library of ≥ 200 episodes by hand.

**Exit criteria**

- [x] T-LIB-*, T-AUD-* green.
- [ ] Import of a real library of ≥ 200 episodes in ≤ 30 s (without online metadata), with the correct groupings checked by hand.
- [x] **Release 0.2.0** (2026-10-25, tag `v0.2.0`, at the maintainer's request; the manual check above and the decision on ADR 0004 follow it).

---

## M6 — Statistics, full settings, i18n, advanced mining → 0.3.0

**Requirements**: STA-001…STA-005, SET-001…SET-006, ANK-040, ANK-041, NFR-A11Y-01.

The proxy setting and the mpv presets with their settings page moved to M4b (D-14).

**Status as of 2026-10-25**

- Done: statistics (STA-001…STA-005), ported from Fushi with its vectors: the watch tracker with interval coverage, per-cue credits, the session clock by local hour, the Statistics tab of the Library page with its chart, calendar, totals by series, sessions and CSV export.
- Done: the full settings (SET-001…SET-006): eleven tabs down the side of one page; `config.toml` keeps its comments and takes a wrong value as its default with a notice; reset per tab; light, dark and system theme (the desktop's portal) with an accent, the tokens checked for contrast; the language and the interface scale changed at once; the shortcut editor with conflict checks (KEY-001…KEY-004).
- Done: the `it`/`en` review, with `cargo xtask check-i18n` in the CI (T-I18N-001, T-I18N-002): every key used, every key asked for present, no untranslated text in the views.
- Done: the advanced mining dialog (ANK-040, ANK-041): Shift+click or Ctrl+Shift+Enter, lines added to the sentence, the clip with a preview, the picture and the audio chosen.
- Done: the keyboard-only tour (NFR-A11Y-01): pages take the keys no global shortcut takes, Enter and ← → look words up, Ctrl+, opens the settings, the library's first card has the keyboard with a drawn focus; T-E2E-A11Y-001 goes from the library to a card and back with keys only, and T-A11Y-001 reads the controls through AT-SPI.
- Released as 0.3.0 on 2026-10-25, after the maintainer's checks.

**Deliverables**

- Watch tracker (interval coverage, per-cue credits), session clock, statistics page, CSV export.
- Full settings page, shortcut editor with conflict checks, light/dark/system themes, interface scale.
- Fluent with complete `it` and `en`.
- Advanced mining dialog; multiple sentences.

**Exit criteria**

- [x] T-STA-*, T-SET-*, T-I18N-*, T-A11Y-* green.
- [x] Full tour of the app with the keyboard only (T-E2E-A11Y-001).
- [x] **Release 0.3.0** (2026-10-25, tag `v0.3.0`, after the maintainer's checks).

---

## M7 — Online metadata → 0.4.0

**Requirements**: MET-001, MET-002.

The online subtitles, their alignment with the audio and the secondary subtitle moved to M4b (D-14).

**Deliverables**

- `nikomiru-online`: AniList client (GraphQL), Jikan with rate limiting, behind a trait and with tests against a fake server; Jimaku searched by `anilist_id` first.
- UI: series identification (automatic if unique, otherwise chosen by the user).

**Status as of 2026-10-26**

- Done: AniList and Jikan clients (`nikomiru-online::metadata`) behind one trait, with their fake routes; the identification rule (exact and unique, otherwise the user's choice); the `series_info` table; "Identify online" on a series' page, the results to choose from, "Forget", the cover downloaded; the source chosen in Settings → Subtitle services; Jimaku asked by `anilist_id` first.
- T-MET-LIVE on 2026-10-26: AniList identified Sousou no Frieren (154587); Jikan's API (`api.jikan.moe`) did not answer at all, while its site did: an outage of the service, to run again.

**Exit criteria**

- [x] T-MET-* green on fake servers; [ ] T-MET-LIVE-* (real network) green: AniList yes, Jikan to run again once its API answers.
- [x] **Release 0.4.0** (2026-10-26, tag `v0.4.0`, at the maintainer's request; Jikan's live check to run again once its API answers).

---

## Ports — macOS, Windows, Android (D-16)

The maintainer asked for these builds on 2026-10-25. Linux stays the reference.

**Spike S6 — what each port takes** (first, before any port is promised for a release)

- Windows: a cross build from Linux (`x86_64-pc-windows-gnu`) that opens a window with egui and plays a video through libmpv; the list of Linux-only layers to put behind traits (portals, iconv, `localtime_r`, the single-instance socket, XDG folders, the fonts) and their Windows counterparts; how libmpv and ffmpeg ship, with their source obligations.
- Android: egui and mpv's render API on GLES through winit's Android backend, with mpv-android's libmpv; AnkiDroid's API for cards; touch for lookups; the size of the work.
- macOS: what a Mac or a macOS build machine must do (the Apple SDK cannot be used elsewhere), CGL or Metal.
- Output: ADR 0009 with the order of the ports and what each costs.

**Status as of 2026-11-03**

- Windows: `nikomiru.exe` builds from Linux against libmpv for Windows, and under wine opens its window and plays a video. Done on 2026-11-04: the Windows layers (dialogs and links, screen kept on, theme, keyring, single instance, encodings, local time, folders), and every crate's unit tests pass for Windows under wine. Left: a package, and the checks on a real Windows ([ADR 0009](adr/0009-ports.md)).
- Android and macOS: not tried; ADR 0009 sets their order.

**Exit criteria**

- [x] ADR 0009 accepted by the maintainer (2026-11-03).
- [ ] Each port it keeps: built, started, a video played with clickable subtitles and a card made, on the real platform.

---

## M8 — Stabilization and packages → 1.0.0

**Requirements**: LIB-013; all NFRs not assigned to other milestones (NFR-PERF-01…NFR-PERF-09, NFR-REL-*, NFR-SEC-02, NFR-PORT-01, NFR-MAINT-02), D-5.

**Deliverables**

- Packages: PKGBUILD (AUR) and Flatpak (manifest with libmpv and ffmpeg, freedesktop runtime), as decided in D-5 (runtime updated by D-10 and D-13).
- User guide in `docs/guide/` (Italian and English): installation, first start, dictionary import, Anki setup with AnkiConnect (code 2055492159).
- Security review (TEST §6.7) and accessibility review.
- Optimization until all T-PERF pass on REF.
- Cleanup of the P1/P2 bug backlog.

**Status as of 2026-10-26**

- Done: the PKGBUILD in `packaging/aur` (built and checked with `makepkg` and `namcap`: the program, the desktop entry with its icon, `THIRD_PARTY_LICENSES.html` where Settings → About finds it, the logic's tests in `check()`); the user guide in `docs/guide/` (English and Italian); the desktop entry's icon.
- Done: the security review (`docs/security-review-1.0.md`): every entry point of external data and every `unsafe` block; two findings fixed (covers decoded within limits, subtitle files bounded to 64 MiB); `cargo deny check advisories` clean.
- Done: T-PERF-01 (start → library, median 0.45 s), T-PERF-02 (open → first frame of the 1080p60 files: 0.19 s and 0.06 s), T-PERF-09 (152 MiB at rest) in the L6 suite; T-SEC-003: the app's HOME stays empty through the whole L6 suite.
- Done: NFR-MAINT-02 (`cargo xtask coverage`: 92–97% of the lines of the logic crates), NFR-PORT-01 (the smoke test on X11 through Xwayland; the offline build in `ci --full`).
- Done: the Flatpak (`packaging/flatpak`): freedesktop 26.08, whose FFmpeg has the programs and encoders of the cards; libass, libplacebo and libmpv built in it; the crates as offline sources (`cargo xtask flatpak-sources`); `cargo xtask flatpak` builds a bundle. Built, its libraries resolved, its manifest and AppStream file passing `flatpak-builder-lint`.
- Done: the accessibility review (`docs/accessibility-review-1.0.md`), with T-A11Y-002: every page's controls named for a screen reader.
- Done: the first steps on the library page (LIB-013), which the release checklist expects of a first start; T-REL-003, a two-hour session, as a test to run before a release.
- Done: the Flatpak installs `THIRD_PARTY_LICENSES.html` too, generated with its crate sources; T-PRV-001 under `strace`; T-PERF-03 as one command for REF, `cargo xtask perf-playback` (checked for its mechanics in an off-screen KWin).
- Open: publishing on the AUR and on Flathub (the maintainer's accounts), the Flatpak run on a desktop, T-PERF-03 by hand on REF, the bug backlog (no issue open on 2026-10-26), the manual checklist of TEST §9.

**Exit criteria**

- [ ] All automatic tests green; no open P1 bugs.
- [ ] Manual release checklist TEST §9 complete on: GNOME Wayland, KDE Wayland, X11 (Xfce or i3), Intel, AMD and NVIDIA GPUs (proprietary driver).
- [x] `THIRD_PARTY_LICENSES.html` included in the packages and visible in "About" (2026-10-26: the PKGBUILD and the Flatpak install it where About finds it; `ci` checks the Flatpak's copy).
- [x] **Release 1.0.0** (2026-10-30, tag `v1.0.0`, at the maintainer's request; the manual checklist of TEST §9, in `docs/qa/1.0.0.md`, and the publishing on the AUR and Flathub follow it).

---

## M9 — Words in the subtitles → 1.0.0 with M8

Asked by the maintainer while 1.0.0 waits for its manual checks (D-17).

**Requirements**: LKP-051, LKP-060, LKP-061, NFR-PERF-10.

**Deliverables**

- `nikomiru-dict::segment`: the words of a text by greedy longest match, on a thread of its own in the app; the cues shown and the next three split ahead.
- The overlay: readings over the kanji of each word (off by default), the words already made into cards underlined (on by default), both in Settings → Subtitles.
- ← → move the keyboard lookup word by word.

**Status as of 2026-10-26**

- Done: the segmentation (T-LKP-060; 3 ms per line, p95 8 ms, on the dictionaries of T-PERF-04), the furigana of inflected words (T-LKP-051), the mined words (T-LKP-061), the settings, the keyboard by word, T-E2E-WORDS-001.

**Exit criteria**

- [x] T-LKP-051, T-LKP-060, T-LKP-061, T-PERF-10, T-E2E-WORDS-001 green.
- [ ] The furigana checked by the maintainer on real subtitles and a real dictionary (JMdict).
- [x] Released with 1.0.0 (2026-10-30).

---

## M10 — Moving pictures → 1.0.0 with M8

Proposed after M9, when the maintainer asked to go on (D-18).

**Requirements**: ANK-042, PLY-014.

**Deliverables**

- Cards whose picture is the sentence, moving: animated WebP or AVIF made by ffmpeg from the clip (ANK-042).
- Thumbnails over the progress bar (PLY-014).

**Status as of 2026-10-26**

- Done: the animated picture (T-ANK-042, T-E2E-ANK-042), its formats and levels in Settings → Anki.
- Done: the thumbnails of the progress bar (T-PLY-014, T-E2E-PLY-014): about 0.15 s a frame for 1080p HEVC 10-bit.

**Exit criteria**

- [x] T-ANK-042, T-E2E-ANK-042, T-PLY-014 and T-E2E-PLY-014 green.
- [ ] An animated card checked by the maintainer in Anki desktop and AnkiDroid.
- [x] Released with 1.0.0 (2026-10-30).

---

## After 1.0

The order is the maintainer's (D-19, 2026-10-30): M11 to M16, then the rest of the backlog. Every milestone starts with its requirements written into SPECIFICATION.md (with their tests in TEST.md) and accepted by the maintainer; until then, its deliverables below are a scope, not a design. Fixes found by the manual checks of 1.0.0 go out as 1.0.x patches meanwhile.

## M11 — Jellyfin and Plex → 1.1.0

**Goal**: watch the series of a Jellyfin or Plex server with the same subtitles, lookups and cards as a local file.

**Requirements**: SRV-001…SRV-013 (D-20).

**Deliverables**

- `nikomiru-online`: the Jellyfin and Plex clients and the loopback relay.
- `nikomiru-library`: the table `server_items`, server videos in "Continue watching".
- `nikomiru-ui`: Settings → Media servers, a tab for each server.
- `nikomiru-app`: playback, subtitles, progress and scene links for server videos.

**Status as of 2026-10-31**

- Done on simulated servers: the Jellyfin and Plex clients, the relay, the settings tab, a tab for each server, playback, subtitles, progress, scene links (T-SRV-001…T-SRV-013 except what is listed below).
- Checked on 2026-11-01 against a real Jellyfin 12.4 in a container (T-SRV-LIVE-001, -002): the API, and the app playing through the relay. It found one bug: Jellyfin names SubRip `subrip`, which made a file no one read as a subtitle.
- Open: a real Plex, which needs the maintainer's account.

**Notes**: the HTTP client in use (`reqwest`, blocking); no new dependency. Test servers simulated as for AniList and Jimaku; the live checks need a real Jellyfin and the maintainer's Plex, since the development machine has no container runtime.

**Exit criteria**

- [x] SRV-001…SRV-013 accepted (D-20); T-SRV-001…T-SRV-013 green on simulated servers.
- [ ] An episode from a real Jellyfin and from a real Plex: played, looked up, made into a card whose link reopens it.
- [x] **Released with 1.5.0** (2026-11-01, tag `v1.5.0`, D-26).

---

## M12 — Backup, restore and WebDAV sync → 1.2.0

**Goal**: keep the library, the statistics and the settings safe, and the same on two computers.

**Requirements**: BAK-001…BAK-010 (D-21).

**Deliverables**

- `nikomiru-library`: the consistent copy, the export and merge of records, the tombstones.
- `nikomiru-online`: the WebDAV client.
- `nikomiru-app`: the backup, the restore and the `sync` worker.
- `nikomiru-ui`: Settings → Backup.

**Status as of 2026-10-31**

- Done against a simulated WebDAV server: the backup and its restore at the next start, the device files, the merge, the tombstones, Settings → Backup, the sync at start and close (T-BAK-001…T-BAK-010).
- Checked on 2026-11-01 against a real Nextcloud 35 in a container (T-BAK-LIVE-001, -002): the folder, and the app syncing with another device's file. Two real computers are still to try.

**Notes**: WebDAV is HTTP over the client in use, and the archives use `zip`: no new dependency expected. The live check needs a real Nextcloud (a container, once Podman has its network). Cloud sync, iroh P2P and the like stay out (SPECIFICATION §1.3).

**Exit criteria**

- [x] BAK-001…BAK-010 accepted (D-21); T-BAK-001…T-BAK-010 green, against a simulated WebDAV server.
- [x] A device synced through a real Nextcloud (T-BAK-LIVE-002), with a second device's file put there by the test.
- [x] **Released with 1.5.0** (2026-11-01, tag `v1.5.0`, D-26).

---

## M13 — Advanced ASS and screenshots with subtitles → 1.3.0

**Goal**: typeset fansubs drawn as their authors meant, and screenshots with what is on screen.

**Requirements**: SUB-019, PLY-015 (D-22).

**Status as of 2026-10-31**

- Done: the tags of SUB-019 read into effects, computed for each frame and drawn glyph by glyph with their click areas (T-SUB-019); `Shift+S` (T-PLY-015).
- Open: real typeset fansubs compared by hand with mpv's libass. Golden images were replaced by the geometry tests, since the off-screen renderer's text differs between machines.

**Exit criteria**

- [x] SUB-019 and PLY-015 specified; T-SUB-019 and T-PLY-015 green.
- [ ] Real typeset fansubs checked by hand against mpv's libass.
- [x] **Released with 1.5.0** (2026-11-01, tag `v1.5.0`, D-26).

---

## M14 — Clipboard lookup and texthooker → 1.4.0

**Goal**: the dictionary and the cards for visual novels and games, through Textractor or LunaTranslator.

**Requirements**: HOK-001…HOK-005 (D-23).

**Status as of 2026-10-31**

- Done with a simulated hooker: the WebSocket client, the page, lookups, cards of text only, Ctrl+V and the clipboard through `wl-paste` or `xclip` (T-HOK-001…T-HOK-005).
- Open: a real visual novel through Textractor or LunaTranslator. No highlight of the word on the line yet, as a subtitle has.

**Notes**: `tungstenite` (MIT/Apache) for the WebSocket: blocking, like the rest of the workers.

**Exit criteria**

- [x] HOK-001…HOK-005 accepted (D-23); T-HOK-001…T-HOK-005 green with a simulated hooker.
- [ ] A real visual novel through Textractor or LunaTranslator.
- [x] **Released with 1.5.0** (2026-11-01, tag `v1.5.0`, D-26).

---

## M15 — MDict, StarDict and DSL dictionaries → 1.5.0

**Goal**: the dictionaries that are not in Yomitan's format (DIC-004).

**Requirements**: DIC-004 (D-24).

**Status as of 2026-10-31**

- Done on files made by the tests: the three formats, read into the same store, from a file to a lookup (T-DIC-004).
- Checked on 2026-11-01: FreeDict's Japanese-English StarDict (173 747 entries) imported and looked up (T-DIC-LIVE-001).
- Open: a real DSL and a real MDict. The MDict reader and the MDict files of its tests come from the same reading of the format, so only a real `.mdx` can prove it. `.mdd` media are not read, and definitions are plain text.

**Exit criteria**

- [x] DIC-004 specified (D-24); T-DIC-004 green on project-made files of each format.
- [ ] Real dictionaries of each format imported by the maintainer.
- [x] **Release 1.5.0** (2026-11-01, tag `v1.5.0`, at the maintainer's request; what is left to check is in the status of each milestone).

---

## M16 — Books, manga and audiobooks → 2.0.0

**Goal**: the direction of D-12: reading with the same dictionary and cards.

**Requirements**: BOK-001…BOK-010 for books (D-25, D-27); ABK-001…ABK-005, SUB-020 for audiobooks (D-29, D-39); MNG-001…MNG-006 for manga (D-30).

**Status as of 2026-10-31**

- Books done with a small EPUB made by the tests: reading, furigana, lookups, cards of text only, the place kept, a session in the statistics (T-BOK-001…T-BOK-008).
- Checked on 2026-11-01: a real EPUB of Project Gutenberg (T-BOK-LIVE-001); it has no furigana.
- Done on 2026-11-01, for 1.6.0: vertical writing, pictures, the word marked, book progress in the WebDAV sync (T-BOK-009, T-BOK-010).
- Open for books: a real EPUB with furigana; the ttu sync, whose format needs checking against the real reader.
- Audiobooks done on 2026-11-01, for 1.7.0: sound with timed text beside it, read along in the subtitle list, cards with the sound of the line (T-ABK-001…T-ABK-004). Open: a real audiobook; linking the text to an EPUB.
- Manga done on 2026-11-01, for 2.0.0: CBZ, one page at a time, a selection read on this computer by a model fetched on request, lookups and cards with the part of the page (T-MNG-001…T-MNG-006). The real model reads computer-set text (T-MNG-LIVE-001). Open: real manga pages.
- Done on 2026-11-01, for 2.1.0: folders of pictures, two pages side by side (T-MNG-001, T-MNG-002), and from the backlog the video of the sentence with sound (ANK-043).
- Done on 2026-11-02, for 2.2.0: from the backlog the Japanese interface (T-I18N-003, D-32), not yet read by a native speaker.
- Done on 2026-11-02, for 2.3.0: from the backlog the keys in the keyring, on request (T-MET-005, D-33), not yet tried on KWallet.
- Done on 2026-11-02, for 2.9.0: an audiobook read along in its EPUB (T-ABK-005, D-39), tried on a book and timed text made by the tests.

**Notes**: they reuse the text, dictionary and Anki crates, which know nothing about video.

**Exit criteria**

- [x] Requirements of each part accepted (D-25, D-27, D-29, D-30).
- [ ] Real books, manga and audiobooks checked by hand.
- [x] **Release 2.0.0** (2026-11-01).

---

## M17 — Review in Nikomiru → 2.4.0

**Goal**: cards that stay in Nikomiru and come back on a schedule, for a learner without Anki (D-34).

**Requirements**: REV-001…REV-009.

**Status as of 2026-11-02**

- Done: cards made in the review instead of Anki, FSRS-5 written here, the Review tab, undo and delete (T-REV-001…T-REV-005, T-E2E-REV-001).
- Done on 2026-11-02, for 2.5.0: the review's cards and their media in the WebDAV sync (T-REV-006, D-35). Not yet tried on a real Nextcloud.
- Done on 2026-11-02, for 2.7.0: the answers noted, and the review's statistics (T-REV-007, T-REV-008, D-37).
- Done on 2026-11-02, for 2.8.0: the list of the cards, searched, with Start over (T-REV-009, D-38).

**Exit criteria**

- [x] T-REV-001…T-REV-009 and T-E2E-REV-001 green.
- [x] **Release 2.5.0** (2026-11-02): the review in the sync.
- [x] **Release 2.7.0** (2026-11-02): its statistics.
- [x] **Release 2.8.0** (2026-11-02): its cards listed.
- [x] **Release 2.4.0** (2026-11-02).

---

## M18 — Web pages → 2.6.0

**Goal**: the "online resources" of D-12, as D-36 reads them: a web page read like a book.

**Requirements**: WEB-001…WEB-003.

**Status as of 2026-11-02**

- Done: a page fetched on request, decoded and saved, read as a book of one chapter; HTML files of this computer; the pages in backups (T-WEB-001…T-WEB-003, T-E2E-WEB-001).
- Open: real pages (NHK News Web Easy, a web novel, Aozora Bunko), tried only as pages made by the tests.

**Exit criteria**

- [x] T-WEB-001…T-WEB-003 and T-E2E-WEB-001 green.
- [ ] Real pages checked by hand.
- [x] **Release 2.6.0** (2026-11-02).

---

## M19 — Setup assistant → 2.17.0

**Goal**: dictionaries, word audio and cards working from the first start, as Fushi's wizard and recommended pack give them (D-48).

**Requirements**: INS-001…INS-006.

**Status as of 2026-11-08**

- Done: the assistant, the catalogue, the pack read by range with its labels, a library downloaded, resumed and checked, the cards as Fushi asks (T-INS-001…T-INS-006 against local hosts); Fushi's real pack read by range (L7).
- Open: the real Japanese library downloaded whole by hand (6.3 GB); a pack of Nikomiru's own (D-48).

**Exit criteria**

- [x] T-INS-001…T-INS-006 green.
- [ ] The real pack read and the Japanese library downloaded once by hand.
- [ ] **Release 2.17.0**.

---

## Historical gap analysis against Migaku and similar tools (2026-11-09)

Asked by the maintainer: what Migaku and similar programs have that Nikomiru lacks. The programs compared are Migaku (its browser extension and apps), asbplayer, Language Reactor and SubMiner/Saitenka, as of 2026-11-09, from their store pages, their documentation and their sites. Nikomiru already has, among others:

- the clickable subtitles and the popup;
- the cards with audio and picture, and the review with FSRS;
- the dual subtitles, the pause at the end of each line and the alignment with the audio;
- books, manga and web pages.

At that date, the main gap was learner vocabulary knowledge: statuses, Anki-derived known words, comprehension scores and playback guided by unknown words. **Those gaps have since been implemented in M20–M24 and extended through M101.** The table below is a historical snapshot, not the current missing-feature list. Current gaps and proposals are in the [2026-11-15 comparison](#comparison-with-fushi-migaku-jidoujisho-mizune-openkoto-and-lector-2026-11-15). AI and speech features still follow SPECIFICATION §1.3.

| Feature | Who has it | Nikomiru on 2026-11-09 | Where |
|---|---|---|---|
| Word statuses (unknown, learning, known, ignored) | Migaku, asbplayer, Language Reactor (saved words) | no: only cards made | M20 |
| Known words from Anki decks, by card interval | Migaku, asbplayer, SubMiner | no | M20 |
| Words coloured by status in the subtitles; i+1 lines | Migaku, asbplayer, SubMiner, Saitenka | underline of mined words only | M20 |
| Word lists imported and exported | Migaku, asbplayer | no | M20 |
| Furigana only over words not known | Migaku | all or none (LKP-051) | M20 |
| Comprehension score of an episode, a series, a book | Migaku | no | M21 |
| Word browser of the current media; known words over time | asbplayer, Migaku | no | M21 |
| Subtitles shown only on lines with a new word; pause only there | Migaku | blur/hidden for every line, pause at every line | M22 |
| Subtitle list filtered to lines with new words | Migaku | text search only | M22 |
| Pitch accent as colours on the words of a subtitle | Migaku | in the popup only (LKP-042) | M22 |
| Condensed audio of an episode for listening away from the screen | subs2srs, Immersion Kit tools | no | M23 |
| Gaps without dialogue sped through | mpv's sub-skip, Language Reactor | no | M23 |
| Videos from the web (YouTube) with their subtitles | Migaku, asbplayer, Language Reactor (in the browser) | local files and media servers only | M24 |
| Machine translation of a line | Migaku, Language Reactor | no | decision |
| AI explanation of a line | Migaku | no | decision |
| Text to speech for words without a recording | Migaku | no | decision |
| Subtitles made from the speech of a video without any | Migaku (AI subtitles), community Whisper tools | no | decision |
| Netflix and other DRM streaming in the browser | Migaku, asbplayer, Language Reactor | no | excluded (DRM; Nikomiru is not a browser extension) |

Sources: [Migaku in the Chrome Web Store](https://chromewebstore.google.com/detail/lkhiljgmbeecmljiogckofcalncmfnfo), [asbplayer's annotation guide](https://docs.asbplayer.dev/docs/guides/annotation), [Language Reactor](https://languagereactor.com), [SubMiner's subtitle annotations](https://subminer.pages.dev/subtitle-annotations).

---

## M20 — Knowing words → 2.20.0, 2.21.0, 2.29.0

**Goal**: Nikomiru knows the words the learner knows, and shows it where words are read, as Migaku and asbplayer do.

**Deliverables**

- Word statuses: unknown, learning, known, ignored, by (expression, reading), in `library.redb`.
  - Set from the popup (buttons and keys) and from the subtitle list.
  - A word made into a card (ANK-039) or into a review card (REV-002) is learning until it is marked otherwise.
  - Kept in the backup and the WebDAV sync (BAK-005), merged by the newest change.
- Known words from Anki: the decks and the field chosen in Settings → Anki.
  - A card whose interval is at least 21 days makes its word known; any other card makes it learning; suspended ones are left out.
  - Read through AnkiConnect (`findCards`, `cardsInfo`) at start and on request; a word marked by hand wins.
- Words coloured by status in the subtitles, the subtitle list, books and web pages. This generalises LKP-061.
  - The colours are chosen in the settings, and the colouring can be turned off.
  - A line with exactly one word not known (i+1) is marked.
  - It uses the segmentation of LKP-060.
- Word lists imported and exported: one word per line, or CSV with its status, to move from Migaku, asbplayer or a deck.
- Furigana over words not known only, a third mode of LKP-051.

**Notes**: own code and storage, no new dependency. The ignored status keeps names and noise out of the scores.

**Status as of 2026-11-12**

- Done for 2.20.0 (KNW-001…KNW-004, D-52): the statuses set from the popup, kept and synced; the words coloured in the subtitles and their list; i+1 lines; readings over unknown words only.
- Done for 2.21.0 (KNW-005, KNW-006): known words from the cards of Anki's decks, read at start and on request; word lists imported and exported.
- Done for 2.29.0 (KNW-002, D-58): status underlines in horizontal and vertical EPUB and web-page text, with the same setting and statuses as the subtitles. Native ruby and lookup are preserved.
- Open: a real Anki collection read by hand.

**Exit criteria**

- [ ] Requirements in SPECIFICATION.md, with tests for each (statuses, Anki rules against the fake AnkiConnect, colouring in L6, lists).
- [x] **Release 2.20.0** (the first part).
- [x] **Release 2.21.0**.
- [x] **2.29.0 source release prepared** (reader colours; not published).

---

## M21 — Choosing what to watch → 2.22.0…2.24.0, 2.29.0…2.33.0

**Requirements**: KNW-008, KNW-014…KNW-018.

**Goal**: before playing, how much of an episode, a series or a book the learner will understand.

**Deliverables**

- The comprehension score: the share of word tokens known and the share of lines with no unknown word.
  - Shown on the library's cards, in the episode list and on the books page.
  - Computed in the background from the subtitles that would load (SUB-008) and cached by their key; recomputed when the statuses change.
- A word browser of the current episode or book: its words by how often they occur, with their status, frequency and whether a card exists; several marked at once.
- Word statistics in the Statistics tab: known words over time, and new words met per episode.

**Status as of 2026-11-13**

- Done for 2.22.0 (KNW-007, D-53): the score of the main subtitle being watched, in the subtitle list's header, counted from all its lines in the background and again when a status changes.
- Done for 2.23.0 (KNW-008, D-54): the scores of a series' episodes before they play, in the episode list, from the subtitle file each would load by itself.
- Done for 2.24.0 (KNW-009, KNW-010, D-55): the words of the subtitle being watched in a tab of the subtitle list, several marked at once; the words in the Statistics tab, known by day.
- Done for 2.29.0 (KNW-014, KNW-015, D-58): the current text chapter's score and Words view, including web pages, with search, frequency and bulk status changes. Bounded analysis runs after subtitle and visible text work; completed counts survive segmentation-cache eviction.
- Done for 2.30.0 (KNW-008, D-59): episode scores include local embedded text subtitles, with saved-track identity and language priorities matching playback. Probing/extraction and queued work are cancelled at shutdown; count epochs reject stale replies after series, language, tool or dictionary changes.
- Done for 2.31.0 (2026-11-13, KNW-016, D-60): explicit whole-book analysis from the Books list, bounded local EPUB/HTML text on a dedicated worker, retained counts rescored with shared statuses, and no reading-progress writes.
- Done for 2.32.0 (2026-11-13, KNW-017, D-61): explicit series-card analysis, weighted token/line totals, source coverage, one queued episode at a time and status rescoring.
- Done for 2.33.0 (2026-11-13, KNW-018, D-62): historical distinct unknown words encountered in active main text during playback, shown by episode in Statistics, kept across status edits/restarts/backups and merged by earliest encounter in sync.
- Open: manual comparisons on a real book and series; a real two-device sync of encounter history.

**Exit criteria**

- [ ] Requirements and tests; the score checked by hand on a real episode against a count made by hand.
- [x] **Release 2.22.0** (the first part).
- [x] **Release 2.23.0** (the second part).
- [x] **Release 2.24.0**.
- [x] **2.29.0 source release prepared** (current chapter; not published).
- [x] **2.30.0 source release prepared** (embedded episode scores; not published).
- [x] **2.31.0 source release prepared** (whole-book analysis; not published).
- [x] **2.32.0 source release prepared** (series-card analysis; not published).
- [x] **2.33.0 source release prepared** (new words encountered during playback; not published).

---

## M22 — Watching by what you know → 2.25.0, 2.26.0

**Goal**: the subtitles help only where help is needed.

**Deliverables**

- A mode of the main subtitle (SUB-014): shown only on lines with a word not known, hidden or blurred on the others.
- The pause at the end of a line (SUB-026) only after lines with a word not known.
- The subtitle list (SUB-015) filtered to the lines with a word not known, or to i+1 lines.
- Pitch accent as colours on the words of the subtitles, from the pitch dictionaries installed (LKP-042), off by default.
  - The colours follow the usual convention: heiban blue, atamadaka red, nakadaka orange, odaka green.

**Status as of 2026-11-10**

- Done for 2.25.0 (KNW-011…KNW-013, D-56): the look of the lines with no new word, the pause only after lines with a new word, the list's filters.
- Done for 2.26.0 (LKP-062): the pitch accent as a coloured line over each word of the subtitles.

**Exit criteria**

- [x] Requirements and tests (L6 for the modes).
- [x] **Release 2.25.0** (the first part).
- [x] **Release 2.26.0**.

---

## M23 — Listening away from the screen → 2.27.0

**Goal**: an episode's speech for passive listening, and less time spent where nobody speaks.

**Requirements**: PLY-022, AUD-010.

**Deliverables**

- Condensed audio: the lines of an episode only, written to an Opus or MP3 file by ffmpeg.
  - Each line keeps the padding of ANK-032; lines closer than a second are merged.
  - One chapter per line, so a player can step through it.
  - From the episode's menu and for a whole series.
- Gaps without dialogue longer than a few seconds sped through, or jumped, as mpv's sub-skip does (`[player] gap_speed`, off by default). The sound and the subtitles come back a moment before the next line.

**Progress** (2026-11-12): PLY-022 implements gap speed at 2–4× in Settings → General → Playback. Gaps between main-subtitle lines at least 3 s long accelerate, leaving the dialogue edges at the user's speed; offsets and overlaps count. Pause, replay and popups restore that speed, hold-to-speed takes priority, and only the user's choice is saved per episode. AUD-010 adds current-episode, library-episode and whole-series exports to Opus/MP3, including embedded text tracks, accurate chapters, cancellation, per-episode errors and output name reservation. L4 checks both formats, the chosen audio track, chapters, no overwrite and cleanup; L6 checks that changing files does not change the captured export. The 2.27.0 source release is prepared; publishing was not requested.

**Notes**: ffmpeg only, no new dependency.

**Exit criteria**

- [x] Requirements and tests (L4 for the audio, L6 for export and gaps); `cargo xtask ci` green on 2026-11-12.
- [x] **2.27.0 source release prepared** (not published).

---

## M24 — Videos from the web → 2.28.0

**Goal**: a YouTube video or another site's video watched as a file is, with clickable subtitles.

**Requirements**: PLY-023.

Reuses the scene links already assigned to M4 (ANK-050).

**Deliverables**

- A URL opened from the Open web video dialog, by drag and drop or on the command line, resolved by yt-dlp and played through the shared local relay (D-57).
- Its Japanese subtitles, uploaded or automatic, fetched by yt-dlp as text tracks, so they are clicked and mined as local ones are.
- Cards from it: the clip's audio and picture taken from the stream by ffmpeg.
- The source link of the card (ANK-050) reopens the URL at its time.

**Notes**: yt-dlp (Unlicense) is the user's own executable, found as ffmpeg is (EXT-001), never shipped. The sites' terms of use are the user's to respect. Nothing goes to the network until a URL is opened (PRV-001).

**Progress** (2026-11-12): PLY-023 implements uploaded/automatic subtitles, separate audio/video HTTP streams, source links and resume through the original page, without a schema change. Local-server/fake-extractor L4 and real-app L6 checks pass, including a card with audio and picture and reopening its source after restart. The opt-in L7 check also passed on a real NHK YouTube video: 66 Japanese cues, a sentence audio clip and PNG frame. The human check below stays open; no release is published. See [QA notes](qa/m23-m24.md).

**Exit criteria**

- [x] Requirements and tests against a local HTTP server and a fake yt-dlp.
- [x] Real YouTube extraction, Japanese text, sentence audio and frame (L7, 2026-11-12).
- [ ] One real YouTube video with Japanese subtitles watched and mined by hand.
- [x] **2.28.0 source release prepared** (not published).

---

## Next ten milestones — M25…M34 (2026-11-14)

The maintainer asked for ten consecutive milestones, prioritising subtitles
and study tools. AI/speech services and ports are outside this batch. Each
milestone gets its requirement and automated checks before implementation;
manual checks remain explicit. Development continues to the next milestone
without requiring a new request after each increment.

| Milestone | Deliverable | Status |
|---|---|---|
| M25 | Graphic subtitle OCR progressively from the playback position | done |
| M26 | External VobSub `.idx`/`.sub` pairs read as text | done |
| M27 | Embedded DVB subtitles read as text | done |
| M28 | Cancel book and series comprehension analyses | done |
| M29 | Browse and bulk-mark the words of a whole analysed book | done |
| M30 | Browse and bulk-mark the words of an analysed series | done |
| M31 | Export analysed media word lists for study elsewhere | done |
| M32 | Inspect and clear historical word encounters, including sync | done |
| M33 | Order/filter library material by comprehension | done |
| M34 | Bounded persistent analysis caches with source/dictionary invalidation | done |

## M25 — Progressive graphic OCR

**Requirements**: SUB-030. **Goal**: use nearby recognised subtitle text while
later pictures are still being read. Prioritise cues at/after the captured
playback position, deliver bounded batches, reject stale generations and
write the cache only when the whole track completes. Partial text supports
lookup/mining, but is not presented as a complete comprehension/export source.

**Exit criteria**: priority/batching/cancellation/error tests, actual loader
and GUI progress checks, unchanged whole-track cache behavior, `cargo xtask ci`.

---

## M26 — External VobSub pairs

**Requirements**: SUB-031. Open/drop either member of a local `.idx`/`.sub`
pair on the current video and read its selected language as text. The index
supplies palette, stream id, packet positions and authoritative timestamps.
OCR is progressive as M25; the cache includes signatures of both files and
the selected stream. This increment is explicit opening, not automatic sidecar
selection or background comprehension/OCR. Pending external text has no mpv
picture fallback. Missing/damaged/oversized pairs fail without a partial cache.

**Exit criteria**: multi-stream/index/timestamp/bounds and companion/cache
tests; actual paired-file GUI lookup, replacement and changed-source refresh;
`cargo xtask ci`.

---

## M27 — Embedded DVB subtitles read as text

**Requirements**: SUB-032. Reuse FFmpeg's bitmap codecs to convert embedded
DVB subtitles into a bounded DVD bitmap stream with an explicit grayscale
palette, then the existing progressive local OCR pipeline. Pictures remain
available until text is ready; extraction and shutdown share cancellation.
The conversion cache is separate from copied DVD streams. Teletext is not
DVB bitmap and remains outside this increment.

**Exit criteria**: extraction arguments/cache/cancellation tests, real
DVB→DVD conversion and decoded pictures/timing, GUI text/lookup, full CI.

---

## M28 — Cancel comprehension analysis

**Requirements**: KNW-019. Explicit cancellation stops the selected book or
series work, drops pending episodes and rejects stale responses. Child
processes observe the same request token as segmentation. Playback and
ordinary episode-list scoring keep independent cancellation identities.

**Exit criteria**: linked token isolation, cancellation/restart and stale
metadata/count tests, accessible UI actions and `cargo xtask ci`.

---

## M29 — Whole-book vocabulary

**Requirements**: KNW-020. Browse complete retained whole-book counts with
frequency, shared statuses, search and bulk marking. Reuse the word-list
controls; keep the reader closed and clear stale selections on refresh.

**Exit criteria**: whole-book occurrence/status/invalidation and accessible
browser/bulk-mark tests; `cargo xtask ci`.

---

## M30 — Series vocabulary

**Requirements**: KNW-021. Combine the completed episode vocabulary, retaining
separate readings and summed frequencies. Show coverage, search/filter and
shared bulk statuses without playing or opening a series.

**Exit criteria**: aggregation/coverage/partial/invalidation and accessible
browser/bulk-mark tests; `cargo xtask ci`.

---

## M31 — Export study vocabulary

**Requirements**: KNW-022. Export shown/selected analysis rows through the
native save dialog as a bounded atomic UTF-8 TSV snapshot. Retain frequency,
status and card columns, neutralise control characters/formula fields.

**Exit criteria**: format/size/sanitisation tests and filtered/selected UI
snapshot commands; `cargo xtask ci`.

---

## M32 — Encounter history management

**Requirements**: KNW-023. Inspect bounded per-episode historical word lists,
search word/readings and clear an episode. Persist and sync reset epochs so
old device histories cannot resurrect deleted words; preserve other study data.

**Exit criteria**: reset/reopen/new-encounter/old-device merge tests, bounded
history projection and accessible inspect/search/clear controls; full CI.

---

## M33 — Choose by comprehension

**Requirements**: KNW-024. Display Books and local series in original,
most-known or least-known order, with stable ties and unscored items last.
Filter completed scores by a minimum known-token percentage. Use only
retained counts, keeping library order and playback unchanged.

**Exit criteria**: ratio/tie/missing/threshold/rescore tests and accessible
filter controls without automatic analysis; `cargo xtask ci`.

---

## M34 — Persistent analysis counts

**Requirements**: KNW-025. Reuse complete local counts across restarts on the
existing workers, with stable source/content/dictionary fingerprints. Bound
entries and total disk bytes, reject corrupt/partial/cancelled data, and
rescore current statuses instead of persisting stale percentages.

**Exit criteria**: restart/source/dictionary invalidation, corrupt/oversized
cache and eviction/cancellation tests, actual worker parity and full CI.

---

## Ten more milestones — M35…M44 (2026-11-14)

The maintainer asked during M34 to resume and continue with ten more milestones.
The same subtitle/study priority applies; development proceeds in order.

| Milestone | Deliverable | Status |
|---|---|---|
| M35 | Normalised kana/width/case search in study lists, history and subtitles | done |
| M36 | Precise word-status and card filters in vocabulary lists | done |
| M37 | Vocabulary ordering by frequency, expression and reading | done |
| M38 | Copy shown/selected study vocabulary to the clipboard | done |
| M39 | Export per-episode historical encounters | done |
| M40 | Browse episode vocabulary before playback | done |
| M41 | Visible graphic OCR progress and explicit cancellation | done |
| M42 | Export the current complete text subtitle track as SRT | done |
| M43 | Inspect and clear persistent analysis caches | done |
| M44 | Export comprehension summaries for analysed books and series | done |
| M45 | Install selected platform-specific support tools in the setup assistant | done |

## M35 — Normalised study and subtitle search

**Requirements**: KNW-026. Search NFKC width variants, basic kana scripts and
case consistently without changing stored text or lookup offsets. Multiple
space-separated terms all match, across expression/reading when available.

**Exit criteria**: kana/width/dakuten/case/whitespace/multiple-term tests,
shared vocabulary/history/subtitle integration and full CI.

---

## M36 — Vocabulary status/card filters

**Requirements**: KNW-027. Combine status and card-presence filters with
normalised search and the existing new/learning toggle. Preserve hidden ticks
for explicit selected actions and apply filters to shown exports.

**Exit criteria**: filter intersection, hidden selections, accessible controls
and export-snapshot checks; `cargo xtask ci`.

---

## M37 — Vocabulary ordering

**Requirements**: KNW-028. Shared vocabulary views offer both frequency
directions, expression and reading order. Preserve selections and use the
chosen order for shown/selected exports, including hidden selections.

**Exit criteria**: frequency/lexical/tie/fallback and filter/selection tests,
accessible selector and export ordering; full CI.

---

## M38 — Copy vocabulary

**Requirements**: KNW-029. Shared vocabulary lists copy shown or selected
rows as bounded sanitised TSV only on an explicit click. Retain hidden ticks,
chosen ordering and statuses; give copied/limit feedback.

**Exit criteria**: actual egui clipboard output, scope/filter/selection and
no-status-command checks; full CI.

---

## M39 — Export historical encounters

**Requirements**: KNW-030. Export the complete episode history on the library
worker, not the bounded/query-filtered display projection, with original first
encounter timestamps and bounded atomic TSV output.

**Exit criteria**: full-history order/format/sanitisation, accessible action
and actual worker file/status-preservation checks; full CI.

---

## M40 — Episode vocabulary before playback

**Requirements**: KNW-031. Browse retained complete episode counts from an
open series, with shared vocabulary controls and live status/card marks.
Never play a file; reject stale count epochs and unavailable/partial sources.

**Exit criteria**: complete/epoch tests, accessible episode/browser actions,
actual pre-playback status updates and no-history checks; full CI.

---

## M41 — Graphic OCR controls

**Requirements**: SUB-033. Show preparation/processed pictures in the primary
subtitle menu/list. Explicit cancellation restores embedded bitmaps or turns
external pairs off, drops partial text and rejects late progress/cache output.

**Exit criteria**: accessible controls and real delayed OCR progress/reset/
cancellation checks; full CI.

---

## M42 — Export current text as SRT

**Requirements**: SUB-034. Freeze complete primary text and its current delay,
clip negative intervals safely and write portable bounded SRT atomically.
Partial OCR and non-text timelines cannot export.

**Exit criteria**: delay/negative/overflow/line/overlap/bound tests, accessible
action and actual complete/partial OCR export checks; full CI.

---

## M43 — Manage count caches

**Requirements**: KNW-032. Statistics reads cache file/byte usage on its worker
and clears recognised count files/temporaries only. Preserve current analyses
and unrelated data; serialise cache writes/clear and clean interrupted writes.

**Exit criteria**: ownership/usage/temporary/clear/repopulate boundary tests,
accessible controls and actual worker/history-preservation case; full CI.

---

## M44 — Export comprehension summaries

**Requirements**: KNW-033. Export retained completed book or series summaries
with current shared statuses, weighted counts, defined percentages and explicit
series coverage, as bounded atomic TSV independent of view filters.

**Exit criteria**: deterministic safe totals/coverage/blank-ratio tests,
accessible scoped actions and actual report snapshots/status parity; full CI
and final batch regression.

---

## Next ten milestones — M46…M55 (2026-11-14)

The maintainer requested another consecutive batch after M45. Continue the
subtitle/study priority (D-63), without a new request between milestones.

| Milestone | Deliverable | Status |
|---|---|---|
| M46 | Selected subtitle SRT | done |
| M47 | Copy subtitle transcripts | done |
| M48 | WebVTT subtitle export | done |
| M49 | Bilingual study transcript | done |
| M50 | Subtitle study time window | done |
| M51 | Vocabulary frequency ranges | done |
| M52 | Vocabulary coverage summary | done |
| M53 | Dictionary lookup from study vocabulary | done |
| M54 | Subtitle word concordance | done |
| M55 | Study frequency dictionary export | done |

## M46 — Selected subtitle SRT

**Requirements**: SUB-035.

The subtitle list offers explicit per-cue selection, Select shown and Clear selection. Selections survive search/filter changes and retain original cue indices, but reset on any primary timeline version change. Export selected as SRT captures the selection, primary delay and complete text before the save dialog; hidden selections are included in timeline order. Partial OCR, empty selections, stale versions and invalid indices cannot export. Reuse SUB-034 bounds and atomic save, without changing playback, cue text or lookup targets.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M47 — Copy subtitle transcripts

**Requirements**: SUB-036.

Copy shown and Copy selected in the subtitle list write a bounded UTF-8 TSV snapshot with start_ms, end_ms and plain text, applying the primary delay and spreadsheet/control-character neutralisation. Only explicit clicks copy; selection is preserved and hidden selected cues remain included. Invalid/empty/partial snapshots report a translated outcome and produce no clipboard output. No file, status or playback changes.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M48 — WebVTT subtitle export

**Requirements**: SUB-037.

The subtitle list can export shown or selected complete primary cues as portable WebVTT. Capture indices, delay and text at the click, clip negative intervals as SUB-034, escape markup and preserve Unicode, multiline text and overlaps; remove structural blank-line/cue injection. Native save defaults to .vtt and writes atomically under the shared 100,000-cue/16 MiB bounds.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M49 — Bilingual study transcript

**Requirements**: SUB-038.

The subtitle list exports shown or selected primary cues as UTF-8 TSV with effective start_ms/end_ms, primary and secondary text. Each complete primary cue is paired with all distinct secondary texts whose effective intervals overlap positively after each track’s independent delay. Retain unmatched primary rows with blank secondary text. Both timelines must be complete, secondary text must exist, and pairing/output work is bounded; snapshot before save, spreadsheet-safe atomic output, no source or playback changes.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M50 — Subtitle study time window

**Requirements**: SUB-039.

The subtitle list offers optional From and To playback-time bounds, populated from the current playback position, plus reset. Keep cues with positive overlap with the inclusive-start/exclusive-end window after the primary delay, alongside existing text/new-word filters. Invalid/empty windows show no cues; selections hidden by a window survive. New timeline versions reset the window and selection. Copy/export shown follows the same window; controls do not seek or change media.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M51 — Vocabulary frequency ranges

**Requirements**: KNW-034.

All shared study vocabulary views offer minimum and optional maximum occurrence counts, combined with search/status/card/order filters. Bounds apply to shown rows, Select shown and shown copy/export, while hidden ticks stay selected for explicit selected actions. Empty/inverted ranges show no rows; changing the range never changes counts, statuses or starts an analysis. Reset removes both bounds.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M52 — Vocabulary coverage summary

**Requirements**: KNW-035.

Every shared vocabulary view reports shown distinct words, shown occurrence tokens and their share of all analysed tokens, plus selected distinct words/tokens including hidden selections. Compute from original count values with overflow-safe arithmetic; empty denominators are explicitly unavailable. Update with every view/selection/status change and do not reinterpret distinct words as tokens or trigger analyses.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M53 — Dictionary lookup from study vocabulary

**Requirements**: KNW-036.

Every shared vocabulary row offers an explicitly labelled dictionary lookup. Open the existing root popup for that row’s expression, without an unrelated subtitle/book cue or automatic mining action; keep its study view, filters and ticks. Lookups run on the existing asynchronous dictionary service, retain normal popup privacy/pause behavior and work before any video or book is opened.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M54 — Subtitle word concordance

**Requirements**: KNW-037.

The current primary subtitle vocabulary offers Examples for a word. Match exact segmented headword/reading identities, including inflected surface forms, against the complete current primary timeline; do not use a substring guess. Show matching original cues in the Lines tab with ordinary seek and lookup, combined with existing filters and export/copy selection. The filter can be cleared, and source/dictionary/status-analysis invalidation rejects stale concordances. Unavailable segmentation is explicit; no implicit playback, status or encounter changes.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

## M55 — Study frequency dictionary export

**Requirements**: KNW-038.

Study vocabulary views export currently shown or explicitly selected rows as a complete Yomitan v3 frequency dictionary ZIP, index.json plus term_meta_bank_1.json. Counts use occurrence-based mode and preserve separate readings, Unicode and exact positive counts independently of display order; duplicates/invalid identities and oversized input/output fail closed. Title identifies the source study list, save is a frozen bounded snapshot and atomic, and export does not install the dictionary or change statuses. Reimport with the existing importer must preserve the exported frequencies.

**Exit criteria**: marked logic and accessible-control tests, relevant actual
worker/GUI checks, `cargo xtask ci`; final batch `cargo xtask ci --full`.

---

## Continuation after the Git tag — M52…M61 (2026-11-14)

The maintainer requested a tag/push at the interrupted M51 and ten more
milestones (D-64). `v2.60.0` captures M45…M51. M52…M55 keep the plan above;
M56…M61 extend it as follows. No new request is needed between increments.

| Milestone | Deliverable | Status |
|---|---|---|
| M56 | Exact vocabulary search | done |
| M57 | Subtitle reading-speed filters | done |
| M58 | Subtitle study statistics | done |
| M59 | Bilingual SRT export | done |
| M60 | Navigate matching subtitle lines | done |
| M61 | Reusable session study filters | done |

## M56 — Exact vocabulary search

**Requirements**: KNW-039.

Shared vocabulary views offer normalised exact headword/reading matching alongside the default contains search. Exact means the whole query matches one whole display field after the existing width/kana/case folding; combine with all existing filters and preserve hidden selections. Empty queries show all eligible rows and the mode affects shown selection/copy/export only.

**Exit criteria**: marked logic/accessibility tests, `cargo xtask ci`, final
batch `cargo xtask ci --full` and committed/pushed source.

## M57 — Subtitle reading-speed filters

**Requirements**: SUB-040.

Study tools optionally filter cues by minimum and maximum reading speed in Unicode non-whitespace characters per second. Compute using the full positive cue duration, with overflow-safe integer comparisons and no rounding at thresholds. Combine with text/word/time/concordance filters and shown actions; invalid ranges show no cues. Reset on source version changes; no media or timing edits.

**Exit criteria**: marked logic/accessibility tests, `cargo xtask ci`, final
batch `cargo xtask ci --full` and committed/pushed source.

## M58 — Subtitle study statistics

**Requirements**: SUB-041.

Study tools show the current shown and selected cue counts, non-whitespace character totals and total effective dialogue time using the union of overlapping clipped intervals. Hidden selected cues are included in selected metrics. Empty scopes show zero; invalid indices and oversized requests are unavailable, not partial totals. Metrics are view-only, use the same filters and captured delay, and reset with the timeline.

**Exit criteria**: marked logic/accessibility tests, `cargo xtask ci`, final
batch `cargo xtask ci --full` and committed/pushed source.

## M59 — Bilingual SRT export

**Requirements**: SUB-042.

Shown or selected complete primary cues can export as SRT with primary text followed by the overlapping distinct secondary translations. Reuse the bounded independently delayed overlap pairing, negative clipping and plain-text SRT escaping. Retain untranslated primary cues and reject missing/partial secondary tracks. Freeze before native save and write atomically without modifying either track.

**Exit criteria**: marked logic/accessibility tests, `cargo xtask ci`, final
batch `cargo xtask ci --full` and committed/pushed source.

## M60 — Navigate matching subtitle lines

**Requirements**: SUB-043.

Study tools offer Previous matching line and Next matching line using the current shown original cue indices after all filters. Choose the nearest strict earlier/later effective start with a small equality margin, no wrapping. Preserve playback pause, ticks and filters; unavailable directions are disabled. User actions alone seek; changing filters or navigation controls does not start playback or record encounters while paused.

**Exit criteria**: marked logic/accessibility tests, `cargo xtask ci`, final
batch `cargo xtask ci --full` and committed/pushed source.

## M61 — Reusable session study filters

**Requirements**: KNW-040.

Shared vocabulary views can explicitly remember the current search, exact/contains mode, status/card/occurrence/order filters and apply or forget that one preset in another view during the same application session. Selection identities are excluded. Applying updates the visible query and filters while preserving current ticks and analysis identity; preset text is bounded. This is session-only and writes no configuration or library data.

**Exit criteria**: marked logic/accessibility tests, `cargo xtask ci`, final
batch `cargo xtask ci --full` and committed/pushed source.

---

## For the maintainer to decide (§1.3 of the specification)

These were identified in the first Migaku comparison. §1.3 still excludes AI, speech recognition and speech synthesis. The [expanded decision backlog](#features-requiring-a-scope-or-architecture-decision) below also covers the other five projects; listing a gap does not change those exclusions:

| Feature | How it could be done | What it costs |
|---|---|---|
| Machine translation of a line, on request and as a card field | DeepL's API with the user's key, or a LibreTranslate server of the user's | Text sent to a third party (PRV-001); terms of each service |
| AI explanation of a line's grammar and meaning | A language model through the user's API key, or a local one | Text sent to a provider, or a model of several GB |
| Text to speech for words without a recording | Piper (MIT) with its voices, or the system's speech-dispatcher | Voices of 20–100 MB each, some with licences that need checking |
| Subtitles made from the speech of a video without any | whisper.cpp (MIT) with OpenAI's Whisper models (MIT), fetched on request as the manga model is (MNG-004) | Models of 75 MB to 3 GB; slow without a GPU |

Completed in M25–M27: progressive graphic OCR, explicit external VobSub pairs and embedded DVB bitmap subtitles. Real-source manual comparisons remain open.

---

## Backlog after M16 (in no binding order)

Every item requires a change to SPECIFICATION.md before work starts. The [M102–M119 candidate scopes](#candidate-milestones-after-m101) extend this backlog with the six-project comparison; AniDB identification remains a separate existing item.

| Item | Notes on licenses and dependencies |
|---|---|
| AniDB ed2k identification (MET-006) | Done in M120 (2026-11-18); the AniDB client registration remains the maintainer's |

Done outside the backlog on 2026-11-03, for 2.10.0: the look of Adwaita asked by the maintainer (SET-009, T-SET-009, D-40).

Done outside the backlog on 2026-11-05, for 2.11.0: what Nikomiru lacked from Fushi's video settings, asked by the maintainer (D-42): the furigana's size (LKP-052), the subtitles' look (SUB-021), revealing on hover as a choice (SUB-022), the list's size (SUB-023), the time left (PLY-020) and the picture's fit (PLY-021), with T-LKP-052, T-SUB-021…023 and T-PLY-020…021.

Done outside the backlog on 2026-11-08, for 2.12.0: Fushi's cards for later (ANK-044, T-ANK-044, D-43).

Done outside the backlog on 2026-11-08, for 2.13.0: the subtitles' font (SUB-024, T-SUB-024, D-44).

Done outside the backlog on 2026-11-08, for 2.14.0: the fonts attached to the video (SUB-025, T-SUB-025, D-45).

Done outside the backlog on 2026-11-08, for 2.15.0: the pause at the end of each line (SUB-026, T-SUB-026, D-46).

Done outside the backlog on 2026-11-08, for 2.16.0: moving the subtitles with the mouse (SUB-027, T-SUB-027, D-47).

Done outside the backlog on 2026-11-09, for 2.18.0: Blu-ray graphic subtitles read as text (SUB-028, T-SUB-028, D-49). Open: DVB; real Blu-ray subtitles checked by hand.

Done outside the backlog on 2026-11-09, for 2.19.0: DVD graphic subtitles (VobSub) read as text (SUB-029, T-SUB-029, D-50). Open: external `.idx`/`.sub` pairs; real DVD subtitles checked by hand.

---

## Definition of done (applies to every PR)

1. The affected requirements are cited in the PR title or description.
2. Every implemented requirement has at least one test marked with its ID (`// T-XXX-NNN`).
3. `cargo xtask ci` is green (fmt, clippy `-D warnings`, deny, test, headers, trace).
4. Code ported from Fushi or from other GPL projects has the provenance header (SPECIFICATION §2.2).
5. Visible strings are in Fluent, for `en`, `it` and `ja`.
6. Every fixed bug has an `AK-BUG-NNN` regression test (TEST §7).
7. CHANGELOG updated in the `[Unreleased]` section.
8. If a specified behavior changes, SPECIFICATION.md is updated **in the same PR**.
9. Documents, code comments and commit messages are in English (D-9).

## Versions

- SemVer. Until 1.0, `0.MINOR.PATCH`: MINOR for each milestone, PATCH for fixes. From 1.0, MINOR for each milestone that adds features, PATCH for fixes, MAJOR for a change that drops what users relied on, and for M16, which makes Nikomiru a reader too (D-19).
- The `library.redb` schema can only change with a migration (DAT-001), even before 1.0.
- CHANGELOG in the *Keep a Changelog* format.

## M45 — Selected support-tool installation

**Requirements**: INS-007. Requested by the maintainer after 2.53.0: the setup
assistant downloads/installs selected FFmpeg, yt-dlp and required support
components for the platform. Include ffprobe, Deno and optional OCR model;
reuse existing tools, verify pinned artifacts and apply paths to active workers.

**Exit criteria**: safe installation/rollback/cancellation and platform tests,
actual local-worker/UI checks, `cargo xtask ci`, refreshed license/vendor data.

Status: done. `cargo xtask ci --full` passed 952 workspace tests and 97 GUI
tests; real Linux x86_64 upstream downloads/probes passed. See [M45 QA](qa/m45.md).

## Continuation M62–M71 after source tag 2.70.0

The maintainer authorises ten consecutive subtitle/study milestones and final Git tag/push.

| Milestone | Requirements | Scope | Status |
| --- | --- | --- | --- |
| M62 | KNW-041 | Named persistent study presets | done |
| M63 | KNW-042 | Vocabulary script filters | done |
| M64 | KNW-043 | Vocabulary expression length | done |
| M65 | SUB-044 | Subtitle duration filters | done |
| M66 | SUB-045 | Listening text masking | done |
| M67 | KNW-044 | Vocabulary from subtitle study scopes | done |
| M68 | SUB-046 | Bilingual HTML study sheets | done |
| M69 | SUB-047 | Subtitle range selection | done |
| M70 | KNW-045 | Vocabulary study batches | done |
| M71 | SUB-048 | Finite subtitle repetition | done |

M62–M71 are complete. Full regression passed 997 workspace/integration tests and 102 actual GUI cases; final cancellation guards passed fast CI and the targeted real-app suite. See [source QA 2.80.0](qa/2.80.0.md).

## Continuation M72–M81 after source tag 2.80.0

| Milestone | Requirements | Scope | Status |
| --- | --- | --- | --- |
| M72 | SUB-049 | Subtitle text-length bounds | done |
| M73 | SUB-050 | Unique subtitle captions | done |
| M74 | SUB-051 | Single or multiline captions | done |
| M75 | KNW-046 | Vocabulary reading filters | done |
| M76 | KNW-047 | Vocabulary coverage targets | done |
| M77 | SUB-052 | Persistent subtitle study presets | done |
| M78 | KNW-048 | Vocabulary HTML study sheets | done |
| M79 | SUB-053 | Context around word examples | done |
| M80 | SUB-054 | Subtitle study keyboard actions | done |
| M81 | SUB-055 | Finite cue practice queues | done |

M72–M81 are complete. Full regression passed 1,013 workspace/integration tests and 103 actual GUI cases. See [source QA 2.90.0](qa/2.90.0.md).

## Continuation M82–M91 after source tag 2.90.0

| Milestone | Requirements | Scope | Status |
| --- | --- | --- | --- |
| M82 | SUB-056 | Exact subtitle search | done |
| M83 | SUB-057 | Subtitle study row ordering | done |
| M84 | SUB-058 | Editable subtitle study time bounds | done |
| M85 | SUB-059 | Cue translation preview | done |
| M86 | KNW-049 | Practice vocabulary from readings | done |
| M87 | KNW-050 | Undo word-status changes | done |
| M88 | SUB-060 | Pauses between practice passes | done |
| M89 | SUB-061 | Skip and restart practice cues | done |
| M90 | KNW-051 | Vocabulary sentence concordance export | done |
| M91 | KNW-052 | Portable study presets | done |

M82–M91 are complete. Full regression passed 1,029 workspace/integration tests and 104 actual GUI cases. See [source QA 2.100.0](qa/2.100.0.md).

## Continuation M92–M101 after source tag 2.100.0

| Milestone | Requirements | Scope | Status |
| --- | --- | --- | --- |
| M92 | KNW-053 | Finite vocabulary recall sessions | done |
| M93 | KNW-054 | Bounded self-rated recall | done |
| M94 | KNW-055 | Recall keyboard controls | done |
| M95 | KNW-056 | Dictionary lookup from recall | done |
| M96 | KNW-057 | Sentence hints for recall | done |
| M97 | KNW-058 | Restart recall in varied orders | done |
| M98 | KNW-059 | Portable recall resume files | done |
| M99 | KNW-060 | Recall results export | done |
| M100 | KNW-061 | Focused recall follow-up rounds | done |
| M101 | KNW-062 | Local recall summary history | done |

M92–M101 are complete. Full regression passed 1,046 workspace/integration tests and 107 actual GUI cases. See [source QA 2.110.0](qa/2.110.0.md).

## Comparison with Fushi, Migaku, jidoujisho, Mizune, OpenKoto and Lector (2026-11-15)

Requested by the maintainer after publishing source v2.110.0. This comparison uses the projects' own documentation retrieved on 2026-11-15 and Nikomiru's current specification and source. A documented feature is evidence of a product direction, not a claim that every platform/version implements it equally. The scopes, priorities and completion checks below are **Nikomiru proposals inferred from the comparison**. They do not update Fushi's pinned reference commit in SPECIFICATION §2, introduce dependencies, or authorize implementation of existing non-goals.

“Lector” here means **heuwels/lector**, the language-learning reader, rather than BasioMeusPuga's Qt ebook reader. jidoujisho means the original **arianneorpilla/jidoujisho** Android project; capabilities of newer forks are not attributed to it.

### Sources and product-specific gaps

| Project / primary evidence | Remaining differences relevant to Nikomiru |
|---|---|
| [Fushi README][src-fushi], [feature guide][src-fushi-features] | Richer reading modes/highlights, MDX/MDD media, Emby, native mobile/desktop delivery, device linking and headless access. Native text/voice hooks, source extensions and on-device speech generation fall under the decision backlog. |
| [Migaku standard-release changelog][src-migaku], [reading/OCR guide][src-migaku-ocr] | Broader reader imports, podcast discovery, batch card creation, guided unknown-word lookup, content recommendations and photo OCR. Browser streaming, courses, speech and AI are separate scope decisions. Early-access or “coming soon” entries are not treated as shipped. |
| [jidoujisho README][src-jidoujisho] | Offline Mokuro/HTMLZ import, song/lyrics handoff, named export profiles, locked composer fields, workflow quick actions and external sentence examples. Android/AnkiDroid delivery remains under the existing ports track. |
| [Mizune README][src-mizune], [implementation guide][src-mizune-details] | Portable keyboard maps, named appearance choices, packaged Anime4K controls, signed app updates and native Android/macOS/Windows packages. Its first-kanji-word automatic lookup is distinct from Migaku's first-unknown-word mode. |
| [OpenKoto README][src-openkoto], [desktop releases][src-openkoto-releases] | TXT/Markdown/paste and PDF/Word imports, search across imported material, language profiles and listening/shadowing workflows. Cloud sync, AI, CLI/MCP and iOS are decision items. The README still lists some desktop features as coming soon; iOS-only features are not assumed to exist on desktop. |
| [Lector README][src-lector], [reading/practice guide][src-lector-practice], [language coverage][src-lector-languages] | Phrase vocabulary, typed/multiple-choice frequency cloze, broader text imports and podcast lessons. Anki review feedback is documented as beta. **Japanese and Korean have dictionaries but no supplied cloze bank**; this is not evidence of a ready-made Japanese sentence corpus. |

### Capabilities already present: do not plan them again

| Capability | Nikomiru baseline and remaining distinction |
|---|---|
| Clickable subtitles, recursive dictionaries, frequencies, pitch and word audio | M2–M5/M9/M22; dictionary collapse controls and Yomitan structured content already exist. MDict `.mdd` media and rich legacy definitions remain a distinct gap. |
| Anki cards with editable templates, sentence context, clips/stills/animations and pending export | M4/M6/M10 and subsequent mining work. Multi-cue composition and sending already captured pending cards exist; previewing and generating a new batch and named reusable export profiles do not. |
| Vocabulary statuses, Anki-derived knowledge, comprehension scores and unknown-word playback | M20–M22 and M25–M91. Existing filtering, coverage, concordance, presets and reports are retained. |
| Finite recall and built-in spaced review | M92–M101 plus M17's FSRS review. Recall is self-rated and finite; typed/choice cloze, phrase-specific study and imported sentence banks remain extensions. |
| EPUB/HTML/web reading, vertical text, pictures and read-along audiobooks | M16/M18 and audiobook work. Broad document import, persistent named annotations and full-library text search remain gaps. |
| Manga region OCR and cropped card pictures | M16 already selects a balloon and exports that image region. Mokuro region import is missing; cropping itself is not. |
| Clipboard/WebSocket texthooking | M14 already receives text from an external hooker. Native game injection, captured voice and a game overlay are different capabilities and remain excluded. |
| Dual subtitles, translation preview, replay and finite practice queues | M2/M23 and M46–M89. A hold-to-peek player shortcut, guided lookup and microphone shadowing are separate extensions; translation preview does not generate a translation. |
| Jellyfin/Plex, WebDAV sync, backups and tool installation | M11/M12/M45. Review schedules, logs and review media already sync through WebDAV (REV-006/007). Emby, remote device control and app self-updating are separate gaps. |
| Remappable shortcuts, light/dark/system appearance and mpv presets | KEY/SET/PLY requirements already cover these. Missing: dedicated key-map interchange, named palettes and supported bundled shader presets; raw `glsl-shaders` options already work. |

### Candidate milestones after M101

Priority is a proposed order: **P1** extends subtitles/study first, **P2** broadens reading and media, **P3** improves delivery/customization. Sizes are estimates, not release dates. M102–M109 are **done in development**; M111–M119 are accepted for implementation under the whole-roadmap request. Before any implementation, add concrete requirement IDs and test cases to SPECIFICATION.md and TEST.md, resolve dependency/license choices, and apply the existing definition of done. No version/tag or completion is reserved by this table.

| Milestone | Priority / size | Proposed scope and completion check | Evidence | Status |
|---|---|---|---|---|
| M102 | P1 / M | **TXT, Markdown and pasted-text reading.** Import into the existing safe paragraph/lookup pipeline, retain source identity and reading progress. Check Unicode, headings, ruby preservation where present, bounded input, reopen and normal lookup/mining; imported markup must not execute. | [OpenKoto][src-openkoto], [Lector][src-lector], [Migaku][src-migaku] | done |
| M103 | P1 / M | **Offline Mokuro manga import.** Read supported preprocessed text/region data with local page images, map lookup and card capture to the correct region, retain page progress and cropped pictures. Check missing images, coordinates, traversal and executable HTML rejection; do not rerun OCR for existing text. | [jidoujisho][src-jidoujisho] | done |
| M104 | P1 / M | **Phrase vocabulary.** Save an explicitly selected multiword phrase with its source sentence, translation/definition and status, separately from expression/reading word identities. Check export, duplicate handling and source reopening; phrase statuses must not silently mark each constituent word known or distort comprehension scores. | [Lector][src-lector] | done |
| M105 | P1 / L | **Typed and multiple-choice cloze.** Explicitly turn captured sentences into masked-word exercises with Unicode-aware answer rules and distractors. Offer finite practice and a separate opt-in scheduled mode using the existing review engine. Check answer concealment, ambiguous readings, undo and single ownership of schedules. No Japanese bank is presumed available. | [Lector practice][src-lector-practice], [language limitations][src-lector-languages] | done |
| M106 | P1 / L | **Sentence bank and cross-media examples.** Index/import user-owned sentence/context references across books and subtitle sources, retaining original offsets and source links. Add optional external example providers only after defining provenance, licenses and request behavior. Check exact word identities, stale sources, offline results and bounded queries. Current concordance only covers the current primary subtitle. | [jidoujisho examples][src-jidoujisho], [Lector sentence packs][src-lector-languages] | done |
| M107 | P1 / L | **Previewed batch card generation.** Select words/cues, choose contexts and inspect cards before starting bounded sequential media extraction/export. Show per-card outcomes, duplicate checks, cancellation and safe retries after an unknown Anki outcome. Preserve pending-card export and advanced single-card composition; neither already generates a new study batch. | [Migaku][src-migaku] | done in development |
| M108 | P1 / M | **Named mining profiles and composer quick actions.** Reuse deck/note-type/field/tag mappings, pin selected composer fields across cards and choose dictionary senses explicitly. Check profile switches, missing note types and source changes without carrying stale media or overriding locked text unexpectedly. Existing templates remain supported. | [jidoujisho][src-jidoujisho] | done in development |
| M109 | P1 / M | **Guided lookup and hold-to-peek controls.** Optionally select the first unknown word when paused and expose a held-key translation peek from an existing secondary track. Keep first-kanji lookup as a separate optional rule. Check key release, focus loss, popup priority, unchanged word statuses and no automatic translation/provider request. | [Migaku][src-migaku], [Mizune][src-mizune-details] | done in development |
| M110 | P2 / L | **Additional document formats.** Stage HTMLZ/RTF, DOCX and text-layer PDF import as separately verifiable formats. Preserve reading order and source locations; validate archive/extraction limits and malformed inputs. PDF image OCR is separate from text-layer import. Select supported dependencies before promising any format. | [OpenKoto][src-openkoto], [jidoujisho][src-jidoujisho], [Migaku][src-migaku] | done in development |
| M111 | P2 / L | **Reader modes, annotations and library text search.** Add named bookmarks/highlights/notes, search across imported book/article text, and explicit horizontal paging/sentence-focus modes. Keep stable locations, delete/export behavior and backup coverage; check reopening, source replacement, Japanese offsets and bounded asynchronous indexing. Current lookup highlights and reading position are not annotations. | [Fushi reading][src-fushi-features], [Fushi highlights][src-fushi], [OpenKoto][src-openkoto] | done in development |
| M112 | P2 / L | **Podcast feeds and lyrics lessons.** Add explicit RSS/episode import, offline audio/resume and provided/imported transcript or LRC lyrics. Reuse timed lookup, line replay and card clipping. Check duplicate episode identity, interrupted downloads, missing transcripts and source links. Speech transcription is decision-gated; current-song handoff on Android waits for M117. | [Migaku podcasts][src-migaku], [jidoujisho music][src-jidoujisho], [OpenKoto lyrics][src-openkoto] | done in development |
| M113 | P2 / S | **Portable shortcut maps.** Add a dedicated bounded versioned import/export for keyboard bindings, with conflict preview, atomic apply and reset. Check unknown actions, duplicate chords, physical-key layouts and typing/popup/recall priority. This extends existing remapping without sharing an entire settings file. | [Mizune][src-mizune] | done in development |
| M114 | P2 / L | **Rich MDict resources.** Extend existing plain-text `.mdx` import with `.mdd` images/audio and a defined safe rich-definition subset. Reuse resource-size limits and glossary rendering; check paired/missing resources, malformed archives, network/script exclusion and resource retention in exported cards. Real MDict/DSL validation remains open in M15. | [Fushi dictionaries][src-fushi-features] | done in development |
| M115 | P2 / L | **Study-language profiles.** Select dictionary/normalization/tokenization/reading settings per study language and isolate vocabulary, phrase and review data. Prove Japanese plus one additional language end to end, including import, lookup, counts and cards. Existing multilingual transform data is not proof of complete multilingual product support. | [Fushi][src-fushi], [Migaku][src-migaku-ocr], [OpenKoto][src-openkoto], [Lector][src-lector-languages] | done in development |
| M116 | P2 / M | **Emby media-server support.** Add Emby alongside existing Jellyfin/Plex using the same playback, subtitle, source-link and progress interfaces. Check authentication, server identity, direct-play capability, expiry and resume against an Emby fixture/server; do not assume Jellyfin API compatibility is sufficient. | [Fushi media servers][src-fushi-features] | done in development |
| M117 | P2 / XL | **Deliver the existing Windows/macOS/Android ports track.** Complete native packaging and actual device checks, platform tool installation, touch/gestures and Android AnkiDroid integration. Track each platform separately: Windows cross-compilation/Wine is not native release validation. This implements D-16; iOS is not added by implication. | [Fushi][src-fushi], [jidoujisho][src-jidoujisho], [Mizune][src-mizune] | partial: touch done, native checks open |
| M118 | P3 / M | **Named palettes and supported shader presets.** Extend current light/dark/system and accent controls with readable named palettes, including OLED/high contrast, and an optional licensed Anime4K preset pack. Check contrast, unavailable GPU fallback, performance and removal. Preserve raw mpv shader settings and default rendering. | [Mizune][src-mizune], [shader details][src-mizune-details] | done in development |
| M119 | P3 / L | **Signed application update delivery.** Define release channels and signed manifests/artifacts, then explicit checks/download/install with interruption recovery. Respect distro/Flatpak package ownership and show an external update path where self-update is inappropriate. Check tampering, version rollback and failed installs. Tool installation in M45 is already separate. | [Mizune signed updates][src-mizune-details] | done in development (feed not published) |
| M120 | P3 / M | **AniDB file identification.** Identify a series from an episode's ed2k hash and size through AniDB's UDP API with the user's account, then find AniDB's title on the metadata source. Check hashing vectors, protocol errors, pacing, proxy refusal and that only the size and hash are sent. The client registration is the maintainer's. | Backlog MET-006 | done in development (client registration open) |
| M121 | P1 / M | **Subtitles read from the speech.** whisper.cpp and its model in the setup assistant; the current audio track read on this computer into an SRT kept with the video's subtitles and shown. Check pinned artifacts, library links, cancellation, the stored file and that nothing is sent. | D-71, SUB-062, INS-008 | done in development (real-model check open) |
| M122 | P2 / S | **A line translated.** DeepL with the user's key, one line on request, into the interface language; the line tools panel. | D-72, TRN-001, TRN-002 | done in development (real-key check open) |
| M123 | P2 / S | **A line explained.** Claude's Messages API with the user's key, the line and its neighbours, in the interface language. | D-73, AIX-001, AIX-002 | done in development (real-key check open) |
| M124 | P2 / S | **Shadowing.** Record the microphone with ffmpeg, read it with whisper.cpp and score it against the line; play it back. | D-74, SHD-001, SHD-002 | done in development (real-microphone check open) |
| M125 | P2 / S | **Text read from the picture.** A dragged part of the frame read by the manga OCR model, looked up as a Texthooker line. | D-75, OCR-001 | done in development |
| M127 | P1 / M | **Main page shelves, manga lookups and furigana.** Tabs for the collection, videos (history and saved links), books, manga and websites; no overlapping text; one-click lookups on Mokuro pages and a dictionary opened after a dragged box is read; furigana kept on their base in web pages. | D-77, VID-001, VID-002, BOK-015, MNG-010, WEB-004 | done in development |
| M128 | P1 / S | **Manga pages read ahead, and zoom.** A text detector finds a page's balloons; the page shown and the next are read in the background and clicked like a Mokuro volume. Ctrl and the wheel zoom books' text and manga pages; the text found is written over the balloons; pages read further ahead within a set memory, and a manga dictionary that stays where it is put. | D-78…D-82, MNG-011…MNG-014, RDR-005 | done in development |
| M129 | P1 / M | **What Fushi 3 has and Nikomiru lacks.** Episodes marked watched or unwatched by hand and the last card undone (2.170.0); editable subtitle lines; automatic backups; encrypted sync; Audiobookshelf and Kavita. What Nikomiru already has, `.apkg` import, HDR/passthrough, the page curl and §1.3's exclusions are left out. | D-83, LIB-014, ANK-054, SUB-063, BAK-011, BAK-012, SRV-017…SRV-022 | done (checked against fake servers; real Anki, Audiobookshelf and Kavita open) |
| M130 | P1 / L | **An Android preview.** A signed APK built from Linux with the NDK: the desktop app in a NativeActivity with libmpv-android, its own file chooser, the system bars kept out, a zoom for upright phones, the screen kept on; checked on an emulator. A real phone, AnkiDroid, FFmpeg's command line, the keyring and a phone layout stay open in M117. | D-84, PORT-005 | done in development (emulator only) |
| M131 | P1 / L | **Android: AnkiDroid, FFmpeg, keyring, a phone layout; manga reading.** Cards into AnkiDroid through its content provider, FFmpeg's programs built for Android, the keyring on the Android Keystore, a narrow bar and narrow settings; a balloon's unsure lines set right by the balloon read whole. | D-85, ANK-055, PLY-024 | done in development (emulator only) |
| M132 | P1 / M | **The look of Fushi 3.** Material 3 Expressive after Fushi 3.3.0: tinted surfaces, pill-shaped controls, a tonal "chosen", a light primary action in the dark theme; the library's navigation rail (compact and expanded), larger cards and a card of what is being watched; the settings' tabs with icons; icons drawn in code. | D-86, SET-010 | done (checked by eye on the screenshots in both themes) |
| M133 | P1 / L | **Android as the desktop.** yt-dlp, whisper.cpp and pdftotext in the APK; the on-screen keyboard, clipboard, microphone, Back, "Open with" and "Share"; every page checked on phones, folding phones, tablets and landscape screens |
| M134 | P1 / L | **Packages for every system.** A `.deb`, an Arch package and the macOS app beside the Flatpak, the archives, Windows and Android; the default player button; one video opened from the Collection tab; "Continue watching" by the last opening | D-88, D-89, APP-004, PORT-007 | done (macOS written, never built: no runner obtained) |
| M135 | P1 / L | **Sections, openings, cards in part.** Alignment by speech, and in sections for another cut of an episode; openings and endings skipped from chapters or AniSkip; the audio, picture or sentence of an existing card made again | D-90, SUB-018, SUB-064, PLY-025, ANK-056 | done |
| M136 | P1 / M | **Listening line by line, words looked up.** At the end of each line: the text hidden the first time, the line played again, going on by itself; the words looked up most, to practise | D-91, SUB-065, KNW-063 | done |
| M137 | P1 / M | **The listening practice in the player.** A panel over the video and a menu for the line-by-line practice; dictation; a daily goal and the days in a row | D-92, SUB-066, SUB-067, STA-006 | done |
| M126 | P3 / L | **Live device linking.** Host on the local network, QR pairing, phone browser remote with lookups and mining on the host, then hand-off and streaming. | D-76, [ADR 0011](adr/0011-device-linking.md) | proposed, waiting for the maintainer |

Suggested sequence: **M102–M109 first**, retaining the maintainer's subtitle/study priority, then M110–M117 for reading, media and platform delivery, followed by M118–M119 for customization and updates. Dependency readiness can adjust the order. M111's full-library index and M106's sentence index should share source identity/invalidation. Any new persisted data needs migration, backup and WebDAV decisions before its milestone starts. The original M1/M3/M8 and real-collection/manual exit checks remain open alongside this work.

### Features requiring a scope or architecture decision

These are recorded gaps, **not scheduled implementation**. SPECIFICATION §1.3 and existing privacy/license rules remain authoritative. The roadmap request authorizes this inventory; it does not reverse exclusions.

| Missing capability / evidence | Current boundary and next decision |
|---|---|
| **Speech-generated subtitles**, including raw video and podcasts — [Fushi][src-fushi-features], [Migaku][src-migaku], [OpenKoto][src-openkoto], [Lector][src-lector] | **Done in M121 (D-71)**: local whisper.cpp with a pinned MIT model, on request. Subtitle editing stays open. |
| **Machine translation, context/grammar explanations and text Q&A** — [Migaku][src-migaku-ocr], [OpenKoto][src-openkoto], [Lector][src-lector-practice] | **Done in M122 and M123 (D-72, D-73)**: DeepL for translation and Claude for explanations, one line on request with the user's keys. Free-form text Q&A stays open. |
| **TTS, microphone shadowing and pronunciation feedback** — [OpenKoto iOS][src-openkoto], [Migaku][src-migaku], [Lector][src-lector] | **Shadowing done in M124 (D-74)**: recording, local reading and a text score. TTS and phoneme-level pronunciation feedback stay excluded. |
| **Tutor, writing journal/correction and generated exercises** — [Lector][src-lector], [OpenKoto][src-openkoto] | New AI/product scope. M105 covers deterministic cloze only; it does not authorize an AI tutor or generated lesson service. |
| **Photo/screen OCR and automatic full-page manga regions** — [Migaku photo OCR][src-migaku-ocr], [Fushi manga][src-fushi-features] | **A dragged part of the video's frame done in M125 (D-75).** Camera, other programs' windows and automatic panel/balloon detection stay open; Google Lens remains excluded. |
| **Browser extension and in-page streaming integration** — [Fushi browser tools][src-fushi], [Migaku][src-migaku] | **Not for now (D-76).** A separate browser bridge/permission and local protocol design is needed. No DRM decryption is proposed. |
| **Live device linking, extra cloud backends and headless/web/API/CLI/MCP access** — [Fushi][src-fushi], [OpenKoto tools][src-openkoto], [OpenKoto sync][src-openkoto-releases], [Lector deployment][src-lector] | **Device linking proposed as M126 in [ADR 0011](adr/0011-device-linking.md) (D-76)**, waiting for the maintainer. WebDAV already syncs progress, vocabulary and review data/media. OAuth providers, multi-user hosting and agent access remain new architecture scopes. |
| **Anki review feedback beyond current known-word import** — [Lector beta sync][src-lector] | Existing Anki export, pending queue and mature-card knowledge import stay. Decide note identity, conflict/undo behavior and one scheduler's authority before importing review history or synchronizing schedules. Keep D-34's protection against reviewing the same card twice. |
| **Native game text/voice hooks, game overlay and voice mining** — [Fushi][src-fushi-features] | Native injection remains excluded. M14 can continue using an external WebSocket/clipboard producer; text-only interoperability does not authorize hooking or recording another process. |
| **Source-extension ecosystems, torrent/download center and subscriptions** — [Fushi][src-fushi] | Remain excluded by §1.3; ordinary local files, requested podcast feeds, URL playback and configured media servers are separate existing/proposed scopes. |
| **iOS delivery** — [Fushi][src-fushi], [OpenKoto][src-openkoto] | Not part of D-16. Platform/runtime, distribution and AnkiMobile choices require an explicit scope decision beyond M117. |
| **Hosted courses, curated recommendation catalogs, CEFR/fluency estimates, leaderboard and telemetry** — [Migaku][src-migaku], [Lector dashboard][src-lector-site], [Fushi][src-fushi] | Local comprehension filters and statistics already exist. A hosted content/course service and validated proficiency estimates are different products; leaderboard/usage telemetry stay excluded. Do not present vocabulary coverage as a validated language level. |

### Rechecking and accepting a gap

Use a small real fixture from the relevant workflow, record the upstream version/platform and compare observable behavior with Nikomiru. A website or README claim alone is not an acceptance test. Before starting a candidate, write its measurable behavior and failure cases into SPECIFICATION/TEST, including migration/backup/sync effects where applicable. Implemented parity is recorded only after the normal automated checks and the relevant real-source/manual checks; keep any remaining limits visible.

[src-fushi]: https://github.com/hajisensai/Fushi/blob/main/README.md
[src-fushi-features]: https://fushi.moe/
[src-migaku]: https://migaku.com/blog/changelog
[src-migaku-ocr]: https://migaku.com/faq/goals
[src-jidoujisho]: https://github.com/arianneorpilla/jidoujisho/blob/main/README.md
[src-mizune]: https://github.com/finchett/Mizune/blob/main/README.md
[src-mizune-details]: https://github.com/finchett/Mizune/blob/main/docs/how-it-works.md
[src-openkoto]: https://github.com/hikariming/openkoto/blob/main/README.md
[src-openkoto-releases]: https://github.com/hikariming/openkoto/releases
[src-lector]: https://github.com/heuwels/lector/blob/master/README.md
[src-lector-site]: https://lector.dev/
[src-lector-practice]: https://lector.dev/docs/features/
[src-lector-languages]: https://lector.dev/docs/languages/


## M102 — TXT, Markdown and pasted-text reading

**Requirements**: BOK-011…BOK-014.

Implement safe bounded loose-text parsing and an explicit paste editor using the existing book reader, content-derived document identities and durable local pasted sources. Requirements and checks are specified above in SPECIFICATION/TEST before implementation. Reuse existing lookup, analysis, mining, progress and backup paths. No release/version change is implied by starting this milestone.

**Exit criteria**: T-BOK-011…T-BOK-014 logic/component/native-app cases, translated UI/errors, `cargo xtask ci`, regenerated dependency/package notices and documented remaining Markdown rendering limits.

M102 is complete in development: full CI passed 1,052 workspace/integration tests and 109 actual GUI cases in 462 seconds. See [M102 QA](qa/m102.md). The work is Unreleased on `development/m102-text-reader`; published source/binary tags are unchanged.


## Execution of the remaining roadmap (2026-11-15)

The maintainer requested development of the whole planned roadmap after M102. Execute M103–M119 consecutively, preferring shared source identities and existing reader/mining workers. Each milestone receives requirements and test cases before code, a focused validation and a commit; run full regression at integration checkpoints. Existing manual/platform exit checks remain visible. The separate scope/architecture decision inventory remains unapproved for implementation; this request accepts the listed milestone scopes and routine implementation choices, not unrelated excluded products.

| Work | State | Evidence |
| --- | --- | --- |
| M103–M119 implementation | done | From M102 commit `1107ae6` on `development/m103-m119`; merged as PR #92, source tag v2.120.0, binaries published with 2.120.0 |
| Native Windows/macOS/Android verification | pending | Maintainer confirmed Linux only for now; native Windows/macOS/Android checks remain open; cross checks alone never close M117 |
| Production signing/feed deployment | pending (maintainer's key) | `cargo xtask linux` makes the `.tar.xz` the updater installs, `cargo xtask update-manifest` writes the channel manifest; signing and uploading follow [RELEASING](RELEASING.md) once the key exists |


## M103 — Offline Mokuro manga import

**Requirements**: MNG-007…MNG-009.

Implement maintained `.mokuro` JSON and local page images, explicit scaled region targets and off-thread exact-text/crop selection. Preserve existing manga lookup, cards and progress; reject invalid volumes atomically without executing legacy viewers. See SPECIFICATION/TEST for bounds and supported formats.

**Exit criteria**: parser/path/coordinate checks, accessible region controls and actual import/lookup/mining/restart cases; fast CI and integration regression.


## M104 — Phrase vocabulary

**Requirements**: PHR-001…PHR-003.

Implement bounded independent phrase records and explicit reader/caption capture, editing, source navigation and shown TSV export through a translated notebook. Retain local records in database backups; no word-status, review-schedule or WebDAV merge changes are implied.

**Exit criteria**: real redb validation/restart/isolation checks, accessible explicit draft controls, actual-app source capture/edit/export/restart tests and fast CI.

## M105 — Typed and multiple-choice cloze

**Requirements**: CLO-001…CLO-004.

Turn user-owned phrase/context snapshots into explicitly previewed exercises. Keep Unicode-aware finite practice separate from opt-in FSRS schedules; reuse the existing algorithm and retain one memory owner per exercise. No supplied Japanese sentence bank or generated provider is assumed.

**Exit criteria**: concealed accessible prompts, exact answer/distractor checks, finite undo/progress, transactional schedule compare/undo/restart/backup and actual-app checks; fast CI and batch integration regression.

## M106 — Local sentence bank and cross-media examples

**Requirements**: SEN-001…SEN-003.

Index explicitly chosen owned book text, primary text tracks and bounded owned JSON sentence packs with real dictionary identities and original positions. Provide exact offline cross-media examples with explicit validated source navigation, provenance, deletion and shown export. External providers are optional and not enabled by this milestone.

**Exit criteria**: real dictionary and transaction/limit checks; translated accessible browser and actual cross-media/restart/source-change tests; backup and regression CI.

## M107 — Previewed batch card generation

**Requirements**: BMG-001…BMG-004.

Capture bounded explicit word/context selections, inspect effective text mappings before media extraction, and export sequentially through the existing miner. Journal operation identities before mutation and resolve unknown Anki outcomes without automatic resend. Preserve advanced single-card and pending-card flows.

**Exit criteria**: selection/preview/ordering/cancellation checks, fake-Anki unknown/duplicate/retry fault cases, actual-app batch flows, journal restart/backup and regression CI.

## M108 — Named mining profiles and composer controls

**Requirements**: MCP-001…MCP-004.

Reuse bounded credential-free TOML profiles, explicit session-only plain-text field pins and exact dictionary-record sense selections. Preserve templates, single/pending export and frozen source ownership.

**Exit criteria**: real configuration/worker/pending isolation checks, accessible translated controls, actual-app profile/pin/sense/source-change cases, fast CI and integration regression.

## M109 — Guided lookup and held secondary peek

**Requirements**: GDL-001…GDL-004.

Add explicit paused-lookup rules over installed dictionaries and a physical-key hold that temporarily reveals an existing secondary track. Preserve popup/input ownership, statuses and playback; never request translation or another source.

**Exit criteria**: exact identity/offset and delayed-source guards, accessible translated settings/actions, actual-app pause/held-key/focus/page cases and regression CI.

## M110 — Additional local document formats

**Requirements**: DOC-001…DOC-005. Dependency choices: [ADR 0010](adr/0010-document-imports.md).

Stage inert HTMLZ, bounded Unicode/legacy RTF, namespace-aware DOCX and external Poppler text-layer PDF independently. Retain original source locations and reader/analysis identities; expose helper installation explicitly without reading-time downloads.

**Exit criteria**: separate real format/limit tests, native helper fault/cancellation/setup checks, actual reader/lookup/mining/restart/isolation cases and regression CI. Native/sandboxed helper packaging remains separately verified in M117.

M110 is complete in development: full regression passed **1,102 workspace/integration tests** and **128 actual GUI cases** in **526 seconds**. Native Linux extraction used installed Poppler 26.10.0; real distribution package transactions and native/sandboxed platform packaging checks remain open. See [M110 QA](qa/m110.md). The next accepted milestone is M111 (reader modes, annotations and library text search).


## M111 — Reader modes, annotations and library text search

**Requirements**: RDR-001…RDR-004.

Add bounded local annotations (named bookmarks, highlights and notes) over original reader locations with stale detection, an in-memory library-wide literal text search through the shared document support, and explicit Pages and Sentence-focus modes for horizontal writing. Reuse validated source navigation; no WebDAV merge or new dependency.

**Exit criteria**: real redb/backup checks, search cache/limit/cancellation tests, deterministic pagination/sentence tests, accessible translated controls and actual-app annotation/search/mode/restart cases; fast CI.

M111 is complete in development: fast CI passed **1,062 tests** and both new actual-app cases passed. See [M111 QA](qa/m103-m119.md#m111--reader-modes-annotations-and-library-search). The next accepted milestone is M112 (podcast feeds and lyrics lessons).

## M112 — Podcast feeds and lyrics lessons

**Requirements**: POD-001…POD-004.

Explicit HTTPS RSS feeds with bounded inert parsing and stable episode identities, resumable offline downloads through `.part` files and HTTP ranges, SRT/WebVTT feed transcripts and imported LRC/subtitle files as sidecars, reusing audio-only playback, timed lookup, line replay and cards. No transcription, automatic refresh or streaming.

**Exit criteria**: parser/identity/limit tests, fake-host resume/fault tests, real redb/backup checks, translated accessible page and actual-app feed/download/transcript/playback/lyrics cases; fast CI.

M112 is complete in development: fast CI passed **1,071 tests** and the new actual-app podcast case passed. See [M112 QA](qa/m103-m119.md#m112--podcast-feeds-and-lyric-lessons). The next accepted milestone is M113 (portable shortcut maps).

## M113 — Portable shortcut maps

**Requirements**: KEY-008…KEY-010.

Versioned JSON export of physical-key bindings, bounded import with a preview of changes, unknown actions, invalid chords and conflicts, and apply through the existing atomic Shortcuts save; Reset unchanged.

**Exit criteria**: format/bound/conflict tests, accessible translated preview controls and an actual-app export/import/apply/restart case; fast CI.

M113 is complete in development: fast CI passed **1,076 tests** and the new actual-app case passed. See [M113 QA](qa/m103-m119.md#m113--portable-shortcut-maps). The next accepted milestone is M114 (rich MDict resources).

## M114 — Rich MDict resources

**Requirements**: DIC-036…DIC-038.

MDict HTML becomes the existing safe structured-content model; referenced `.mdd` images and sounds become dictionary media for the popup and cards; sound links play only on click.

**Exit criteria**: conversion/allowlist tests, generated `.mdx`/`.mdd` import tests with faults, popup/card media checks and an actual-app import/lookup/card case; fast CI. Real commercial MDict validation stays open (M15).

M114 is complete in development: fast CI passed **1,080 tests** and the new actual-app case passed. See [M114 QA](qa/m103-m119.md#m114--rich-mdict-resources). The next accepted milestone is M115 (study-language profiles).

## M115 — Study-language profiles

**Requirements**: LNG-001…LNG-004.

Per-language profiles (dictionaries, segmentation, readings) chosen live in General settings; per-language statuses/known words with legacy Japanese keys, filtered phrases/cloze/bank and an additive review-language table; English proven end to end beside Japanese.

**Exit criteria**: config/selection/segmentation tests, real redb isolation checks, accessible settings and an actual-app English+Japanese case with restart; fast CI.

M115 is complete in development: fast CI passed **1,085 tests** and the new actual-app English+Japanese case passed. See [M115 QA](qa/m103-m119.md#m115--study-language-profiles). The next accepted milestone is M116 (Emby media-server support).

## M116 — Emby media-server support

**Requirements**: SRV-014…SRV-016.

Emby through the shared Jellyfin-family client with Emby's `/emby` prefix, headers, per-user routes, identity and direct-play checks, against a fake Emby.

**Exit criteria**: fake-server L4 login/browse/play/expiry tests, accessible choice and an actual-app relay playback case; fast CI. Real Emby validation stays manual.

M116 is complete in development against a fake Emby: fast CI passed **1,088 tests** and the actual-app relay case passed; validation on a real Emby server remains manual. See [M116 QA](qa/m103-m119.md#m116--emby-media-server-support). The next accepted milestone is M117 (platform ports).

## M117 — Platform ports delivery

**Requirements**: PORT-003, PORT-004.

Touch gestures for the touch-first platforms (verifiable on Linux) and a per-platform status in `docs/qa/ports.md`. Native Windows/Android/macOS packaging and device checks and AnkiDroid stay open: the maintainer confirmed Linux only for now.

**Exit criteria**: recognizer/component tests and an actual-app touch case; each platform's native checks remain unchecked until run on it.

M117 is **partial**: touch gestures are implemented and checked on Linux (fast CI **1,091 tests**, actual-app touch case); native Windows/Android/macOS packaging and device checks and AnkiDroid stay open per [ports.md](qa/ports.md). The next accepted milestone is M118 (named palettes and shader presets).

## M118 — Named palettes and supported shader presets

**Requirements**: THM-001…THM-003.

Default, OLED and High-contrast palettes checked for contrast; an explicitly downloaded, pinned Anime4K v4.0.1 pack (MIT) with Fast/Quality presets through `glsl-shaders`, user mpv options winning and refusal falling back to default rendering.

**Exit criteria**: contrast tests per palette, pack verification/extraction tests, preset tests and an actual-app preset case with a local pack; fast CI.

M118 is complete in development: fast CI passed **1,093 tests**, the real pinned pack download passed as an L7 test and the actual-app preset case passed. See [M118 QA](qa/m103-m119.md#m118--named-palettes-and-shader-presets). The next accepted milestone is M119 (signed application update delivery).

## M119 — Signed application update delivery

**Requirements**: UPD-001…UPD-004. Dependency: `minisign-verify` 0.3 (MIT, §4).

Explicit update checks against a minisign-signed channel manifest pinning artifacts by size and SHA-256, rollback refusal, package-ownership detection, resumable download and a verified, atomic portable install. The production key and feed remain the maintainer's to create.

**Exit criteria**: signature/rollback/ownership/install tests with generated keys, a fake update host and an actual-app check/download/install into a portable test root; fast CI. Publishing a signed production feed stays open.

M119 is complete in development except for publishing: fast CI passed **1,100 tests** and the actual-app signed-update case passed. Creating the maintainer's minisign key, setting `PRODUCTION_KEY` and publishing signed channel manifests remain open. See [M119 QA](qa/m103-m119.md#m119--signed-application-updates).

M102–M119 are complete in development, with M117 partial (native ports and AnkiDroid) and M119's production key and signed feed unpublished. Full regression passed 1,159 workspace/integration tests and 138 actual GUI cases. See [source QA 2.120.0](qa/2.120.0.md).

## M120 — AniDB file identification

**Requirements**: MET-006. Dependency: `md4` (MIT OR Apache-2.0, already listed in §4).

From the backlog, requested on 2026-11-18 with the rest of the remaining work (D-66). "Identify by file (AniDB)" on a series hashes one of its episodes (ed2k), asks AniDB's UDP API with the user's account and then searches AniDB's titles on AniList or Jikan, reusing MET-001's choice.

**Exit criteria**: ed2k vectors, protocol tests against a fake UDP AniDB, component tests and an actual-app identification. A check against the real AniDB needs a registered client.

M120 is complete in development: the unit, L4, component and actual-app tests pass, and the full regression of [source QA 2.130.0](qa/2.130.0.md) is green. **Open**: registering Nikomiru's AniDB client and setting `CLIENT`, then a check against the real AniDB with a real file.

## M121…M125 — Speech, translation, explanation, shadowing and text from the picture

**Requirements**: INS-008, SUB-062, TRN-001, TRN-002, AIX-001, AIX-002, SHD-001, SHD-002, OCR-001. No new Rust dependency: whisper.cpp is an external program installed on request (MIT), DeepL and Claude are reached with the existing HTTP client, recording uses ffmpeg.

Asked by the maintainer on 2026-11-18 (D-71…D-76): whisper.cpp in the installer, a translation service of the agent's choice, an API integration for grammar explanations, and shadowing and OCR at the agent's discretion. Every tool works on one line, only when asked.

**Exit criteria**: unit tests of each request, score and area; L4 tests against fake DeepL and Claude APIs and of the `.tar.gz` library install; component tests of the panel and the settings; one actual-app test that reads a video's speech with a stand-in `whisper-cli`, translates, explains, shadows through ffmpeg's test microphone and reads text from the frame.

**Open**: a check with the real whisper.cpp model on a real episode, real DeepL and Anthropic keys, and a real microphone.

## M126 — Live device linking (proposed)

[ADR 0011](adr/0011-device-linking.md) proposes the computer as host on the local network, QR pairing with pinned self-signed certificates, a phone browser page first (remote, live lines, lookups and mining on the host), then hand-off and streaming. Nothing is implemented until the maintainer decides (D-76).

## M127 — Main page shelves, manga lookups and furigana

**Requirements**: VID-001, VID-002, BOK-015, MNG-010, WEB-004. No new dependency and no new library table: the video history is the library's own records of videos without a series, the links are in `config.toml`, the shelves sort books by their path.

Asked by the maintainer on 2026-11-18 (D-77).

## M128 — Manga pages read ahead, and zoom

**Requirements**: MNG-011, RDR-005, MNG-012, MNG-013, MNG-014. One new model file, comic-text-detector (GPL-3.0), fetched with the reader; no new crate; a JSON cache of pages read.

Asked by the maintainer on 2026-11-18 (D-78): OCR was still slow, so the page shown and the next should be read before the reader asks. Then (D-79): Ctrl and the wheel zoom in manga and books. Then (D-80, 2.161.0): the text found written in its place, at about its size. Then (D-81, 2.162.0): pages read further ahead within a memory set in the options, and the manga dictionary moved where it does not cover the text, remembered.

**Exit criteria**: unit tests of the blocks kept, the guessed lines, the cache and the text zoom's range; component tests of the read-ahead regions and of zooming text and manga pages; an actual-app test of the page shown and the next read ahead and clicked; an L7 check with the real detector and reader.

**Exit criteria**: unit tests of the history, the links, Mokuro's point-to-character mapping, HTML white space and ruby; component tests of the shelves, the series view, the reader header and the furigana placement; actual-app tests of a real pointer drag over a CBZ page and a one-click Mokuro lookup; screenshots of every shelf; an L7 check with the real OCR model.

## M129 — What Fushi 3 has and Nikomiru lacks

**Requirements**: LIB-014, ANK-054, SUB-063, BAK-011, BAK-012, SRV-017…SRV-022.

Asked by the maintainer on 2026-11-19 (D-83) after a comparison with Fushi 3.0–3.3: implement only what is missing and only where it makes sense. Parts, each its own release:

1. **2.170.0**: episodes marked watched or unwatched by hand (LIB-014), synced with the latest watch after the latest mark (BAK-007); the last card undone from the menu of `✓↩` (ANK-054).
2. **2.171.0**: subtitle lines edited by hand (SUB-063), kept in the library by the subtitle's own lines, never in its file.
3. **2.172.0**: backups made by themselves (BAK-011) and an encrypted sync (BAK-012).
4. **2.173.0**: Audiobookshelf servers (SRV-017…SRV-019).
5. **2.174.0**: Kavita servers (SRV-020…SRV-022), chapters read in the manga reader.

**Exit criteria**: unit, merge-property, fake-AnkiConnect and component tests for each part; the full regression green before each release.

## M130 — An Android preview

**Requirements**: PORT-005.

Asked by the maintainer on 2026-11-21 (D-84) with Windows and Linux installers in the same release. The first step of ADR 0009's Android port:

1. `crates/nikomiru-android`: the library the NativeActivity loads, running the desktop's `main` in the activity's event loop.
2. The Android layers of `nikomiru-app` (`src/android/`): folders in the app's storage, the Java VM handed to FFmpeg, links and "all files access" through JNI, the screen kept on from Java's main thread, no keyring; the Linux calls (signals, iconv, time) shared.
3. The window on EGL/GLES 3, its surface dropped and made again when the app goes to the background; Android's keys mapped to the bindings' codes; the system bars as egui's safe area; a zoom so an upright phone shows at least 560 points across.
4. The app's own file chooser (APP-003) in `nikomiru-ui`.
5. `cargo xtask android`: the APK with libmpv-android's libraries, the licenses and `SOURCES.txt`, aligned and signed; `cargo xtask ci` checks the Android build with clippy (T-PORT-006).

**Exit criteria**: the chooser's unit and kittest tests; the APK installed on an Android 15 emulator, a folder added to the library, a video with its subtitles played, the app sent to the background and back (T-PORT-007); the full regression green.

## M131 — Android: AnkiDroid, FFmpeg, keyring, a phone layout; manga reading

**Requirements**: ANK-055, PLY-024; the Android parts of the requirements on FFmpeg, the keyring and manga lines belong to their earlier milestones.

Asked by the maintainer on 2026-11-21 (D-85), after the Android preview's known limits:

1. `nikomiru_anki::bridge`: the AnkiConnect requests answered in the app on a `Store`, and `Client` talking to it at `ankidroid://`; on Android the store is AnkiDroid's content provider through JNI (`src/android/ankidroid.rs`), with a small Java provider of the card media (`packaging/android/java`, compiled into the APK's `classes.dex`).
2. `packaging/android/ffmpeg.sh`: FFmpeg 8.1.3 with LAME, Opus and libwebp for arm64-v8a and x86_64, its programs as `lib*.so` beside the app's libraries; `cargo xtask android --ffmpeg` puts them in the APK, and the app links `ffmpeg`/`ffprobe` to them at start.
3. The keyring on the Android Keystore (`src/android/keyring.rs`).
4. A narrow bar, narrow settings and wrapping first steps below 720 points.
5. Manga: a balloon whose lines have an unsure character is read whole too, and the surer character of each kept (`nikomiru_ocr::reconcile`).

**Exit criteria**: the bridge's unit tests; the narrow bar's GUI test; on the emulator with AnkiDroid, cards with their media, embedded subtitles, a scaled frame equal to Linux's, a key through the Keystore (T-ANK-055, T-PORT-008); the manga sets of 2.180.0 compared block by block; the full regression green.

## M133 — Android as the desktop

**Requirements**: PORT-006.

Asked by the maintainer on 2026-12-29 (D-87): every feature of the Linux version on Android, tried on various resolutions and screen formats.

1. `packaging/android/tools.sh`: whisper.cpp, Poppler's `pdftotext`, QuickJS and yt-dlp on Python for Android, for arm64-v8a and x86_64, from sources checked by SHA-256; `cargo xtask android` puts them in the APK with their licenses and sources.
2. `NikomiruActivity` and `KeyboardView`: the on-screen keyboard's text and composition, the clipboard, the insets, the density, the full screen, the bars' icons, the microphone, and the files, addresses and links of other apps; `src/android/activity.rs` and `touch.rs` on the native side.
3. Pages for narrow and short windows: the setup assistant, the dictionaries, the books, the reader's header, the navigation rail, the player's bar measured rather than guessed, readable subtitles, popups placed under the system's bars.
4. The symbols of Android's own symbol font.

**Exit criteria**: T-PORT-009; the full regression green. The checks on a real phone stay open (`docs/qa/ports.md`).

## M134 — Packages for every system

**Requirements**: APP-004, PORT-007.

Asked by the maintainer on 2026-12-30 (D-88, D-89).

1. "Continue watching" follows the last opening, whether the episode was watched before or not.
2. The Collection tab opens a single video; Settings → General makes Nikomiru the default player.
3. The macOS layers and `packaging/macos`; the one GitHub workflow, `macos.yml`, started by hand.
4. `packaging/debian/build.sh`, and the Arch package built from the `PKGBUILD`.

**Exit criteria**: T-APP-004, T-PORT-010; the packages install and report their version on Debian 13, Ubuntu 24.04 and Arch; the full regression green. A check on a real Mac stays open (`docs/qa/ports.md`).

## M135 — Sections, openings, cards in part

**Requirements**: SUB-064, PLY-025, ANK-056.

Approved by the maintainer on 2026-12-31 (D-90), from a backlog of missing features.

1. A measure of speech in place of loudness for SUB-018; the sections, found or made by hand, tried, kept and undone.
2. Openings and endings from the names of the chapters; AniSkip only when turned on, and only for the right season and a file of the same length.
3. The audio, the picture or the sentence of a card already in Anki made again, with the note shown first and an undo.

**Exit criteria**: T-SUB-064, T-PLY-025, T-ANK-056; the alignment measured on real episodes (`docs/qa/m135.md`); the full regression green.

## M136 — Listening line by line, words looked up

**Requirements**: SUB-065, KNW-063.

Asked by the maintainer on 2026-12-31 (D-91), from the same backlog as M135.

1. On top of the pause at the end of each line: the text only after the first listening, the line played again, playback going on by itself.
2. The words looked up, kept apart from the words met, listed in Statistics and given to a recall round; in the backups and the sync.
3. New cards in the order of frequency: **left out**, AnkiConnect does not allow it (D-91).

**Exit criteria**: T-SUB-065, T-KNW-063; the full regression green.

## M137 — The listening practice in the player

**Requirements**: SUB-066, SUB-067, STA-006.

Asked by the maintainer on 2026-12-31 (D-92).

1. A panel over the video that shows where the line is and what can be done with it, and the same choices in the subtitle menu.
2. Dictation: the line written before it is seen, right in kanji or in kana, with the pieces missed marked.
3. A goal of minutes or characters a day, today against it and the days in a row.

**Exit criteria**: T-SUB-066, T-SUB-067, T-STA-006; the full regression green.
