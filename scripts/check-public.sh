#!/bin/sh
# Searches the tracked files for what must not be published: internal names
# and addresses, paths below real home folders, links to work sessions,
# tokens, private keys, text in PNG files. Every hit is printed as
# KIND: FILE:LINE: TEXT, and the exit status is 1 if there is one; it is 2 if
# the search itself fails (a pattern that grep cannot read, a missing list).
#
# Usage: scripts/check-public.sh [-r] [-p PATTERN_FILE]
#
#   -p FILE   extended regular expressions, one per line (# starts a
#             comment), of the internal names, matched without regard to
#             case. They are not in this repository: the list itself would
#             publish them. Without -p the list comes from the environment
#             variable LOTSE_INTERNAL_PATTERNS (the same lines); without
#             either the check fails.
#   -r        release: the placeholder address of packaging/identity in the
#             files that scripts/apply-identity.sh writes is an error, not a
#             warning.
#
# The generic checks need no list: paths below home folders (/home/NAME,
# /Users/NAME, C:\Users\NAME) other than the made-up examples of the tests
# and documents, links to Claude sessions, GitHub and Gitea tokens, private
# keys, Windows security identifiers, and text chunks in PNG files. vendor/
# is not tracked (scripts/vendor.sh makes it) and so not searched.
set -eu
cd "$(dirname "$0")/.."

release=
patterns=
while getopts rp: opt; do
    case $opt in
        r) release=yes ;;
        p) patterns=$(cat "$OPTARG") || {
               echo "check-public.sh: cannot read $OPTARG" >&2
               exit 2
           } ;;
        *) sed -n '8p' "$0" >&2; exit 2 ;;
    esac
done
[ -n "$patterns" ] || patterns=${LOTSE_INTERNAL_PATTERNS:-}
internal=$(printf '%s\n' "$patterns" | sed 's/[[:space:]]*#.*//; /^[[:space:]]*$/d')
if [ -z "$internal" ]; then
    echo "check-public.sh: no list of internal names (-p FILE or LOTSE_INTERNAL_PATTERNS)" >&2
    exit 2
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
printf '%s\n' "$internal" > "$work/list"
# A pattern that grep cannot read would make every search below find nothing.
if ! grep -E -f "$work/list" /dev/null 2> "$work/err"; then
    if [ -s "$work/err" ]; then
        echo "check-public.sh: the list of internal names is not readable:" >&2
        cat "$work/err" >&2
        exit 2
    fi
fi
# All tracked files, and those of the generic checks: not this script,
# which names the patterns.
git ls-files -z > "$work/all"
tr '\0' '\n' < "$work/all" | grep -v -e '^scripts/check-public\.sh$' |
    tr '\n' '\0' > "$work/own"

found=0
# $1: kind, $2: list of files, then grep arguments. Prints KIND: FILE:LINE:
# TEXT. Anything grep writes to its error output ends the check.
hits() {
    kind=$1 files=$2
    shift 2
    out=$(xargs -0 -r grep -InE "$@" -- < "$files" 2> "$work/err" || true)
    if [ -s "$work/err" ]; then
        echo "check-public.sh: the search for $kind failed:" >&2
        cat "$work/err" >&2
        exit 2
    fi
    if [ -n "$out" ]; then
        printf '%s\n' "$out" | sed "s/^/$kind: /"
        found=1
    fi
}

hits internal "$work/all" -i -f "$work/list"

# Home folders: each path on its own, so that an allowed example in the
# same line does not hide another. Not a folder named home below a
# variable ($work/home).
home=$(xargs -0 -r grep -InoE \
    '(^|[^A-Za-z0-9_}.$-])(/home/|/Users/|[Cc]:\\+Users\\+)[A-Za-z0-9_.-]+' \
    -- < "$work/own" 2> "$work/err" || true)
if [ -s "$work/err" ]; then
    echo "check-public.sh: the search for home folders failed:" >&2
    cat "$work/err" >&2
    exit 2
fi
home=$(printf '%s\n' "$home" |
    grep -vE '(/home/|/Users/|[Cc]:\\+Users\\+)(me|admin|demo|ci|signer|user|meier|Public)$' |
    sed '/^$/d' || true)
if [ -n "$home" ]; then
    printf '%s\n' "$home" | sed 's/^/home: /'
    found=1
fi

hits session "$work/own" 'claude\.ai/code/session|session_0[0-9A-Za-z]{10}'
hits token "$work/own" 'ghp_[A-Za-z0-9]{20}|gho_[A-Za-z0-9]{20}|github_pat_|glpat-[A-Za-z0-9]'
hits key "$work/own" 'BEGIN (RSA |EC |OPENSSH |DSA |ENCRYPTED |PGP )?PRIVATE KEY'
hits windows "$work/own" 'S-1-5-21-[0-9]+'

# PNG files carry no text: no comments, no software, no time, no Exif.
png=$(tr '\0' '\n' < "$work/all" | grep -iE '\.png$' | python3 -c '
import struct, sys
for name in sys.stdin.read().split("\n"):
    if not name:
        continue
    data = open(name, "rb").read()
    at = 8
    while at + 8 <= len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        if kind in (b"tEXt", b"iTXt", b"zTXt", b"eXIf"):
            print(name + ": " + kind.decode())
        at += 12 + size
')
if [ -n "$png" ]; then
    printf '%s\n' "$png" | sed 's/^/png: /'
    found=1
fi

# The placeholder of packaging/identity, where apply-identity.sh writes.
placeholder=$(grep -l 'NOREPLY-ID' debian/control debian/changelog Cargo.toml \
    data/io.github.der_felix.lotse.metainfo.xml.in 2>/dev/null || true)
if [ -n "$placeholder" ]; then
    if [ -n "$release" ]; then
        echo "identity: the address of packaging/identity is not set:"
        printf '%s\n' "$placeholder" | sed 's/^/identity: /'
        found=1
    else
        echo "warning: the address of packaging/identity is still the placeholder" >&2
    fi
fi

if [ "$found" = 0 ]; then
    echo "check-public.sh: nothing found"
fi
exit "$found"
