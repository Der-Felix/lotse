#!/bin/sh
# Regenerates lotse.pot and merges it into the translations.
# xgettext 0.23 has no Rust support, so Rust sources are read as C.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
grep '\.rs$' po/POTFILES.in > "$tmp/rust"
grep -v '\.rs$' po/POTFILES.in > "$tmp/other"
# Single-quote literals and lifetimes only cause harmless C lexer warnings.
xgettext --language=C --keyword=gettext --from-code=UTF-8 --add-comments=Translators \
    --msgid-bugs-address=https://github.com/Der-Felix/lotse/issues \
    --files-from="$tmp/rust" -o "$tmp/a.pot" 2>"$tmp/log" || { cat "$tmp/log" >&2; exit 1; }
xgettext --from-code=UTF-8 --files-from="$tmp/other" -o "$tmp/b.pot"
msgcat --use-first "$tmp/a.pot" "$tmp/b.pot" -o po/lotse.pot
for lang in $(cat po/LINGUAS); do
    if [ -f "po/$lang.po" ]; then
        msgmerge --quiet --update --backup=none "po/$lang.po" po/lotse.pot
    else
        msginit --no-translator --locale="$lang" -i po/lotse.pot -o "po/$lang.po"
    fi
    msgfmt --statistics -o /dev/null "po/$lang.po"
done
