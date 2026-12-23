#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Starts Lotse.app where nothing of Homebrew can be read, and checks that it
# stays, with its own libraries only and a shell in its first tab. For what scripts/macos-app.sh -s made.
#
# Usage: scripts/macos-check.sh APP
#
# Lotse gets an empty home of its own and is ended after some seconds. Needs a
# desktop, since it opens its window.
set -eu
[ $# -eq 1 ] || { sed -n '3,9s/^# \{0,1\}//p' "$0"; exit 2; }
app=$(cd "$1" && pwd -P)
program=$app/Contents/MacOS/lotse
fail() { echo "macos-check.sh: $1" >&2; exit 1; }
codesign --verify --deep --strict "$app" || fail "the signature is not valid"

work=$(mktemp -d)
pid=
end() {
    if [ -n "$pid" ]; then
        kill "$pid" 2> /dev/null || true
        # It still writes into its home while it ends.
        wait "$pid" 2> /dev/null || true
    fi
    rm -rf "$work"
}
trap end EXIT
trap 'exit 1' INT TERM
mkdir "$work/home"
cat > "$work/profile" <<'SB'
(version 1)
(allow default)
(deny file-read* file-map-executable
    (subpath "/opt/homebrew") (subpath "/usr/local/Cellar")
    (subpath "/usr/local/lib") (subpath "/usr/local/share"))
SB
# sandbox-exec becomes the program, so the process stays the same one.
env -i HOME="$work/home" PATH=/usr/bin:/bin SHELL=/bin/zsh USER="$(id -un)" TMPDIR="${TMPDIR:-/tmp}" \
    /usr/bin/sandbox-exec -f "$work/profile" "$program" > "$work/output" 2>&1 &
pid=$!
sleep 10
if ! kill -0 "$pid" 2> /dev/null; then
    cat "$work/output" >&2
    pid=
    fail "Lotse ended at once"
fi
vmmap "$pid" 2> /dev/null | grep -oE '/[^ ]*\.(dylib|so)$' | sort -u > "$work/loaded"
# Only the end of the path: vmmap writes /tmp for /private/tmp.
own=$(grep -cF "/$(basename "$app")/Contents/Frameworks/" "$work/loaded" || true)
other=$(grep -E '^/(opt|usr/local)/' "$work/loaded" || true)
cat "$work/output"
[ -z "$other" ] || fail "libraries from outside: $other"
[ "$own" -gt 0 ] || fail "no library of the bundle is loaded"
pgrep -P "$pid" zsh > /dev/null || fail "no shell runs in its first tab"
echo "###### $own libraries of the bundle loaded, none from outside; a shell runs"
