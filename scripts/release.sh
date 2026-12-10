#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Makes a release of Lotse, from the commit of its tag: the package, the
# tests, lintian, the APT repository with all earlier packages, the
# documentation site, and the files of the GitHub Release. With -P it also
# publishes them on GitHub. The release workflow of Gitea
# (.gitea/workflows/release.yml) runs this script; by hand it does the same
# on the Dev-VM. docs/RELEASING.md describes the whole way.
#
# Usage: scripts/release.sh [-u] [-B] [-d BUILD_DIR] [-T] [-P] [-p PATTERN_FILE]
#                           [-g GITHUB_URL] [-K OLD_KEY_FILE] [-E DEB_DIR] [-W WINDOWS_DIR] KEY_ID WORK_DIR
#
#   KEY_ID     fingerprint (40 hex digits) of the signing key; it must be the
#              key of packaging/lotse-archive-keyring.asc, and its secret
#              key (or a signing subkey) must be in the keyring of gpg
#              (GNUPGHOME). "-" with -u or -B.
#   WORK_DIR   where everything is made; must not exist yet or be empty
#   -u         unsigned dry run: everything but the signatures and the
#              publishing; the placeholder address of packaging/identity is
#              a warning only
#   -B         build and test only, into WORK_DIR/build, then stop (the
#              workflow does this before it loads the key)
#   -d DIR     take the packages from DIR (made with -B) instead of building
#   -T         no tests (with -d: they ran with -B)
#   -P         publish: push the commit of the tag as main and the tag to
#              GitHub, the site and the repository as the branch gh-pages,
#              and make the GitHub Release. Without -P the script stops
#              before and shows what it would publish.
#   -p FILE    the list of internal names for scripts/check-public.sh;
#              else the variable LOTSE_INTERNAL_PATTERNS
#   -g URL     the repository on GitHub, default
#              https://github.com/Der-Felix/lotse.git; for tests also a
#              file:// address of a local repository in its place (not with -P)
#   -K FILE    the public key that signed the published repository, when it
#              is not the key of packaging/lotse-archive-keyring.asc: once,
#              for the first release after the key was replaced
#              (docs/RELEASING.md, "Replacing the key")
#   -E DIR     start the APT repository anew although releases were made
#              before, with the packages of the earlier releases from DIR
#              (copies that you trust): only after a key was exposed
#              (docs/RELEASING.md, "Replacing the key")
#   -W DIR     add the Windows files of this version from DIR to the
#              Release: lotse-VERSION-windows-x86_64.zip and
#              lotse-VERSION-windows-x86_64-setup.exe, made by
#              scripts/windows-bundle.ps1 -Installer from the commit of the
#              tag (the zip names its commit; another one stops the run)
#
# Every run that gets that far shows, before anything is pushed, what goes
# to GitHub: the commits and every file of main with its size, every file of
# gh-pages with its size and whether it is new, changed or deleted, the
# files of the Release, and the fingerprints of the key of
# packaging/lotse-archive-keyring.asc with their expiry dates. The lists
# stay in WORK_DIR (push-main.txt, push-pages.txt). A file over 100 MB in
# a commit that goes up, which GitHub refuses, stops the run there. The
# probe before the real run is the same command without -P (with -u if
# there is no key yet).
#
# For -P: GH_PUBLISH_TOKEN, a GitHub token that may write the contents and
# the workflows of that repository. The script takes it out of its
# environment at the start and gives it only to git push and to
# scripts/github-release.py.
#
# The earlier repository comes from the branch gh-pages and is checked
# before anything is signed (scripts/check-pool.py): the signature of its
# InRelease must be one of the key of packaging/lotse-archive-keyring.asc,
# and every package in its pool must be listed with size and SHA256 in the
# signed Packages. Only the first release, with no gh-pages and no earlier
# tag (here or on GitHub), has an empty repository and skips that; every
# earlier release must still have its package in the pool.
#
# This script never creates a key and never prints one.
set -eu
unset CDPATH

