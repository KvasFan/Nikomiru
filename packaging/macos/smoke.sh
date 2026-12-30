#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Starts the app of a .dmg on this Mac (T-PORT-010): a clip handed over as the
# Finder does, played for a few seconds; the log must show the OpenGL
# context and no error, and the app must end when asked. A picture of the
# screen and the log go to the output folder.
#
# usage: packaging/macos/smoke.sh <nikomiru.dmg> <output folder>

set -euo pipefail

dmg=${1:?usage: smoke.sh <dmg> <output folder>}
out=${2:?usage: smoke.sh <dmg> <output folder>}
mkdir -p "$out"
work=$(mktemp -d)
mount=$work/volume
hdiutil attach -nobrowse -readonly -mountpoint "$mount" "$dmg"
cp -R "$mount/Nikomiru.app" "$work/"
hdiutil detach "$mount"
app=$work/Nikomiru.app
"$app/Contents/MacOS/ffmpeg" -v error -f lavfi -i testsrc2=size=1280x720:rate=30:duration=20 \
  -f lavfi -i sine=duration=20 -c:v libx264 -c:a aac -shortest "$work/clip.mkv"
export NIKOMIRU_TEST_NO_SETUP=1
open -n -a "$app" --env NIKOMIRU_TEST_NO_SETUP=1 "$work/clip.mkv"
sleep 12
pgrep -x nikomiru
screencapture -x "$out/screen.png" || echo "no picture of the screen"
pkill -TERM -x nikomiru
for _ in $(seq 20); do pgrep -x nikomiru > /dev/null || break; sleep 0.5; done
if pgrep -x nikomiru; then echo "the app did not end" >&2; exit 1; fi
cat "$HOME/Library/Application Support/Nikomiru/state/logs/"* | tee "$out/log.txt"
grep -q "OpenGL through CGL" "$out/log.txt"
grep -q "file loaded" "$out/log.txt"
grep -q "exit 0" "$out/log.txt"
# the runner has no sound device: mpv's own errors do not count
if grep -E "ERROR nikomiru|panicked" "$out/log.txt"; then exit 1; fi
