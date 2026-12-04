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

## Build tools

On the Dev-VM, besides the build dependencies of the package (debian/control):
`lintian`, `apt-utils` (apt-ftparchive), `gnupg`, `gpgv`, `xz-utils`,
`git`. `python3-markdown` of trixie builds the site and, since 1.4.0, the
pages in the package; it is a build dependency in debian/control. The
tests need what docs/site/contributing.md names (xvfb, openssh-server,
breeze-icon-theme, ...). The workflow installs all of them in its
container.

## Once, before the first release

1. **The address.** Put the noreply address of the GitHub account (GitHub,
   Settings, Emails: `ID+Der-Felix@users.noreply.github.com`) into
   `packaging/identity`, run `scripts/apply-identity.sh`, check `git diff`
   and commit. The commits of `main` were made with the placeholder; give
   them the address before the first push:

        addr='ID+Der-Felix@users.noreply.github.com'
        git -c user.name=Felix -c user.email="$addr" rebase --root \
            --exec 'git commit --amend --no-edit --reset-author'
        git log --format='%an <%ae> / %cn <%ce>' | sort -u

   The last line must show only that address. The rebase gives the commits
   new hashes and the time of now: push `main` to Gitea once with
   `--force-with-lease` afterwards (before anything is on GitHub). Until it
   is set,
   `scripts/check-public.sh -r` refuses the placeholder, and with it every
   signed release.

2. **The signing key** (next section). Its public part goes into
   `packaging/lotse-archive-keyring.asc`; commit it.

3. **The secrets** of the repository in Gitea (Settings, Actions, Secrets):

   | Secret | Content |
   |---|---|
   | `APT_SIGNING_KEY` | The signing subkey, armored, without passphrase (next section). |
   | `GH_PUBLISH_TOKEN` | A fine-grained GitHub token for the repository Der-Felix/lotse only, permissions "Contents: Read and write" and "Workflows: Read and write" (GitHub refuses pushes that touch `.github/workflows/` without it), with an expiry date. |
   | `INTERNAL_PATTERNS` | The list of internal names for `scripts/check-public.sh`: one extended regular expression per line, matched without regard to case. It is not in the repository, because it would publish them. |

   The workflow loads `APT_SIGNING_KEY` only in the step that signs, as a
   user of its own (not the one that built and ran the tests), into a
   folder on tmpfs that is deleted after the step, and removes the variable
   before scripts/release.sh starts; release.sh takes `GH_PUBLISH_TOKEN` out
   of its environment at once and hands it only to `git push` and
   `scripts/github-release.py`. Gitea masks secrets in the log; no step
   prints them.

4. **The runner** of Gitea: a runner with the label `ubuntu-latest` that
   runs jobs in containers (act_runner in docker mode). The jobs use the
   image `debian:trixie` and need deb.debian.org (packages), crates.io
   (`scripts/vendor.sh`) and github.com.

5. **GitHub Pages:** after the first release has pushed `gh-pages`:
   repository Settings, Pages, "Deploy from a branch", `gh-pages`, `/`.

6. Push `main` to Gitea. The workflow `.gitea/workflows/ci.yml` runs on
   every push: build, tests, lintian, the site, and the search for internal
   names, which turns the run red on a hit.

## The signing key

One OpenPGP key signs the repository (InRelease, Release.gpg) and
`SHA256SUMS`. Its primary key stays offline with the maintainer; a signing
subkey with an expiry date does the signing, on the Dev-VM and in the
workflow. Ed25519 is accepted by apt of Debian 13. No script makes a key;
these commands are for the maintainer, on a trusted machine:

    gpg --quick-generate-key 'Lotse Archive Signing Key' ed25519 cert 5y
    fpr=FINGERPRINT_OF_THE_NEW_KEY        # 40 hex digits, gpg prints it
    gpg --quick-add-key "$fpr" ed25519 sign 2y
    gpg --armor --export "$fpr" > packaging/lotse-archive-keyring.asc
    gpg --output lotse-revoke.asc --gen-revoke "$fpr"   # keep it offline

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

## Making a release

1. The version in Cargo.toml (`[workspace.package]`), meson.build, the
   newest `<release>` of the metainfo, debian/changelog (not UNRELEASED) and
   a section `## [VERSION]` in CHANGELOG.md: scripts/release.sh stops if
   they differ. Commit, with fmt, clippy and build as always.
2. Tag the commit and push both to Gitea:

        git tag -a vVERSION -m 'Lotse VERSION'
        git push GITEA_REMOTE main vVERSION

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
   and try `apt update` against it.

### By hand on the Dev-VM

`scripts/release.sh` does the same steps. Run it from a clean working tree
on the tag:

    scripts/release.sh -u -p PATTERN_FILE - ~/.cache/lotse-release/dry   # dry run
    scripts/release.sh -p PATTERN_FILE FPR ~/.cache/lotse-release/1     # signed, not published
    scripts/release.sh -P -p PATTERN_FILE FPR ~/.cache/lotse-release/2  # published

Every run shows, before anything is pushed, what goes to GitHub: the
commits of main and every file with its size, every file of gh-pages with
its size and whether it is new, changed or deleted, the files of the
Release, and the fingerprints of the key with their expiry dates. A file
over 100 MB in a commit that goes up stops the run (GitHub refuses it).
Without `-P` it stops there and leaves what it made:
`WORK_DIR/pages` (the next state of gh-pages, committed locally),
`WORK_DIR/release`, and the lists `push-main.txt` and `push-pages.txt`.
`-P` needs `GH_PUBLISH_TOKEN` in the environment (the
token of the secret, or one of your own with the same rights); the pushes
and the GitHub Release use it.

### When a run breaks off

Running it again is safe. The pushes are not forced; a tag or a commit that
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
GitHub Pages.