me=release.sh
die() {
    echo "$me: $*" >&2
    exit 1
}
usage() {
    sed -n '10,11p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}
frame() {
    echo "######"
    echo "###### $*"
    echo "######"
}

sign=yes
build_only=no
from=
tests=yes
publish=no
pattern_file=
github=https://github.com/Der-Felix/lotse.git
old_key=
anew=
windows=
# Out of the environment, so that no other program sees it.
token=${GH_PUBLISH_TOKEN:-}
unset GH_PUBLISH_TOKEN
while getopts uBd:TPp:g:K:E:W: opt; do
    case $opt in
        u) sign=no ;;
        B) build_only=yes ;;
        d) from=$OPTARG ;;
        T) tests=no ;;
        P) publish=yes ;;
        p) pattern_file=$OPTARG ;;
        g) github=$OPTARG ;;
        K) old_key=$OPTARG ;;
        E) anew=$OPTARG ;;
        W) windows=$OPTARG ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 2 ] || usage
key=$1
work=$2
[ "$build_only" = yes ] && sign=no
[ "$sign" = yes ] || [ "$publish" = no ] || die "-P needs the signatures: not with -u or -B"
[ -z "$from" ] || [ "$build_only" = no ] || die "-d and -B exclude each other"
[ "$publish" = no ] || [ -n "$token" ] || die "-P needs GH_PUBLISH_TOKEN in the environment"
case $github in
    https://github.com/*/*.git) ;;
    file:///*) [ "$publish" = no ] || die "-P publishes to GitHub only, not to $github" ;;
    *) die "not a GitHub repository address (https://github.com/OWNER/NAME.git): $github" ;;
