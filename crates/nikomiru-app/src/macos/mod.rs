// SPDX-License-Identifier: GPL-3.0-only

//! What is macOS's own beside the Unix calls it shares with Linux (ADR 0009,
//! PORT-007): the files the Finder hands over, the default player, the
//! folders of Homebrew's programs. `unsafe` is allowed here (ARC-011).

use std::ffi::c_void;
use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSApplication, NSApplicationDelegate};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL};

/// The bundle's identifier (`packaging/macos/Info.plist`).
pub const BUNDLE_ID: &str = "io.github.kvasfan.Nikomiru";

/// Where Homebrew puts its programs, on Apple silicon and on Intel.
const HOMEBREW: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

/// Adds Homebrew's folders to `PATH`: an app started from the Finder gets
/// only the system's, and yt-dlp, whisper.cpp or Poppler are looked for in
/// `PATH`. MUST run before any other thread exists.
pub fn extend_path() {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    for dir in HOMEBREW.map(PathBuf::from) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    if let Ok(path) = std::env::join_paths(dirs) {
        // SAFETY: called at the start of `main`, before any thread is
        // spawned, so nothing reads the environment concurrently.
        unsafe { std::env::set_var("PATH", path) };
    }
}

/// What the delegate calls with a file's path or an address.
type OnOpen = Box<dyn Fn(String)>;

define_class!(
    // SAFETY: `NSObject` asks nothing of its subclasses, and `Delegate` does
    // not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "NikomiruDelegate"]
    #[ivars = OnOpen]
    struct Delegate;

    // SAFETY: `NSObjectProtocol` asks nothing more.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the method has the signature AppKit documents.
    unsafe impl NSApplicationDelegate for Delegate {
        // SAFETY: the selector and types of `application:openURLs:`.
        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            for url in urls {
                let target = if url.isFileURL() {
                    url.path()
                } else {
                    url.absoluteString()
                };
                if let Some(target) = target {
                    (self.ivars())(target.to_string());
                }
            }
        }
    }
);

/// Calls `on_open` with every file and `nikomiru:` link macOS hands to the
/// app: they come as events, not as arguments. After the event loop is made,
/// on the main thread.
pub fn follow_opened(on_open: impl Fn(String) + 'static) {
    let Some(mtm) = MainThreadMarker::new() else {
        tracing::warn!("not on the main thread: files from the Finder are not opened");
        return;
    };
    let delegate = Delegate::alloc(mtm).set_ivars(Box::new(on_open) as OnOpen);
    // SAFETY: `init` of `NSObject`, on an object just allocated.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    NSApplication::sharedApplication(mtm).setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // the application holds its delegate weakly, and needs it to the end
    std::mem::forget(delegate);
}

/// The kinds of video given to Nikomiru, as `Info.plist` declares them.
const VIDEO_KINDS: [&str; 10] = [
    "public.mpeg-4",
    "com.apple.m4v-video",
    "com.apple.quicktime-movie",
    "public.avi",
    "public.mpeg",
    "public.mpeg-2-transport-stream",
    "org.matroska.mkv",
    "org.webmproject.webm",
    "com.microsoft.windows-media-wmv",
    "com.adobe.flash.video",
];

/// Every role of Launch Services (`kLSRolesAll`).
const ALL_ROLES: u32 = 0xffff_ffff;

// SAFETY: the declaration of <LaunchServices/LSInfo.h>; a `CFStringRef` is an
// `NSString` (toll-free bridged).
#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    fn LSSetDefaultRoleHandlerForContentType(
        content_type: *const c_void,
        role: u32,
        bundle_id: *const c_void,
    ) -> i32;
}

/// Makes the app the default one for the videos (APP-004). Only the app
/// macOS knows, as a bundle, can be.
pub fn become_default_player() -> Result<(), String> {
    let bundle = NSString::from_str(BUNDLE_ID);
    let mut failed = None;
    let mut done = 0;
    for kind in VIDEO_KINDS {
        let name = NSString::from_str(kind);
        // SAFETY: two valid strings that outlive the call, which keeps
        // neither.
        let status = unsafe {
            LSSetDefaultRoleHandlerForContentType(
                Retained::as_ptr(&name).cast(),
                ALL_ROLES,
                Retained::as_ptr(&bundle).cast(),
            )
        };
        if status == 0 {
            done += 1;
        } else {
            tracing::warn!("{kind}: Launch Services error {status}");
            failed = Some(status);
        }
    }
    match failed {
        Some(status) if done == 0 => Err(format!("Launch Services error {status}")),
        _ => Ok(()),
    }
}

/// Drag and drop: winit reports dropped files on macOS itself
/// (`WindowEvent::DroppedFile`).
pub mod dnd {
    use std::path::PathBuf;
    use std::sync::Arc;

    use winit::window::Window;

    /// What a drop calls with its files.
    pub type OnDrop = Arc<dyn Fn(Vec<PathBuf>) + Send + Sync>;

    /// Nothing to listen to beside winit.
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
