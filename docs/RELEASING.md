<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Releasing Lotse

Where things are:

- The private Gitea is the place of work. It has the whole history; its
  branch `main` is the one that is published.
- The public repository is https://github.com/Der-Felix/lotse. Its `main`
  and its tags are pushed there by the release, never edited there.
- GitHub Pages serves the branch `gh-pages` of that repository at
  https://der-felix.github.io/lotse/: the documentation site at the root,
  the APT repository below `/apt/`, its public key as
  `/apt/lotse-archive-keyring.asc`.
- Each release on GitHub has the .deb, the -dbgsym package, `SHA256SUMS`,
  `SHA256SUMS.asc` and the release notes (the section of the version in
  CHANGELOG.md).

There is no runner of Gitea yet. Until there is, a release is made by hand
on the Dev-VM with `scripts/release.sh`, as below; the workflow of Gitea
runs the same script later (section "With the runner of Gitea").

## Build tools

On the Dev-VM, besides the build dependencies of the package (debian/control):
`lintian`, `apt-utils` (apt-ftparchive), `gnupg`, `gpgv`, `xz-utils`,
`git`. `python3-markdown` of trixie builds the site and, since 1.4.0, the
pages in the package; it is a build dependency in debian/control. The
tests need what docs/site/contributing.md names (xvfb, openssh-server,
breeze-icon-theme, ...). The workflow installs all of them in its
container.

## The first release, by hand on the Dev-VM

Each command in the order you type it, in one shell on the Dev-VM, in the
working tree of Lotse on the branch `main`. `origin` is the Gitea there.
Nothing reaches GitHub before step 9. First, in that shell:

    patterns=~/.config/lotse-release/internal-patterns
    export GPG_TTY=$(tty)

`patterns` is the list of internal names for `scripts/check-public.sh`
(one extended regular expression per line), kept outside the repository.
`GPG_TTY` lets gpg ask for a passphrase in the terminal.

1. **The address.** Put the noreply address of the GitHub account (GitHub,
   Settings, Emails: `ID+Der-Felix@users.noreply.github.com`) into
   `packaging/identity` (`PUBLIC_EMAIL`). Then make it the address of
   every commit and tag of this working tree, write it into the files,
   and give the earlier commits, made with the placeholder, the same
   address:

        addr='ID+Der-Felix@users.noreply.github.com'
        git config user.name Felix
        git config user.email "$addr"
        scripts/apply-identity.sh
        git diff
        git commit -am 'Identity: the public address of the maintainer'
        git rebase --root --exec 'git commit --amend --no-edit --reset-author'
        git log --format='%an <%ae> / %cn <%ce>' | sort -u
        git push --force-with-lease origin main

   `git config` without `--global` holds for this working tree only, so
   the commits and the tag below get that address and not the one of
   `~/.gitconfig`. The `git log` line must show only that address. The
   rebase gives the commits new hashes and the time of now, so Gitea gets
   them once with `--force-with-lease`, before anything is on GitHub. Until
   the address is set, `scripts/check-public.sh -r` refuses the
   placeholder, and with it every signed run.

   Since 2026-12-16 the address is one that receives mail (DECISIONS 413):
   Debian sends the reports of bugs to the maintainer. A later change goes
   the same way without the rebase: `PUBLIC_EMAIL` in `packaging/identity`,
   `git config user.email`, `scripts/apply-identity.sh`, one commit; the
   commits before it keep their address.