esac
slug=${github#https://github.com/}
slug=${slug%.git}
case $github in
    https://*) case $slug in */*/* | /* | */) die "not OWNER/NAME: $slug" ;; esac ;;
esac

script=$(readlink -f -- "$0")
root=$(dirname -- "$(dirname -- "$script")")
cd -- "$root"
grep -qx 'name = "lotse"' Cargo.toml || die "$root is not the lotse source tree"
key_file=$root/packaging/lotse-archive-keyring.asc
if [ -n "$old_key" ]; then
    [ -f "$old_key" ] || die "no such file: $old_key"
    old_key=$(readlink -f -- "$old_key")
else
    old_key=$key_file
fi
if [ -n "$anew" ]; then
    [ -d "$anew" ] || die "no such folder: $anew"
    anew=$(readlink -f -- "$anew")
fi
if [ -n "$windows" ]; then
    [ -d "$windows" ] || die "no such folder: $windows"
    windows=$(readlink -f -- "$windows")
fi
if [ -n "$from" ]; then
    [ -d "$from" ] || die "no such folder: $from"
    from=$(readlink -f -- "$from")
fi
if [ -e "$work" ] && [ -n "$(ls -A -- "$work")" ]; then
    die "$work is there and not empty"
fi
mkdir -p -- "$work"
work=$(readlink -f -- "$work")

for tool in git dpkg-parsechangelog dpkg-deb sha256sum python3 apt-ftparchive; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is not installed"
done
python3 -c 'import markdown' 2>/dev/null ||
    die "python3-markdown is not installed (the site is built with it)"

frame "Checks"
version=$(dpkg-parsechangelog -S Version)
package=$(dpkg-parsechangelog -S Source)
distribution=$(dpkg-parsechangelog -S Distribution)
upstream=${version%-*}
upstream=${upstream#*:}
tag=v$upstream
[ "$distribution" != UNRELEASED ] || die "debian/changelog still says UNRELEASED"
cargo_version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
meson_version=$(sed -n "s/^ *version: '\(.*\)',\$/\1/p" meson.build | head -n 1)
metainfo_version=$(sed -n 's/.*<release version="\([^"]*\)".*/\1/p' \
    data/io.github.der_felix.lotse.metainfo.xml.in | head -n 1)
for pair in "Cargo.toml:$cargo_version" "meson.build:$meson_version" \
    "metainfo:$metainfo_version"; do
    [ "${pair#*:}" = "$upstream" ] ||
        die "version mismatch: debian/changelog has $upstream, ${pair%%:*} has '${pair#*:}'"
done
grep -q "^## \[$upstream\]" CHANGELOG.md || die "CHANGELOG.md has no section [$upstream]"
# The translations name the version too (po/update-po.sh writes it).
for po in po/lotse.pot po/*.po; do
    grep -qx "\"Project-Id-Version: lotse $upstream\\\\n\"" "$po" ||
        die "$po does not say Project-Id-Version: lotse $upstream; run po/update-po.sh"
done
# The code map of the website is made from this version (scripts/code-map.sh).
grep -q "^Made by scripts/code-map.sh .* from lotse $upstream\\.\$" docs/graph/GRAPH_REPORT.md ||
    die "docs/graph/GRAPH_REPORT.md is not made from lotse $upstream; run scripts/code-map.sh"
echo "Version $version ($distribution), tag $tag"

if [ -n "$(git status --porcelain)" ]; then
    [ "$sign" = no ] || die "the working tree has changes that are not committed"
    echo "$me: warning: the working tree has changes that are not committed" >&2
fi
head=$(git rev-parse HEAD)
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    [ "$(git rev-parse "$tag^{commit}")" = "$head" ] || die "the tag $tag is not on the commit that is checked out"
elif [ "$publish" = yes ]; then
    die "there is no tag $tag on the commit that is checked out"
else
    echo "$me: warning: no tag $tag yet" >&2
fi
if [ -n "$windows" ]; then
    win_name=$package-$upstream-windows-x86_64
    win_zip=$windows/$win_name.zip
    win_setup=$windows/$win_name-setup.exe
    for file in "$win_zip" "$win_setup"; do
        [ -f "$file" ] || die "$windows has no ${file##*/}"
    done
    # scripts/windows-bundle.ps1 writes the commit it built into the bundle.
    built=$(python3 -c 'import sys, zipfile
names = {n.replace("\\", "/"): n for n in zipfile.ZipFile(sys.argv[1]).namelist()}
print(zipfile.ZipFile(sys.argv[1]).read(names[sys.argv[2]]).decode().strip())' \
        "$win_zip" "$win_name/share/doc/lotse/source.txt") ||
        die "${win_zip##*/} names no commit (share/doc/lotse/source.txt)"
    [ "$built" = "Lotse $upstream, built from the commit $head." ] ||
        die "${win_zip##*/} is not built from $head: $built"
    echo "Windows: ${win_zip##*/} and ${win_setup##*/}, built from $head"
fi
# What is published as main must be on main here (in the workflow: the main
# of Gitea, as cloned).
if git rev-parse -q --verify refs/heads/main >/dev/null; then
    git merge-base --is-ancestor "$head" refs/heads/main ||
        die "the commit $head is not on the branch main"
elif [ "$publish" = yes ]; then
    die "there is no branch main to check the commit against"
fi

if [ -n "$pattern_file" ]; then
    set -- -p "$pattern_file"
else
    set --
fi
if [ "$sign" = yes ]; then
    scripts/check-public.sh -r "$@"
else
    scripts/check-public.sh "$@"
fi

fingerprint=
if [ "$sign" = yes ]; then
    command -v gpg >/dev/null 2>&1 || die "gpg is not installed; install the package gnupg"
    grep -q -- '-----BEGIN PGP PUBLIC KEY BLOCK-----' "$key_file" ||
        die "packaging/lotse-archive-keyring.asc is not a public key yet; see docs/RELEASING.md"
    mkdir -m 700 "$work/show"
    fingerprint=$(gpg --homedir "$work/show" --batch --with-colons --show-keys "$key_file" 2>/dev/null |
        awk -F: '$1 == "pub" { primary = 1; next }
                 $1 == "fpr" && primary { print $10; exit }') || true
    rm -rf -- "$work/show"
    [ -n "$fingerprint" ] || die "packaging/lotse-archive-keyring.asc holds no readable public key"
    [ "$(printf '%s' "$key" | tr a-f A-F)" = "$fingerprint" ] ||
        die "KEY_ID $key is not the key of packaging/lotse-archive-keyring.asc ($fingerprint)"
    gpg --batch --with-colons --list-secret-keys "$fingerprint" >/dev/null 2>&1 ||
        die "no secret key for $fingerprint in the keyring of gpg; the secret key must be the one of packaging/lotse-archive-keyring.asc"
    echo "Signing key $fingerprint"
fi

######
###### Package, lintian, tests
######
if [ -n "$from" ]; then
    build=$from
else
    frame "Package"
    build=$work/build
    mkdir -p -- "$work/src" "$build"
    # What is committed, nothing else of the working tree but vendor/, which
    # is not in git: cargo checks every vendored crate against the checksum
    # of Cargo.lock when it builds (--locked, offline), so a changed crate
    # stops the build. A vendor/ of another Cargo.lock (one made before the
    # version changed, say) is not taken: debian/rules would refuse it, so
    # it is made anew in the copy, as without one.
    git archive --format=tar HEAD | tar -x -C "$work/src"
    if [ -d vendor ] && cmp -s "$work/src/Cargo.lock" vendor/.Cargo.lock; then
        cp -a vendor "$work/src/vendor"
    else
        if [ -d vendor ]; then
            echo "$me: vendor/ does not match the Cargo.lock of $head; scripts/vendor.sh makes it anew in the copy" >&2
        fi
        (cd -- "$work/src" && scripts/vendor.sh)
        cmp -s debian/copyright "$work/src/debian/copyright" ||
            die "scripts/vendor.sh changed debian/copyright; commit the new one first"
    fi
    (cd -- "$work/src" && dpkg-buildpackage -us -uc -b)
    for file in "$work/${package}_${version#*:}"_* "$work/${package}-dbgsym_${version#*:}"_*; do
        if [ -f "$file" ]; then
            mv -- "$file" "$build/"
        fi
    done
    rm -rf -- "$work/src"
fi
deb=$(ls -- "$build/${package}_${version#*:}"_amd64.deb 2>/dev/null) ||
    die "$build has no ${package}_${version#*:}_amd64.deb"
dbgsym=$(ls -- "$build/${package}-dbgsym_${version#*:}"_amd64.deb 2>/dev/null) ||
    die "$build has no ${package}-dbgsym_${version#*:}_amd64.deb"
[ "$(dpkg-deb -f "$deb" Version)" = "$version" ] || die "$deb is not version $version"
if [ -z "$from" ]; then
    frame "lintian"
    command -v lintian >/dev/null 2>&1 || die "lintian is not installed"
    lintian --fail-on error,warning --info "$build/${package}_${version#*:}"_amd64.changes
fi
if [ "$tests" = yes ]; then
    frame "Tests"
    cargo test --locked --workspace
    scripts/ui-test.sh
    python3 scripts/check-pool-test.py
fi
if [ "$build_only" = yes ]; then
    echo "Built and tested: $build"
    exit 0
fi

######
###### The published state of gh-pages, checked
######
frame "gh-pages"
pages=$work/pages
set +e
git ls-remote --exit-code "$github" refs/heads/gh-pages >/dev/null
remote=$?
set -e
case $remote in
    0) git clone --quiet --branch gh-pages --single-branch "$github" "$pages" ;;
    2)
        echo "There is no branch gh-pages."
        git init --quiet "$pages"
        git -C "$pages" checkout --quiet --orphan gh-pages
        ;;
    *) die "cannot read $github (git ls-remote ended with $remote)" ;;
