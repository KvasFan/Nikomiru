// SPDX-License-Identifier: GPL-3.0-only

//! What Android adds to the Linux calls (D-16, ADR 0009): the activity the
//! app runs in, the folders Android gives it, the Java VM handed to FFmpeg,
//! the programs that come in the APK, AnkiDroid's collection, the touch input,
//! and no drag and drop.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub mod activity;
pub mod ankidroid;
pub mod touch;

pub use winit::platform::android::activity::AndroidApp;

/// The activity, set once by the library's `android_main`.
static APP: OnceLock<AndroidApp> = OnceLock::new();

/// Keeps the activity for the event loop and the platform layers, sets the
/// folders the app writes to, and hands the Java VM to FFmpeg. Call it once,
/// first thing in `android_main`.
pub fn start(app: AndroidApp) {
    let files = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/local/tmp/nikomiru"));
    set_folders(&files);
    give_java_vm_to_ffmpeg(app.vm_as_ptr());
    if APP.set(app).is_err() {
        tracing::warn!("the Android activity was set twice");
    }
    follow_the_system();
    find_programs(&files);
    find_program_data(&files);
    nikomiru_anki::bridge::install(Box::new(nikomiru_anki::bridge::Dispatcher::new(
        ankidroid::AnkiDroid,
    )));
}

/// What a desktop session has in its environment: the user's language, and a
/// pictures folder other apps see (the screenshots, PLY-011).
fn follow_the_system() {
    let mut pairs = vec![(
        "XDG_PICTURES_DIR",
        "/storage/emulated/0/Pictures".to_string(),
    )];
    if let Some(language) = activity::language() {
        pairs.push(("LANG", format!("{language}.UTF-8")));
    }
    for (name, value) in pairs {
        // SAFETY: still at start, before any other thread of the app reads
        // the environment.
        unsafe { std::env::set_var(name, value) };
    }
}

/// The programs that come in the APK as libraries, and their names.
const PROGRAMS: [(&str, &str); 6] = [
    ("ffmpeg", "libffmpeg.so"),
    ("ffprobe", "libffprobe.so"),
    ("whisper-cli", "libwhisper-cli.so"),
    ("pdftotext", "libpdftotext.so"),
    ("yt-dlp", "libyt-dlp.so"),
    ("qjs", "libqjs.so"),
];

/// The programs come in the APK named as libraries, beside the app's own, the
/// one place Android lets an app run its own programs from
/// (`packaging/android/ffmpeg.sh`, `tools.sh`). Links with their real names in
/// `files/bin` point at them; that folder is `NIKOMIRU_FFMPEG` (EXT-001) and
/// the first of `PATH`, where the others are looked for.
fn find_programs(files: &Path) {
    let libraries = match with_activity(|env, activity| {
        let info = env
            .call_method(
                activity,
                jni::jni_str!("getApplicationInfo"),
                jni::jni_sig!("()Landroid/content/pm/ApplicationInfo;"),
                &[],
            )?
            .l()?;
        let dir = env
            .get_field(
                &info,
                jni::jni_str!("nativeLibraryDir"),
                jni::jni_sig!("Ljava/lang/String;"),
            )?
            .l()?;
        let dir = env.cast_local::<jni::objects::JString>(dir)?;
        dir.try_to_string(env)
    }) {
        Ok(dir) => PathBuf::from(dir),
        Err(e) => {
            tracing::warn!("the app's library folder: {e}");
            return;
        }
    };
    if !libraries.join("libffmpeg.so").is_file() {
        tracing::info!("this APK has no FFmpeg");
        return;
    }
    let bin = files.join("bin");
    let linked = std::fs::create_dir_all(&bin).and_then(|()| {
        for (name, library) in PROGRAMS {
            let link = bin.join(name);
            let _ = std::fs::remove_file(&link);
            if !libraries.join(library).is_file() {
                continue;
            }
            std::os::unix::fs::symlink(libraries.join(library), &link)?;
        }
        Ok(())
    });
    match linked {
        // SAFETY: still at start, before any other thread of the app exists.
        Ok(()) => unsafe {
            std::env::set_var("NIKOMIRU_FFMPEG", &bin);
            let mut path = bin.into_os_string();
            if let Some(old) = std::env::var_os("PATH") {
                path.push(":");
                path.push(old);
            }
            std::env::set_var("PATH", path);
        },
        Err(e) => tracing::warn!("{}: {e}", bin.display()),
    }
}

