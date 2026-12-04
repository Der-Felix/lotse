#!/bin/sh
# Builds or updates a static APT repository with reprepro and signs it.
#
# Usage: scripts/apt-repo.sh [-c CODENAME] [-u URI] [-k KEYRING_PATH]
#                            REPO_DIR KEY_ID FILE...
#
#   REPO_DIR      directory of the repository; created if it does not exist
#   KEY_ID        OpenPGP key ID or fingerprint of the signing key, which must
#                 already be in the gpg keyring of the calling user
#   FILE          .deb or .changes files to add
#   -c CODENAME   distribution, default: trixie
#   -u URI        address under which REPO_DIR will be published, for the
#                 .sources file; default: file://REPO_DIR
#   -k PATH       where the key will be installed on the client, default:
#                 /usr/share/keyrings/lotse-archive-keyring.gpg
#
# This script never creates a key. It stops if KEY_ID has no secret key in
# the keyring. The private key never leaves gpg: reprepro asks gpg to sign
# (SignWith), and only the public key is exported.
#
# Besides the repository (conf/, db/, dists/, pool/) it writes into REPO_DIR:
#   lotse-archive-keyring.gpg   public key, binary; this is the file that
#                               Signed-By names
#   lotse-archive-keyring.asc   the same key, armored, for reading and for
#                               comparing the fingerprint
#   lotse.sources               source entry in DEB822 format
#
# The .sources file refers to the key by path (Signed-By: /usr/share/...)
# instead of embedding the armored key. Reasons: the key file can be fetched
# and checked against the fingerprint on its own before apt trusts anything,
# a renewed key replaces one file and leaves the source entry alone, and a
# path works with every apt since 1.4, while an embedded key needs apt 2.4.
#
# On a client:
#   install -m 644 lotse-archive-keyring.gpg /usr/share/keyrings/
#   install -m 644 lotse.sources /etc/apt/sources.list.d/
#   apt update
set -eu
unset CDPATH

me=apt-repo.sh
die() {
    echo "$me: $*" >&2
    exit 1
}
usage() {
    sed -n '4,5p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

codename=trixie
uri=
keyring=/usr/share/keyrings/lotse-archive-keyring.gpg
while getopts c:u:k: opt; do
    case $opt in
        c) codename=$OPTARG ;;
        u) uri=$OPTARG ;;
        k) keyring=$OPTARG ;;
        *) usage ;;
    esac
done
shift $((OPTIND - 1))
[ $# -ge 3 ] || usage
repo=$1
key=$2
shift 2

case $codename in
    *[!a-z0-9-]* | '') die "not a codename: $codename" ;;
esac
# Only a long key ID or a fingerprint: gpg would take anything else for a part
# of a name and pick whatever key matches.
hex=${key#0x}
case $hex in
    *[!0-9A-Fa-f]* | '') die "not a key ID or fingerprint: $key" ;;
esac
[ ${#hex} -eq 16 ] || [ ${#hex} -eq 40 ] ||
    die "the key must be given as 16 or 40 hex digits: $key"
case $keyring in
    *[[:space:]]*) die "the keyring path must not contain spaces: $keyring" ;;
    /*.gpg) ;;
    *) die "the keyring path must be absolute and end in .gpg: $keyring" ;;
esac
for file in "$@"; do
    [ -f "$file" ] || die "no such file: $file"
    case $file in
        *.deb | *.changes) ;;
        *) die "neither .deb nor .changes: $file" ;;
    esac
done

command -v reprepro >/dev/null 2>&1 ||
    die "reprepro is not installed; install the package reprepro"
command -v gpg >/dev/null 2>&1 ||
    die "gpg is not installed; install the package gnupg"

# The full fingerprint of the primary key, so that conf/distributions and the
# export always mean the same key. No key is ever created here.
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

mkdir -p -- "$repo"
repo=$(cd -- "$repo" && pwd)
[ -n "$uri" ] || uri="file://$repo"
case $uri in
    *[[:space:]]*) die "the URI must not contain spaces: $uri" ;;
esac

conf=$repo/conf/distributions
if [ -f "$conf" ]; then
    grep -qx "Codename: $codename" "$conf" ||
        die "$conf has no distribution $codename; add it by hand"
    # A repository is never moved to another key without the user noticing.
    grep -qix "SignWith: $fingerprint" "$conf" ||
        die "$conf is not set up for key $fingerprint; change SignWith by hand if the key was replaced"
else
    mkdir -p -- "$repo/conf"
    cat > "$conf" <<EOF
Origin: Lotse
Label: Lotse
Codename: $codename
Architectures: amd64 arm64
Components: main
Description: Lotse packages for Debian $codename
SignWith: $fingerprint
EOF
fi

for file in "$@"; do
    case $file in
        *.changes) reprepro -b "$repo" include "$codename" "$file" ;;
        *.deb) reprepro -b "$repo" includedeb "$codename" "$file" ;;
    esac
done
# Also signs again when nothing new was added, for example after the key
# was prolonged.
reprepro -b "$repo" export "$codename"

name=${keyring##*/}
gpg --batch --yes --export-options export-minimal --output "$repo/$name" --export "$fingerprint"
gpg --batch --yes --armor --export-options export-minimal --output "$repo/${name%.gpg}.asc" --export "$fingerprint"
[ -s "$repo/$name" ] || die "the public key could not be exported"

cat > "$repo/lotse.sources" <<EOF
Types: deb
URIs: $uri
Suites: $codename
Components: main
Signed-By: $keyring
EOF

# Checked the way a client does: with the exported key and nothing else.
command -v gpgv >/dev/null 2>&1 || die "gpgv is not installed; install the package gpgv"
gpgv --keyring "$repo/$name" "$repo/dists/$codename/Release.gpg" "$repo/dists/$codename/Release" ||
    die "dists/$codename/Release.gpg does not verify with the exported key"
gpgv --keyring "$repo/$name" --output /dev/null "$repo/dists/$codename/InRelease" ||
    die "dists/$codename/InRelease does not verify with the exported key"

echo "Repository: $repo ($codename), signed with $fingerprint"
echo "Publish the directory without conf/ and db/; clients need"
echo "$name and lotse.sources (see the head of this script)."
reprepro -b "$repo" list "$codename"