esac
# No symbolic link anywhere in what is published.
if [ "$remote" = 0 ] && git -C "$pages" ls-tree -r HEAD | awk '$1 == "120000" { found = 1 } END { exit !found }'; then
    die "gh-pages holds a symbolic link; nothing is signed or published"
fi
# The releases before this one: the tags v* of this clone (in the workflow
# the clone of Gitea, which those who can change GitHub cannot change), and
# those on GitHub as well. A failure to read them stops the run.
remote_tags=$(git ls-remote --tags "$github" 'v*') ||
    die "cannot read the tags of $github"
earlier=$({
    git tag -l 'v*' | sed 's/^v//'
    printf '%s\n' "$remote_tags" | sed -n 's|.*refs/tags/v\([^^]*\)$|\1|p'
} | grep -vx "$upstream" | sort -u) || earlier=
empty=yes
if [ -n "$(find "$pages/apt/dists" "$pages/apt/pool" -type f 2>/dev/null | head -n 1)" ]; then
    empty=no
fi
if [ "$empty" = yes ]; then
    if [ "$remote" = 0 ] || [ -n "$earlier" ]; then
        [ -n "$anew" ] ||
            die "the APT repository is empty, but gh-pages or earlier tags ($(echo $earlier)) say that releases were made before; nothing is signed or published (see -E)"
        echo "The APT repository is started anew (-E), with the packages in $anew."
    else
        echo "No gh-pages and no earlier tag: the first release."
    fi
