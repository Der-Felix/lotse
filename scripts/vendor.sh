#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Creates vendor/ from Cargo.lock and regenerates debian/copyright.
# Needs network access (or a filled cargo cache) and python3.
# Run it after a fresh checkout and whenever Cargo.lock changes.
set -eu
unset CDPATH
script=$(readlink -f -- "$0")
root=$(dirname -- "$(dirname -- "$script")")
cd -- "$root"
if ! grep -qx 'name = "lotse"' Cargo.toml; then
    echo "vendor.sh: $root is not the lotse source tree, stopping" >&2
    exit 1
fi
rm -rf vendor
cargo vendor --locked --versioned-dirs vendor >/dev/null
python3 scripts/vendor-finish.py
# Written last: debian/rules takes this file as proof of a complete tree.
cp Cargo.lock vendor/.Cargo.lock
echo "vendor/ is ready; review changes with: git diff debian/copyright"
