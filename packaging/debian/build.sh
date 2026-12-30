#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Nikomiru as a .deb for Debian 13, Ubuntu 24.04 and later, amd64. Built with
# podman in Ubuntu 24.04, the oldest of them with mpv 0.37 (SPECIFICATION
# §2): the program then asks for no newer glibc than theirs. The sources are
# those of the commit checked out; the crates' licenses come from
# `cargo xtask about`.
#
# usage: packaging/debian/build.sh <output folder>

set -euo pipefail

if [ "${1:-}" != --inside ]; then
  out=${1:?usage: packaging/debian/build.sh <output folder>}
  root=$(cd "$(dirname "$0")/../.." && pwd)
  mkdir -p "$out"
  out=$(cd "$out" && pwd)
  stage=$root/target/deb
  mkdir -p "$stage"/{src,cargo,build}
  find "$stage/src" -mindepth 1 -delete
  git -C "$root" archive HEAD | tar -x -C "$stage/src"
  (cd "$root" && cargo xtask about)
  cp "$root/target/THIRD_PARTY_LICENSES.html" "$stage/src/"
  exec podman run --rm --security-opt label=disable \
    -v "$stage/src:/build" -v "$stage/cargo:/cargo" -v "$stage/build:/target" \
    -v "$out:/out" docker.io/library/ubuntu:24.04 \
    bash /build/packaging/debian/build.sh --inside
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -qy --no-install-recommends \
  build-essential ca-certificates curl dpkg-dev libmpv-dev libssl-dev pkg-config \
  libwayland-dev libxkbcommon-dev > /dev/null
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/target
export PATH=/cargo/bin:$PATH
cd /build
if ! command -v rustup > /dev/null; then
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
fi
rustup toolchain install --profile minimal \
  "$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)"
RUSTFLAGS="--remap-path-prefix=/cargo=/home" cargo build --release --locked -p nikomiru-app

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
[ "$(/target/release/nikomiru --version)" = "nikomiru $version" ]
tree=$(mktemp -d)
chmod 755 "$tree"
install -Dm755 /target/release/nikomiru -t "$tree/usr/bin"
strip --strip-unneeded "$tree/usr/bin/nikomiru"
install -Dm644 assets/nikomiru.desktop -t "$tree/usr/share/applications"
install -Dm644 assets/brand/logo-light.svg \
  "$tree/usr/share/icons/hicolor/scalable/apps/nikomiru.svg"
install -Dm644 THIRD_PARTY_LICENSES.html -t "$tree/usr/share/licenses/nikomiru"
install -Dm644 README.md CHANGELOG.md -t "$tree/usr/share/doc/nikomiru"
cat > "$tree/usr/share/doc/nikomiru/copyright" <<'C'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: Nikomiru
Source: https://github.com/KvasFan/Nikomiru

Files: *
Copyright: the Nikomiru contributors
License: GPL-3.0-only
 On Debian systems, the full text of the GNU General Public License version 3
 is in /usr/share/common-licenses/GPL-3. The licenses of the Rust crates in
 the program are in /usr/share/licenses/nikomiru/THIRD_PARTY_LICENSES.html.
C
# the libraries it links, from their packages' symbols
shlibs=$(mktemp -d)
mkdir "$shlibs/debian"
printf 'Source: nikomiru\n\nPackage: nikomiru\nArchitecture: amd64\n' > "$shlibs/debian/control"
links=$(cd "$shlibs" && dpkg-shlibdeps -O "$tree/usr/bin/nikomiru" | sed -n 's/^shlibs:Depends=//p')
mkdir "$tree/DEBIAN"
cat > "$tree/DEBIAN/control" <<C
Package: nikomiru
Version: $version-1
Architecture: amd64
Maintainer: KvasFan <KvasFan@users.noreply.github.com>
Installed-Size: $(du -sk "$tree/usr" | cut -f1)
Depends: $links, libmpv2 (>= 0.37), ffmpeg, libegl1, libgl1, libfontconfig1, libwayland-client0, libwayland-egl1, libwayland-cursor0, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, hicolor-icon-theme
Recommends: xdg-utils, xdg-desktop-portal, fonts-noto-cjk, poppler-utils
Section: video
Priority: optional
Homepage: https://github.com/KvasFan/Nikomiru
Description: video player for learning Japanese
 Watch videos with clickable subtitles, look words up in Yomitan dictionaries
 and make Anki cards with the sentence, its audio and a picture. It also reads
 books and manga, and keeps a library of your series.
C
dpkg-deb --root-owner-group --build "$tree" "/out/nikomiru_$version-1_amd64.deb"