fi
[ "$old_key" = "$key_file" ] || echo "Checked with the earlier key $old_key"
python3 scripts/check-pool.py "$pages/apt" "$old_key" trixie ||
    die "the published repository is not as signed; nothing is signed or published"
[ -z "$anew" ] || [ "$empty" = yes ] || die "-E is only for an empty APT repository"
# Older releases stay: each one's package must still be in the pool (or,
# with -E, in the folder it names).
for old in $earlier; do
    ls -- "$pages/apt/pool/main/l/$package/${package}_${old}"-*_amd64.deb >/dev/null 2>&1 ||
        ls -- "${anew:-/nonexistent}/${package}_${old}"-*_amd64.deb >/dev/null 2>&1 ||
        die "the package of the release $old is missing in the pool; nothing is signed or published"
done
set --
if [ -n "$anew" ]; then
    for old in "$anew"/*.deb; do
        if [ -f "$old" ]; then
            set -- "$@" "$old"
        fi
    done
fi

######
###### Site and repository
######
frame "Site and APT repository"
python3 scripts/build-site.py --graph "$work/site"
# The new state of gh-pages: the site as built, and apt/ as checked.
find "$pages" -mindepth 1 -maxdepth 1 ! -name .git ! -name apt -exec rm -rf -- {} +
cp -a "$work/site/." "$pages/"
rm -rf -- "$work/site"
if [ "$sign" = yes ]; then
    sh scripts/apt-repo.sh "$pages/apt" "$key_file" "$fingerprint" "$@" "$deb"
else
    sh scripts/apt-repo.sh -u "$pages/apt" "$key_file" - "$@" "$deb"
fi

######
###### The files of the GitHub Release
######
frame "Release files"
release=$work/release
mkdir -p -- "$release"
cp -- "$deb" "$dbgsym" "$release/"
[ -z "$windows" ] || cp -- "$win_zip" "$win_setup" "$release/"
(
    cd -- "$release"
    set -- "${deb##*/}" "${dbgsym##*/}"
    [ -z "$windows" ] || set -- "$@" "${win_zip##*/}" "${win_setup##*/}"
    sha256sum -- "$@" > SHA256SUMS
    sha256sum --check --strict SHA256SUMS
)
if [ "$sign" = yes ]; then
    gpg --local-user "$fingerprint" --digest-algo SHA512 --armor --detach-sign \
        --output "$release/SHA256SUMS.asc" "$release/SHA256SUMS"
    mkdir -m 700 "$work/check"
    gpg --dearmor < "$key_file" > "$work/check/key.gpg"
    gpgv --homedir "$work/check" --keyring "$work/check/key.gpg" \
        "$release/SHA256SUMS.asc" "$release/SHA256SUMS" ||
        die "SHA256SUMS.asc does not verify with packaging/lotse-archive-keyring.asc"
    rm -rf -- "$work/check"