2. **The signing key.** No script makes it (see "The signing key" below
   for what it is). Make it on a machine you trust that keeps the primary
   key offline, not in the working tree:

        export GPG_TTY=$(tty)
        gpg --quick-generate-key 'Lotse Archive Signing Key' ed25519 cert 5y
        fpr=FINGERPRINT_OF_THE_NEW_KEY        # 40 hex digits, gpg prints it
        gpg --quick-add-key "$fpr" ed25519 sign 2y
        gpg --output ~/lotse-revoke.asc --gen-revoke "$fpr"
        gpg --armor --export "$fpr" > ~/lotse-archive-keyring.asc
        gpg --list-keys --with-subkey-fingerprints "$fpr"
        gpg --armor --export-secret-subkeys "SUB!" > ~/subkey.asc

   `SUB` is the fingerprint of the signing subkey that the `--list-keys`
   line shows; the `!` takes that one subkey only. Keep
   `lotse-revoke.asc` offline. Bring `lotse-archive-keyring.asc` and
   `subkey.asc` to the Dev-VM (a medium of your own), delete `subkey.asc`
   there with `shred -u ~/subkey.asc`, and on the Dev-VM, in the shell of
   the release (`KEYS` is where the two files are now):

        gpg --import KEYS/subkey.asc && shred -u KEYS/subkey.asc
        fpr=FINGERPRINT_OF_THE_KEY
        gpg --list-secret-keys "$fpr"
        cp KEYS/lotse-archive-keyring.asc packaging/lotse-archive-keyring.asc
        gpg --show-keys packaging/lotse-archive-keyring.asc
        git add packaging/lotse-archive-keyring.asc
        git commit -m 'APT repository: the public signing key'

   `--list-secret-keys` shows `sec#` (the primary key is not here) and
   `ssb` (the signing subkey is). Made on the Dev-VM itself instead, the
   commands of the first block run there and the primary key stays on
   the Dev-VM, which is not the recommended way; write `lotse-revoke.asc` outside the working tree all the
   same.

3. **The check of the version and of the tree.** The version in
   Cargo.toml (`[workspace.package]`), meson.build, the newest `<release>`
   of the metainfo, debian/changelog (not UNRELEASED), a section
   `## [VERSION]` in CHANGELOG.md and `Project-Id-Version` of po/lotse.pot
   and the po files (written by `po/update-po.sh` from Cargo.toml) must
   agree; scripts/release.sh stops if they do not. After 1.5.0 the code
   map of the website belongs to it as well: after the version commit,
   `scripts/code-map.sh` writes docs/graph/GRAPH_REPORT.md and
   docs/graph/graph.html from it (graphify, outside Debian:
   `pipx install graphifyy==0.9.106`), and they are committed before the
   tag; release.sh stops if the report is made from another version.
   Then:

        scripts/check-public.sh -r -p "$patterns"
        git status --short

   The first must say "nothing found", the second nothing at all.

4. **The tag**, on the commit that is released (here 1.4.0), and the
   check of all addresses:

        git tag -a v1.4.0 -m 'Lotse 1.4.0'
        git log --format='%an <%ae> / %cn <%ce>' | sort -u
        git for-each-ref --format='%(taggername) %(taggeremail)' refs/tags

   Both must show only the address of step 1. The tag stays here and not
   in Gitea until step 11 (GitHub gets it in step 9). If a check below
   fails: `git tag -d v1.4.0`, fix, commit, tag again, and make the dry
   run of step 7 anew in an empty folder (`rm -rf ~/.cache/lotse-release/dry
   ~/.cache/lotse-release/signed` first): steps 8 and 9 take the packages of
   that folder, and release.sh checks only their version, not their
   commit.

5. **The repository on GitHub.** Der-Felix/lotse must exist, be public,
   and be empty or hold only an earlier release: make it without README,
   licence or .gitignore, so that the first push of `main` goes forward.
   GitHub Pages is switched on in step 12, after gh-pages exists.

6. **The GitHub token.** GitHub, Settings, Developer settings, Personal
   access tokens, Fine-grained tokens, "Generate new token": resource
   owner Der-Felix, "Only select repositories" Der-Felix/lotse,
   permissions "Contents: Read and write" and "Workflows: Read and write"
   (GitHub refuses pushes that touch `.github/workflows/` without it), an
   expiry date of a few days. Copy it, then in the shell of the release:

        read -rs GH_PUBLISH_TOKEN    # paste, Enter; nothing is shown
        export GH_PUBLISH_TOKEN

   `read` keeps it out of the history of the shell. Only the run with
   `-P` (step 9) needs it; release.sh hands it to `git push` and
   `scripts/github-release.py` alone.

