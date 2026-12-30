// SPDX-License-Identifier: GPL-3.0-only

//! The Nikomiru binary: the event loop and its window (egui, D-13), single
//! instance and the wiring between the crates.

#![deny(unsafe_code)]

use std::process::ExitCode;
use std::sync::Arc;

use nikomiru_app::inhibit::PortalInhibitor;
use nikomiru_app::shell::{ProxyWaker, Shell, UserEvent};
use nikomiru_app::{cli, instance, logging, platform};
use nikomiru_core::{Config, ConfigError, Paths, SystemClock};
use nikomiru_library::{DictionaryManager, Library};
use nikomiru_player::{Player, PlayerEvent, VideoOutput};
use nikomiru_ui::dictionaries::{DictionaryService, Done};
use nikomiru_ui::i18n::Translator;
use nikomiru_ui::popup::Reply;
use nikomiru_ui::{Inbound, Services, Waker};
use winit::event_loop::EventLoop;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) fn main() -> ExitCode {
    let cwd = std::env::current_dir().unwrap_or_default();
    let mut imports = Vec::new();
    let options = match cli::parse(std::env::args_os().skip(1), &cwd) {
        Ok(cli::Command::Run(o)) => o,
        Ok(cli::Command::ImportDictionaries(zips)) => {
            imports = zips;
            cli::Options::default()
        }
        Ok(cli::Command::Help) => {
            print!("{}", cli::USAGE);
            return ExitCode::SUCCESS;
        }
        Ok(cli::Command::Version) => {
            println!("nikomiru {VERSION}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("nikomiru: {e}\n\n{}", cli::USAGE);
            return ExitCode::from(2);
        }
    };
    let token = platform::take_activation_token();
    #[cfg(target_os = "macos")]
    platform::macos::extend_path();

    let debug = options.debug || std::env::var("NIKOMIRU_LOG").is_ok_and(|v| v == "debug");
    let paths = Paths::from_env();
    let logs = paths.as_ref().ok().map(Paths::logs_dir);
    let _log = logging::init(logs.as_deref(), debug);
    let paths = match paths {
        Ok(p) => p,
        Err(e) => return fatal(&e),
    };
    tracing::info!("Nikomiru {VERSION}");
    // BAK-003: a backup put in place before anything opens the files
    match nikomiru_library::backup::finish(
        &paths.data_dir,
        &paths.config_file(),
        &paths.mpv_presets_dir(),
    ) {
        Ok(true) => tracing::info!("a backup was restored"),
        Ok(false) => {}
        Err(e) => tracing::error!("restoring a backup: {e}"),
    }
    if !imports.is_empty() {
        return import_dictionaries(&paths, &imports);
    }

    // APP-001
    let request = instance::Request {
        open: options.targets.clone(),
    };
    // macOS (PORT-007): the socket's folder is the app's own
    #[cfg(target_os = "macos")]
    if let Some(dir) = &paths.runtime_dir
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        tracing::warn!("{}: {e}", dir.display());
    }
    let server = match paths.socket_path() {
        None => {
            tracing::warn!("XDG_RUNTIME_DIR is not set: no single-instance check");
            None
        }
        Some(socket) => match instance::acquire(&socket, &request) {
            Ok(instance::Role::Forwarded) => {
                tracing::info!("targets handed to the running instance");
                return ExitCode::SUCCESS;
            }
            Ok(instance::Role::Primary(server)) => Some(server),
            Err(e @ instance::InstanceError::NoAnswer(_)) => return fatal(&e),
            Err(e) => {
                tracing::warn!("single-instance check unavailable: {e}");
                None
            }
        },
    };
    run(&paths, &options, server, token)
}

