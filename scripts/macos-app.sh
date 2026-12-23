#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Makes Lotse.app from a built program, with its symbol and translations, and
# with -s one that needs no Homebrew (docs/MACOS.md, step 3).
#
# Usage: scripts/macos-app.sh [-s] [-m] [-i IDENTITY] [-d DOCS] PROGRAM DIR
#
#   -s           with the libraries of Homebrew in it; without -s it runs only
#                on a Mac that has them
#   -m           also a disk image, DIR/lotse-VERSION-macos-ARCH.dmg
#   -i IDENTITY  sign with this certificate ("Developer ID Application: ..."),
#                with the hardened runtime; else signed for this Mac only
#   -d DOCS      with the documentation that scripts/build-site.py wrote
#   PROGRAM      the built program, such as $CARGO_TARGET_DIR/release/lotse
#   DIR          gets Lotse.app; what is there already is not replaced
#
# Needs rsvg-convert (librsvg) and msgfmt (gettext) of Homebrew, and the
# command line tools of Xcode. Nothing is notarized here.
set -eu
usage() { sed -n '3,18s/^# \{0,1\}//p' "$0"; exit 2; }
standalone= image= identity=- docs=
while getopts smi:d: option; do
    case $option in
        s) standalone=1 ;;
        m) image=1 ;;
        i) identity=$OPTARG ;;
        d) docs=$OPTARG ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 2 ] || usage
program=$1
app=$2/Lotse.app
here=$(cd "$(dirname "$0")/.." && pwd)
[ -x "$program" ] || { echo "macos-app.sh: no program at $program" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Without the entries for a debugger: they name the folders it was built in.
cp "$program" "$work/lotse"
strip -S "$work/lotse" 2> "$work/strip" || { cat "$work/strip" >&2; exit 1; }
# Not with strings, which leaves out parts of the file.
if [ -n "$standalone" ] && LC_ALL=C /usr/bin/grep -aqF "$HOME/" "$work/lotse"; then
    echo "macos-app.sh: $program names folders of $HOME; build it with --remap-path-prefix (docs/MACOS.md)" >&2
    exit 1
fi
[ ! -e "$app" ] || { echo "macos-app.sh: $app is there already" >&2; exit 1; }
id=io.github.der_felix.lotse
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml")
[ -n "$version" ] || { echo "macos-app.sh: no version in Cargo.toml" >&2; exit 1; }
dmg=$2/lotse-$version-macos-$(uname -m).dmg
[ -z "$image" ] || [ ! -e "$dmg" ] || { echo "macos-app.sh: $dmg is there already" >&2; exit 1; }
[ -z "$docs" ] || [ -f "$docs/index.html" ] || { echo "macos-app.sh: no index.html in $docs" >&2; exit 1; }
resources=$app/Contents/Resources
mkdir -p "$app/Contents/MacOS" "$resources"
cp "$work/lotse" "$app/Contents/MacOS/lotse"

# The symbol as it is, on a plate in the shape that macOS gives all symbols:
# 824 of 1024 points wide. macOS would put one of its own under it otherwise.
{
    cat <<'SVG'
<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs><linearGradient id="plate" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#dfe6ef"/>
  </linearGradient></defs>
  <rect x="100" y="100" width="824" height="824" rx="185" fill="url(#plate)"/>
  <g transform="translate(192 192) scale(5)">
SVG
    grep -v '^<?xml' "$here/data/icons/hicolor/scalable/apps/$id.svg"
    echo '</g></svg>'
} > "$work/icon.svg"
set="$work/lotse.iconset"
mkdir "$set"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    rsvg-convert -w $size -h $size -o "$set/icon_${size}x$size.png" "$work/icon.svg"
    rsvg-convert -w $double -h $double -o "$set/icon_${size}x$size@2x.png" "$work/icon.svg"
done
iconutil -c icns -o "$resources/lotse.icns" "$set"

# Where src/platform/macos/paths.rs looks for them.
languages=
for lang in $(sed 's/#.*//' "$here/po/LINGUAS"); do
    mkdir -p "$resources/locale/$lang/LC_MESSAGES" "$resources/$lang.lproj"
    msgfmt -o "$resources/locale/$lang/LC_MESSAGES/lotse.mo" "$here/po/$lang.po"
    languages="$languages<string>$lang</string>"
done

[ -z "$docs" ] || cp -R "$docs" "$resources/doc"

# The oldest macOS it runs on: that of its libraries, which Homebrew builds for
# the macOS of the Mac that has them.
oldest=$(vtool -show-build "$program" | sed -n 's/^ *minos //p')
[ -z "$standalone" ] || oldest=$("$here/scripts/macos-libraries.py" "$app")

cat > "$app/Contents/Info.plist" <<EOF2
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>$id</string>
<key>CFBundleName</key><string>Lotse</string>
<key>CFBundleExecutable</key><string>lotse</string>
<key>CFBundleIconFile</key><string>lotse</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string>$languages</array>
<key>LSMinimumSystemVersion</key><string>$oldest</string>
<key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF2
plutil -lint -s "$app/Contents/Info.plist"

# From the inside out, as codesign wants it.
sign() {
    if [ "$identity" = - ]; then
        codesign --force --sign - "$@"
    else
        codesign --force --options runtime --timestamp --sign "$identity" "$@"
    fi
}
[ -z "$standalone" ] || sign "$app"/Contents/Frameworks/*.dylib 2> "$work/sign" || { cat "$work/sign" >&2; exit 1; }
sign "$app" 2> "$work/sign" || { cat "$work/sign" >&2; exit 1; }
codesign --verify --deep --strict "$app"
echo "$app (macOS $oldest or newer)"

if [ -n "$image" ]; then
    mkdir "$work/image"
    cp -R "$app" "$work/image/"
    ln -s /Applications "$work/image/Applications"
    # The picture for usual and for fine displays in one file.
    mkdir "$work/image/.background"
    picture=$here/packaging/macos/background.svg
    rsvg-convert -o "$work/background.png" "$picture"
    rsvg-convert -z 2 -o "$work/background@2x.png" "$picture"
    tiffutil -cathidpicheck "$work/background.png" "$work/background@2x.png" \
        -out "$work/image/.background/background.tiff" 2> "$work/tiff" || { cat "$work/tiff" >&2; exit 1; }
    "$here/scripts/macos-window.py" "$work/image" Lotse
    # Now and then macOS still reads what was just written ("Resource busy").
    for try in 1 2 3; do
        hdiutil create -quiet -ov -fs HFS+ -format UDZO -volname Lotse -srcfolder "$work/image" "$dmg" && break
        [ $try -lt 3 ] || { echo "macos-app.sh: hdiutil could not make $dmg" >&2; exit 1; }
        sleep 5
    done
    [ "$identity" = - ] || codesign --timestamp --sign "$identity" "$dmg"
    echo "$dmg"
fi
