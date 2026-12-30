// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask install [--prefix DIR]` (APP-002): the release build of
//! `nikomiru` in `DIR/bin`, its icon in `DIR/share/icons` and its desktop
//! entry in `DIR/share/applications`,
//! registered for `nikomiru://` links, so that the links in Anki cards open
//! Nikomiru. For builds from source, until the packages of 1.0 (D-5).

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use nikomiru_core::desktop_entry::installed_entry;

use crate::util;

fn prefix(args: &[String]) -> Result<PathBuf> {
    match args {
        [] => {
            let home = std::env::var_os("HOME").context("HOME is not set")?;
            Ok(PathBuf::from(home).join(".local"))
        }
        [flag, dir] if flag == "--prefix" => Ok(PathBuf::from(dir)),
        _ => bail!("usage: cargo xtask install [--prefix DIR]"),
    }
}

/// Runs a desktop tool if it is installed; says so if it is not.
fn optional(program: &str, args: &[&str]) {
    match Command::new(program).args(args).status() {
        Ok(status) if status.success() => {}
        Ok(status) => eprintln!("warning: {program} {} failed ({status})", args.join(" ")),
        Err(_) => eprintln!("note: {program} is not installed: skipped"),
    }
}

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let prefix = prefix(args)?;
    util::run(util::cargo().args(["build", "--release", "--locked", "-p", "nikomiru-app"]))?;
    let bin_dir = prefix.join("bin");
    let apps = prefix.join("share/applications");
    std::fs::create_dir_all(&bin_dir)?;
    std::fs::create_dir_all(&apps)?;
    let bin = bin_dir.join("nikomiru");
    // a running copy keeps its file: the new one replaces the name
    let staged = bin_dir.join(".nikomiru.new");
    std::fs::copy(root.join("target/release/nikomiru"), &staged)
        .context("copying target/release/nikomiru")?;
    std::fs::rename(&staged, &bin)?;
    let entry = std::fs::read_to_string(root.join("assets/nikomiru.desktop"))?;
    let desktop = apps.join("nikomiru.desktop");
    std::fs::write(&desktop, installed_entry(&entry, &bin))?;
    // the logo, the entry's icon
    let icons = prefix.join("share/icons/hicolor/scalable/apps");
    std::fs::create_dir_all(&icons)?;
    std::fs::copy(
        root.join("assets/brand/logo-light.svg"),
        icons.join("nikomiru.svg"),
    )?;
    eprintln!("installed {} and {}", bin.display(), desktop.display());
    optional("update-desktop-database", &[&apps.to_string_lossy()]);
    optional(
        "xdg-mime",
        &["default", "nikomiru.desktop", "x-scheme-handler/nikomiru"],
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prefix() {
        assert_eq!(
            prefix(&["--prefix".into(), "/opt/n".into()]).unwrap(),
            PathBuf::from("/opt/n")
        );
        assert!(prefix(&["--wat".into()]).is_err());
    }
}