/// The first termination signal closes the window like the user would, so the
/// position is saved (LIB-006); a second one exits at once.
fn watch_termination_signals(waker: Arc<dyn Waker>) {
    let mut signals = match platform::catch_termination_signals() {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("termination signals: {e}");
            return;
        }
    };
    let spawned = std::thread::Builder::new()
        .name("signals".into())
        .spawn(move || {
            let mut asked = false;
            while let Some(signal) = signals.wait() {
                if asked {
                    tracing::warn!("signal {signal} again: exiting now");
                    std::process::exit(128 + signal);
                }
                tracing::info!("signal {signal}: quitting");
                waker.wake(Inbound::Quit);
                asked = true;
            }
        });
    if let Err(e) = spawned {
        tracing::warn!("signal thread: {e}");
    }
}

/// EXT-001: finds ffmpeg and ffprobe and logs what they can do, on a thread so
/// that a slow executable does not delay the window. Nothing in M1 uses them
/// yet; from M2 the result goes to the features that need it.
fn check_ffmpeg(setting: &str) {
    let search = nikomiru_media::tools::Search::from_env(setting);
    let spawned = std::thread::Builder::new()
        .name("ffmpeg-probe".into())
        .spawn(move || match nikomiru_media::tools::probe(&search) {
            Ok(tools) => {
                tracing::info!(
                    "ffmpeg {} at {} ({:?})",
                    tools.version,
                    tools.ffmpeg.display(),
                    tools.origin
                );
                for m in tools.missing_encoders() {
                    tracing::warn!(
                        "ffmpeg has no {} encoder: the {} format is disabled",
                        m.encoder,
                        m.format
                    );
                }
            }
            Err(e) => tracing::warn!("{e}: subtitle extraction and card media are disabled"),
        });
    if let Err(e) = spawned {
        tracing::warn!("ffmpeg probe thread: {e}");
    }
}

/// Logs a startup error, prints it and fails.
fn fatal(e: &dyn std::fmt::Display) -> ExitCode {
    tracing::error!("{e}");
    eprintln!("nikomiru: {e}");
    ExitCode::FAILURE
}

/// The settings, or the defaults and the error to show (ERR-001); the keys
/// whose wrong values took their defaults (SET-001).
fn load_config(paths: &Paths) -> (Config, Option<ConfigError>, Vec<String>) {
    match Config::load(&paths.config_file()) {
        Ok((config, invalid)) => {
            let unknown = config.unknown_keys();
            if !unknown.is_empty() {
                tracing::info!("settings this version does not know: {unknown:?}");
            }
            if !invalid.is_empty() {
                tracing::warn!("settings with a wrong value, used with their default: {invalid:?}");
            }
            (config, None, invalid)
        }
        Err(e) => {
            tracing::warn!("{e}");
            (Config::default(), Some(e), Vec::new())
        }
    }
}

