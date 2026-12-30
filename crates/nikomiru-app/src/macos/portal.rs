// SPDX-License-Identifier: GPL-3.0-only

//! File dialogs and links (APP-003, POP-011), on macOS (PORT-007): AppKit's
//! panels, which answer later without stopping the event loop, and `open` for
//! web addresses.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use block2::RcBlock;
use nikomiru_ui::{FileDialog, Inbound, Waker, is_web_address};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSOpenPanel, NSSavePanel};
use objc2_foundation::{NSArray, NSString, NSURL};

/// One dialog at a time.
static OPEN: AtomicBool = AtomicBool::new(false);

/// The extensions of the dialog's filters; none when one takes any file.
fn extensions(dialog: &FileDialog) -> Vec<String> {
    let mut all = Vec::new();
    for pattern in dialog.filters.iter().flat_map(|(_, patterns)| patterns) {
        match pattern.strip_prefix("*.") {
            Some(e) if !e.contains('*') => all.push(e.to_ascii_lowercase()),
            _ => return Vec::new(),
        }
    }
    all.sort();
    all.dedup();
    all
}

/// Title, folder and extensions, the same for both panels.
fn prepare(panel: &NSSavePanel, dialog: &FileDialog) {
    panel.setMessage(Some(&NSString::from_str(&dialog.title)));
    if let Some(folder) = &dialog.folder {
        let folder = NSString::from_str(&folder.to_string_lossy());
        panel.setDirectoryURL(Some(&NSURL::fileURLWithPath(&folder)));
    }
    let extensions = extensions(dialog);
    if !dialog.directory && !extensions.is_empty() {
        let types: Vec<_> = extensions.iter().map(|e| NSString::from_str(e)).collect();
        // by extension: subtitles, dictionaries and books have no type of
        // their own that macOS knows
        #[allow(deprecated)]
        panel.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&types)));
    }
}

/// Opens `dialog`, on the main thread, where the interface runs; the chosen
/// file comes back as `Inbound::Chosen`.
pub fn open_file(dialog: FileDialog, waker: Arc<dyn Waker>) {
    let Some(mtm) = MainThreadMarker::new() else {
        tracing::warn!("file dialog: not on the main thread");
        waker.wake(Inbound::DialogFailed);
        return;
    };
    if OPEN.swap(true, Ordering::SeqCst) {
        tracing::debug!("a file dialog is open already");
        return;
    }
    let panel = match &dialog.save_as {
        Some(name) => {
            let panel = NSSavePanel::savePanel(mtm);
            panel.setNameFieldStringValue(&NSString::from_str(name));
            panel
        }
        None => {
            let panel = NSOpenPanel::openPanel(mtm);
            panel.setCanChooseFiles(!dialog.directory);
            panel.setCanChooseDirectories(dialog.directory);
            panel.setAllowsMultipleSelection(false);
            panel.into_super()
        }
    };
    prepare(&panel, &dialog);
    let which = dialog.dialog;
    let answered = panel.clone();
    let done = RcBlock::new(move |response: NSModalResponse| {
        OPEN.store(false, Ordering::SeqCst);
        let path = (response == NSModalResponseOK)
            .then(|| answered.URL())
            .flatten()
            .and_then(|url| url.path());
        match path {
            Some(path) => waker.wake(Inbound::Chosen {
                dialog: which,
                path: PathBuf::from(path.to_string()),
            }),
            None => tracing::debug!("file dialog cancelled"),
        }
    });
    panel.beginWithCompletionHandler(&done);
}

/// Opens a web address from a dictionary in the browser (POP-011). Anything
/// but `http(s)` is refused again here.
pub fn open_uri(url: &str) {
    if !is_web_address(url) {
        tracing::warn!("not a web address, not opened");
        return;
    }
    match Command::new(Path::new("/usr/bin/open")).arg(url).spawn() {
        // reaped on a thread: `open` ends at once
        Ok(mut child) => {
            let _ = std::thread::Builder::new()
                .name("open-uri".into())
                .spawn(move || child.wait());
        }
        Err(e) => tracing::warn!("open: {e}"),
    }
}