/// The data the programs of `tools.sh` read comes in the APK as archives:
/// Poppler's character maps for PDFs in Japanese without their own, and
/// Python's library with yt-dlp. Each is unpacked once for each version of the
/// app, in a folder its program is told of.
fn find_program_data(files: &Path) {
    #[cfg(target_arch = "aarch64")]
    let python = c"python-arm64-v8a.zip";
    #[cfg(not(target_arch = "aarch64"))]
    let python = c"python-x86_64.zip";
    let archives = [
        ("poppler-data", "NIKOMIRU_POPPLER_DATA", c"poppler-data.zip"),
        ("python", "NIKOMIRU_PYTHON", python),
    ];
    let mut waiting = Vec::new();
    for (name, variable, asset) in archives {
        let folder = files.join(name);
        // SAFETY: still at start, before any other thread of the app exists.
        unsafe { std::env::set_var(variable, &folder) };
        if std::fs::read_to_string(folder.join("version"))
            .is_ok_and(|v| v == env!("CARGO_PKG_VERSION"))
        {
            continue;
        }
        let bytes = app().and_then(|app| {
            let mut asset = app.asset_manager().open(asset)?;
            asset.buffer().ok().map(<[u8]>::to_vec)
        });
        match bytes {
            Some(bytes) => waiting.push((folder, bytes)),
            None => tracing::info!("this APK has no {name}"),
        }
    }
    let certificates = files.join("certificates.pem");
    // SAFETY: as above.
    unsafe { std::env::set_var("SSL_CERT_FILE", &certificates) };
    // a second or two on a phone: not before the first frame
    let spawned = std::thread::Builder::new()
        .name("program-data".into())
        .spawn(move || {
            for (folder, bytes) in waiting {
                if let Err(e) = unpack(&folder, bytes) {
                    tracing::warn!("{}: {e}", folder.display());
                }
            }
            if let Err(e) = gather_certificates(&certificates) {
                tracing::warn!("the system's certificates: {e}");
            }
        });
    if let Err(e) = spawned {
        tracing::warn!("program data thread: {e}");
    }
}

/// Unpacks an archive of the APK to `folder`; its version is written last, so
/// one cut short is unpacked again.
fn unpack(folder: &Path, bytes: Vec<u8>) -> std::io::Result<()> {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder)?;
    zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .and_then(|mut z| z.extract(folder))
        .map_err(std::io::Error::other)?;
    std::fs::write(folder.join("version"), env!("CARGO_PKG_VERSION"))
}

/// Android's certificate authorities in one file, which OpenSSL reads
/// (`SSL_CERT_FILE`, for Python): the system's folder names them in a way
/// OpenSSL has left. Written anew at each start, as the system updates them.
fn gather_certificates(to: &Path) -> std::io::Result<()> {
    let folder = [
        "/apex/com.android.conscrypt/cacerts",
        "/system/etc/security/cacerts",
    ]
    .into_iter()
    .find_map(|p| std::fs::read_dir(p).ok())
    .ok_or_else(|| std::io::Error::other("no folder of certificates"))?;
    let mut all = String::new();
    for file in folder.flatten() {
        let text = std::fs::read_to_string(file.path())?;
        // each file has the certificate, then a description of it
        if let Some(end) = text.find("-----END CERTIFICATE-----") {
            all.push_str(&text[..end]);
            all.push_str("-----END CERTIFICATE-----\n");
        }
    }
    let new = to.with_extension("new");
    std::fs::write(&new, all)?;
    std::fs::rename(&new, to)
}

