#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Regenerates lotse.pot and merges it into the translations, with the
# version of Cargo.toml as Project-Id-Version of all of them.
# xgettext 0.23 has no Rust support, so Rust sources are read as C.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || { echo "update-po.sh: no version in Cargo.toml" >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
grep '\.rs$' po/POTFILES.in > "$tmp/rust"
grep -v '\.rs$' po/POTFILES.in > "$tmp/other"
# Single-quote literals and lifetimes only cause harmless C lexer warnings.
xgettext --language=C --keyword=gettext --from-code=UTF-8 --add-comments=Translators \
    --package-name=lotse --package-version="$version" \
    --msgid-bugs-address=https://github.com/Der-Felix/lotse/issues \
    --files-from="$tmp/rust" -o "$tmp/a.pot" 2>"$tmp/log" || { cat "$tmp/log" >&2; exit 1; }
xgettext --from-code=UTF-8 --files-from="$tmp/other" -o "$tmp/b.pot"
msgcat --use-first "$tmp/a.pot" "$tmp/b.pot" -o po/lotse.pot
# The licence of the template, as in every own file.
sed -i '1i # SPDX-License-Identifier: GPL-3.0-or-later' po/lotse.pot
for lang in $(sed 's/#.*//' po/LINGUAS); do
    if [ -f "po/$lang.po" ]; then
        msgmerge --quiet --update --backup=none "po/$lang.po" po/lotse.pot
        # msgmerge keeps the header of the translation: the version is set here.
        sed -i "s/^\"Project-Id-Version: .*\\\\n\"\$/\"Project-Id-Version: lotse $version\\\\n\"/" "po/$lang.po"
    else
        msginit --no-translator --locale="$lang" -i po/lotse.pot -o "po/$lang.po"
    fi
    msgfmt --statistics -o /dev/null "po/$lang.po"
done
