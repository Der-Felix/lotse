#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Test server: freerdp-shadow-cli3 on a virtual display, on 127.0.0.1:3390 only,
# with NLA and a throwaway account. Usage: rdp-server.sh WORKDIR; runs until it
# is killed. WORKDIR gets the password (file "password") and the server's HOME.
set -eu
work=$1
case $work in
    /*) ;;
    *) echo "WORKDIR must be absolute"; exit 2 ;;
esac
umask 077
mkdir -p "$work/home" "$work/run"
[ -s "$work/password" ] || od -An -N12 -tx1 /dev/urandom | tr -d ' \n' > "$work/password"
winpr-hash3 -u lotsetest -p "$(cat "$work/password")" -f sam > "$work/sam"
echo >> "$work/sam"
export HOME="$work/home" XDG_RUNTIME_DIR="$work/run"
unset WAYLAND_DISPLAY XDG_CONFIG_HOME XDG_DATA_HOME DBUS_SESSION_BUS_ADDRESS
Xvfb -displayfd 3 -screen 0 800x600x24 -nolisten tcp -ac -noreset 3> "$work/display" 2> "$work/xvfb.log" &
xvfb=$!
server=
trap 'kill $server $xvfb 2>/dev/null; wait 2>/dev/null' EXIT
trap 'exit 0' INT TERM
for _ in $(seq 50); do [ -s "$work/display" ] && break; sleep 0.1; done
DISPLAY=":$(cat "$work/display")"
export DISPLAY
xsetroot -solid '#336699' 2>/dev/null || true
freerdp-shadow-cli3 /port:3390 /bind-address:127.0.0.1 "/sam-file:$work/sam" /sec:nla \
    /log-level:WARN > "$work/server.log" 2>&1 &
server=$!
wait $server
