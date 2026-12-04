#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Tests scripts/check-pool.py and scripts/apt-repo.sh with a pool prepared
# here: two small packages, an unsigned repository made by apt-repo.sh -u,
# then changes that must be found (a swapped package first).
#
# The signature check is tried with a signature that exists on every Debian
# system: the InRelease of Debian trixie in /var/lib/apt/lists/ and the key
# in debian-archive-keyring. No key is created. Without that InRelease
# (apt update never ran) that part is skipped and says so.
#
# Usage: scripts/check-pool-test.py
# Temporary files go below TMPDIR.

import base64
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("check_pool", ROOT / "scripts" / "check-pool.py")
check_pool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_pool)

DEBIAN_INRELEASE = Path("/var/lib/apt/lists/deb.debian.org_debian_dists_trixie_InRelease")
# Debian signs with three keys (the automatic keys of trixie and of the
# release before, and the release key); gpgv wants all of them, as
# check-pool.py wants every signature to verify. debian-archive-keyring.gpg
# has them all; the release key alone must not do.
DEBIAN_KEYS = [Path("/usr/share/keyrings/debian-archive-keyring.gpg"),
               Path("/usr/share/keyrings/debian-archive-trixie-stable.gpg")]
OTHER_KEY = Path("/usr/share/keyrings/debian-archive-bookworm-stable.gpg")

failures = []


def expect(what, condition, detail=""):
    print(f"{'ok  ' if condition else 'FAIL'} {what}" + (f": {detail}" if detail and not condition else ""))
    if not condition:
        failures.append(what)


def make_deb(folder, version, content):
    """A package lotse VERSION for amd64 with one file of CONTENT."""
    tree = folder / f"tree-{version}-{len(content)}"
    (tree / "DEBIAN").mkdir(parents=True)
    (tree / "usr/share/doc/lotse").mkdir(parents=True)
    (tree / "usr/share/doc/lotse/note").write_text(content)
    (tree / "DEBIAN/control").write_text(
        f"Package: lotse\nVersion: {version}\nArchitecture: amd64\n"
        "Maintainer: Test <test@example.org>\nDescription: test package\n"
    )
    deb = folder / f"lotse_{version}_amd64.deb"
    subprocess.run(["dpkg-deb", "--root-owner-group", "-Zxz", "--build", str(tree), str(deb)],
                   check=True, capture_output=True)
    shutil.rmtree(tree)
    return deb


def findings(repo):
    text = (repo / "dists/trixie/Release").read_text()
    return check_pool.check_tree(repo, "trixie", text)


def armor(data):
    """An armored public key block of binary DATA, CRC-24 included."""
    crc = 0xB704CE
    for byte in data:
        crc ^= byte << 16
        for _ in range(8):
            crc <<= 1
            if crc & 0x1000000:
                crc ^= 0x1864CFB
    crc &= 0xFFFFFF
    body = base64.b64encode(data).decode()
    lines = [body[i:i + 64] for i in range(0, len(body), 64)]
    checksum = base64.b64encode(crc.to_bytes(3, "big")).decode()
    return ("-----BEGIN PGP PUBLIC KEY BLOCK-----\nComment: test\n\n" + "\n".join(lines)
            + f"\n={checksum}\n-----END PGP PUBLIC KEY BLOCK-----\n").encode()


