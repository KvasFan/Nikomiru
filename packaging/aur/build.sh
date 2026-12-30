#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# The Arch package of the release, from the PKGBUILD beside this script, in a
# clean Arch container: the maintainer's own makepkg.conf may compile for the
# processor of that machine (-march=native), which others cannot run.
#
# usage: packaging/aur/build.sh <output folder>

set -euo pipefail

if [ "${1:-}" != --inside ]; then
  out=${1:?usage: packaging/aur/build.sh <output folder>}
  here=$(cd "$(dirname "$0")" && pwd)
  mkdir -p "$out"
  out=$(cd "$out" && pwd)
  exec podman run --rm --security-opt label=disable --memory 18g \
    -v "$here:/in:ro" -v "$out:/out" docker.io/library/archlinux:base-devel \
    bash /in/build.sh --inside
fi

pacman -Syu --noconfirm --needed base-devel rustup cargo-about mpv ffmpeg clang > /dev/null
useradd -m builder
echo 'builder ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/builder
install -d -o builder /home/builder/build
install -o builder -m644 /in/PKGBUILD /home/builder/build
su builder -c 'cd ~/build && PACKAGER="Nikomiru <177037241+KvasFan@users.noreply.github.com>" makepkg -s --noconfirm'
package=$(find /home/builder/build -name 'nikomiru-[0-9]*.pkg.tar.zst')
# it installs, starts and finds every library
pacman -U --noconfirm "$package" > /dev/null
nikomiru --version
if ldd /usr/bin/nikomiru | grep 'not found'; then exit 1; fi
cp "$package" /out/
