<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg">
    <img src="assets/brand/logo-light.svg" alt="Nikomiru logo" width="128" height="128">
  </picture>
</p>

<h1 align="center">Nikomiru</h1>

<p align="center"><b>A video player for learning Japanese from the anime and series you watch.</b></p>

<p align="center">
  Click a word in the subtitles, read it in your Yomitan dictionaries with pitch accent and frequencies,
  and make an Anki card with the sentence, the frame and the audio of the line in one click.
  Written in Rust, with mpv for playback.
</p>

<p align="center">
  <a href="https://github.com/KvasFan/Nikomiru/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/KvasFan/Nikomiru?style=flat-square&label=latest%20release&color=6aa0ff"></a>
  <a href="https://github.com/KvasFan/Nikomiru/releases/latest"><img alt="Release date" src="https://img.shields.io/github/release-date/KvasFan/Nikomiru?style=flat-square&label=released&color=1e2a44"></a>
  <a href="https://github.com/KvasFan/Nikomiru/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/KvasFan/Nikomiru/total?style=flat-square&label=downloads&color=1e2a44"></a>
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-1e2a44?style=flat-square&logo=rust">
  <img alt="Runs on Linux (Wayland · X11)" src="https://img.shields.io/badge/runs%20on-Linux%20(Wayland%20%C2%B7%20X11)-1e2a44?style=flat-square&logo=linux&logoColor=white">
  <img alt="Previews for Windows and Android" src="https://img.shields.io/badge/preview-Windows%20%C2%B7%20Android-1e2a44?style=flat-square">
  <img alt="License GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-1e2a44?style=flat-square">
</p>

<p align="center">
  <img src="docs/images/popup.png" alt="Nikomiru playing a video: the word 食べ in the subtitle was clicked, and the dictionary popup shows 食べる with its conjugation, frequency, pitch accent and meaning">
  <br>
  <sub>A click on 食べ in 食べました: the popup finds 食べる through the conjugation, with its frequency, pitch accent and meaning. Project-made video and test dictionaries.</sub>
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#why-nikomiru">Why Nikomiru</a> ·
  <a href="#what-works-today">What works today</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#license-and-credits">License and credits</a>
</p>

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/images/popup-card-menu.png" alt="The popup after a card was made: the card button shows a check mark, and its menu offers Overwrite, Open in Anki and Add anyway"><br><sub>The card is in Anki: overwrite it, open it in Anki or add another.</sub></td>
    <td width="50%"><img src="docs/images/subtitle-list.png" alt="The subtitle list beside the video, with a search field and the current line highlighted"><br><sub>The subtitle list: search, jump to a line, click its words too.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/online-search.png" alt="The online subtitles page with three results from Jimaku and a Use button on each"><br><sub>Subtitles found online, the Japanese ones of the episode first.</sub></td>
    <td width="50%"><img src="docs/images/settings-services.png" alt="Settings, Subtitle services tab: Jimaku and OpenSubtitles ticked and ordered, with their keys, the automatic subtitles and the proxy"><br><sub>Settings: the subtitle services to use, in your order.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/settings-player.png" alt="Settings, Player tab: presets, the mpv.conf in use as editable text, and the rendering controls"><br><sub>Settings: the mpv options as <code>mpv.conf</code> text and as controls.</sub></td>
    <td width="50%"><img src="docs/images/anki-settings.png" alt="Settings, Anki tab: the AnkiConnect address, deck, note type and the template of each field"><br><sub>Settings: the Anki deck, note type and fields (Lapis ready).</sub></td>
  </tr>
</table>

## Why Nikomiru

- **Every word is clickable.** Nikomiru draws the subtitles itself (SRT, ASS, WebVTT, embedded tracks), so any character can be looked up; mpv draws only the video. Image subtitles of Blu-rays (PGS) and DVDs (VobSub) are read as text on your computer, so they can be clicked too.
- **Words you know, words you don't.** Mark each word new, learning, known or ignored from the popup, or take them from your Anki decks and from word lists. Subtitles, EPUB and web pages underline what you don't know yet; episodes and the chapter being read show how much you understand, with their words listed by frequency and several marked known at once.
- **Choose before watching.** The episode list scores local external and embedded text subtitles, with the same saved track and preferred languages as playback.
- **Your Yomitan dictionaries.** Import the same ZIP files as Yomitan: terms, kanji, frequencies and pitch accent, with conjugations undone as Yomitan does.
- **One-click Anki cards.** A Lapis card with the word in the sentence, the frame, the audio of the line and a link that reopens the scene; Ctrl+Enter from the keyboard. Anki closed? Keep the cards for later and send them all when it is open. The setup assistant gets dictionaries, word audio and Anki ready on the first start. No Anki? The cards can stay in Nikomiru and come back on its own review.
- **Subtitles that fit.** Files next to the video are found also by episode; the missing ones come from Jimaku or OpenSubtitles, by hand or by themselves; an offset is found from the audio; a second subtitle (a translation) can sit above the first.
- **mpv as you like it.** Your `mpv.conf` loads with a preview of every line, presets switch in one click, and the options apply without reloading the file.
- **Private by default.** Nothing goes online unless you ask; keys stay in a file only you can read, never in the logs.

