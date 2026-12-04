#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Checks the APT repository as it was published (fetched from the branch
# gh-pages) before a release adds to it and signs it again.
#
# Usage: scripts/check-pool.py REPO_DIR KEY_FILE [CODENAME]
#
#   REPO_DIR  the repository: dists/ and pool/ as published
#   KEY_FILE  the public key of the repository
#             (packaging/lotse-archive-keyring.asc), armored or binary
#   CODENAME  default trixie
#
# 1. dists/CODENAME/InRelease must carry a good signature of KEY_FILE, checked
#    by gpgv with that key and no other: every signature good, none of an
#    expired or revoked key, the primary key one of KEY_FILE. Release and
#    Release.gpg, if there, must be the same text and carry such a
#    signature too.
# 0. The folder holds dists/CODENAME, pool/, lotse-archive-keyring.asc and
#    lotse.sources, nothing else, and no symbolic link.
# 2. Every file that the signed text lists below dists/CODENAME must be there
#    with that size and SHA256, and no other file may be there.
# 3. Every package in those Packages files must be in pool/ with the size and
#    SHA256 written there, and every file in pool/ must be listed so.
#
# Anything else stops with one line per finding and exit status 1; nothing is
# signed then. A repository without any file in dists/ and pool/ passes: that
# is an empty repository (check() gives None for it); whether that may be,
# because it is the first release, scripts/release.sh decides. Exit status 2 is a wrong call.
#
# check_tree() is the check of 2 and 3 alone, for the tests
# (scripts/check-pool-test.py); the command always checks the signature.

import base64
import bz2
import gzip
import hashlib
import lzma
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ALLOWED_UNLISTED = {"InRelease", "Release", "Release.gpg"}


class Bad(Exception):
    pass


def dearmor(data):
    """The binary key of an armored OpenPGP block; binary data as it is."""
    text = data.decode("ascii", "replace")
    if "-----BEGIN PGP PUBLIC KEY BLOCK-----" not in text:
        return data
    lines = text.split("-----BEGIN PGP PUBLIC KEY BLOCK-----", 1)[1].splitlines()
    body = []
    in_body = False
    for line in lines[1:]:
        line = line.strip()
        if line.startswith("-----END"):
            break
        if not in_body:
            # Armor headers end with an empty line.
            if line == "" or ":" not in line:
                in_body = True
                if line == "":
                    continue
            else:
                continue
        if line.startswith("="):
            break
        body.append(line)
    try:
        return base64.b64decode("".join(body), validate=True)
    except ValueError as error:
        raise Bad(f"the key file is not readable: {error}") from None


def primary_fingerprints(key):
    """The fingerprints of the primary keys (version 4) in binary KEY."""
    found = []
    at = 0
    while at < len(key):
        first = key[at]
        if not first & 0x80:
            raise Bad("the key file is not an OpenPGP key")
        if first & 0x40:
            tag = first & 0x3F
            octet = key[at + 1]
            if octet < 192:
                length, head = octet, 2
            elif octet < 224:
                length, head = ((octet - 192) << 8) + key[at + 2] + 192, 3
            elif octet == 255:
                length, head = int.from_bytes(key[at + 2:at + 6], "big"), 6
            else:
                raise Bad("the key file has a packet of a kind keys do not use")
        else:
            tag = (first >> 2) & 0x0F
            size = {0: 1, 1: 2, 2: 4}.get(first & 3)
            if size is None:
                raise Bad("the key file has a packet of a kind keys do not use")
            length, head = int.from_bytes(key[at + 1:at + 1 + size], "big"), 1 + size
        body = key[at + head:at + head + length]
        if len(body) != length:
            raise Bad("the key file ends inside a packet")
        if tag == 6:
            if not body or body[0] != 4:
                raise Bad("only keys of OpenPGP version 4 are understood here")
            prefix = b"\x99" + length.to_bytes(2, "big")
            found.append(hashlib.sha1(prefix + body).hexdigest().upper())
        at += head + length
    if not found:
        raise Bad("the key file holds no public key")
    return found


# What gpgv says of a signature that must not count, even where it exits
# with 0: a bad one, one it cannot check, and one of an expired or revoked
# key (apt refuses these as well).
REFUSED = {"BADSIG", "ERRSIG", "NO_PUBKEY", "EXPSIG", "EXPKEYSIG", "REVKEYSIG"}


