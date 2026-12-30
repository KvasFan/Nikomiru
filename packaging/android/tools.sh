#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
#
# Builds the other programs of the Android package (PORT-006), which a desktop
# downloads or has from its system: whisper.cpp's whisper-cli, for subtitles
# read from the speech (SUB-062), Poppler's pdftotext, for PDF books (DOC-004),
# and yt-dlp, for videos of web pages (PLY-023), with CPython to run it and
# QuickJS for the pages' JavaScript (Deno has no Android build). Android runs
# only programs that came with the app.
#
#   packaging/android/tools.sh <sources> <out>
#
# <sources> holds the files below (checked against their SHA-256);
# <out> receives <abi>/lib*.so, poppler-data.zip, python-<abi>.zip and
# TOOLS-SOURCES.txt.
# <out> may be the folder of ffmpeg.sh: `cargo xtask android --ffmpeg <out>`
# puts everything there in the APK. Needs ANDROID_NDK_HOME, cmake, ninja,
# zip and unzip. ABIS="arm64-v8a x86_64" chooses the ABIs.

set -euo pipefail

WHISPER=v1.9.5.tar.gz
WHISPER_SHA=ff1a9053feb509ff9d7729703355541ae9690073a6b1c40eb692c962e0dc1720
POPPLER=poppler-26.12.0.tar.xz
POPPLER_SHA=1c15f3b4ce790e30bc3c4d32d98efb068a4d48701820ea377d257ced083be024
DATA=poppler-data-0.4.12.tar.gz
DATA_SHA=c835b640a40ce357e1b83666aabd95edffa24ddddd49b8daff63adb851cdab74
FREETYPE=freetype-2.15.0.tar.xz
FREETYPE_SHA=93cd47eb719c325107f2d3cf087d06299e944c3b48a40b55537302304dea1dd5
PYTHON=3.15.3
PYTHON_ARM_SHA=d15c5fd798d5e159754a75ac7a20af3915a6204f2afa49fbc82b49eb367dbdeb
PYTHON_X86_SHA=afa3a725a5ac5855b266d2da4e81b83971dcd85a064c42c5409943c2827d3350
QUICKJS=quickjs-ng-0.19.0.tar.gz
QUICKJS_SHA=99e20b45dc75293abad3a795957de1a5302e16bdbc707c93550aaf20c9891baf
# the release the setup assistant installs elsewhere (assets/setup/tools.json)
YTDLP=2026.12.12
YTDLP_SHA=64dc23fcd1838b1c085d20b4e60c63add7d8847f93348f58f28dc91ddf9a07cf

API=28
HERE=$(dirname "$(realpath "$0")")

