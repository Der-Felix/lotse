#!/bin/sh
# Makes a release: the .deb, SHA256SUMS and a detached, armored signature
# SHA256SUMS.asc.
#
# Usage: scripts/release.sh [-d DEB] [-n] KEY_ID OUT_DIR
#
#   KEY_ID    OpenPGP key ID or fingerprint of the signing key, which must
#             already be in the gpg keyring of the calling user
#   OUT_DIR   where the files go; created if it does not exist
#   -d DEB    take this package instead of building one; it must have the
#             version of debian/changelog
#   -n        dry run: everything except the signature; KEY_ID is not looked
#             up and SHA256SUMS.asc is not written
#
# This script never creates a key. Without -n it stops before the build if
# KEY_ID has no secret key in the keyring.
#
# The version comes from debian/changelog and has to agree with Cargo.toml,
# meson.build and the newest release in the AppStream metainfo. The package is
# built in the source tree with "dpkg-buildpackage -us -uc -b", which needs
# vendor/ (scripts/vendor.sh); dpkg-buildpackage leaves its results in the
# directory above the tree.
set -eu
unset CDPATH

me=release.sh
die() {
    echo "$me: $*" >&2
    exit 1
}
usage() {
    sed -n '5p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

deb=
sign=yes
while getopts d:n opt; do
    case $opt in
        d) deb=$OPTARG ;;
        n) sign=no ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 2 ] || usage
key=$1
out=$2
# Only a long key ID or a fingerprint: gpg would take anything else for a part
# of a name and pick whatever key matches.
hex=${key#0x}
case $hex in
    *[!0-9A-Fa-f]* | '') die "not a key ID or fingerprint: $key" ;;
esac
[ ${#hex} -eq 16 ] || [ ${#hex} -eq 40 ] ||
    die "the key must be given as 16 or 40 hex digits: $key"
if [ -n "$deb" ]; then
    [ -f "$deb" ] || die "no such file: $deb"
    deb=$(readlink -f -- "$deb")
fi
script=$(readlink -f -- "$0")
root=$(dirname -- "$(dirname -- "$script")")
cd -- "$root"
grep -qx 'name = "lotse"' Cargo.toml || die "$root is not the lotse source tree"

for tool in dpkg-parsechangelog dpkg-deb sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is not installed"
done

# No key is ever created here.
if [ "$sign" = yes ]; then
    command -v gpg >/dev/null 2>&1 ||
        die "gpg is not installed; install the package gnupg"
    # The fingerprint of the primary key, so that signing and checking mean
    # the same key.
    fingerprint=$(gpg --batch --with-colons --list-secret-keys "$key" 2>/dev/null |
        awk -F: '$1 == "sec" { primary = 1; next }
                 $1 == "fpr" && primary { print $10; exit }') || true
    if [ -z "$fingerprint" ]; then
        echo "######" >&2
        echo "###### No secret key for $key in the gpg keyring." >&2
        echo "###### This script does not create keys. Import or create the" >&2
        echo "###### signing key yourself and run the script again." >&2
        echo "######" >&2
        exit 1
    fi
fi

######
###### Version check
######
version=$(dpkg-parsechangelog -S Version)
package=$(dpkg-parsechangelog -S Source)
distribution=$(dpkg-parsechangelog -S Distribution)
upstream=${version%-*}
upstream=${upstream#*:}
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
echo "Version $version ($distribution), upstream $upstream"

######
###### Package
######
if [ -z "$deb" ]; then
    if command -v git >/dev/null 2>&1 && [ -n "$(git status --porcelain 2>/dev/null)" ]; then
        echo "$me: warning: the working tree has uncommitted changes" >&2
    fi
    dpkg-buildpackage -us -uc -b
    arch=$(dpkg-architecture -qDEB_HOST_ARCH)
    deb=$(readlink -f -- "../${package}_${version#*:}_${arch}.deb")
    [ -f "$deb" ] || die "the build left no $deb"
fi
[ "$(dpkg-deb -f "$deb" Package)" = "$package" ] || die "$deb is not the package $package"
[ "$(dpkg-deb -f "$deb" Version)" = "$version" ] ||
    die "$deb has version $(dpkg-deb -f "$deb" Version), debian/changelog has $version"

mkdir -p -- "$out"
out=$(cd -- "$out" && pwd)
name=${deb##*/}
if [ "$deb" != "$out/$name" ]; then
    cp -- "$deb" "$out/$name"
fi

######
###### Checksums and signature
######
cd -- "$out"
rm -f SHA256SUMS SHA256SUMS.asc
# All architectures of this version that are here, so that a second run for
# another architecture does not drop the first.
sha256sum -- "${package}_${version#*:}"_*.deb > SHA256SUMS
sha256sum --check --strict SHA256SUMS
if [ "$sign" = no ]; then
    echo "Dry run: $out/$name and SHA256SUMS written, nothing signed."
    exit 0
fi
# Not --batch: gpg may have to ask for the passphrase.
if ! gpg --local-user "$fingerprint!" --armor --detach-sign --output SHA256SUMS.asc SHA256SUMS; then
    rm -f SHA256SUMS.asc
    die "nothing was signed; $out holds the package and SHA256SUMS without a signature"
fi
# A good signature of any key in the keyring is not enough: it has to be this
# key (the last field of VALIDSIG is the fingerprint of the primary key).
gpg --batch --status-fd 1 --verify SHA256SUMS.asc SHA256SUMS 2>/dev/null |
    awk -v want="$fingerprint" '$2 == "VALIDSIG" && $NF == want { ok = 1 } END { exit !ok }' ||
    die "the signature does not verify as one of key $fingerprint"
echo "Release $version in $out, signed with $fingerprint:"
ls -l -- "${package}_${version#*:}"_*.deb SHA256SUMS SHA256SUMS.asc