fi
{
    # The section of this version in CHANGELOG.md, without its heading.
    awk -v head="## [$upstream]" 'index($0, head) == 1 { inside = 1; next }
        inside && /^## \[/ { exit } inside { print }' CHANGELOG.md
    echo
    echo "## Install"
    echo
    echo "Debian 13 (trixie) on amd64: from the APT repository, see"
    echo "https://der-felix.github.io/lotse/installation.html, or this package with"
    echo "\`sudo apt install ./${deb##*/}\` after checking SHA256SUMS and its signature."
    if [ -n "$windows" ]; then
        echo
        echo "Windows 10 or later, 64 bit: \`${win_setup##*/}\` installs Lotse for your"
        echo "own user, without administrator rights; \`${win_zip##*/}\` is the"
        echo "same as a folder to unpack (Lotse is lotse.exe in its folder bin). Neither is signed"
        echo "with a certificate for code, so Windows SmartScreen warns before the first"
        echo "start. SSH needs the OpenSSH client of Windows (an optional feature)."
    fi
    if [ -n "$fingerprint" ]; then
        echo
        echo "The repository and SHA256SUMS are signed with the key $fingerprint."
    fi
} > "$release/release-notes.md"

frame "Commit for gh-pages"
. ./packaging/identity
git -C "$pages" add -A
git -C "$pages" -c user.name="$PUBLIC_NAME" -c user.email="$PUBLIC_EMAIL" \
    commit --quiet -m "Release $upstream"
git -C "$pages" log --oneline -1 | cat

######
###### What goes to GitHub: shown on every run, before anything is pushed
######
# Reads "SIZE PATH" lines (and "- PATH" for a deleted file, with a mark in
# front if there is one), prints them with a readable size, then the count
# and the sum. With "branch" as $1, files over 50 MB are marked and those
# over 100 MB (GitHub refuses them in a branch) make the exit status 1.
list_files() {
    awk -v branch="${1:-}" -v big=$((50 * 1024 * 1024)) -v limit=$((100 * 1024 * 1024)) '
        function human(n,   u, i) {
            if (n < 1024) return n " B"
            split("KB MB GB", u, " ")
            for (i = 0; n >= 1024 && i < 3; i++) n /= 1024
            return sprintf("%.1f %s", n, u[i])
        }
        {
            mark = ""
            if ($1 !~ /^[0-9-]+$/) { mark = $1; sub(/^[^ ]+ /, "") }
            size = $1
            path = substr($0, length($1) + 2)
            note = ""
            if (branch && size != "-" && size > limit) { note = "  (over 100 MB: GitHub refuses it)"; over = 1 }
            else if (branch && size != "-" && size > big) note = "  (over 50 MB)"
            shown = size == "-" ? "-" : human(size)
            printf "  %-9s %10s  %s%s\n", mark, shown, path, note
            if (size != "-") { count++; sum += size }
        }
        END {
            printf "  %d files, %s\n", count, human(sum + 0)
            exit over
        }'
}
too_big=no
frame "What would be pushed to $github"
# No pipefail in sh: the output of ls-remote first, so that its failure
# stops the run instead of reading as "no main".
remote_main=$(git ls-remote "$github" refs/heads/main) ||
    die "cannot read the branch main of $github"
remote_main=$(printf '%s\n' "$remote_main" | cut -f 1)
echo "Branch main: $head ($tag)"
if [ -z "$remote_main" ]; then
    echo "  GitHub has no main yet: the whole history goes up (commits: $(git rev-list --count "$head"))."
elif [ "$remote_main" = "$head" ]; then
    echo "  main on GitHub is this commit already: no change."
