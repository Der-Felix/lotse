#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Builds the APT repository of Lotse from all packages in its pool and signs
# it. The repository holds no state of its own: dists/ is made anew from
# pool/ each time, so the packages of older releases stay in it as long as
# they stay in the pool.
#
# Usage: scripts/apt-repo.sh [-c CODENAME] [-u] REPO_DIR KEY_FILE KEY_ID [DEB...]
#
#   REPO_DIR   the repository; created if it does not exist. A repository
#              that is there already must have been checked first
#              (scripts/check-pool.py), as scripts/release.sh does.
#   KEY_FILE   the public key of the repository
#              (packaging/lotse-archive-keyring.asc)
#   KEY_ID     fingerprint (40 hex digits) of that key; its secret key, or a
#              signing subkey of it, must be in the keyring of gpg (GNUPGHOME)
#   DEB        packages to add to the pool; a file of the same name that is
#              there already must be the same, it is never replaced
#   -c         distribution, default trixie
#   -u         unsigned, for tests: KEY_ID is not used, no InRelease and no
#              Release.gpg are written
#
# This script never creates a key. It stops if KEY_FILE is not a public key,
# if KEY_ID is not its fingerprint, if there is no secret key for it, and if
# the signatures it made do not verify with KEY_FILE alone.
#
# Written into REPO_DIR: pool/main/X/SOURCE/*.deb, dists/CODENAME/ (Release,
# InRelease, Release.gpg, main/binary-amd64/Packages, .gz, .xz),
# lotse-archive-keyring.asc (a copy of KEY_FILE) and lotse.sources (the
# source entry, for /etc/apt/sources.list.d/, with the key in
# /etc/apt/keyrings/).
set -eu
unset CDPATH

me=apt-repo.sh
die() {
    echo "$me: $*" >&2
    exit 1
}
usage() {
    sed -n '8p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

codename=trixie
sign=yes
while getopts c:u opt; do
    case $opt in
        c) codename=$OPTARG ;;
        u) sign=no ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -ge 3 ] || usage
repo=$1
key_file=$2
key=$3
shift 3
script_dir=$(dirname -- "$(readlink -f -- "$0")")

case $codename in
    *[!a-z0-9-]* | '') die "not a codename: $codename" ;;
esac
for tool in apt-ftparchive dpkg-deb gzip xz python3; do
    command -v "$tool" >/dev/null 2>&1 || die "$tool is not installed"
done
for deb in "$@"; do
    [ -f "$deb" ] || die "no such file: $deb"
    case $deb in
        *.deb) ;;
        *) die "not a .deb: $deb" ;;
    esac
done
[ -f "$key_file" ] || die "no such file: $key_file"
key_file=$(readlink -f -- "$key_file")

