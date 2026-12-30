#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Nikomiru for macOS (PORT-007): Nikomiru.app in a .dmg, for Apple silicon.
# Run on a Mac, or on GitHub's runner (.github/workflows/macos.yml): Apple's
# SDK may be used only there (ADR 0009). It needs Xcode's command line tools,
# rustup and Homebrew with:
#
#   brew install meson ninja pkgconf dylibbundler ffmpeg libass libplacebo
#
# mpv is built here, without the scripting and the players' parts Nikomiru
# does not use; the other libraries are Homebrew's, copied into the bundle.
# Without an Apple certificate the bundle is signed ad hoc.
#
# usage: packaging/macos/build.sh <output folder>

set -euo pipefail

out=${1:?usage: packaging/macos/build.sh <output folder>}
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
cd "$root"

mpv_version=0.42.0
mpv_sha256=bcfebbfa2b65a6d88dc97ea18117831072373e38b5785a2afb874ed4df5070dd
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(uname -m)
brew=$(brew --prefix)
# Homebrew's libraries ask for the macOS they were built on
minimum=$(sw_vers -productVersion | cut -d. -f1).0
export MACOSX_DEPLOYMENT_TARGET=$minimum

work=$root/target/macos
rm -rf "$work"
mkdir -p "$work"

# libmpv
curl -fsSL -o "$work/mpv.tar.gz" \
  "https://github.com/mpv-player/mpv/archive/refs/tags/v$mpv_version.tar.gz"
echo "$mpv_sha256  $work/mpv.tar.gz" | shasum -a 256 -c -
tar -xzf "$work/mpv.tar.gz" -C "$work"
meson setup "$work/mpv-build" "$work/mpv-$mpv_version" \
  --prefix="$work/mpv" --buildtype=release \
  -Dlibmpv=true -Dcplayer=false -Dlua=disabled -Djavascript=disabled \
  -Dvapoursynth=disabled -Drubberband=disabled -Dlibbluray=disabled \
  -Dvulkan=disabled -Dshaderc=disabled -Dswift-build=disabled \
  -Dmanpage-build=disabled -Dhtml-build=disabled -Dpdf-build=disabled \
  -Dgl=enabled -Dgl-cocoa=enabled -Dvideotoolbox-gl=enabled
meson install -C "$work/mpv-build"

# the program, with no path of the build machine
target=$([ "$arch" = arm64 ] && echo aarch64 || echo x86_64)-apple-darwin
RUSTFLAGS="--remap-path-prefix=$root=/build --remap-path-prefix=$HOME=/home -L native=$work/mpv/lib" \
  cargo build --release --locked -p nikomiru-app --target "$target"
cargo about generate --locked --fail --manifest-path crates/nikomiru-app/Cargo.toml \
  --target "$target" --output-file "$work/THIRD_PARTY_LICENSES.html" about.hbs

# the bundle
app=$work/stage/Nikomiru.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$app/Contents/Frameworks"
sed -e "s/@VERSION@/$version/" -e "s/@MINIMUM@/$minimum/" \
  packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
cp "target/$target/release/nikomiru" "$app/Contents/MacOS/"
cp -L "$brew/bin/ffmpeg" "$brew/bin/ffprobe" "$app/Contents/MacOS/"
chmod u+w "$app"/Contents/MacOS/*
cp assets/brand/nikomiru.icns "$app/Contents/Resources/"
cp LICENSE CHANGELOG.md "$work/THIRD_PARTY_LICENSES.html" "$app/Contents/Resources/"
dylibbundler -of -b -cd \
  -x "$app/Contents/MacOS/nikomiru" \
  -x "$app/Contents/MacOS/ffmpeg" \
  -x "$app/Contents/MacOS/ffprobe" \
  -d "$app/Contents/Frameworks" -p @executable_path/../Frameworks/ \
  -s "$work/mpv/lib" -s "$brew/lib" < /dev/null

# nothing may still ask for a library of this machine
if otool -L "$app"/Contents/MacOS/* "$app"/Contents/Frameworks/* |
  grep -E "^[[:space:]]+($brew|/usr/local|$work)"; then
  echo "a library outside the bundle is still needed" >&2
  exit 1
fi
if LC_ALL=C grep -a -l -F "$HOME/" "$app/Contents/MacOS/nikomiru"; then
  echo "the program carries a path of the build machine" >&2
  exit 1
fi

{
  echo "Nikomiru $version for macOS ($arch)"
  echo
  echo "Nikomiru is free software under the GNU GPL version 3 (LICENSE)."
  echo "Its source code: https://github.com/KvasFan/nikomiru/tree/v$version"
  echo
  echo "libmpv is mpv $mpv_version (GNU GPL), built by packaging/macos/build.sh from"
  echo "https://github.com/mpv-player/mpv/archive/refs/tags/v$mpv_version.tar.gz"
  echo "(SHA-256 $mpv_sha256)."
  echo
  echo "ffmpeg, ffprobe (GNU GPL) and the libraries in Contents/Frameworks are"
  echo "Homebrew's builds. Each version below has its formula, which names the"
  echo "source archive and its SHA-256, at"
  echo "https://github.com/Homebrew/homebrew-core/tree/HEAD/Formula :"
  echo
  brew deps --union ffmpeg libass libplacebo | sort | xargs brew list --versions
  brew list --versions ffmpeg libass libplacebo
} > "$app/Contents/Resources/SOURCES.txt"

# inside out: the libraries, the programs, the bundle
find "$app/Contents/Frameworks" -type f -exec codesign --force --sign - {} +
codesign --force --sign - "$app/Contents/MacOS/ffmpeg" "$app/Contents/MacOS/ffprobe"
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"
[ "$("$app/Contents/MacOS/nikomiru" --version)" = "nikomiru $version" ]
"$app/Contents/MacOS/ffmpeg" -hide_banner -version > /dev/null

ln -s /Applications "$work/stage/Applications"
dmg=$out/nikomiru-$version-macos-$arch.dmg
rm -f "$dmg"
hdiutil create -volname Nikomiru -srcfolder "$work/stage" -format UDZO "$dmg"
echo "wrote $dmg"
