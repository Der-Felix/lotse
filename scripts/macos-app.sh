#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Makes Lotse.app from a built program, with its symbol and translations, for
# trying it on the Mac that built it: the libraries stay those of Homebrew, and
# nothing is signed or notarized (docs/MACOS.md, step 3).
#
# Usage: scripts/macos-app.sh PROGRAM DIR
#
#   PROGRAM  the built program, such as $CARGO_TARGET_DIR/debug/lotse
#   DIR      gets Lotse.app; one that is there already is not replaced
#
# Needs rsvg-convert (librsvg) and msgfmt (gettext) of Homebrew, and iconutil
# of macOS.
set -eu
[ $# -eq 2 ] || { sed -n '3,14s/^# \{0,1\}//p' "$0"; exit 2; }
program=$1
app=$2/Lotse.app
here=$(cd "$(dirname "$0")/.." && pwd)
[ -x "$program" ] || { echo "macos-app.sh: no program at $program" >&2; exit 1; }
[ ! -e "$app" ] || { echo "macos-app.sh: $app is there already" >&2; exit 1; }
id=io.github.der_felix.lotse
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml")
[ -n "$version" ] || { echo "macos-app.sh: no version in Cargo.toml" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
resources=$app/Contents/Resources
mkdir -p "$app/Contents/MacOS" "$resources"
cp "$program" "$app/Contents/MacOS/lotse"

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
<key>LSMinimumSystemVersion</key><string>15.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
EOF2
plutil -lint -s "$app/Contents/Info.plist"
echo "$app"