else
    git fetch --quiet --no-tags "$github" refs/heads/main ||
        die "cannot fetch the branch main of $github"
    # main may have moved since ls-remote: what was fetched counts.
    remote_main=$(git rev-parse --verify FETCH_HEAD^{commit}) ||
        die "cannot read what was fetched from $github"
    if git merge-base --is-ancestor "$remote_main" "$head"; then
        echo "  $(git rev-list --count "$remote_main..$head") commits after main on GitHub ($remote_main)."
    else
        echo "  main on GitHub ($remote_main) is not before this commit: the push would be refused (no force)."
        [ "$publish" = no ] || die "main on GitHub is not before $head; nothing is published"
    fi
fi
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
    echo "  The tag $tag with it."
else
    echo "  The tag $tag with it; it does not exist yet, -P needs it."
fi
echo "Files of main (size, path):"
git ls-tree -r -l --full-tree "$head" > "$work/tree.txt" ||
    die "cannot list the files of $head"
awk -F '\t' '{ split($1, f, " "); print f[4] " " $2 }' "$work/tree.txt" |
    tee "$work/push-main.txt" | list_files branch || too_big=yes
rm -f -- "$work/tree.txt"
# GitHub refuses a file over 100 MB in any commit that is pushed, not only
# in the last one: every blob of the commits that GitHub does not have.
if [ -z "$remote_main" ]; then
    range=$head
else
    range="$remote_main..$head"
fi
# shellcheck disable=SC2086
git rev-list --objects $range > "$work/objects.txt" ||
    die "cannot list the objects of $range"
cut -d ' ' -f 1 "$work/objects.txt" |
    git cat-file --batch-check='%(objecttype) %(objectsize) %(objectname)' > "$work/sizes.txt" ||
    die "cannot read the sizes of the objects of $range"
old_big=$(awk -v limit=$((100 * 1024 * 1024)) '$1 == "blob" && $2 > limit { print $3 }' "$work/sizes.txt")
if [ -n "$old_big" ]; then
    echo "  Over 100 MB in a commit that goes up (GitHub refuses it):"
    for blob in $old_big; do
        grep "^$blob " "$work/objects.txt" | sed 's/^[0-9a-f]* /    /'
    done
    too_big=yes
fi
rm -f -- "$work/objects.txt" "$work/sizes.txt"

echo
echo "Branch gh-pages: $(git -C "$pages" rev-parse HEAD)"
git -C "$pages" ls-tree -r -l HEAD > "$work/tree.txt" ||
    die "cannot list the files of gh-pages"
awk -F '\t' '{ split($1, f, " "); print f[4] " " $2 }' "$work/tree.txt" |
    sort -k 2 > "$work/pages-now.txt"
rm -f -- "$work/tree.txt"
if git -C "$pages" rev-parse -q --verify HEAD~1 >/dev/null; then
    echo "  After the commit on GitHub ($(git -C "$pages" rev-parse HEAD~1)): new, changed and deleted files are marked."
    git -C "$pages" diff --no-renames --name-status HEAD~1 HEAD > "$work/pages-diff.txt"
else
    echo "  GitHub has no gh-pages yet: every file is new."
    git -C "$pages" ls-tree -r --name-only HEAD | sed 's/^/A\t/' > "$work/pages-diff.txt"
fi
echo "Files of gh-pages (state, size, path):"
awk -F '\t' 'NR == FNR { state[$2] = $1; next }
    {
        path = substr($0, index($0, " ") + 1)
        size = substr($0, 1, index($0, " ") - 1)
        mark = state[path] == "A" ? "new" : state[path] ~ /^[MT]$/ ? "changed" : "same"
        print mark " " size " " path
        seen[path] = 1
    }
    END { for (p in state) if (state[p] == "D" && !(p in seen)) print "deleted - " p }' \
    "$work/pages-diff.txt" "$work/pages-now.txt" | tee "$work/push-pages.txt" | list_files branch || too_big=yes
echo "  $(grep -c '^new ' "$work/push-pages.txt" || true) new, $(grep -c '^changed ' "$work/push-pages.txt" || true) changed, $(grep -c '^deleted ' "$work/push-pages.txt" || true) deleted"
rm -f -- "$work/pages-now.txt" "$work/pages-diff.txt"