def main():
    with tempfile.TemporaryDirectory(prefix="lotse-pool-test-") as temp:
        temp = Path(temp)
        debs = temp / "debs"
        debs.mkdir()
        old = make_deb(debs, "1.0.0-1", "old\n")
        new = make_deb(debs, "1.1.0-1", "new\n")
        placeholder = temp / "key.asc"
        placeholder.write_text("not a key\n")

        ######
        ###### A repository from two releases, made by apt-repo.sh
        ######
        repo = temp / "apt"
        run = lambda *debs_: subprocess.run(
            ["sh", str(ROOT / "scripts/apt-repo.sh"), "-u", str(repo), str(placeholder), "-", *map(str, debs_)],
            capture_output=True, text=True)
        first = run(old)
        expect("apt-repo.sh makes a repository", first.returncode == 0, first.stderr)
        second = run(new)
        expect("apt-repo.sh adds the next release", second.returncode == 0, second.stderr)
        packages = (repo / "dists/trixie/main/binary-amd64/Packages").read_text()
        expect("the older release stays in Packages", "Version: 1.0.0-1" in packages and "Version: 1.1.0-1" in packages)
        expect("the repository is as listed", findings(repo) == [], findings(repo))
        release = (repo / "dists/trixie/Release").read_text()
        expect("Release has SHA256 and no MD5 or SHA1",
               "SHA256:" in release and "MD5Sum:" not in release and "SHA1:" not in release)
        sources = (repo / "lotse.sources").read_text()
        expect("lotse.sources names the key in /etc/apt/keyrings",
               "Signed-By: /etc/apt/keyrings/lotse-archive-keyring.asc" in sources)

        ######
        ###### apt itself reads it (as a simulation, without root)
        ######
        state = temp / "apt-state"
        for folder in ("lists/partial", "cache/archives/partial", "etc/sources.list.d", "etc/preferences.d"):
            (state / folder).mkdir(parents=True)
        (state / "etc/sources.list").write_text(f"deb [trusted=yes] file:{repo} trixie main\n")
        options = []
        for setting in (f"Dir::Etc={state}/etc", f"Dir::Etc::sourcelist={state}/etc/sources.list",
                        f"Dir::Etc::sourceparts={state}/etc/sources.list.d",
                        f"Dir::State::Lists={state}/lists", f"Dir::Cache={state}/cache",
                        "Debug::NoLocking=1", f"APT::Sandbox::User={os.environ.get('USER', 'root')}"):
            options += ["-o", setting]
        update = subprocess.run(["apt-get", *options, "update"], capture_output=True, text=True)
        expect("apt-get update reads the repository", update.returncode == 0 and "Err:" not in update.stdout,
               update.stdout + update.stderr)
        policy = subprocess.run(["apt-cache", *options, "madison", "lotse"], capture_output=True, text=True)
        expect("apt sees both versions", "1.0.0-1" in policy.stdout and "1.1.0-1" in policy.stdout,
               policy.stdout + policy.stderr)
        install = subprocess.run(["apt-get", *options, "-s", "install", "lotse=1.0.0-1"],
                                 capture_output=True, text=True)
        expect("apt could install the older version", "Inst lotse" in install.stdout or "Conf lotse" in install.stdout,
               install.stdout + install.stderr)

        swapped = make_deb(temp, "1.0.0-1", "something else\n")
        again = run(swapped)
        expect("apt-repo.sh refuses to replace a published package", again.returncode != 0)

        ######
        ###### Changes that must be found
        ######
        def probe(what, change):
            copy = temp / "probe"
            if copy.exists():
                shutil.rmtree(copy)
            shutil.copytree(repo, copy, symlinks=True)
            change(copy)
            result = findings(copy)
            expect(f"found: {what}", result != [], "nothing found")
            return result

        pool_old = "pool/main/l/lotse/lotse_1.0.0-1_amd64.deb"
        result = probe("a swapped package", lambda r: shutil.copyfile(swapped, r / pool_old))
        expect("the finding names the swapped package", any("lotse_1.0.0-1_amd64.deb" in f for f in result), result)
        probe("a package in the pool that no Packages lists",
              lambda r: shutil.copyfile(swapped, r / "pool/main/l/lotse/lotse_0.9.0-1_amd64.deb"))
        probe("another file in the pool", lambda r: (r / "pool/main/l/lotse/README").write_text("x"))
        probe("a listed package that is missing", lambda r: (r / pool_old).unlink())
        probe("a package that grew", lambda r: open(r / pool_old, "ab").write(b"\0"))
        probe("a changed Packages", lambda r: open(r / "dists/trixie/main/binary-amd64/Packages", "a").write("\n"))
        probe("a file in dists that Release does not list",
              lambda r: (r / "dists/trixie/main/binary-amd64/Packages.bz2").write_text("x"))
        probe("a symbolic link in the pool",
              lambda r: os.symlink("/etc/hostname", r / "pool/main/l/lotse/link.deb"))

        def edited_release(r):
            path = r / "dists/trixie/main/binary-amd64/Packages"
            text = path.read_text().replace("Version: 1.0.0-1", "Version: 1.0.0-2")
            path.write_text(text)
            for name in ("Packages.gz", "Packages.xz"):
                (r / "dists/trixie/main/binary-amd64" / name).unlink()
        probe("Packages changed and its compressed forms removed", edited_release)

        def root_probe(what, change):
            copy = temp / "probe"
            if copy.exists():
                shutil.rmtree(copy)
            shutil.copytree(repo, copy, symlinks=True)
            change(copy)
            expect(f"found: {what}", check_pool.check_root(copy, "trixie") != [], "nothing found")

        expect("the folder holds only what belongs there", check_pool.check_root(repo, "trixie") == [])
        root_probe("another file beside dists/ and pool/", lambda r: (r / "install.sh").write_text("x"))
        root_probe("another distribution", lambda r: (r / "dists/bookworm").mkdir())

        def linked_pool(r):
            shutil.move(r / "pool", r / "elsewhere")
            os.symlink("elsewhere", r / "pool")
        root_probe("pool/ as a symbolic link", linked_pool)

        ######
        ###### What gpgv says, judged (expired and revoked keys need a key
        ###### to sign with, so these are the status lines gpgv writes)
        ######
        mine = "A" * 40
        good = ["[GNUPG:] NEWSIG", "[GNUPG:] GOODSIG 1234 x", f"[GNUPG:] VALIDSIG BBBB 2026 1 0 4 0 22 8 01 {mine}"]
        expect("a good signature counts", check_pool.judge(good, {mine}))
        expect("lines before the first signature do not count as one",
               check_pool.judge(["[GNUPG:] PLAINTEXT 74 0"] + good, {mine}))
        for what, lines in [
            ("no signature at all", []),
            ("an expired key", ["[GNUPG:] NEWSIG", "[GNUPG:] EXPKEYSIG 1234 x", good[2]]),
            ("a revoked key", ["[GNUPG:] NEWSIG", "[GNUPG:] REVKEYSIG 1234 x", good[2]]),
            ("an expired signature", ["[GNUPG:] NEWSIG", "[GNUPG:] EXPSIG 1234 x", good[2]]),
            ("a primary key that is not the one", good[:2] + [good[2].replace(mine, "C" * 40)]),
            ("a second signature that cannot be checked", good + ["[GNUPG:] NEWSIG", "[GNUPG:] ERRSIG 99 1 8 01 1 9 X"]),
            ("a bad signature", ["[GNUPG:] NEWSIG", "[GNUPG:] BADSIG 1234 x"]),
        ]:
            expect(f"refused: {what}", not check_pool.judge(lines, {mine}))

        empty = temp / "empty"
        empty.mkdir()
        expect("an empty repository is the first release", check_pool.check(empty, placeholder, "trixie") is None)
        (empty / "pool").mkdir()
        (empty / "pool/x.deb").write_text("x")
        try:
            check_pool.check(empty, placeholder, "trixie")
            expect("a pool without a signed index is refused", False)
        except check_pool.Bad:
            expect("a pool without a signed index is refused", True)

        cli = subprocess.run([sys.executable, str(ROOT / "scripts/check-pool.py"), str(repo), str(placeholder)],
                             capture_output=True, text=True)
        expect("the command refuses a repository without a signature", cli.returncode == 1, cli.stdout)

        ######
        ###### The signature, with Debian's own
        ######
        if not DEBIAN_INRELEASE.exists() or not all(k.exists() for k in DEBIAN_KEYS):
            print(f"skip the signature: {DEBIAN_INRELEASE} or debian-archive-keyring is missing")
        else:
            DEBIAN_KEY = DEBIAN_KEYS[0]
            only_one = temp / "stable-only.gpg"
            only_one.write_bytes(DEBIAN_KEYS[1].read_bytes())
            text = check_pool.verify(DEBIAN_INRELEASE, DEBIAN_KEY)
            expect("a good signature gives the signed text", b"Codename: trixie" in text)
            armored = temp / "debian.asc"
            armored.write_bytes(armor(DEBIAN_KEY.read_bytes()))
            expect("an armored key works the same", check_pool.verify(DEBIAN_INRELEASE, armored) == text)
            for what, key, data in [
                ("a signature of another key", OTHER_KEY, DEBIAN_INRELEASE.read_bytes()),
                ("a further signature of an unknown key", only_one, DEBIAN_INRELEASE.read_bytes()),
                ("a changed signed text", DEBIAN_KEY,
                 DEBIAN_INRELEASE.read_bytes().replace(b"Codename: trixie", b"Codename: trixia", 1)),
            ]:
                signed = temp / "InRelease"
                signed.write_bytes(data)
                try:
                    check_pool.verify(signed, key)
                    expect(f"refused: {what}", False)
                except check_pool.Bad:
                    expect(f"refused: {what}", True)

    if failures:
        print(f"check-pool-test.py: {len(failures)} failed")
        return 1
    print("check-pool-test.py: all passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