7. **The dry run**, without signatures and without pushing: the package
   from the commit of the tag, lintian, all tests (the tests of the window
   under Xvfb included, which takes a while), the site and the repository.
   The build and the tests run as you; so that gpg-agent does not hold the
   unlocked subkey meanwhile, end it first:

        gpgconf --kill gpg-agent
        scripts/release.sh -u -p "$patterns" - ~/.cache/lotse-release/dry

   If the `vendor/` of the working tree was made for another Cargo.lock
   (an earlier version), the run says so and makes it anew in its copy,
   which needs crates.io. It must end with "Not published" and must not
   warn of changes that are not committed or of a missing tag. Before
   that it shows what would go to GitHub: the commits and every file of
   `main` with its size, every file of `gh-pages` (new, changed or
   deleted), the files of the Release.
   The lists stay as `push-main.txt` and `push-pages.txt` in the folder.
   A file over 100 MB in a commit that goes up stops the run (GitHub
   refuses it).

8. **The signed run**, still without pushing, with the packages of the
   dry run (same commit, tested there):

        scripts/release.sh -d ~/.cache/lotse-release/dry/build -T \
            -p "$patterns" "$fpr" ~/.cache/lotse-release/signed

   gpg asks for the passphrase. The run checks that `$fpr` is the key of
   `packaging/lotse-archive-keyring.asc`, signs the repository and
   `SHA256SUMS`, checks the signatures with that file alone, and shows the
   same lists and the fingerprints of the primary key and its subkeys with
   their expiry dates: compare them with step 2. Look at
   `~/.cache/lotse-release/signed/pages` (the next gh-pages, committed
   locally) and `.../signed/release`.

9. **The real run**, the same with `-P`:

        scripts/release.sh -P -d ~/.cache/lotse-release/dry/build -T \
            -p "$patterns" "$fpr" ~/.cache/lotse-release/publish

   It shows the lists once more and then pushes: the commit of the tag as
   `main` and the tag (together, not forced), `gh-pages`, and the GitHub
   Release (a draft first, published when all files are up). If it breaks
   off, run it again with a new folder (`.../publish2`); see "When a run
   breaks off". Then:

        unset GH_PUBLISH_TOKEN

   and delete the token on GitHub if it is not needed again soon.

10. **What is on GitHub now:** the release page
    https://github.com/Der-Felix/lotse/releases/tag/v1.4.0 with the two
    packages, `SHA256SUMS` and `SHA256SUMS.asc`; `main` and the tag; the
    branch `gh-pages`.

11. **Gitea gets the commit and the tag:**

        git push origin main v1.4.0

    The tag starts the workflow `release.yml` in Gitea, and the push of
    `main` the workflow `ci.yml`; without a runner their jobs wait. Cancel
    them there (Actions), so that a runner set up later does not take them
    up.

12. **GitHub Pages**, once: repository Settings, Pages, "Deploy from a
    branch", branch `gh-pages`, folder `/ (root)`, Save. After a few
    minutes:

        curl -fsSI https://der-felix.github.io/lotse/ | head -n 1
        curl -fsS https://der-felix.github.io/lotse/apt/dists/trixie/InRelease | head -n 3

13. **The check on a fresh system**: a Debian 13 that has never seen Lotse,
    a new VM, or a container on the Dev-VM (needs the package `podman`):

        podman run --rm -it debian:trixie

    The commands are for root: the container starts as root, on a VM
    first `sudo -i`.

        apt update
        apt install -y ca-certificates curl gpg gpgv
        install -d -m 0755 /etc/apt/keyrings
        curl -fsSL -o /etc/apt/keyrings/lotse-archive-keyring.asc \
            https://der-felix.github.io/lotse/apt/lotse-archive-keyring.asc
        gpg --show-keys /etc/apt/keyrings/lotse-archive-keyring.asc
        curl -fsSL -o /etc/apt/sources.list.d/lotse.sources \
            https://der-felix.github.io/lotse/apt/lotse.sources
        apt update
        apt install -y lotse
        dpkg-query -W lotse
        apt policy lotse

    The fingerprint must be the one of step 2; `apt update` must read the
    repository without a warning about its signature; `dpkg-query` must
    show `1.4.0-1`, and `apt policy` the repository as its source. On a VM
    with a desktop, start Lotse once as your user. The packages of the
    Release itself:

        cd "$(mktemp -d)"
        curl -fsSLO https://github.com/Der-Felix/lotse/releases/download/v1.4.0/SHA256SUMS
        curl -fsSLO https://github.com/Der-Felix/lotse/releases/download/v1.4.0/SHA256SUMS.asc
        curl -fsSLO https://github.com/Der-Felix/lotse/releases/download/v1.4.0/lotse_1.4.0-1_amd64.deb
        gpg --dearmor < /etc/apt/keyrings/lotse-archive-keyring.asc > lotse.gpg
        gpgv --keyring ./lotse.gpg SHA256SUMS.asc SHA256SUMS
        sha256sum --check --ignore-missing SHA256SUMS

