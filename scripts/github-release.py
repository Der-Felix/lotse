#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Makes the GitHub Release of a tag with its notes and files, through the
# REST API of GitHub. Called by scripts/release.sh -P.
#
# Usage: scripts/github-release.py OWNER/NAME TAG NOTES_FILE FILE...
#
# The token comes from the environment variable GH_PUBLISH_TOKEN (a token
# that may write the contents of the repository); it is never printed. The
# release is made as a draft, gets its files, and is published only when all
# are there. A draft of the same tag left by a run that broke off is deleted
# first; a release that is published already is never changed.

import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

API = "https://api.github.com"


class Stop(Exception):
    pass


def call(method, url, token, data=None, content_type="application/json"):
    body = None
    if data is not None:
        body = data if isinstance(data, bytes) else json.dumps(data).encode()
    request = urllib.request.Request(url, data=body, method=method)
    request.add_header("Accept", "application/vnd.github+json")
    request.add_header("X-GitHub-Api-Version", "2022-11-28")
    request.add_header("User-Agent", "lotse-release")
    request.add_header("Authorization", f"Bearer {token}")
    if body is not None:
        request.add_header("Content-Type", content_type)
    try:
        with urllib.request.urlopen(request, timeout=300) as answer:
            text = answer.read()
            return json.loads(text) if text else None
    except urllib.error.HTTPError as error:
        detail = error.read().decode("utf-8", "replace")[:300]
        raise Stop(f"{method} {url.split('?')[0]}: {error.code} {detail}") from None
    except urllib.error.URLError as error:
        raise Stop(f"{method} {url.split('?')[0]}: {error.reason}") from None


def main(argv):
    if len(argv) < 5:
        raise Stop("usage: scripts/github-release.py OWNER/NAME TAG NOTES_FILE FILE...")
    slug, tag, notes, files = argv[1], argv[2], Path(argv[3]), [Path(f) for f in argv[4:]]
    if slug.count("/") != 1 or not tag.startswith("v"):
        raise Stop(f"not OWNER/NAME and vVERSION: {slug} {tag}")
    token = os.environ.get("GH_PUBLISH_TOKEN", "")
    if not token:
        raise Stop("GH_PUBLISH_TOKEN is not set")
    for file in files:
        if not file.is_file():
            raise Stop(f"no such file: {file}")
    names = [file.name for file in files]
    if len(set(names)) != len(names):
        raise Stop("two files of the same name")

    # Drafts have no tag yet, so they are found in the list of releases.
    page = call("GET", f"{API}/repos/{slug}/releases?per_page=100", token)
    for release in page or []:
        if release.get("tag_name") != tag:
            continue
        if not release.get("draft"):
            raise Stop(f"the release {tag} is published already; it is not changed")
        print(f"github-release.py: deleting the draft of {tag} left by an earlier run")
        call("DELETE", f"{API}/repos/{slug}/releases/{release['id']}", token)

    release = call("POST", f"{API}/repos/{slug}/releases", token, {
        "tag_name": tag,
        "name": f"Lotse {tag[1:]}",
        "body": notes.read_text(encoding="utf-8"),
        "draft": True,
        "prerelease": False,
    })
    upload = release["upload_url"].split("{", 1)[0]
    for file in files:
        query = urllib.parse.urlencode({"name": file.name})
        call("POST", f"{upload}?{query}", token, file.read_bytes(), "application/octet-stream")
        print(f"github-release.py: uploaded {file.name}")
    call("PATCH", f"{API}/repos/{slug}/releases/{release['id']}", token,
         {"draft": False, "make_latest": "true"})
    print(f"github-release.py: published https://github.com/{slug}/releases/tag/{tag}")


if __name__ == "__main__":
    try:
        main(sys.argv)
    except Stop as stop:
        print(f"github-release.py: {stop}", file=sys.stderr)
        sys.exit(1)
