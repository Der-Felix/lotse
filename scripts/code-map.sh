#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Makes the code map of the website: graphify reads the committed source of
# HEAD (its syntax tree only: no language model, no network) and writes
# docs/graph/GRAPH_REPORT.md and docs/graph/graph.html. Run it for every
# release, after the version commit, and commit the two files; release.sh
# stops when the report is not made from the version it releases.
# DECISIONS 358 gives the reasons.
#
# Usage: scripts/code-map.sh
#
# Needs graphify (the Python package graphifyy, outside Debian: pipx install
# graphifyy==0.9.106). graph.html loads vis-network from
# docs/graph/vis-network/, the copy beside it, instead of unpkg.com; the
# script stops if graphify asks for another version of it.
set -eu
unset CDPATH

me=code-map.sh
die() {
    echo "$me: $*" >&2
    exit 1
}
cd "$(dirname "$0")/.."
command -v graphify >/dev/null 2>&1 || die "graphify is not installed (pipx install graphifyy==0.9.106)"
graphify_version=$(graphify --version 2>/dev/null | sed -n 's/^graphify \([0-9][0-9.]*\)$/\1/p')
[ -n "$graphify_version" ] || die "graphify --version names no version"
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || die "no version in Cargo.toml"
vis=https://unpkg.com/vis-network@9.1.6/standalone/umd/vis-network.min.js
here=vis-network/vis-network.min.js
[ -f "docs/graph/$here" ] || die "docs/graph/$here is missing"
if [ -n "$(git status --porcelain -- . ':!docs/graph')" ]; then
    echo "$me: warning: changes that are not committed are left out; the map shows HEAD" >&2
fi

# Never below /tmp (CLAUDE.md); removed at the end.
cache=${XDG_CACHE_HOME:-$HOME/.cache}
mkdir -p "$cache"
work=$(mktemp -d "$cache/lotse-code-map.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
# The folder is named lotse: graphify names the report after it.
mkdir "$work/lotse"
git archive HEAD | tar -x -C "$work/lotse"
# The map does not map itself.
rm -rf -- "$work/lotse/docs/graph"
# Without the keys of language models in the environment graphify reads the
# syntax tree only.
(cd "$work/lotse" && env -i HOME="$HOME" PATH="$PATH" LANG=C.UTF-8 graphify update . >"$work/log" 2>&1) || {
    cat "$work/log" >&2
    die "graphify failed"
}
report=$work/lotse/graphify-out/GRAPH_REPORT.md
page=$work/lotse/graphify-out/graph.html
[ -s "$report" ] && [ -s "$page" ] || die "graphify wrote no GRAPH_REPORT.md or graph.html"
# Nothing of this computer goes into the files: not the folder they were
# made in, not the home folder.
for file in "$report" "$page"; do
    if grep -qF -e "$work" -e "$HOME" "$file"; then
        die "$(basename "$file") names a local path"
    fi
done
grep -qF "\"$vis\"" "$page" ||
    die "graph.html does not load $vis; update docs/graph/vis-network"
other=$(grep -oE '<script[^>]*src="[^"]*"' "$page" | grep -vF "\"$vis\"" || true)
[ -z "$other" ] || die "graph.html loads more than vis-network: $other"

# The report says what it was made from, below its title.
{
    sed -n '1p' "$report"
    echo
    echo "Made by scripts/code-map.sh with graphify $graphify_version from lotse $version."
    sed '1d' "$report"
} > docs/graph/GRAPH_REPORT.md
sed "s|\"$vis\"|\"$here\"|" "$page" > docs/graph/graph.html
echo "$me: docs/graph/GRAPH_REPORT.md and docs/graph/graph.html from lotse $version (graphify $graphify_version)"