if [ "$sign" = yes ]; then
    grep -q -- '-----BEGIN PGP PUBLIC KEY BLOCK-----' "$key_file" ||
        die "$key_file is not a public key yet; see docs/RELEASING.md"
    case $key in
        *[!0-9A-Fa-f]*) die "KEY_ID must be a fingerprint of 40 hex digits: $key" ;;
    esac
    [ ${#key} -eq 40 ] || die "KEY_ID must be a fingerprint of 40 hex digits: $key"
    command -v gpg >/dev/null 2>&1 || die "gpg is not installed; install the package gnupg"
    command -v gpgv >/dev/null 2>&1 || die "gpgv is not installed; install the package gpgv"
    # The fingerprint of the key in KEY_FILE, read without any keyring.
    scratch=$(mktemp -d)
    trap 'rm -rf "$scratch"' EXIT
    published=$(gpg --homedir "$scratch" --batch --with-colons --show-keys "$key_file" 2>/dev/null |
        awk -F: '$1 == "pub" { primary = 1; next }
                 $1 == "fpr" && primary { print $10; exit }') || true
    [ -n "$published" ] || die "$key_file holds no readable public key"
    upper=$(printf '%s' "$key" | tr a-f A-F)
    [ "$upper" = "$published" ] ||
        die "KEY_ID $key is not the key of $key_file ($published)"
    # A secret key for it, the primary or a signing subkey, in GNUPGHOME.
    gpg --batch --with-colons --list-secret-keys "$published" >/dev/null 2>&1 || {
        echo "######" >&2
        echo "###### No secret key for $published in the keyring of gpg." >&2
        echo "###### The key that signs must be the key of $key_file." >&2
        echo "###### This script does not create keys." >&2
        echo "######" >&2
        exit 1
    }
fi

mkdir -p -- "$repo"
repo=$(cd -- "$repo" && pwd)

######
###### Pool
######
for deb in "$@"; do
    package=$(dpkg-deb -f "$deb" Package)
    source=$(dpkg-deb -f "$deb" Source | sed 's/ .*//')
    [ -n "$source" ] || source=$package
    arch=$(dpkg-deb -f "$deb" Architecture)
    case $arch in
        amd64 | all) ;;
        *) die "$deb is for $arch; the repository has amd64 only" ;;
    esac
    case $source in
        lib?*) letter=$(printf '%s' "$source" | cut -c1-4) ;;
        *) letter=$(printf '%s' "$source" | cut -c1) ;;
    esac
    folder=$repo/pool/main/$letter/$source
    target=$folder/${deb##*/}
    mkdir -p -- "$folder"
    if [ -e "$target" ]; then
        cmp -s -- "$deb" "$target" ||
            die "$target is there already with other content; a published package is never replaced"
        echo "$me: ${deb##*/} is in the pool already"
    else
        cp -- "$deb" "$target.part"
        mv -- "$target.part" "$target"
        echo "$me: ${deb##*/} added"
    fi
done
[ -n "$(find "$repo/pool" -name '*.deb' 2>/dev/null)" ] || die "the pool holds no package"

######
###### Index and Release
######
dists=$repo/dists/$codename
rm -rf -- "$dists"
mkdir -p -- "$dists/main/binary-amd64"
cd -- "$repo"
apt-ftparchive --arch amd64 packages pool/main > "$dists/main/binary-amd64/Packages"
gzip -9n -k -- "$dists/main/binary-amd64/Packages"
xz -9 -k -- "$dists/main/binary-amd64/Packages"
cd -- "$dists"
apt-ftparchive \
    -o APT::FTPArchive::Release::Origin=Lotse \
    -o APT::FTPArchive::Release::Label=Lotse \
    -o APT::FTPArchive::Release::Suite="$codename" \
    -o APT::FTPArchive::Release::Codename="$codename" \
    -o APT::FTPArchive::Release::Architectures=amd64 \
    -o APT::FTPArchive::Release::Components=main \
    -o APT::FTPArchive::Release::Description="Lotse for Debian $codename" \
    -o APT::FTPArchive::Release::MD5=false \
    -o APT::FTPArchive::Release::SHA1=false \
    -o APT::FTPArchive::Release::SHA512=false \
    release . > "$repo/Release.part"
mv -- "$repo/Release.part" Release

cp -- "$key_file" "$repo/lotse-archive-keyring.asc"
cat > "$repo/lotse.sources" <<EOF
Types: deb
URIs: https://der-felix.github.io/lotse/apt
Suites: $codename
Components: main
Architectures: amd64
Signed-By: /etc/apt/keyrings/lotse-archive-keyring.asc
EOF

if [ "$sign" = no ]; then
    echo "$me: unsigned repository in $repo (no InRelease, no Release.gpg)"
    exit 0
fi

######
###### Signature
######
# Not --batch: gpg may have to ask for the passphrase. Without "!" after the
# fingerprint gpg takes the signing subkey where the primary key is offline.
gpg --local-user "$published" --digest-algo SHA512 --armor --detach-sign \
    --output Release.gpg Release
gpg --local-user "$published" --digest-algo SHA512 --clearsign \
    --output InRelease Release
# Checked as a client checks: with KEY_FILE alone, and the whole repository
# against what is signed.
python3 "$script_dir/check-pool.py" "$repo" "$key_file" "$codename" ||
    die "the repository does not verify with $key_file; do not publish it"
echo "$me: repository in $repo, signed with $published"