if [[ $# -ne 2 ]]; then
    echo "usage: $0 <sources> <out>" >&2
    exit 2
fi
SRC=$(realpath "$1")
mkdir -p "$2"
OUT=$(realpath "$2")
: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME}"
BIN=$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
ABIS=${ABIS:-arm64-v8a x86_64}

while read -r name sha; do
    echo "$sha  $SRC/$name" | sha256sum -c --quiet - || {
        echo "$name: checksum mismatch" >&2
        exit 1
    }
done <<EOF
$WHISPER $WHISPER_SHA
$POPPLER $POPPLER_SHA
$DATA $DATA_SHA
$FREETYPE $FREETYPE_SHA
python-$PYTHON-aarch64-linux-android.tar.gz $PYTHON_ARM_SHA
python-$PYTHON-x86_64-linux-android.tar.gz $PYTHON_X86_SHA
$QUICKJS $QUICKJS_SHA
yt-dlp $YTDLP_SHA
EOF

WORK=$OUT/.build-tools
rm -rf "$WORK"
mkdir -p "$WORK"
for tarball in "$WHISPER" "$POPPLER" "$DATA" "$FREETYPE" "$QUICKJS"; do
    tar -xf "$SRC/$tarball" -C "$WORK"
done
WHISPER_DIR=$WORK/whisper.cpp-1.9.5
POPPLER_DIR=$WORK/${POPPLER%.tar.xz}
DATA_DIR=$WORK/${DATA%.tar.gz}
FREETYPE_DIR=$WORK/${FREETYPE%.tar.xz}

# where the character maps are is known only on the phone: the app says it
sed -i 's|std::string { POPPLER_DATADIR }|std::string { getenv("NIKOMIRU_POPPLER_DATA") ? getenv("NIKOMIRU_POPPLER_DATA") : POPPLER_DATADIR }|' \
    "$POPPLER_DIR/poppler/GlobalParams.cc"
grep -q NIKOMIRU_POPPLER_DATA "$POPPLER_DIR/poppler/GlobalParams.cc"

# the programs find their libraries beside them (cmake writes no path of its
# own for Android)
RPATH="-Wl,-rpath,'\$ORIGIN'"

# cmake for one ABI; no folder of this computer in what it builds, and 16 KiB
# pages (Android 15)
configure() {
    local abi=$1 source=$2 build=$3
    shift 3
    cmake -S "$source" -B "$build" -G Ninja --log-level=ERROR \
        -DCMAKE_TOOLCHAIN_FILE="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake" \
        -DANDROID_ABI="$abi" -DANDROID_PLATFORM="android-$API" \
        -DANDROID_STL=c++_static -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_C_FLAGS="-ffile-prefix-map=$WORK=." \
        -DCMAKE_CXX_FLAGS="-ffile-prefix-map=$WORK=." \
        -DCMAKE_SHARED_LINKER_FLAGS="-Wl,-z,max-page-size=16384 $RPATH" \
        -DCMAKE_EXE_LINKER_FLAGS="-Wl,-z,max-page-size=16384 $RPATH" \
        "$@"
}

whisper() {
    local abi=$1 build=$WORK/$1/whisper
    # ggml's processor code in one library for each generation of processors,
    # the best chosen as it starts: one APK for old and new phones
    configure "$abi" "$WHISPER_DIR" "$build" \
        -DBUILD_SHARED_LIBS=ON -DGGML_BACKEND_DL=ON -DGGML_CPU_ALL_VARIANTS=ON \
        -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DGGML_LLAMAFILE=OFF \
        -DWHISPER_BUILD_TESTS=OFF -DWHISPER_BUILD_SERVER=OFF \
        -DWHISPER_CURL=OFF -DWHISPER_SDL2=OFF
    ninja -C "$build" >"$build/build.log"
    cp "$build/bin/whisper-cli" "$OUT/$abi/libwhisper-cli.so"
    # the names the programs ask for, without versions
    find "$build" -name 'lib*.so' -type f -exec cp {} "$OUT/$abi/" \;
    # servers' and rare processors: none in a Chromebook or an emulator's host
    # that the others do not serve
    rm -f "$OUT/$abi"/libggml-cpu-{sapphirerapids,cooperlake,cascadelake,cannonlake,skylakex,icelake,piledriver,ivybridge,zen4}.so
    # another engine of whisper.cpp, which whisper-cli does not load
    rm -f "$OUT/$abi/libparakeet.so"
}

pdftotext() {
    local abi=$1 prefix=$WORK/$1/prefix
    configure "$abi" "$FREETYPE_DIR" "$WORK/$abi/freetype" \
        -DBUILD_SHARED_LIBS=OFF -DCMAKE_INSTALL_PREFIX="$prefix" \
        -DFT_DISABLE_BZIP2=ON -DFT_DISABLE_PNG=ON -DFT_DISABLE_HARFBUZZ=ON \
        -DFT_DISABLE_BROTLI=ON -DFT_REQUIRE_ZLIB=ON
    ninja -C "$WORK/$abi/freetype" install >"$WORK/$abi/freetype.log"
    local off=()
    for option in ENABLE_BOOST ENABLE_CPP ENABLE_GLIB ENABLE_GOBJECT_INTROSPECTION \
        ENABLE_QT5 ENABLE_QT6 ENABLE_BROTLI ENABLE_LIBOPENJPEG ENABLE_LIBJPEG \
        ENABLE_LCMS ENABLE_LIBCURL ENABLE_LIBTIFF ENABLE_NSS3 ENABLE_GPGME \
        ENABLE_HARFBUZZ BUILD_SHARED_LIBS BUILD_MANUAL_TESTS; do
        off+=("-D$option=OFF")
    done
    configure "$abi" "$POPPLER_DIR" "$WORK/$abi/poppler" "${off[@]}" \
        -DFONT_CONFIGURATION=android -DENABLE_UTILS=ON \
        -DCMAKE_INSTALL_PREFIX=/nikomiru \
        -DCMAKE_FIND_ROOT_PATH="$prefix" -DCMAKE_PREFIX_PATH="$prefix"
    ninja -C "$WORK/$abi/poppler" pdftotext >"$WORK/$abi/poppler.log"
    cp "$WORK/$abi/poppler/utils/pdftotext" "$OUT/$abi/libpdftotext.so"
}

ytdlp() {
    local abi=$1 arch
    case $abi in
    arm64-v8a) arch=aarch64 ;;
    *) arch=$abi ;;
    esac
    local dir=$WORK/$abi/python
    mkdir -p "$dir"
    tar -xf "$SRC/python-$PYTHON-$arch-linux-android.tar.gz" -C "$dir"
    local prefix=$dir/prefix short=${PYTHON%.*}
    # the script's launcher, and the libraries it needs beside the app's
    "$BIN/$arch-linux-android$API-clang" -O2 -Wall -Werror \
        -I"$prefix/include/python$short" "$HERE/ytdlp.c" \
        -L"$prefix/lib" -lpython"$short" -Wl,-rpath,'$ORIGIN' \
        -Wl,--no-as-needed -lssl_python -lcrypto_python -lsqlite3_python \
        -Wl,-z,max-page-size=16384 -o "$OUT/$abi/libyt-dlp.so"
    cp "$prefix/lib/libpython$short.so" "$prefix/lib/libssl_python.so" \
        "$prefix/lib/libcrypto_python.so" "$prefix/lib/libsqlite3_python.so" "$OUT/$abi/"
    # Python's own library without what yt-dlp never loads, and yt-dlp
    local home=$WORK/$abi/home
    mkdir -p "$home/lib"
    cp -r "$prefix/lib/python$short" "$home/lib/"
    (cd "$home/lib/python$short" &&
        rm -rf test idlelib tkinter turtledemo ensurepip lib2to3 pydoc_data \
            config-* __phello__ &&
        find . \( -name __pycache__ -o -name tests -o -name '_test*.so' \) -prune \
            -exec rm -rf {} +)
    "$BIN/llvm-strip" --strip-unneeded "$home/lib/python$short"/lib-dynload/*.so
    # unpacked, so that Python keeps it compiled: an archive is compiled anew
    # at each run (unzip's 1 is a warning about the line before the archive)
    unzip -q "$SRC/yt-dlp" -d "$home/yt-dlp" 2>/dev/null || [[ $? -eq 1 ]]
    rm -f "$OUT/python-$abi.zip"
    (cd "$home" && zip -qr9X "$OUT/python-$abi.zip" .)

    # yt-dlp runs the players' JavaScript with it
    configure "$abi" "$WORK/quickjs-0.19.0" "$WORK/$abi/quickjs" \
        -DBUILD_SHARED_LIBS=OFF -DQJS_BUILD_EXAMPLES=OFF
    ninja -C "$WORK/$abi/quickjs" qjs_exe >"$WORK/$abi/quickjs.log"
    cp "$WORK/$abi/quickjs/qjs" "$OUT/$abi/libqjs.so"
}

for abi in $ABIS; do
    mkdir -p "$OUT/$abi" "$WORK/$abi"
    whisper "$abi"
    pdftotext "$abi"
    ytdlp "$abi"
    "$BIN/llvm-strip" --strip-unneeded \
        "$OUT/$abi"/lib{whisper*,ggml*,pdftotext,yt-dlp,qjs,python*,*_python}.so
done

# the character maps of Asian PDFs without their own (Adobe-Japan1 and others)
rm -f "$OUT/poppler-data.zip"
(cd "$DATA_DIR" && zip -qr9X "$OUT/poppler-data.zip" cidToUnicode cMap nameToUnicode unicodeMap COPYING COPYING.adobe COPYING.gpl2)

{
    echo "Other programs of Nikomiru's Android package, built by packaging/android/tools.sh:"
    echo "  whisper.cpp 1.9.5 (MIT)  $WHISPER_SHA"
    echo "    https://github.com/ggml-org/whisper.cpp/archive/refs/tags/$WHISPER"
    echo "  $POPPLER (GPL-2.0-or-later)  $POPPLER_SHA"
    echo "    https://poppler.freedesktop.org/$POPPLER"
    echo "  $DATA (GPL-2.0, BSD-3-Clause)  $DATA_SHA"
    echo "    https://poppler.freedesktop.org/$DATA"
    echo "  $FREETYPE (FTL)  $FREETYPE_SHA"
    echo "    https://download.savannah.gnu.org/releases/freetype/$FREETYPE"
    echo "  CPython $PYTHON for Android, as python.org builds it (PSF-2.0, with OpenSSL,"
    echo "    Apache-2.0, and SQLite, public domain)"
    echo "    aarch64  $PYTHON_ARM_SHA"
    echo "    x86_64   $PYTHON_X86_SHA"
    echo "    https://www.python.org/ftp/python/$PYTHON/"
    echo "  $QUICKJS (MIT)  $QUICKJS_SHA"
    echo "    https://github.com/quickjs-ng/quickjs/archive/refs/tags/v0.19.0.tar.gz"
    echo "  yt-dlp $YTDLP (Unlicense)  $YTDLP_SHA"
    echo "    https://github.com/yt-dlp/yt-dlp/releases/tag/$YTDLP"
} >"$OUT/TOOLS-SOURCES.txt"
rm -rf "$WORK"
echo "done: $OUT"