14. The work folders can go once the release is out:

        rm -rf ~/.cache/lotse-release/dry ~/.cache/lotse-release/signed \
            ~/.cache/lotse-release/publish

## Later releases by hand

The address (with `git config` of the working tree), the key, the
repository on GitHub and Pages are there. In a new shell set `patterns`,
`GPG_TTY` (top of the previous section) and `fpr` again. For version
VERSION: steps 3 and 4 (the tag `vVERSION`), 6 (a token), 7 to 9 (the
folders of step 14 are gone by then, or take new names), 11, 13 and 14.
The run checks the published repository before it signs anything and
keeps every earlier package in it.

## The Windows files

A release can carry the Windows files: the setup program and the zip. They
are built on a Windows machine with the environment of docs/PACKAGING.md
("Windows") and NSIS (`mingw-w64-ucrt-x86_64-nsis`), from a checkout of the
tag with nothing changed in it:

    git worktree add ..\lotse-vVERSION vVERSION
    cd ..\lotse-vVERSION
    scripts\windows-bundle.ps1 -Installer -Out DIR

`DIR` then holds `lotse-VERSION-windows-x86_64.zip` and
`lotse-VERSION-windows-x86_64-setup.exe`. Give the folder to the release as
`scripts/release.sh -W DIR` (on the machine of the release, a copy of it).
The run reads the commit that the zip names (`share/doc/lotse/source.txt`)
and stops if it is not the commit of the tag or if the working tree had
changes; then both files go into SHA256SUMS, its signature and the Release,
and the release notes say how to install them. Without `-W` the Release
has the Debian packages only. The workflow of Gitea has no Windows runner
and makes no Windows files.

## With the runner of Gitea

Later, a runner of Gitea makes the release on a tag. Once:

1. **The secrets** of the repository in Gitea (Settings, Actions, Secrets):

   | Secret | Content |
   |---|---|
   | `APT_SIGNING_KEY` | The signing subkey, armored, without passphrase ("The secret APT_SIGNING_KEY" below). |
   | `GH_PUBLISH_TOKEN` | A fine-grained GitHub token for the repository Der-Felix/lotse only, permissions "Contents: Read and write" and "Workflows: Read and write" (GitHub refuses pushes that touch `.github/workflows/` without it), with an expiry date. |
   | `INTERNAL_PATTERNS` | The list of internal names for `scripts/check-public.sh`: one extended regular expression per line, matched without regard to case. It is not in the repository, because it would publish them. |

   The workflow loads `APT_SIGNING_KEY` only in the step that signs, as a
   user of its own (not the one that built and ran the tests), into a
   folder on tmpfs that is deleted after the step, and removes the variable
   before scripts/release.sh starts; release.sh takes `GH_PUBLISH_TOKEN` out
   of its environment at once and hands it only to `git push` and
   `scripts/github-release.py`. Gitea masks secrets in the log; no step
   prints them.

2. **The runner** of Gitea: a runner with the label `ubuntu-latest` that
   runs jobs in containers (act_runner in docker mode). The jobs use the
   image `debian:trixie` and need deb.debian.org (packages), crates.io
   (`scripts/vendor.sh`) and github.com.

3. Push `main` to Gitea. The workflow `.gitea/workflows/ci.yml` runs on
   every push: build, tests, lintian, the site, and the search for internal
   names, which turns the run red on a hit.

Then a release is:

1. The version as in step 3 of the first release, committed, with fmt,
   clippy and build as always; then `scripts/code-map.sh` and its two
   files committed.
