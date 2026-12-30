// SPDX-License-Identifier: GPL-3.0-only

//! The screen kept on during playback (PLY-013), on macOS (PORT-007): the
//! system's `caffeinate`, which holds its assertion while it runs and ends by
//! itself if this process does.

use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use nikomiru_ui::session::IdleInhibitor;

/// The assertion held, if any.
#[derive(Debug)]
pub struct PortalInhibitor {
    held: Mutex<Option<Child>>,
}

impl PortalInhibitor {
    /// `reason` is for desktops that show one; macOS does not.
    pub fn start(_reason: String) -> Self {
        Self {
            held: Mutex::new(None),
        }
    }
}

fn release(held: &mut Option<Child>) {
    if let Some(mut child) = held.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl IdleInhibitor for PortalInhibitor {
    fn set(&self, inhibit: bool) {
        let Ok(mut held) = self.held.lock() else {
            return;
        };
        if !inhibit {
            release(&mut held);
        } else if held.is_none() {
            let spawned = Command::new("/usr/bin/caffeinate")
                .args(["-d", "-i", "-w", &std::process::id().to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            match spawned {
                Ok(child) => *held = Some(child),
                Err(e) => tracing::warn!("caffeinate: {e}"),
            }
        }
    }
}

impl Drop for PortalInhibitor {
    fn drop(&mut self) {
        if let Ok(held) = self.held.get_mut() {
            release(held);
        }
    }
}