## What works today

[![Latest release](https://img.shields.io/github/v/release/KvasFan/Nikomiru?style=flat-square&label=latest%20release&color=6aa0ff)](https://github.com/KvasFan/Nikomiru/releases/latest) The [latest release](https://github.com/KvasFan/Nikomiru/releases/latest) lists what is new and has packages for Linux x86_64 (a Flatpak, a `.deb` for Debian and Ubuntu, an Arch package, native archives); an app for Macs with Apple silicon (a preview; its file will be added to the release once GitHub has a Mac to build it on); an MSI installer and a portable ZIP for Windows x86_64 (a preview, checked under Wine); and an APK for Android 9 and later (a preview, checked on an emulator: the library, its own file chooser, videos with clickable and embedded subtitles, cards into AnkiDroid with their audio and picture, keys in the Android Keystore and a player bar made for an upright phone). The interface follows Fushi 3's Material 3 Expressive: surfaces tinted by the accent, pill-shaped controls, a navigation rail with icons in the library and in the settings. Manga pages are read ahead and their text written over the balloons at the original's size, every column read on its own and clickable like a subtitle; the layout is checked page by page on four volumes of Kaiji and Nana. Episodes can be marked watched by hand, the last Anki card undone and subtitle lines edited; backups are automatic, the sync can be encrypted, and Audiobookshelf and Kavita servers are supported. The main page is in tabs (collection, videos with a history and saved links, books, manga, websites), subtitles are generated from the speech with whisper.cpp, and line tools translate (DeepL), explain (Claude), shadow and read text from the picture. What changed in each version is in the [CHANGELOG](CHANGELOG.md); the status of each area follows the [ROADMAP](docs/ROADMAP.md).

Books also read local HTMLZ, RTF, DOCX and text-layer PDF files in Books (M110). PDF needs installed Poppler `pdftotext`; Setup can explicitly reuse it or offer a supported Linux system-package installation. See the [document guide](docs/guide/en.md#additional-local-documents-m110-development) for supported structures and limits.

It also adds local bookmarks, highlights and notes, a search through the text of every added book and Pages/Sentence reading modes (M111); see the [guide](docs/guide/en.md#annotations-library-search-and-reading-modes-m111-development). Podcasts can be added by RSS feed and listened to offline with transcripts or your own LRC/subtitle text (M112). Shortcut maps can be exported and imported with a preview (M113). MDict dictionaries keep rich definitions with `.mdd` pictures and sounds (M114). Other study languages, such as English, get their own profile and separate study data (M115). Emby servers join Jellyfin and Plex (M116). A series can be identified from one of its files through AniDB with your AniDB account (M120). Touchscreens can swipe to seek and turn pages (M117); Windows, Android and macOS are previews not yet checked on a real Windows, phone or Mac (see `docs/qa/ports.md`). OLED and high-contrast palettes and optional Anime4K shader presets are available (M118). Explicit signed updates for portable installs are implemented, but no signed feed is published yet (M119). Subtitles can be generated from an episode's speech on your computer with whisper.cpp, installed by the setup assistant (M121). The player's line tools translate a line with DeepL (M122) or explain it with Claude (M123) using your own API keys, record and score your shadowing (M124), and read burned-in text from the picture for lookups (M125); see the [guide](docs/guide/en.md#line-tools-speech-translation-explanation-shadowing-and-text-from-the-picture-m121m125-development).

| Area | Status |
|---|---|
| Player: open, play, seek, speed, tracks, chapters, fullscreen, resume, screenshots | Works; the manual checklist on Wayland and X11 is still open (M1) |
| Subtitles: SRT, ASS, WebVTT, embedded tracks, encodings, list, blur, offset | Works (M2) |
| Dictionaries: Yomitan import, lookup with deinflection, popup with pitch accent and frequencies | Works with the project's test dictionaries; the comparison with Fushi on real dictionaries is still open (M3) |
| Mining to Anki: Lapis cards with sentence audio, frame and a link back to the scene | Works against a simulated AnkiConnect; not yet checked with a real Anki and AnkiDroid (M4) |
| Online subtitles: Jimaku and OpenSubtitles, by hand or automatic; alignment with the audio; secondary subtitle | Works against simulated services; not yet checked with real keys (M4b) |
| mpv options: controls, `mpv.conf` presets, import and export | Works (M4b) |
| Library, word audio (also from a local `android.db`) | Works with project-made files; a real library of hundreds of episodes is still to be checked by hand (M5) |
| Statistics, the full settings (themes, languages, shortcuts), cards made by hand, the keyboard alone | Works (M6) |
| Series identified online (AniList, Jikan); Jimaku by AniList id | Works against simulated services and the real AniList (M7) |
| Media servers: Jellyfin and Plex, in a tab of their own, played with subtitles, lookups and cards | Works with a real Jellyfin; Plex only against a simulated server (M11) |
| Backup to a file, sync of progress, statistics and cards through WebDAV | Works with a real Nextcloud (M12) |
| Advanced ASS, screenshots with subtitles | Works; real typeset fansubs still to compare with libass (M13) |
| Texthooker for visual novels, with lookups and cards of text only | Works with a simulated hooker (M14) |
| StarDict, DSL and MDict dictionaries, their definitions as plain text | StarDict works with a real dictionary; DSL and MDict only on files made by the tests (M15) |
| Books: EPUB with furigana and pictures, vertical or horizontal, lookups and cards of text only | Works with a real EPUB; a book with furigana still to check (M16) |
| Audiobooks: sound with timed text (LRC, SRT, VTT, ASS), read along in the list or in their EPUB, cards with the sound of the line | Works with a file made by the tests; a real audiobook still to check (M16) |
| Manga: CBZ, a balloon read on this computer by a model fetched on request, lookups, cards with the part of the page | Works; the real model was tried on computer-set text, real pages still to check (M16) |
| Words in the subtitles: the words already in Anki underlined, readings over the kanji, ← → word by word | Works with the project's test dictionaries; to check with JMdict (M9) |
| Moving pictures: a card's picture as the animated sentence (WebP, AVIF), thumbnails over the progress bar | Works against a simulated AnkiConnect; to check in Anki and AnkiDroid (M10) |
| Web pages read as books: an address typed on the Books page, or an HTML file, with lookups and cards | Works with pages made by the tests; real sites still to check (M18) |
| Review in Nikomiru: cards kept without Anki, brought back with FSRS on the Library page, synced with their media, with statistics | Works; the sync of the review against the simulated WebDAV only (M17) |
| Progressive graphic subtitle OCR: PGS, embedded DVD/DVB and explicit external VobSub pairs | Works with generated media; real broadcast/DVD comparisons remain manual (M25–M27, M41) |
| Book/series/episode vocabulary, comprehension filtering, exports and encounter history management | Automated worker/GUI checks; real book/series and two-device reset comparisons remain manual (M28–M40, M42–M44) |
| Packages (AUR, Flatpak) | Built and checked; publishing on the AUR and Flathub follows (M8) |

Condensed episode audio can be exported to Opus or MP3, with chapters for the subtitle lines, from the subtitle menu or the library's episode and series menus. Settings → General → Playback can also speed through long gaps between lines.

**Open web video** on the Library page or player bar opens a video page with the user's own `yt-dlp`, including its uploaded or automatic text subtitles. A page URL can also be dropped or passed on the command line. Set the executable in Settings → Advanced if it is not on PATH. This supports on-demand direct HTTP media and separate audio/video streams; live, DRM and segmented-only streams are outside this release.

With word colours enabled, **Analyse** in the Books list counts comprehension across a whole local EPUB or saved web page before opening it. **Refresh** rereads the source; shared word statuses update retained scores without changing reading progress.

With word colours enabled, **Analyse** below a series card combines episode comprehension and shows subtitle-source coverage. Statistics also keeps the distinct new words encountered per episode during playback; later status changes preserve that history, including across backups and sync.

## Quick start

The [user guide](docs/guide/en.md) ([in Italian](docs/guide/it.md)) covers everything below in more detail. On Arch Linux, `packaging/aur/PKGBUILD` builds a package (`makepkg -si`).

You need Rust through `rustup` (the version is pinned in `rust-toolchain.toml`) and these system libraries: libmpv ≥ 0.37, FFmpeg ≥ 6, OpenGL with EGL (Mesa or NVIDIA's driver), the Wayland or X11 client libraries and libxkbcommon, fontconfig, OpenSSL 3 and a font with Japanese glyphs (for example Noto Sans CJK). Building also needs the development files of libmpv and OpenSSL, and `pkg-config`.

```sh
git clone https://github.com/KvasFan/nikomiru.git
cd nikomiru
cargo xtask install            # release build into ~/.local/bin, with the desktop entry
nikomiru path/to/episode.mkv
```

`cargo xtask install` also registers Nikomiru for `nikomiru://` links, so the link in a card opens its scene. To try it without installing: `cargo run --release -p nikomiru-app -- path/to/episode.mkv`.

Then:

1. **Dictionaries**: 📚 in the bar → import your Yomitan dictionaries (JMdict, a frequency and a pitch accent dictionary). Nikomiru ships none.
2. **Anki**: install the [AnkiConnect](https://ankiweb.net/shared/info/2055492159) add-on in Anki and keep Anki open. In Nikomiru, ⚙ → Anki → "Create Lapis deck", or choose your own deck and note type.
3. **Online subtitles** (optional): ⚙ → Subtitle services → tick the services, paste a free [Jimaku](https://jimaku.cc) key and/or an [OpenSubtitles](https://www.opensubtitles.com) consumer key.

Logs are in `~/.local/state/nikomiru/logs/`.

## Architecture

A Cargo workspace of 11 crates: pure logic (`nikomiru-core`, `-text`, `-dict`, `-subs`, `-anki`, `-library`, `-online`), the programs it drives (`nikomiru-media` for ffmpeg, `nikomiru-player` for libmpv), the egui interface (`nikomiru-ui`) and the binary (`nikomiru-app`). mpv draws the video with its OpenGL render API into the window under the interface; workers on their own threads talk to Anki, the online services and ffmpeg, so the interface never waits. See [SPECIFICATION §5](docs/SPECIFICATION.md#5-architecture) and the [architecture decisions](docs/adr/).

| Document | Contents |
|---|---|
| [docs/SPECIFICATION.md](docs/SPECIFICATION.md) | Purpose, licenses, architecture, requirements, decisions and risks |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Milestones through M119 (native ports and the signed feed open), exit criteria and the six-project feature comparison |
| [docs/TEST.md](docs/TEST.md) | Test strategy, fixtures, conformance with Fushi, case catalog |
| [docs/adr/](docs/adr/) | Architecture decisions with the spike measurements |

### Development

```sh
cargo install --locked cargo-deny
cargo install --locked cargo-about --features cli
```

| Command | What it does |
|---|---|
| `cargo xtask ci` | fmt, clippy `-D warnings`, architecture checks, interface strings, licenses (`cargo deny`), traceability, tests |
| `cargo xtask ci --full` | as above, plus fixtures, L4/L5 tests, the offline build, the release build, the GUI end-to-end tests (L6, in an off-screen `kwin_wayland` on a private `dbus-daemon`; the accessibility test also needs at-spi2-core) and `THIRD_PARTY_LICENSES.html` |
| `cargo xtask fixtures [--large] [--perf]` | generates test media and dictionaries in `target/fixtures/` (requires `ffmpeg`) |
| `cargo xtask trace` | requirements ↔ tests ↔ milestones matrix in `target/trace.md` |
| `cargo xtask about` | generates `target/THIRD_PARTY_LICENSES.html` |
| `cargo xtask coverage` | line coverage of the logic crates with `cargo-llvm-cov`, at least 80% each |
| `packaging/debian/build.sh <folder>` | the `.deb`, in a container |
| `cargo xtask flatpak` | the Flatpak of the last commit (`packaging/flatpak`), into `target/nikomiru.flatpak` |
| `cargo xtask check-i18n` | every interface string used and translated, no untranslated text in the views |
| `cargo xtask install [--prefix DIR]` | builds the release binary into `DIR/bin` (default `~/.local`) and installs the desktop entry |

The screenshots on this page come from the GUI harness: `NIKOMIRU_SCREENSHOTS=<folder> cargo test -p nikomiru-app --features test-harness --test e2e -- --include-ignored screenshots_of_the_interface`.

## Roadmap

0.1.0 brought mining to Anki (M4) and online subtitles with the mpv presets (M4b), 0.2.0 the library and word audio (M5), 0.3.0 statistics, the full settings, cards made by hand and the keyboard alone (M6), 0.4.0 series identified online (M7), 1.0.0 stabilization and packages (M8), with the words in the subtitles (M9) and the moving pictures (M10), 1.5.0 media servers, backup and sync, advanced ASS, a texthooker, more dictionary formats and books (M11–M15, the books of M16); what is left is the checks by hand of each milestone. 1.6.0 brought vertical writing and pictures to books, 1.7.0 audiobooks, 2.0.0 manga (D-12, D-28), 2.1.0 video cards, 2.2.0 the interface in Japanese, 2.3.0 keys in the system keyring, 2.4.0 a review of its own (M17), 2.5.0 the review in the sync, 2.6.0 web pages read as books (M18), 2.7.0 the review's statistics, 2.8.0 its cards listed, 2.9.0 audiobooks read along in their book, 2.10.0 a look after GNOME's Adwaita. 2.120.0 brought a Windows preview, 2.180.0 an Android preview (D-16, D-84) and 2.181.0 AnkiDroid cards, FFmpeg and the keyring on Android (D-85); macOS needs Apple hardware to build on. The details are in the [ROADMAP](docs/ROADMAP.md).

## Downloads

[![Latest release](https://img.shields.io/github/v/release/KvasFan/Nikomiru?style=flat-square&label=latest%20release&color=6aa0ff)](https://github.com/KvasFan/Nikomiru/releases/latest)

The [latest release](https://github.com/KvasFan/Nikomiru/releases/latest) has these files, where `<version>` is the number above:

| System | File | Status |
|---|---|---|
| Linux x86_64 | `nikomiru-<version>-x86_64.flatpak` | Any distribution with Flatpak: `flatpak install --user ./nikomiru-<version>-x86_64.flatpak` |
| Linux x86_64 | `nikomiru-<version>-linux-x86_64-glibc…-openssl….tar.xz` (and `.tar.gz`) | Native, for current Arch/CachyOS-like systems with libmpv; FFmpeg from the system |
| Debian 13, Ubuntu 24.04 and later, amd64 | `nikomiru_<version>-1_amd64.deb` | `sudo apt install ./nikomiru_<version>-1_amd64.deb` |
| Arch Linux | `nikomiru-<version>-1-x86_64.pkg.tar.zst` | `sudo pacman -U nikomiru-<version>-1-x86_64.pkg.tar.zst` |
| Arch Linux | `PKGBUILD` | Builds the tagged source with `makepkg -si`; on the AUR soon (D-5) |
| Windows 10/11 x86_64 | `nikomiru-<version>-windows-x86_64.msi` / `.zip` | Preview: installer or portable, with libmpv and FFmpeg; checked under Wine, not yet on a real Windows |
| macOS 15+ (Apple silicon) | `nikomiru-<version>-macos-arm64.dmg` | Preview, file not published yet: not signed with an Apple certificate, so confirm the first start in System Settings → Privacy & Security; not yet tried on a real Mac |
| Android 9+ (arm64, x86_64) | `nikomiru-<version>-android.apk` | Preview: checked on an emulator, not yet on a phone; cards go to AnkiDroid ([guide](docs/guide/en.md#android-preview)) |
| Source | `nikomiru-<version>-source.tar.gz` | `cargo xtask install` builds and installs it |

## License and credits

[GPL-3.0-only](LICENSE). Nikomiru is a Rust rewrite of [Fushi](https://github.com/hajisensai/Fushi) and derives from GPL-3.0 code: Fushi, [Yomitan](https://github.com/yomidevs/yomitan) (deinflection tables), hoshidicts and the [Lapis](https://github.com/donkuri/lapis) note type, whose templates ship unchanged in `assets/anki/lapis/`. The logo and icons are original works of the project, under the same license.

Reading manga uses [manga-ocr](https://github.com/kha-white/manga-ocr) by kha-white (Apache-2.0), a model trained on the [Manga109-s](https://huggingface.co/datasets/hal-utokyo/Manga109-s) dataset, as an [ONNX export](https://huggingface.co/onnx-community/manga-ocr-base-ONNX). It is not part of Nikomiru: it is fetched only if you ask for it.

The allowed dependencies are MIT, Apache-2.0, GPL and LGPL, with a few permissive exceptions documented in [SPECIFICATION §3](docs/SPECIFICATION.md#3-licenses) and checked by `cargo deny`; `cargo xtask about` lists them all in `THIRD_PARTY_LICENSES.html`.

Nikomiru was called Anikoto until 2026-10-19 (decision D-11).
