// SPDX-License-Identifier: GPL-3.0-only

//! Nikomiru as the default video player (APP-004), asked for with a button of
//! Settings → General and never done by itself:
//!
//! - Linux: `xdg-mime default` for the video types of the desktop entry; a
//!   copy without an installed entry (the archive) writes its own first. A
//!   Flatpak cannot change the desktop's choice: the user does.
//! - Windows lets only the user choose: Nikomiru registers itself for this
//!   user and opens the page of the system's settings.
//! - macOS: Launch Services.
//! - Android asks at the next video opened from another app.

use std::sync::Arc;

use nikomiru_ui::{DefaultPlayer, Inbound, Waker};

/// Does it on a thread; the outcome comes back as `Inbound::DefaultPlayer`.
pub fn start(waker: Arc<dyn Waker>) {
    let spawned = std::thread::Builder::new()
        .name("default-player".into())
        .spawn(move || {
            let result = make_default();
            if let Err(e) = &result {
                tracing::warn!("default player: {e}");
            }
            waker.wake(Inbound::DefaultPlayer(result));
        });
    if let Err(e) = spawned {
        tracing::warn!("default player thread: {e}");
    }
}

#[cfg(target_os = "android")]
fn make_default() -> Result<DefaultPlayer, String> {
    Ok(DefaultPlayer::AtNextVideo)
}

#[cfg(windows)]
fn make_default() -> Result<DefaultPlayer, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    crate::platform::register_player(&exe, &VIDEO_EXTENSIONS)?;
    crate::platform::open_default_apps()?;
    Ok(DefaultPlayer::ChooseInSettings)
}

#[cfg(target_os = "macos")]
fn make_default() -> Result<DefaultPlayer, String> {
    crate::platform::macos::become_default_player()?;
    Ok(DefaultPlayer::Done)
}

/// The extensions registered on Windows: the videos of LIB-001.
#[cfg(windows)]
const VIDEO_EXTENSIONS: [&str; 13] = [
    "mkv", "mp4", "m4v", "avi", "mov", "webm", "ts", "m2ts", "flv", "wmv", "mpg", "mpeg", "ogv",
];

#[cfg(target_os = "linux")]
pub use linux::{install_entry, video_types};

#[cfg(target_os = "linux")]
fn make_default() -> Result<DefaultPlayer, String> {
    linux::make_default()
}

#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use nikomiru_core::Cancel;
    use nikomiru_media::process::{Job, output, run};
    use nikomiru_ui::DefaultPlayer;

    /// The desktop entry of the packages (APP-002).
    const ENTRY: &str = include_str!("../../../assets/nikomiru.desktop");
    /// Its icon.
    const ICON: &str = include_str!("../../../assets/brand/logo-light.svg");
    /// Its file name.
    const NAME: &str = "nikomiru.desktop";

    /// The video types of a desktop entry.
    pub fn video_types(entry: &str) -> Vec<&str> {
        entry
            .lines()
            .find_map(|l| l.strip_prefix("MimeType="))
            .unwrap_or_default()
            .split(';')
            .filter(|t| t.starts_with("video/"))
            .collect()
    }

    /// The folders of the desktop's data, the user's first.
    fn data_dirs() -> Vec<PathBuf> {
        let home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        let system = std::env::var_os("XDG_DATA_DIRS")
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        home.into_iter()
            .chain(std::env::split_paths(&system))
            .collect()
    }

    /// Writes the entry of the program `exe` and its icon in the data folder
    /// `data`, for a copy no package installed.
    pub fn install_entry(data: &Path, exe: &Path) -> std::io::Result<()> {
        let apps = data.join("applications");
        std::fs::create_dir_all(&apps)?;
        std::fs::write(
            apps.join(NAME),
            nikomiru_core::desktop_entry::installed_entry(ENTRY, exe),
        )?;
        let icons = data.join("icons/hicolor/scalable/apps");
        std::fs::create_dir_all(&icons)?;
        std::fs::write(icons.join("nikomiru.svg"), ICON)
    }

    fn job(program: &str, args: &[&str]) -> Job {
        let mut job = Job::new(program, args);
        job.timeout = Duration::from_secs(20);
        job
    }

    pub(super) fn make_default() -> Result<DefaultPlayer, String> {
        if std::env::var_os("FLATPAK_ID").is_some() || Path::new("/.flatpak-info").exists() {
            return Ok(DefaultPlayer::ByHand);
        }
        let dirs = data_dirs();
        if !dirs
            .iter()
            .any(|d| d.join("applications").join(NAME).is_file())
        {
            let data = dirs.first().ok_or("HOME is not set")?;
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            install_entry(data, &exe).map_err(|e| format!("{}: {e}", data.display()))?;
            // only a cache: the desktop also reads the entry itself
            let apps = data.join("applications");
            let _ = run(
                &job("update-desktop-database", &[&apps.to_string_lossy()]),
                &Cancel::new(),
            );
        }
        let types = video_types(ENTRY);
        let mut args = vec!["default", NAME];
        args.extend(&types);
        run(&job("xdg-mime", &args), &Cancel::new()).map_err(|e| e.to_string())?;
        // xdg-mime answers well even when it could write nothing
        let now = output(
            &job("xdg-mime", &["query", "default", "video/mp4"]),
            &Cancel::new(),
        )
        .map_err(|e| e.to_string())?;
        if now.trim() == NAME {
            Ok(DefaultPlayer::Done)
        } else {
            Err(format!("xdg-mime: {}", now.trim()))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // T-APP-004
        #[test]
        fn the_video_types_are_those_of_the_entry() {
            let types = video_types(ENTRY);
            assert!(types.contains(&"video/x-matroska") && types.contains(&"video/matroska"));
            assert!(types.iter().all(|t| t.starts_with("video/")));
            assert!(video_types("[Desktop Entry]\nName=x\n").is_empty());
        }

        // T-APP-004
        #[test]
        fn a_copy_without_a_package_gets_an_entry_of_its_own() {
            let dir = tempfile::tempdir().unwrap();
            install_entry(dir.path(), Path::new("/home/u/my apps/nikomiru")).unwrap();
            let text = std::fs::read_to_string(dir.path().join("applications/nikomiru.desktop"));
            assert!(
                text.unwrap()
                    .contains("Exec=\"/home/u/my apps/nikomiru\" %U\n")
            );
            assert!(
                dir.path()
                    .join("icons/hicolor/scalable/apps/nikomiru.svg")
                    .is_file()
            );
        }
    }
}