/// The activity, once [`start`] has run.
pub fn app() -> Option<AndroidApp> {
    APP.get().cloned()
}

/// The folders of Nikomiru's settings, data, cache and state, all in the
/// app's own storage, named as on Linux so `Paths` finds them.
fn set_folders(files: &Path) {
    let pairs = [
        ("HOME", files.to_path_buf()),
        ("XDG_CONFIG_HOME", files.join("config")),
        ("XDG_DATA_HOME", files.join("data")),
        ("XDG_CACHE_HOME", files.join("cache")),
        ("XDG_STATE_HOME", files.join("state")),
    ];
    for (name, path) in pairs {
        if let Err(e) = std::fs::create_dir_all(&path) {
            eprintln!("nikomiru: {}: {e}", path.display());
        }
        // SAFETY: called once at start, before any other thread of the app
        // exists, so nothing reads the environment meanwhile.
        unsafe { std::env::set_var(name, &path) };
    }
    // a file `debug-log` in the app's folder turns on the debug log, as
    // `--debug` does on the desktop (Android has no command line)
    if files.join("debug-log").exists() {
        // SAFETY: as above.
        unsafe { std::env::set_var("NIKOMIRU_LOG", "debug") };
    }
}

/// FFmpeg's Android decoders and mpv's AudioTrack output reach Java through
/// the VM FFmpeg was given (`av_jni_set_java_vm`). libavcodec is loaded with
/// libmpv; without it, nothing to give.
fn give_java_vm_to_ffmpeg(vm: *mut std::ffi::c_void) {
    // SAFETY: only the type of FFmpeg's function, called below.
    type SetJavaVm = unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32;
    // SAFETY: a lookup by name in the libraries already loaded.
    let symbol = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"av_jni_set_java_vm".as_ptr()) };
    if symbol.is_null() || vm.is_null() {
        return;
    }
    // SAFETY: the symbol is FFmpeg's `int av_jni_set_java_vm(void *vm, void
    // *log_ctx)`; the VM lives as long as the process.
    let set: SetJavaVm = unsafe { std::mem::transmute(symbol) };
    // SAFETY: as above; no log context.
    let rc = unsafe { set(vm, std::ptr::null_mut()) };
    if rc != 0 {
        eprintln!("nikomiru: av_jni_set_java_vm: {rc}");
    }
}

/// Runs `act` with Java attached to this thread and the activity at hand.
pub fn with_activity<T>(
    act: impl FnOnce(&mut jni::Env<'_>, &jni::objects::JObject<'_>) -> jni::errors::Result<T>,
) -> Result<T, String> {
    let app = app().ok_or("no activity")?;
    // SAFETY: the VM pointer is the one Android gave the activity; it lives
    // as long as the process.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        let raw = app.activity_as_ptr().cast();
        // SAFETY: a global reference to the activity, kept by
        // android-activity for the life of the app.
        let activity = unsafe { jni::objects::JObject::from_raw(env, raw) };
        // the reference stays android-activity's: a `JObject` deletes nothing
        act(env, &activity)
    })
    .map_err(|e: jni::errors::Error| e.to_string())
}

/// Drag and drop: none on Android (files come from the in-app chooser).
pub mod dnd {
    use std::path::PathBuf;
    use std::sync::Arc;

    use winit::window::Window;

    /// What a drop calls with its files.
    pub type OnDrop = Arc<dyn Fn(Vec<PathBuf>) + Send + Sync>;

    /// Nothing to listen to.
    #[derive(Debug)]
    pub struct Drops;

    impl Drops {
        /// Always `None`.
        pub fn new(_window: &Window, _on_drop: OnDrop) -> Option<Self> {
            None
        }

        /// Nothing to dispatch.
        pub fn dispatch(&mut self) {}
    }

    /// Nothing to release; the shell drops it before the event loop, as on
    /// Linux.
    impl Drop for Drops {
        fn drop(&mut self) {}
    }
}