echo
echo "Release $tag of $slug, files (size, file; GitHub takes up to 2 GB each):"
for file in "$release"/*; do
    [ "${file##*/}" = release-notes.md ] || echo "$(stat -c %s -- "$file") ${file##*/}"
done | list_files || true
echo "  Its text: release-notes.md, $(wc -l < "$release/release-notes.md") lines."

echo
echo "Signing key (packaging/lotse-archive-keyring.asc):"
mkdir -m 700 "$work/keys"
if ! command -v gpg >/dev/null 2>&1; then
    echo "  gpg is not installed: not shown"
elif ! grep -q -- '-----BEGIN PGP PUBLIC KEY BLOCK-----' "$key_file"; then
    echo "  no key yet, the file is the placeholder: a signed run stops at this point"
else
    gpg --homedir "$work/keys" --batch --with-colons --with-subkey-fingerprints \
        --show-keys "$key_file" > "$work/keys/list" 2>/dev/null ||
        die "gpg cannot read packaging/lotse-archive-keyring.asc"
    awk -F ':' '
        function day(t) { return t == "" ? "never" : strftime("%Y-%m-%d", t, 1) }
        $1 == "pub" || $1 == "sub" {
            kind = $1 == "pub" ? "primary" : "subkey"
            what = $12; gsub(/[A-Z]/, "", what)
            state = $2 == "r" ? ", revoked" : $2 == "e" ? ", expired" : ""
            line = sprintf("  %-7s %%s  for %s, expires %s%s", kind, what, day($7), state)
            next_fpr = 1
            next
        }
        $1 == "fpr" && next_fpr { printf line "\n", $10; next_fpr = 0; next }
        $1 == "uid" { print "  user    " $10 ($2 == "r" ? " (revoked)" : "") }' "$work/keys/list"
fi
rm -rf -- "$work/keys"
if [ -n "$fingerprint" ]; then
    echo "  Signed with $fingerprint."
else
    echo "  Nothing was signed (-u)."
fi
[ "$too_big" = no ] || die "a file is over 100 MB, GitHub would refuse it; nothing is published"

if [ "$publish" = no ]; then
    frame "Not published"
    echo "Made in $work:"
    echo "  pages/           the branch gh-pages with a new commit: the site, apt/"
    echo "  release/         $(cd -- "$release" && ls | tr '\n' ' ')"
    echo "  push-main.txt    the files of main (size in bytes, path)"
    echo "  push-pages.txt   the files of gh-pages (state, size in bytes, path)"
    echo "With -P the script would push $tag ($head) as main and the tag to"
    echo "$github, pages/ as gh-pages, and make the Release $tag of $slug."
    exit 0
fi

######
###### Publish
######
frame "Publish to $github"
# The token goes to git in the environment of these two commands only, not
# on a command line or into a file.
basic=$(printf 'x-access-token:%s' "$token" | base64 -w 0)
# main only moves forward: no force anywhere; main and the tag together or
# not at all.
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=http.https://github.com/.extraheader \
    GIT_CONFIG_VALUE_0="AUTHORIZATION: basic $basic" \
    git push --atomic "$github" "$head:refs/heads/main" "refs/tags/$tag:refs/tags/$tag"
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=http.https://github.com/.extraheader \
    GIT_CONFIG_VALUE_0="AUTHORIZATION: basic $basic" \
    git -C "$pages" push "$github" gh-pages:gh-pages
set -- "$release/${deb##*/}" "$release/${dbgsym##*/}"
[ -z "$windows" ] || set -- "$@" "$release/${win_zip##*/}" "$release/${win_setup##*/}"
GH_PUBLISH_TOKEN=$token python3 scripts/github-release.py "$slug" "$tag" "$release/release-notes.md" \
    "$@" "$release/SHA256SUMS" "$release/SHA256SUMS.asc"
echo "Published $tag."