/// `--import-dictionary`: imports into the registry and the dictionaries
/// folder, then exits (the running app must be closed: the library is locked).
fn import_dictionaries(paths: &Paths, zips: &[std::path::PathBuf]) -> ExitCode {
    let (config, ..) = load_config(paths);
    let translator =
        Translator::from_setting(&config.general.ui_language, |k| std::env::var(k).ok());
    let library = match Library::open(&paths.library_db()) {
        Ok(l) => Arc::new(l),
        Err(e) => {
            eprintln!("nikomiru: {}", translator.error(&e));
            eprintln!("nikomiru: close Nikomiru before importing from the command line");
            return ExitCode::FAILURE;
        }
    };
    let clock: Arc<dyn nikomiru_core::Clock> = Arc::new(SystemClock::new());
    let manager = match DictionaryManager::open(
        library,
        paths.dicts_dir(),
        clock,
        &config.general.study_language,
    ) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("nikomiru: {}", translator.error(&e));
            return ExitCode::FAILURE;
        }
    };
    let mut failed = false;
    for zip in zips {
        let name = zip.display();
        let replace = match manager.check(zip) {
            Ok(nikomiru_library::Check::Update { id, installed }) => {
                eprintln!("{name}: updating revision {installed}");
                Some(id)
            }
            Ok(_) => None,
            Err(e) => {
                eprintln!("{name}: {}", translator.error(&e));
                failed = true;
                continue;
            }
        };
        let cancel = nikomiru_core::Cancel::new();
        let result = manager.import(zip, replace.as_deref(), &cancel, |p| {
            eprint!(
                "\r{name}: {}/{} files, {} entries",
                p.files_done, p.files_total, p.entries
            );
        });
        eprintln!();
        match result {
            Ok(id) => {
                let info = manager
                    .list()
                    .ok()
                    .and_then(|l| l.into_iter().find(|(i, _)| *i == id));
                if let Some((_, r)) = info {
                    eprintln!(
                        "{name}: {} (revision {}) imported: {} terms",
                        r.title, r.revision, r.counts.terms
                    );
                }
            }
            Err(e) => {
                eprintln!("{name}: {}", translator.error(&e));
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Without a library there are no dictionaries: popups are empty and the
/// page says why.
struct NoDictionaries(String);

impl DictionaryService for NoDictionaries {
    fn count_book(
        &self,
        _: nikomiru_ui::book_scores::Request,
        done: nikomiru_ui::dictionaries::Done<nikomiru_ui::book_scores::Outcome>,
    ) {
        done(Err(self.0.clone()));
    }
    fn lookup(&self, _text: String, done: Done<Reply>) {
        done(Ok(Reply {
            empty: true,
            ..Reply::default()
        }));
    }
    fn list(&self) -> Result<Vec<(String, nikomiru_library::DictionaryRecord)>, String> {
        Ok(Vec::new())
    }
    fn check(&self, _zip: &std::path::Path) -> Result<nikomiru_library::Check, String> {
        Err(self.0.clone())
    }
    fn import(
        &self,
        _zip: std::path::PathBuf,
        _replace: Option<String>,
        _cancel: nikomiru_core::Cancel,
        _progress: Box<dyn Fn(nikomiru_dict::import::Progress) + Send>,
        done: Done<String>,
    ) {
        done(Err(self.0.clone()));
    }
    fn set_enabled(&self, _id: &str, _enabled: bool) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn reorder(&self, _ids: &[String]) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn delete(&self, _id: &str) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn rename(&self, _id: &str, _name: Option<String>) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn set_collapse(&self, _id: &str, _collapse: nikomiru_library::Collapse) -> Result<(), String> {
        Err(self.0.clone())
    }
    fn set_user_css(&self, _id: &str, _css: &str) -> Result<(), String> {
        Err(self.0.clone())
    }
}

fn run(
    paths: &Paths,
    options: &cli::Options,
    server: Option<instance::Server>,
    token: Option<String>,
) -> ExitCode {
    // The event loop first: the player, the instance server, the signal thread
    // and the harness all send to it; on X11 winit sets LC_CTYPE here.
    #[allow(unused_mut)]
    let mut builder = EventLoop::<UserEvent>::with_user_event();
    // Android (D-16): the loop runs in the activity `android_main` was given
    #[cfg(target_os = "android")]
    if let Some(app) = platform::android::app() {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        builder.with_android_app(app);
    }
    let event_loop = match builder.build() {
        Ok(event_loop) => event_loop,
        Err(e) => return fatal(&format!("window system: {e}")),
    };
    platform::force_c_numeric_locale();
    let proxy = event_loop.create_proxy();
    let waker: Arc<dyn Waker> = Arc::new(ProxyWaker::new(proxy.clone()));
    // macOS (PORT-007): files from the Finder come as events
    #[cfg(target_os = "macos")]
    {
        let waker = Arc::clone(&waker);
        platform::macos::follow_opened(move |target| {
            waker.wake(Inbound::Open(target));
            waker.wake(Inbound::Activate);
        });
    }

    let (mut config, config_notice, invalid) = load_config(paths);
    // a file that could not be read is never written over with the defaults
    let config_writable = config_notice.is_none();
    check_ffmpeg(&config.paths.ffmpeg);
    let translator =
        Translator::from_setting(&config.general.ui_language, |k| std::env::var(k).ok());
    let mut notices = Vec::new();
    if let Some(e) = config_notice {
        notices.push(translator.error(&e));
    }
    if !invalid.is_empty() {
        notices.push(translator.tr(
            "error-config-values",
            &[
                ("path", paths.config_file().display().to_string()),
                ("keys", invalid.join(", ")),
            ],
        ));
    }
    // MET-005: before anything takes a copy of the settings
    let secrets = Arc::new(nikomiru_core::secrets::Keeper::new(Arc::new(
        nikomiru_app::keyring::SystemKeyring,
    )));
    if config_writable {
        match secrets.open(&mut config) {
            Ok(true) => {
                if let Err(e) = config.without_secrets().save(&paths.config_file()) {
                    tracing::warn!("{e}");
                }
            }
            Ok(false) => {}
            Err(reason) => {
                tracing::warn!("the keyring: {reason}");
                notices.push(translator.tr("error-keyring", &[("reason", reason)]));
            }
        }
    }
    // a settings folder made with sudo belongs to root: saving would fail
    if let Err(e) = nikomiru_core::config::check_writable(&paths.config_dir) {
        tracing::warn!("{} cannot be written: {e}", paths.config_dir.display());
        notices.push(translator.tr(
            "error-config-dir",
            &[
                ("path", paths.config_dir.display().to_string()),
                ("reason", e.to_string()),
            ],
        ));
    }
    let library = match Library::open(&paths.library_db()) {
        Ok(library) => {
            if library.read_only() {
                tracing::warn!("library schema {} is newer: read-only", library.schema());
                notices.push(translator.tr("error-library-read-only", &[]));
            }
            Some(Arc::new(library))
        }
        Err(e) => {
            tracing::error!("{e}");
            notices.push(translator.error(&e));
            None
        }
    };
    // the dictionaries need the registry in the library (DIC-021)
    let dictionaries = library.as_ref().and_then(|library| {
        let clock: Arc<dyn nikomiru_core::Clock> = Arc::new(SystemClock::new());
        match DictionaryManager::open(
            Arc::clone(library),
            paths.dicts_dir(),
            clock,
            &config.general.study_language,
        ) {
            Ok(m) => {
                // LNG-001: the active profile's dictionaries and segmentation
                let profile = config.language_profile();
                m.set_profile(
                    &config.general.study_language,
                    profile.dictionaries,
                    profile.segmentation == "words",
                );
                library.set_active_language(&config.general.study_language);
                Some(Arc::new(m))
            }
            Err(e) => {
                tracing::error!("{e}");
                notices.push(translator.error(&e));
                None
            }
        }
    });

    let sink = waker.clone();
    let player = match Player::new(VideoOutput::RenderApi, move |e| {
        // the decoders of the last file are gone: what they freed goes back
        // to the system (T-REL-003)
        if e.value == PlayerEvent::FileLoaded {
            platform::release_free_memory();
        }
        sink.wake(Inbound::Player(e))
    }) {
        Ok(player) => player,
        Err(e) => {
            tracing::error!("{e}");
            eprintln!("nikomiru: {}", translator.error(&e));
            return ExitCode::FAILURE;
        }
    };
    let inhibitor = PortalInhibitor::start(translator.tr("inhibit-reason", &[]));
    // SET-003: the system theme follows the desktop's
    #[cfg(target_os = "linux")]
    {
        let waker = Arc::clone(&waker);
        nikomiru_app::appearance::follow(nikomiru_app::dbus::Connection::session, move |dark| {
            waker.wake(Inbound::SystemTheme(dark));
        });
    }
    // Android (PORT-006): the theme too, with what the activity says
    #[cfg(target_os = "android")]
    {
        use platform::android::activity;
        waker.wake(Inbound::SystemTheme(activity::is_dark()));
        let proxy = std::sync::Mutex::new(proxy.clone());
        activity::listen(move |event| {
            if let Ok(proxy) = proxy.lock() {
                let _ = proxy.send_event(UserEvent::Activity(event));
            }
        });
    }
    #[cfg(windows)]
    {
        let waker = Arc::clone(&waker);
        platform::follow_theme(move |dark| waker.wake(Inbound::SystemTheme(Some(dark))));
    }
    // one model for the pages and the graphic subtitles (SUB-028)
    let ocr = nikomiru_app::ocr::OcrWorker::with_cache(
        paths.ocr_model_dir(),
        paths.cache_dir.join("manga-pages"),
    );
    let subtitle_source = nikomiru_app::subtitles::Loader::start(
        translator.clone(),
        config.paths.ffmpeg.clone(),
        paths.cache_dir.join("subtitles"),
        ocr.shared(),
        library.clone(),
    );
    let max_results = Arc::new(std::sync::atomic::AtomicUsize::new(
        config.lookup.max_results,
    ));
    let mining_dir = paths.cache_dir.join("mining");
    let anki = nikomiru_app::anki::Anki::start(nikomiru_app::anki::Parts {
        config: config.anki.clone(),
        ffmpeg: config.paths.ffmpeg.clone(),
        translator: translator.clone(),
        dictionaries: dictionaries.clone(),
        max_results: Arc::clone(&max_results),
        cache_dir: mining_dir.clone(),
        library: library.clone(),
        review_dir: paths.review_dir(),
        later_dir: paths.later_dir(),
        clock: Arc::new(SystemClock::new()),
    });
    let online = nikomiru_app::online::Online::start(nikomiru_app::online::Parts {
        online: config.online.clone(),
        network: config.network.clone(),
        language: config.general.study_language.clone(),
        subtitles_dir: paths.subtitles_dir(),
        web_dir: paths.data_dir.join(nikomiru_library::backup::WEB),
        translator: translator.clone(),
    });
    // SPECIFICATION §6.13
    let servers = nikomiru_app::servers::Servers::start(nikomiru_app::servers::Parts {
        servers: config.servers.clone(),
        proxy: config.network.proxy.clone(),
        device_id: config.network.device_id.clone(),
        plex_tv_url: config.online.plex_tv_url.clone(),
        subtitles_dir: paths.subtitles_dir(),
        covers_dir: paths.cache_dir.join("servers"),
        translator: translator.clone(),
    });
    // SPECIFICATION §6.14
    let sync = nikomiru_app::sync::SyncWorker::start(nikomiru_app::sync::Parts {
        sync: config.sync.clone(),
        proxy: config.network.proxy.clone(),
        device_id: config.network.device_id.clone(),
        library: library.clone(),
        data_dir: paths.data_dir.clone(),
        presets_dir: paths.mpv_presets_dir(),
        translator: translator.clone(),
        clock: Arc::new(SystemClock::new()),
        start_config: Some(Box::new(config.clone())),
    });
    // LIB-002…LIB-012
    let catalog: Box<dyn nikomiru_ui::catalog::LibraryService> = match &library {
        Some(library) => Box::new(nikomiru_app::catalog::Catalog::start(
            nikomiru_app::catalog::Parts {
                library: library.clone(),
                ffmpeg: config.paths.ffmpeg.clone(),
                cache_dir: paths.cache_dir.clone(),
                translator: translator.clone(),
                clock: Arc::new(SystemClock::new()),
                review_dir: paths.review_dir(),
            },
        )),
        None => Box::new(nikomiru_ui::catalog::NoLibrary(
            translator.tr("error-library-unavailable", &[]),
        )),
    };
    // AUD-001…AUD-008
    let word_audio =
        nikomiru_app::word_audio::WordAudioWorker::start(nikomiru_app::word_audio::Parts {
            config: config.word_audio.clone(),
            proxy: config.network.proxy.clone(),
            cache_dir: paths.cache_dir.join("audio"),
            ao: config.player.mpv_options.get("ao").cloned(),
            translator: translator.clone(),
        });
    let no_dictionaries = translator.tr("error-dict-unavailable", &[]);
    let ffmpeg_setting = config.paths.ffmpeg.clone();
    // INS-001…INS-006
    let setup = nikomiru_app::setup::Setup::start(nikomiru_app::setup::Parts {
        proxy: config.network.proxy.clone(),
        cache_dir: paths.cache_dir.join("setup"),
        audio_dir: paths.data_dir.join("audio"),
        tools_dir: paths.data_dir.join("tools"),
        model_dir: paths.ocr_model_dir(),
        speech_dir: paths.speech_model_dir(),
        tool_catalog: nikomiru_online::setup::tools::catalog(),
        manifest_urls: nikomiru_app::setup::Parts::manifest_urls(),
        translator: translator.clone(),
        catalog: nikomiru_online::setup::catalog::catalog(),
    });
    let book_support: Arc<dyn nikomiru_books::documents::Support> = Arc::new(
        nikomiru_app::document_support::NativeSupport::new(config.paths.pdftotext.clone()),
    );
    let services = Services {
        book_support: Arc::clone(&book_support),
        player: player.handle(),
        config,
        library,
        translator: translator.clone(),
        lookup_limit: Arc::clone(&max_results),
        logs_dir: paths.logs_dir(),
        clock: Box::new(platform::LocalClock::default()),
        notices,
        inhibitor: Box::new(inhibitor),
        subtitle_source: Box::new(subtitle_source),
        dictionaries: match dictionaries {
            Some(manager) => Box::new(
                nikomiru_app::dictionaries::Dictionaries::start_with_support(
                    manager,
                    translator.clone(),
                    Arc::clone(&max_results),
                    paths.cache_dir.join("episode-scores"),
                    Arc::clone(&book_support),
                ),
            ),
            None => Box::new(NoDictionaries(no_dictionaries)),
        },
        screenshots_dir: paths.screenshots_dir(),
        text_dir: paths.data_dir.join("text"),
        anki: Box::new(anki),
        online: Box::new(online),
        web_video: Box::new(nikomiru_app::web_video::Worker::start(translator.clone())),
        servers: Box::new(servers),
        sync: Box::new(sync),
        hooker: Box::new(nikomiru_app::hooker::HookerWorker::default()),
        ocr: Box::new(ocr),
        setup: Box::new(setup),
        assist: Box::new(nikomiru_app::assist::Assist::new(
            translator.clone(),
            paths.data_dir.join("tools"),
            paths.speech_model_dir(),
            paths.cache_dir.join("speech"),
        )),
        updates: Box::new(nikomiru_app::updates::Updater::new(
            paths.data_dir.clone(),
            translator.clone(),
        )),
        catalog,
        word_audio: Box::new(word_audio),
        // PLY-014
        thumbnails: Box::new(nikomiru_app::thumbnails::ThumbnailWorker::start(
            ffmpeg_setting,
            paths.cache_dir.join("thumbnails"),
        )),
        subtitles_dir: paths.subtitles_dir(),
        mpv_presets_dir: paths.mpv_presets_dir(),
        user_mpv_conf: paths.user_mpv_conf(),
        config_file: paths.config_file(),
        secrets,
        mining_dir,
        config_writable,
    };
    let instance = server.map(|server| {
        let waker = waker.clone();
        server.serve(move |request| {
            if let Some(target) = request.open.into_iter().next() {
                waker.wake(Inbound::Open(target));
            }
            waker.wake(Inbound::Activate);
        })
    });
    match options.targets.first() {
        Some(target) => waker.wake(Inbound::Open(target.clone())),
        None => waker.wake(Inbound::ShowLibrary),
    }
    watch_termination_signals(waker.clone());
    #[cfg(feature = "test-harness")]
    if let Some(socket) = &options.harness {
        nikomiru_app::harness::start(socket);
    }

    let mut shell = Shell::new(&player, services, proxy, waker, token);
    let code = match event_loop.run_app(&mut shell) {
        Ok(()) => shell.code,
        Err(e) => {
            tracing::error!("event loop: {e}");
            1
        }
    };
    // Shutdown order (SPECIFICATION §5.2.2 #7): mpv's render context, the window
    // and the session went when the loop ended (`Shell::exiting`); the services of
    // a window that never opened go with the shell; then the mpv core.
    drop(shell);
    player.shutdown();
    drop(instance);
    tracing::info!("exit {code}");
    ExitCode::from(code)
}