def judge(status, primaries):
    """Whether the status lines of gpgv say that every signature is a good
    one of one of PRIMARIES (or of a subkey of it), and that there is one."""
    signatures = [[]]
    for line in status:
        words = line.split()
        if len(words) < 2 or words[0] != "[GNUPG:]":
            continue
        if words[1] == "NEWSIG":
            signatures.append([])
            continue
        signatures[-1].append(words[1:])
    # Lines before the first NEWSIG (PLAINTEXT, for one) are about the file,
    # not a signature; a part counts as a signature by what it says.
    marks = REFUSED | {"GOODSIG", "VALIDSIG"}
    signatures = [s for s in signatures if {words[0] for words in s} & marks]
    if not signatures:
        return False
    for signature in signatures:
        kinds = {words[0] for words in signature}
        if kinds & REFUSED or "GOODSIG" not in kinds:
            return False
        valid = [words for words in signature if words[0] == "VALIDSIG"]
        if len(valid) != 1 or valid[0][-1].upper() not in primaries:
            return False
    return True


def verify(signed, key_file, detached=None):
    """The text that a good signature of the key in KEY_FILE covers.

    signed is the clearsigned file, or with detached the signed file and
    detached its signature. gpgv checks with this key alone; every
    signature must be good and of a key that is neither expired nor
    revoked, and its primary key must be one of KEY_FILE."""
    key = dearmor(Path(key_file).read_bytes())
    primaries = set(primary_fingerprints(key))
    with tempfile.TemporaryDirectory() as home:
        keyring = Path(home) / "key.gpg"
        keyring.write_bytes(key)
        output = Path(home) / "text"
        command = ["gpgv", "--homedir", home, "--keyring", str(keyring), "--status-fd", "1"]
        if detached is None:
            command += ["--output", str(output), str(signed)]
        else:
            command += [str(detached), str(signed)]
        run = subprocess.run(command, capture_output=True, text=True)
        if run.returncode != 0 or not judge(run.stdout.split("\n"), primaries):
            name = detached if detached is not None else signed
            raise Bad(f"{name}: no good signature of the key in {key_file}")
        if detached is not None:
            return Path(signed).read_bytes()
        return output.read_bytes()


def stanzas(text):
    """The paragraphs of a Debian control file as dicts."""
    result = []
    current = {}
    field = None
    for line in text.split("\n"):
        if line.strip() == "":
            if current:
                result.append(current)
            current, field = {}, None
        elif line[0] in " \t":
            if field is None:
                raise Bad(f"a continuation line without a field: {line!r}")
            current[field] += "\n" + line.strip()
        else:
            field, _, value = line.partition(":")
            if not _ or field in current:
                raise Bad(f"not a control field, or one given twice: {line!r}")
            current[field] = value.strip()
    if current:
        result.append(current)
    return result


def digest(path):
    sha = hashlib.sha256()
    size = 0
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""):
            sha.update(block)
            size += len(block)
    return size, sha.hexdigest()


def files_below(root):
    """Every entry below root, relative to it; links and other non-files
    are findings."""
    found, findings = set(), []
    if not root.exists():
        return found, findings
    for folder, dirs, names in os.walk(root):
        for name in dirs + names:
            path = Path(folder) / name
            if path.is_symlink():
                findings.append(f"{path}: a symbolic link")
            elif name in names and not path.is_file():
                findings.append(f"{path}: not a plain file")
            elif name in names:
                found.add(path.relative_to(root).as_posix())
    return found, findings


def safe(relative):
    parts = relative.split("/")
    return relative and not relative.startswith("/") and ".." not in parts and "" not in parts


