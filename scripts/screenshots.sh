#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Takes the pictures of docs/design/<desktop>/ in the running Wayland session:
# the start page, an SSH tab with the SFTP sidebar, an SFTP tab, the session
# dialog of each kind, the preview of an import, a split tab and three
# pages of the settings. Lotse runs as in
# scripts/ui-test.sh, with a throwaway HOME and its own ssh server on
# 127.0.0.1; a window of its own appears for a few seconds. Each picture is
# taken twice: with the icon theme of the desktop (Adwaita under Xvfb), and
# with Breeze, named "-breeze" (needs breeze-icon-theme).
#
#   scripts/screenshots.sh gnome     in a GNOME session under Wayland
#   scripts/screenshots.sh plasma    in a KDE Plasma session under Wayland
#   scripts/screenshots.sh xvfb      anywhere, under Xvfb, without a desktop
#   scripts/screenshots.sh guides    the pictures of the guides and the
#                                    drawings of the tunnels, under Xvfb,
#                                    into docs/site/pictures/
#
# A second argument names the folder instead, for a set to compare:
#   scripts/screenshots.sh xvfb before   writes docs/design/before/
set -eu
cd "$(dirname "$0")/.."
if [ "${1:-}" = guides ]; then
    dir=$PWD/docs/site/pictures
    mkdir -p "$dir"
    LOTSE_UI_DISPLAY=xvfb LOTSE_SCREENSHOTS=$dir \
        scripts/ui-test.sh '^window::tests::sshd_screenshots_for_guides$'
    echo "######"
    echo "# Pictures in $dir"
    echo "######"
    ls "$dir"
    exit 0
fi
case ${1:-} in
    gnome) want=GNOME ;;
    plasma) want=KDE ;;
    xvfb) want= ;;
    *) echo "Usage: $0 gnome|plasma|xvfb [folder], or $0 guides"; exit 1 ;;
esac
mode=xvfb
if [ -n "$want" ]; then
    case ${XDG_CURRENT_DESKTOP:-} in
        *"$want"*) ;;
        *) echo "FAIL: this session is ${XDG_CURRENT_DESKTOP:-unknown}, not $want"; exit 1 ;;
    esac
    [ "${XDG_SESSION_TYPE:-}" = wayland ] || { echo "FAIL: no Wayland session"; exit 1; }
    mode=session
fi
name=${2:-$1}
case $name in
    */*|.*|"") echo "FAIL: the folder is one plain name below docs/design/"; exit 1 ;;
esac
dir=$PWD/docs/design/$name
mkdir -p "$dir"
LOTSE_UI_DISPLAY=$mode LOTSE_SCREENSHOTS=$dir \
    scripts/ui-test.sh '^window::tests::sshd_screenshots_\(for_design\|with_breeze\)$'
echo "######"
echo "# Pictures in $dir"
echo "######"
ls "$dir"