2. Tag the commit and push both to Gitea:

        git tag -a vVERSION -m 'Lotse VERSION'
        git push origin main vVERSION

3. The workflow `.gitea/workflows/release.yml` starts on the tag:
   1. **Build and test**, without the key: `scripts/release.sh -B`. The
      package from the commit of the tag (`git archive`, vendored crates),
      lintian (errors and warnings stop it), `cargo test`, the tests of the
      window under Xvfb (no display), `scripts/check-pool-test.py`, and
      `scripts/check-public.sh` with `INTERNAL_PATTERNS`.
   2. **Sign and publish**, with the key: `scripts/release.sh -d ... -T -P`.
      - The key of the secret must be the key of
        `packaging/lotse-archive-keyring.asc`, else it stops; the
        placeholder address of packaging/identity stops it too.
      - It fetches gh-pages from GitHub and checks the APT repository there
        before anything is signed: no symbolic link in gh-pages, nothing in
        `apt/` but `dists/trixie/`, `pool/` and the two files; InRelease
        must carry a good signature of that key (of a key neither expired
        nor revoked), and every package in the pool must be listed with
        size and SHA256 in the signed Packages; any difference, or a file
        that is not listed, stops the run, and nothing is signed. Only the
        first release (no gh-pages and no earlier tag v*, neither in the
        clone of Gitea nor on GitHub) has an
        empty repository and skips this; an empty one after earlier
        releases stops the run. The package of every earlier release must
        still be in the pool.
      - It adds the new package, makes the index anew from the whole pool
        (older releases stay), signs InRelease and Release.gpg, checks them
        again, builds the site, signs SHA256SUMS.
      - Then it pushes: the commit of the tag as `main` and the tag (no
        force, main and the tag together with `--atomic`; the commit must
        be on main), the new commit of `gh-pages`, and the GitHub Release
        (as a draft first, published when all files are up).
4. Look at the release on GitHub and at https://der-felix.github.io/lotse/,
   and check it as in step 13 of the first release.

### The secret APT_SIGNING_KEY

For the secret `APT_SIGNING_KEY`, the signing subkey alone and without
passphrase, made in a folder that is deleted afterwards. `SUB` is the
fingerprint of the current signing subkey (`gpg --list-keys
--with-subkey-fingerprints "$fpr"`); the `!` takes that one subkey only,
not an older one:

    tmp=$(mktemp -d)
    gpg --armor --export-secret-subkeys "SUB!" |
        GNUPGHOME=$tmp gpg --batch --import
    GNUPGHOME=$tmp gpg --passwd "$fpr"      # an empty passphrase
    GNUPGHOME=$tmp gpg --armor --export-secret-subkeys "SUB!" > "$tmp/ci.asc"
    # paste the content of $tmp/ci.asc into the secret, then:
    GNUPGHOME=$tmp gpgconf --kill gpg-agent
    rm -rf "$tmp"

Clear the clipboard afterwards.

## The signing key

One OpenPGP key signs the repository (InRelease, Release.gpg) and
`SHA256SUMS`. Its primary key stays offline with the maintainer; a signing
subkey with an expiry date does the signing, on the Dev-VM and in the
workflow. Ed25519 is accepted by apt of Debian 13. No script makes a key;
step 2 of the first release has the commands. Keep `lotse-revoke.asc` and
the primary key offline.

KEY_ID of scripts/release.sh and scripts/apt-repo.sh is `$fpr`, the
fingerprint of the primary key. Both stop if it is not the key of
`packaging/lotse-archive-keyring.asc` or if no secret key for it is at hand,
and they check every signature with that file alone.

### Extending it

Before the subkey expires (it is 2 years above), and the primary key
(5 years) before it does:

    gpg --quick-set-expire "$fpr" 2y '*'    # the subkeys
    gpg --quick-set-expire "$fpr" 5y        # the primary key, when due
    gpg --armor --export "$fpr" > packaging/lotse-archive-keyring.asc

Commit the file, renew `APT_SIGNING_KEY` as above, and make a release: it
publishes the new public key at `/apt/lotse-archive-keyring.asc`.