def check_tree(repo, codename, release_text):
    """Findings of points 2 and 3 for the Release text, which the caller has
    checked; an empty list means the repository is as signed."""
    repo = Path(repo)
    dists = repo / "dists" / codename
    findings = []
    try:
        (release,) = stanzas(release_text)
    except (Bad, ValueError) as error:
        return [f"{dists}/Release: not one paragraph ({error})"]
    if release.get("Codename") != codename:
        findings.append(f"{dists}/Release: Codename is {release.get('Codename')!r}, not {codename}")
    listed = {}
    for line in release.get("SHA256", "").split("\n"):
        if not line.strip():
            continue
        parts = line.split()
        if len(parts) != 3 or not parts[1].isdigit() or not safe(parts[2]):
            findings.append(f"{dists}/Release: unreadable SHA256 line {line!r}")
            continue
        listed[parts[2]] = (int(parts[1]), parts[0].lower())
    if not listed:
        findings.append(f"{dists}/Release: no SHA256 entries")

    present, odd = files_below(dists)
    findings += odd
    for name in sorted(present - set(listed) - ALLOWED_UNLISTED):
        findings.append(f"{dists}/{name}: not listed in Release")
    packages = {}
    for name, (size, sha) in sorted(listed.items()):
        path = dists / name
        if not path.is_file():
            # apt-ftparchive lists the forms that are there; a listed file
            # that is missing is a finding all the same.
            findings.append(f"{path}: listed in Release, but missing")
            continue
        if digest(path) != (size, sha):
            findings.append(f"{path}: size or SHA256 differ from Release")
            continue
        base = name.rsplit("/", 1)[-1]
        if base.split(".")[0] != "Packages":
            continue
        raw = path.read_bytes()
        opener = {".gz": gzip.decompress, ".xz": lzma.decompress, ".bz2": bz2.decompress}
        suffix = path.suffix if path.suffix in opener else ""
        try:
            text = (opener[suffix](raw) if suffix else raw).decode("utf-8")
            entries = stanzas(text)
        except (Bad, OSError, ValueError, EOFError) as error:
            findings.append(f"{path}: not readable ({error})")
            continue
        packages[name] = entries

    expected = {}
    for name, entries in packages.items():
        seen = {}
        for entry in entries:
            file_name = entry.get("Filename", "")
            size, sha = entry.get("Size", ""), entry.get("SHA256", "").lower()
            if not safe(file_name) or not file_name.startswith("pool/") or not size.isdigit() or len(sha) != 64:
                findings.append(f"{dists}/{name}: an entry without a usable Filename, Size or SHA256")
                continue
            if file_name in seen:
                findings.append(f"{dists}/{name}: {file_name} is listed twice")
            seen[file_name] = (int(size), sha)
        for file_name, value in seen.items():
            if expected.setdefault(file_name, value) != value:
                findings.append(f"{file_name}: the Packages files disagree about it")
    # Every form of the same Packages (plain, .gz, .xz) must list the same.
    groups = {}
    for name, entries in packages.items():
        key = name.split("/Packages")[0]
        listing = sorted((e.get("Filename"), e.get("Size"), e.get("SHA256")) for e in entries)
        if groups.setdefault(key, listing) != listing:
            findings.append(f"{dists}/{name}: differs from another form of the same Packages")

    pool, odd = files_below(repo / "pool")
    findings += odd
    for relative in sorted(pool):
        file_name = "pool/" + relative
        if file_name not in expected:
            findings.append(f"{repo}/{file_name}: in the pool, but in no signed Packages file")
        elif digest(repo / file_name) != expected[file_name]:
            findings.append(f"{repo}/{file_name}: size or SHA256 differ from the signed Packages")
    for file_name in sorted(set(expected) - {"pool/" + p for p in pool}):
        findings.append(f"{repo}/{file_name}: in the signed Packages, but missing")
    return findings


# What may be in the repository folder besides dists/ and pool/.
ROOT_FILES = {"lotse-archive-keyring.asc", "lotse.sources"}


def check_root(repo, codename):
    """Findings about the folder itself: nothing but dists/CODENAME, pool/
    and the two files, and no symbolic link on the way."""
    findings = []
    for path in (repo, repo / "dists", repo / "dists" / codename, repo / "pool"):
        if path.is_symlink():
            findings.append(f"{path}: a symbolic link")
    if findings or not repo.exists():
        return findings
    for entry in sorted(repo.iterdir()):
        if entry.name in ("dists", "pool") and entry.is_dir():
            continue
        if entry.name in ROOT_FILES and entry.is_file() and not entry.is_symlink():
            continue
        findings.append(f"{entry}: does not belong in the repository")
    if (repo / "dists").is_dir():
        for entry in sorted((repo / "dists").iterdir()):
            if entry.name != codename:
                findings.append(f"{entry}: does not belong in the repository")
    return findings


def check(repo, key_file, codename):
    repo = Path(repo)
    dists = repo / "dists" / codename
    odd_root = check_root(repo, codename)
    if odd_root:
        return odd_root
    in_dists, odd_dists = files_below(repo / "dists")
    in_pool, odd_pool = files_below(repo / "pool")
    if not in_dists and not in_pool and not odd_dists and not odd_pool:
        return None
    text = verify(dists / "InRelease", key_file)
    if (dists / "Release").exists() and (dists / "Release").read_bytes() != text:
        raise Bad(f"{dists}/Release is not the text signed in InRelease")
    if (dists / "Release.gpg").exists():
        verify(dists / "Release", key_file, detached=dists / "Release.gpg")
    return check_tree(repo, codename, text.decode("utf-8"))


def main(argv):
    if len(argv) not in (3, 4):
        print("usage: scripts/check-pool.py REPO_DIR KEY_FILE [CODENAME]", file=sys.stderr)
        return 2
    codename = argv[3] if len(argv) == 4 else "trixie"
    try:
        findings = check(argv[1], argv[2], codename)
    except (Bad, OSError) as error:
        findings = [str(error)]
    for finding in findings or []:
        print(f"check-pool.py: {finding}", file=sys.stderr)
    if findings is None:
        print(f"check-pool.py: {argv[1]} is empty: nothing to check (right only for the first release)")
        return 0
    if findings:
        print("check-pool.py: the published repository differs from what was signed; nothing is signed", file=sys.stderr)
        return 1
    print(f"check-pool.py: {argv[1]} is as signed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
