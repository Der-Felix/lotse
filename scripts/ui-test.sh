#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Runs the ignored UI tests under Xvfb with a throwaway HOME and runtime
# directory. They run one after the other, each in its own process.
#
# Each test gets a folder of its own in /tmp as TMPDIR, for what it makes
# there. It is removed when the test passed, and everything else of the run
# when the run ends, also after a failure or Ctrl+C. After a failure only
# the folder of the failed test stays, with its HOME and its output; the
# message names it.
#
# With LOTSE_UI_DISPLAY=session the test of the pictures runs in the
# Wayland session of the desktop instead, in a window of its own
# (scripts/screenshots.sh); HOME, keyring and servers stay the throwaway
# ones. Only that test: the others type and use the clipboard, which would
# reach the desktop. The settings of the desktop that change the look are
# read, never written, and given to the test as a file of its own.
set -eu
case ${LOTSE_UI_DISPLAY:-xvfb} in
    xvfb) ;;
    session)
        [ -n "${WAYLAND_DISPLAY:-}" ] && [ -n "${XDG_RUNTIME_DIR:-}" ] ||
            { echo "FAIL: no Wayland session"; exit 1; }
        # The runtime directory below is the throwaway one, so the socket
        # of the compositor is named with its whole path.
        case $WAYLAND_DISPLAY in
            /*) wayland=$WAYLAND_DISPLAY ;;
            *) wayland=$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY ;;
        esac
        [ -S "$wayland" ] || { echo "FAIL: no socket $wayland"; exit 1; }
        looks=$(for key in interface:font-name interface:document-font-name \
            interface:monospace-font-name interface:text-scaling-factor \
            interface:font-antialiasing interface:font-hinting \
            interface:font-rgba-order interface:color-scheme interface:accent-color \
            interface:icon-theme interface:cursor-theme interface:cursor-size \
            wm.preferences:button-layout; do
            group=org.gnome.desktop.${key%%:*}
            value=$(gsettings get "$group" "${key#*:}" 2>/dev/null) || continue
            printf '%s %s=%s\n' "$(echo "$group" | tr . /)" "${key#*:}" "$value"
        done)
        ;;
    *) echo "FAIL: LOTSE_UI_DISPLAY is xvfb or session"; exit 1 ;;
esac
cd "$(dirname "$0")/.."
# The tests of the symbols try the icon theme Breeze as well: the package
# breeze-icon-theme is needed for the tests only, not by Lotse.
[ -f /usr/share/icons/breeze/index.theme ] ||
    { echo "FAIL: breeze-icon-theme is missing (needed by the tests)"; exit 1; }
command -v pgrep >/dev/null || { echo "FAIL: procps is missing (pgrep)"; exit 1; }
# The RDP test servers: the password file, the shadow server, and the color
# of its screen that the test of the image looks for.
command -v winpr-hash3 >/dev/null || { echo "FAIL: winpr3-utils is missing"; exit 1; }
command -v freerdp-shadow-cli3 >/dev/null ||
    { echo "FAIL: freerdp3-shadow-x11 is missing"; exit 1; }
command -v xsetroot >/dev/null || { echo "FAIL: x11-xserver-utils is missing"; exit 1; }
# Real keys and clicks for the tests of the keyboard.
command -v xdotool >/dev/null || { echo "FAIL: xdotool is missing"; exit 1; }
cargo build
cargo test -p lotse --no-run
bin=$(cargo test -p lotse --no-run --message-format=json 2>/dev/null |
    sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -n 1)
# Short path: the control socket path below it is limited in length.
work=$(mktemp -d /tmp/lotse-ui.XXXXXX)
# The test servers that run, one or two.
server=
# The folder of the test that runs, and the one of a failed test, which stays.
tmp=
kept=
# The test that runs: timeout and all below it, in a process group of its own.
running=
remove() {
    # Daemons of the private session bus may still be writing there.
    rm -rf "$1" 2>/dev/null || { sleep 1; rm -rf "$1"; } || true
}
cleanup() {
    # Once begun, a second Ctrl+C does not stop the cleanup.
    trap '' INT TERM HUP
    # timeout runs the test in a group of its own, which a Ctrl+C in the
    # terminal does not reach.
    if [ -n "$running" ]; then
        # dash takes the signal with -s; a negative number is the group.
        kill -s TERM -- "-$running" 2>/dev/null || kill -s TERM "$running" 2>/dev/null || true
        wait "$running" 2>/dev/null || true
    fi
    stop_masters
    stop_server
    if [ -n "$tmp" ] && [ "$tmp" != "$kept" ]; then
        remove "$tmp"
    fi
    remove "$work"
}
# Masters that a failed test left behind.
stop_masters() {
    for socket in "$work"/run/lotse/*; do
        [ -S "$socket" ] || continue
        timeout 5 /usr/bin/ssh -F none -o "ControlPath=$socket" -O exit x 2>/dev/null || true
        rm -f "$socket"
    done
}
trap cleanup EXIT
# As many files as a program of a desktop session may open, whatever the
# shell that starts the tests allows: a test that leaks file descriptors
# fails the same everywhere (decision 309). Only the soft limit, as there.
# prlimit is of util-linux.
limit="prlimit --nofile=1024: --"
# dash runs the EXIT trap after a signal only if the signal has a trap. The
# test runs in the background and is waited for: a trap waits for a command
# in the foreground to end, not for `wait`.
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP
stop_server() {
    [ -n "$server" ] || return 0
    kill $server 2>/dev/null || true
    wait $server 2>/dev/null || true
    server=
}
mkdir -m 700 "$work/run" "$work/home" "$work/bin"
mkdir -p "$work/locale/de/LC_MESSAGES"
msgfmt -o "$work/locale/de/LC_MESSAGES/lotse.mo" po/de.po
# Stand-in ssh: logs its arguments and never connects anywhere.
cat > "$work/bin/ssh" <<'EOF'
#!/bin/sh
# The tests with the local server use the real one, with their own configuration.
if [ -n "${LOTSE_TEST_SSHD:-}" ]; then
    exec /usr/bin/ssh -F "$LOTSE_TEST_SSHD/config" "$@"
fi
# Questions about the connection are not connections: ssh -G, and ssh -F none
# over a shared connection. A tab may start with -F (decision 359).
case "$1 $2" in
    "-G "*|"-F none") printf '%s\n' "$*" >> "$LOTSE_TEST_SSH_LOG.questions"; exit 1 ;;
esac
{ printf '%s\n' "$@"; echo; } >> "$LOTSE_TEST_SSH_LOG"
exec sleep 60
EOF
chmod +x "$work/bin/ssh"
cat > "$work/bin/no-commands" <<'EOF'
#!/bin/sh
[ "${1:-}" = -c ] && { echo "no-commands: no command is run here" >&2; exit 1; }
exec /bin/sh "$@"
EOF
chmod +x "$work/bin/no-commands"
# RDP test servers, each with its own HOME, on 127.0.0.1:3390 only. The tests
# say by their name which one they need.
listening() { ss -ltn | grep -q '127.0.0.1:3390 '; }
if listening; then
    echo "FAIL: port 3390 is in use"
    exit 1
fi
cc -std=gnu17 -Wall -Wextra -Werror scripts/rdp-test-server.c -o "$work/rdp-test-server" \
    $(pkg-config --cflags freerdp3 freerdp-server3 winpr3 | sed 's/-I/-isystem /g') \
    $(pkg-config --libs freerdp3 freerdp-server3 winpr3)
openssl req -x509 -newkey rsa:2048 -nodes -subj /CN=lotse-test -days 2 \
    -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
start_server() {
    rm -rf "$work/rdp"
    mkdir -p "$work/rdp/home"
    if [ "$1" = shadow ]; then
        scripts/rdp-server.sh "$work/rdp" > "$work/rdp.log" 2>&1 &
    else
        echo throwaway | tr -d '\n' > "$work/rdp/password"
        winpr-hash3 -u lotsetest -p throwaway -f sam > "$work/rdp/sam"
        echo >> "$work/rdp/sam"
        HOME="$work/rdp/home" "$work/rdp-test-server" 3390 "$work/cert.pem" \
            "$work/key.pem" "$work/rdp/sam" "$1" > "$work/rdp.log" 2>&1 &
    fi
    server="$server $!"
    for _ in $(seq 100); do
        listening && break
        sleep 0.1
    done
    LOTSE_TEST_RDP_PASSWORD=$(cat "$work/rdp/password")
    LOTSE_TEST_RDP_LOG=$work/rdp.log
    LOTSE_TEST_RDP_FINGERPRINT=$(find "$work/rdp/home" -name '*.crt' -exec \
        openssl x509 -in {} -noout -fingerprint -sha256 ';' | sed 's/.*=//; s/://g')
    export LOTSE_TEST_RDP_PASSWORD LOTSE_TEST_RDP_FINGERPRINT LOTSE_TEST_RDP_LOG
    listening || { echo "FAIL: no test server"; cat "$work/rdp.log"; exit 1; }
}
# A real ssh server for this user, on 127.0.0.1:3391 and 3392 only. It accepts one key that
# exists for this run. Nothing of ~/.ssh is used or written; the login shell may read
# its startup files.
start_sshd() {
    dir=$work/sshd
    [ -x /usr/sbin/sshd ] || { echo "FAIL: openssh-server is missing"; exit 1; }
    if ss -ltn | grep -q '127.0.0.1:339[12] '; then
        echo "FAIL: port 3391 or 3392 is in use"
        exit 1
    fi
    rm -rf "$dir"
    mkdir -m 700 "$dir"
    ssh-keygen -q -t ed25519 -N '' -f "$dir/host_key"
    ssh-keygen -q -t ed25519 -N '' -f "$dir/id"
    # A key with a passphrase of this run, for the questions of ssh that
    # Lotse answers itself (askpass).
    LOTSE_TEST_SSHD_PASSPHRASE=$(od -An -tx1 -N12 /dev/urandom | tr -d ' \n')
    export LOTSE_TEST_SSHD_PASSPHRASE
    ssh-keygen -q -t ed25519 -N "$LOTSE_TEST_SSHD_PASSPHRASE" -f "$dir/locked"
    cat "$dir/id.pub" "$dir/locked.pub" > "$dir/authorized"
    # What SFTP sees first, instead of the home directory of the user.
    mkdir -p "$dir/files/sub/deep"
    echo one > "$dir/files/one.txt"
    # Without penalties: the tests end many connections before they log
    # in, and OpenSSH would refuse 127.0.0.1 for a while after that.
    cat > "$dir/sshd_config" <<EOF
ListenAddress 127.0.0.1:3391
ListenAddress 127.0.0.1:3392
HostKey $dir/host_key
AuthorizedKeysFile $dir/authorized
PidFile none
UsePAM no
PermitUserRC no
Subsystem sftp internal-sftp -d $dir/files
StrictModes no
PasswordAuthentication no
KbdInteractiveAuthentication no
PerSourcePenalties no
EOF
    cat > "$dir/config" <<EOF
Host shell same
    RemoteCommand echo ready; exec cat
Host stubborn
    RemoteCommand trap '' HUP; echo ready; exec sleep 20
Host reports
    RemoteCommand printf '\\033]7;file://test$dir/files/sub\\033\\\\'; echo ready; exec cat
Host waiting
    Port 3399
    ProxyCommand sleep 30
Host other-port
    Port 3392
    RemoteCommand echo ready; exec cat
Host c1
    Port 3401
    LogLevel INFO
Host c2
    Port 3402
    LogLevel INFO
Host c3
    Port 3403
    LogLevel INFO
Host two
    Port 3402
    ProxyJump c1
    LogLevel INFO
    RemoteCommand echo ready; exec cat
Host three
    Port 3403
    ProxyJump c1,c2
    LogLevel INFO
    RemoteCommand echo ready; exec cat
Host numeric
    Port 3403
    ProxyJump c1,127.0.0.1:3402
    LogLevel INFO
    RemoteCommand echo ready; exec cat
Host swapped
    Port 3403
    ProxyJump c2,c1
    LogLevel INFO
    RemoteCommand echo ready; exec cat
Host skipped
    Port 3403
    ProxyJump c1
    LogLevel INFO
    RemoteCommand echo ready; exec cat
Host locked
    Port 3392
    IdentityFile $dir/locked
    LogLevel DEBUG3
Host secret
    Port 3413
    PubkeyAuthentication no
    PreferredAuthentications password
Host stranger
    UserKnownHostsFile $dir/stranger_known
    StrictHostKeyChecking ask
Host * !locked
    IdentityFile $dir/id
Host *
    HostName 127.0.0.1
    Port 3391
    RequestTTY yes
    IdentitiesOnly yes
    IdentityAgent none
    UserKnownHostsFile $dir/known_hosts
    GlobalKnownHostsFile none
    StrictHostKeyChecking no
    LogLevel ERROR
EOF
    /usr/sbin/sshd -D -f "$dir/sshd_config" -E "$dir/log" &
    server="$server $!"
    export LOTSE_TEST_SSHD="$dir"
    export LOTSE_TEST_SSHD_PID="$!"
    for _ in $(seq 100); do
        ss -ltn | grep -q '127.0.0.1:3391 ' && return
        sleep 0.1
    done
    echo "FAIL: no ssh server"; cat "$dir/log"; exit 1
}
# A chain of three more servers on 127.0.0.1:3401 to 3403, with the key and
# host key of the one above: each may forward only to the next, the last
# only to the first server (3391). A way in another order or with a station
# left out is refused.
start_chain() {
    dir=$work/sshd
    if ss -ltn | grep -q '127.0.0.1:340[123] '; then
        echo "FAIL: port 3401, 3402 or 3403 is in use"
        exit 1
    fi
    for n in 1 2 3; do
        case $n in
            3) next=3391 ;;
            *) next=$((3401 + n)) ;;
        esac
        cat > "$dir/chain$n" <<EOF
ListenAddress 127.0.0.1:340$n
HostKey $dir/host_key
AuthorizedKeysFile $dir/authorized
PidFile none
UsePAM no
PermitUserRC no
StrictModes no
PasswordAuthentication no
KbdInteractiveAuthentication no
PermitOpen 127.0.0.1:$next
PerSourcePenalties no
EOF
        /usr/sbin/sshd -D -f "$dir/chain$n" -E "$dir/chain$n.log" &
        server="$server $!"
    done
    for _ in $(seq 100); do
        [ "$(ss -ltn | grep -c '127.0.0.1:340[123] ')" = 3 ] && return
        sleep 0.1
    done
    echo "FAIL: no chain of ssh servers"; cat "$dir"/chain*.log; exit 1
}
# A second server on 127.0.0.1:3413 that takes passwords only and logs every
# attempt. No password of this user is known to it or ever given: it only
# shows whether one was sent. Without penalties, so that a failed attempt
# does not lock out the next login of the test.
start_password() {
    dir=$work/sshd
    if ss -ltn | grep -q '127.0.0.1:3413 '; then
        echo "FAIL: port 3413 is in use"
        exit 1
    fi
    cat > "$dir/password" <<EOF
ListenAddress 127.0.0.1:3413
HostKey $dir/host_key
PidFile none
UsePAM no
PermitUserRC no
StrictModes no
PubkeyAuthentication no
KbdInteractiveAuthentication no
PasswordAuthentication yes
PerSourcePenalties no
LogLevel VERBOSE
EOF
    /usr/sbin/sshd -D -f "$dir/password" -E "$dir/password.log" &
    server="$server $!"
    export LOTSE_TEST_PASSWORD_LOG="$dir/password.log"
    for _ in $(seq 100); do
        ss -ltn | grep -q '127.0.0.1:3413 ' && return
        sleep 0.1
    done
    echo "FAIL: no ssh server for passwords"; cat "$dir/password.log"; exit 1
}
tests=$("$bin" --list --ignored | sed -n "s/: test\$//p" | grep -e "${1:-.}")
[ -n "$tests" ] || { echo "FAIL: no UI tests found"; exit 1; }
if [ "${LOTSE_UI_DISPLAY:-xvfb}" = session ] &&
    [ "$tests" != window::tests::sshd_screenshots_for_design ]; then
    echo "FAIL: in the session only window::tests::sshd_screenshots_for_design runs"
    exit 1
fi
for name in $tests; do
    case $name in
        *german*) lang=de_DE.UTF-8 ;;
        *) lang=C.UTF-8 ;;
    esac
    case $name in
        *::sshd_rdp_server_*) start_server shadow; start_sshd ;;
        *rdp_server_*) start_server shadow ;;
        *rdp_control_*) start_server control ;;
        *rdp_redirect_*) start_server redirect ;;
        *::sshd_chain_*) start_sshd; start_chain ;;
        *::sshd_password_*) start_sshd; start_password ;;
        *::sshd_*) start_sshd ;;
    esac
    # The chain tests run under a login shell that cannot run a command
    # (as csh cannot run one written for sh): Lotse must start ssh with
    # SHELL=/bin/sh for its ProxyCommand. Interactive, it is sh.
    login_shell=/bin/sh
    case $name in
        *::sshd_chain_*) login_shell=$work/bin/no-commands ;;
    esac
    keyring=:
    case $name in
        *keyring*) keyring='echo throwaway | gnome-keyring-daemon --unlock --components=secrets >/dev/null' ;;
    esac
    rc=0
    rm -rf "$work/ssh.log" "$work/home"
    cp -r tests/fixtures/basic "$work/home"
    # Short, like the folder of the run: sockets may be made below it.
    tmp=$(mktemp -d /tmp/lotse-ui.XXXXXX)
    if [ "${LOTSE_UI_DISPLAY:-xvfb}" = session ]; then
        # The settings of the desktop, as a key file in the throwaway HOME.
        settings=$work/home/.config/glib-2.0/settings
        mkdir -p "$settings"
        printf '%s\n' "$looks" | cut -d' ' -f1 | sort -u | while read -r group; do
            echo "[$group]"
            printf '%s\n' "$looks" | sed -n "s|^$group ||p"
        done > "$settings/keyfile"
        # Without gsettings nothing is known; GTK's own defaults are used.
        [ -n "$looks" ] || rm -f "$settings/keyfile"
        display="env -u DISPLAY -u WAYLAND_SOCKET WAYLAND_DISPLAY=$wayland GDK_BACKEND=wayland GSETTINGS_BACKEND=keyfile"
    else
        display="env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET GDK_BACKEND=x11 GSETTINGS_BACKEND=memory xvfb-run -a"
    fi
    # The test starts in the background, where sh ignores INT and QUIT, and
    # timeout of coreutils 9.12 (Debian unstable) passes that on. Lotse keeps
    # a signal ignored that it was started with, as nohup asks, so the tests
    # of SIGINT would wait for nothing: the test gets them as by default.
    env -u XDG_CONFIG_HOME -u XDG_DATA_HOME -u XDG_CACHE_HOME -u XDG_STATE_HOME LOTSE_TEST_WORKER="$PWD/target/debug/lotse" LC_ALL="$lang" LANGUAGE= LOTSE_LOCALEDIR="$work/locale" PATH="$work/bin:$PATH" LOTSE_TEST_SSH_LOG="$work/ssh.log" SHELL=$login_shell \
        HOME="$work/home" XDG_RUNTIME_DIR="$work/run" TMPDIR="$tmp" \
        GTK_A11Y=none ADW_DISABLE_PORTAL=1 \
        GDK_DEBUG=no-portals timeout -k 10 60 $limit $display dbus-run-session -- \
        env --default-signal=INT,QUIT LOTSE_TEST_KEYRING="$work" sh -c "$keyring"'; exec "$0" "$@"' \
        "$bin" --ignored --exact "$name" --nocapture >"$work/out" 2>&1 &
    running=$!
    wait "$running" || rc=$?
    # timeout ends when xvfb-run does, without its KILL: a test that took
    # TERM into its main loop and hangs there would stay behind. Only the
    # test is killed; the daemons of its bus end on their own (a killed
    # gvfsd-fuse would leave its mount behind).
    for pid in $(pgrep -g "$running" || true); do
        # A binary built anew meanwhile is named as deleted.
        case $(readlink "/proc/$pid/exe" 2>/dev/null) in
            "$bin" | "$bin (deleted)") ;;
            *) continue ;;
        esac
        echo "# process $pid of $name did not end with its time; it is killed"
        kill -s KILL "$pid" 2>/dev/null || true
    done
    running=
    # A warning of GTK fails the test, but one: GTK 4.24 (Debian unstable)
    # warns on X11 when a popover opens the first time, about its own frame
    # timings, whatever the program does.
    if [ "$rc" -ne 0 ] || ! grep -q '1 passed' "$work/out" ||
        grep -E '(CRITICAL|WARNING) \*\*' "$work/out" |
        grep -v 'Gdk-WARNING \*\*: .* gdk_frame_timings_submitted() called on submitted frame\.$'; then
        echo "FAIL: $name (status $rc)"
        cat "$work/out"
        # What the test left: its folder, its HOME and its output.
        stop_masters
        stop_server
        mv "$work/home" "$tmp/home" ||
            echo "WARNING: the HOME of the test could not be kept"
        cp "$work/out" "$tmp/output.txt" ||
            echo "WARNING: the output of the test could not be kept"
        kept=$tmp
        echo "######"
        echo "# The folder of $name stays: $tmp"
        echo "######"
        exit 1
    fi
    stop_masters
    stop_server
    remove "$tmp"
    tmp=
    unset LOTSE_TEST_SSHD LOTSE_TEST_SSHD_PID LOTSE_TEST_SSHD_PASSPHRASE LOTSE_TEST_PASSWORD_LOG
    echo "PASS: $name"
done
