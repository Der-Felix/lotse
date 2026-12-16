#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Writes the public name and address of packaging/identity into the files
# that name the maintainer: debian/control, debian/changelog, Cargo.toml and
# the AppStream metainfo. Run it after changing packaging/identity, then
# review and commit the result. It changes nothing else.
#
# Usage: scripts/apply-identity.sh
set -eu
cd "$(dirname "$0")/.."
. ./packaging/identity
case $PUBLIC_EMAIL in
    *[!A-Za-z0-9.+_@-]*|*@*@*|"") echo "apply-identity.sh: not an address: $PUBLIC_EMAIL" >&2; exit 1 ;;
    *@*) ;;
    *) echo "apply-identity.sh: not an address: $PUBLIC_EMAIL" >&2; exit 1 ;;
esac
# Letters of any language, as in the key of the maintainer; only what would
# break the files or the sed below is refused.
case $PUBLIC_NAME in
    "" | *'"'* | *'\'* | *'|'* | *'&'* | *'<'* | *'>'*)
        echo "apply-identity.sh: unusual name: $PUBLIC_NAME" >&2; exit 1 ;;
esac
who="$PUBLIC_NAME <$PUBLIC_EMAIL>"
sed -i "s|^Maintainer: .*|Maintainer: $who|" debian/control
sed -i "s|^ -- .* <[^>]*>  | -- $who  |" debian/changelog
sed -i "s|^authors = \[.*\]|authors = [\"$who\"]|" Cargo.toml
sed -i "s|<update_contact>.*</update_contact>|<update_contact>$PUBLIC_EMAIL</update_contact>|" \
    data/io.github.der_felix.lotse.metainfo.xml.in
grep -q "^Maintainer: $who\$" debian/control
grep -q "^authors = \[\"$who\"\]\$" Cargo.toml
echo "Maintainer is now: $who"