**Users must fetch the key again** before the old date, or apt stops
accepting the repository on that day:

    sudo curl -fsSL -o /etc/apt/keyrings/lotse-archive-keyring.asc \
        https://der-felix.github.io/lotse/apt/lotse-archive-keyring.asc

Say so in the release notes of that release and in the README, a few months
ahead. The fingerprint stays the same.

### Replacing the key

The check of gh-pages takes a signature of a revoked or expired key as no
signature. So after a key was replaced, the next release stops there, and
which way goes on depends on what happened:

- **A key was lost, not exposed** (nobody else can have it): the published
  repository can still be trusted.
  - The subkey: revoke it (`gpg --edit-key "$fpr"`, `key N`, `revkey`,
    `save`), add a new one (`gpg --quick-add-key "$fpr" ed25519 sign 2y`),
    export the public key into `packaging/lotse-archive-keyring.asc`, renew
    `APT_SIGNING_KEY`. The fingerprint stays.
  - The primary key: make a new key as above and put it into
    `packaging/lotse-archive-keyring.asc`.
  - Either way, run the next release once by hand with the public key file
    as it was before (from git): `scripts/release.sh -K OLD_KEY_FILE -P FPR
    WORK_DIR`. It checks the published repository with the old key and signs
    it with the new one.

- **A key was exposed** (the subkey or the primary key): the published
  repository cannot be trusted any longer, whatever it holds may have been
  signed by someone else.
  1. Revoke the exposed key: the subkey as above, or the primary key with
     `lotse-revoke.asc`; make the new key, export it into
     `packaging/lotse-archive-keyring.asc`, renew `APT_SIGNING_KEY`.
  2. Take the .deb files of the earlier releases from a copy that you
     trust, and compare each with the `SHA256SUMS` of its release, which you
     also have from a trusted copy. Put them into one folder, `DEBS`.
  3. Remove `apt/` from gh-pages in a commit of its own and push it.
  4. Run the release by hand with `scripts/release.sh -E DEBS -P FPR
     WORK_DIR`: `-E` starts the repository anew (it refuses to do that
     otherwise), adds the packages of DEBS, and checks that every earlier
     release has its package in it.

- **What users must do:** fetch the key file again (the command under
  "Extending it") and compare its fingerprint with the one in the release
  notes and the README, which name the old and the new key. Until they do,
  apt reports the signature as one of an unknown or revoked key. After an
  exposure, tell them in the README, the release notes and a pinned issue
  since when the key may have been misused, and that a package installed
  since then should be checked against the SHA256SUMS of its release.

## When a run breaks off

Running it again is safe, with a new or empty WORK_DIR (release.sh
refuses one that holds something). The pushes are not forced; a tag or a commit that
is there already is no change. A package that is in the pool already is
kept, not replaced. A draft release of the same tag is deleted and made
anew; a published release is never changed. If gh-pages was pushed but the
release was not, the next run finds the new package in the signed pool and
goes on. If a run stops at the check of gh-pages, do not work around it:
find out who changed the branch. The same holds when main on GitHub is
not before the commit of the tag (for example, an older tag run again):
the run stops before any push. A tag whose release never got out stops every later
release (its package is missing from the pool): publish that tag first,
or delete it in Gitea if the release is given up.

## What was not tested

Checked on the Dev-VM: the repository from test packages
(`scripts/check-pool-test.py`: apt-repo.sh, apt reading it as a simulation,
the check of the folder, the pool and of signatures, with Debian's own
InRelease as the example of a good signature, and the judgement of what
gpgv says about expired and revoked keys from its status lines), the dry
run of `scripts/release.sh -u` against a local repository standing in for
GitHub, the syntax of the workflows. Not tested, because it cannot be from here: a
signature with the real key (no key was made), the workflow in the Gitea
runner, the pushes to GitHub, the GitHub Release through the API, and
GitHub Pages. Of the first release by hand, only the dry run (step 7) was
run, against a local stand-in for GitHub (`-g file://...`) and with the
packages of an earlier build (`-T -d`); the other
steps need the address, the key or GitHub and were not run. Step 13 takes
the source file that the repository publishes (`apt/lotse.sources`, the
same lines as the `printf` of docs/site/installation.md); neither was run
against the real repository.
