#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Starts a binary under Xvfb in a throwaway HOME and runtime directory, and
# fails on a crash or on any GTK/GLib critical or warning of that process.
# Usage: scripts/smoke-test.sh [BINARY] [SECONDS]
set -u
bin=$(realpath "${1:-target/debug/lotse}")
secs=${2:-6}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -m 700 "$work/run" "$work/home"
# Example sessions, unless the caller chose other ones.
cp -r "${LOTSE_SMOKE_HOME:-$(dirname "$(realpath "$0")")/../tests/fixtures/basic}/." "$work/home/"
# Stand-in shell: proves that the terminal really started its child.
printf '#!/bin/sh\n: > "%s/shell-started"\nexec sleep 60\n' "$work" > "$work/shell"
chmod +x "$work/shell"
env -u WAYLAND_DISPLAY -u XDG_CONFIG_HOME -u XDG_DATA_HOME \
    HOME="$work/home" SHELL="$work/shell" XDG_RUNTIME_DIR="$work/run" GDK_BACKEND=x11 GTK_A11Y=none \
    TMPDIR="$work" \
    GSETTINGS_BACKEND=memory ADW_DISABLE_PORTAL=1 GDK_DEBUG=no-portals GTK_USE_PORTAL=0 \
    timeout "$secs" xvfb-run -a dbus-run-session -- sh -c '"$0"; echo "exit=$?" >&2' "$bin" \
    >"$work/out" 2>&1
rc=$?
if [ "$rc" -ne 124 ]; then
    echo "FAIL: ended early with status $rc"
    cat "$work/out"
    exit 1
fi
if grep -E '\((.*/)?(lotse|process):[0-9]+\).*(CRITICAL|WARNING|ERROR)|panicked' "$work/out"; then
    echo "FAIL: messages found"
    exit 1
fi
if grep '^exit=' "$work/out"; then
    echo "FAIL: application ended early"
    exit 1
fi
if [ ! -e "$work/shell-started" ]; then
    echo "FAIL: the terminal did not start the shell"
    exit 1
fi
echo "PASS: ran ${secs}s without criticals or warnings"
