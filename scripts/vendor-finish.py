#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Prunes vendor/ and writes debian/copyright from the crates' own metadata.

Crates that none of TARGETS uses are reduced to their manifest, licence files
and an empty library, so that Cargo.lock still resolves. TARGETS covers the
trixie architectures only; others, such as loong64, are absent and may need
crates that are pruned here.

A missing licence, an unknown licence name or a missing licence text is an
error. Missing copyright holders are not: they get the crate's authors field
or a fallback text. Only licence files and the first 6000 characters of source
files (SOURCES) are searched for notices, so review debian/copyright by hand.
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
VENDOR = ROOT / "vendor"
# Architectures of trixie only.
TARGETS = [
    "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf", "arm-unknown-linux-gnueabi",
    "i686-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu", "s390x-unknown-linux-gnu",
]
BINARY = re.compile(r"\.(a|lib|dll|so|dylib|exe|o|obj|wasm|rlib)$")
LICENSE_FILE = re.compile(r"^(licen[cs]e|copying|copyright|notice|unlicense)", re.I)
COPYRIGHT = re.compile(
    r"^[\s/*#]*(Copyright\s*(?:\(c\)|©|\d{4}).*|Copyrights in the .* project are retained.*)", re.I)
# SPDX identifier -> DEP-5 name. Unknown identifiers stop the script.
NAMES = {
    "MIT": "Expat", "Apache-2.0": "Apache-2.0", "Unlicense": "Unlicense",
    "Unicode-3.0": "Unicode-3.0",
    "Apache-2.0 WITH LLVM-exception": "Apache-2.0 with LLVM exception",
    "ISC": "ISC", "BSD-3-Clause": "BSD-3-clause",
    "CDLA-Permissive-2.0": "CDLA-Permissive-2.0", "Zlib": "Zlib",
}
COMMON = {
    "Apache-2.0": "Apache License, Version 2.0", "CC0-1.0": "CC0 1.0 Universal licence",
}
# Source files under other terms than their crate: the header is quoted.
SPECIAL = {("futures-channel", "src/mpsc/queue.rs"): "BSD-2-Clause"}
# Directories copied from another project without a header per file:
# (crate, pattern) -> (holders, licence, comment).
COPIED = {
    ("ring", "src/polyfill/once_cell/*"): (
        ["Aleksey Kladov"], "Expat or Apache-2.0",
        "Copied from the once_cell crate, which carries no copyright notice; "
        "holder taken from that crate's authors field."),
}
# Source files whose header is searched for copyright notices.
SOURCES = (".rs", ".c", ".h", ".inl", ".pl", ".S")
ISC_TEXT = re.compile(
    r"Permission to use, copy, modify, and/or distribute this software.*?"
    r"PERFORMANCE\s+OF\s+THIS\s+SOFTWARE\.", re.S)


def metadata(target):
    out = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--config", 'source.crates-io.replace-with="vendored-sources"',
         "--config", f'source.vendored-sources.directory="{VENDOR}"',
         "--offline"] + (["--filter-platform", target] if target else []),
        cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout
    return json.loads(out)


def used_crates():
    used = set()
    for target in TARGETS:
        meta = metadata(target)
        packages = {p["id"]: (p["name"], p["version"]) for p in meta["packages"]}
        used |= {packages[n["id"]] for n in meta["resolve"]["nodes"]}
    return used


def prune(directory, keep_all):
    """Deletes files and drops them from the crate's checksum list."""
    checksum = directory / ".cargo-checksum.json"
    data = json.loads(checksum.read_text())
    for path in sorted(directory.rglob("*")):
        if not path.is_file() or path == checksum:
            continue
        rel = path.relative_to(directory).as_posix()
        keep = rel == "Cargo.toml" or LICENSE_FILE.match(path.name)
        if not BINARY.search(path.name) and (keep_all or keep):
            continue
        path.unlink()
        data["files"].pop(rel, None)
    for path in sorted(directory.rglob("*"), reverse=True):
        if path.is_dir() and not any(path.iterdir()):
            path.rmdir()
    if not keep_all:
        import hashlib
        stub = directory / "src" / "lib.rs"
        stub.parent.mkdir(exist_ok=True)
        stub.write_text("")
        data["files"]["src/lib.rs"] = hashlib.sha256(b"").hexdigest()
    checksum.write_text(json.dumps(data))


def to_dep5(expr):
    expr = expr.replace("/", " OR ")
    expr = re.sub(r"\s+", " ", expr).strip()

    def atom(text):
        # SPDX binds AND tighter than OR; only one level of grouping occurs.
        if "(" in text:
            raise SystemExit(f"cannot translate nested licence expression: {expr}")
        for part in re.split(r" (?:OR|AND) ", text):
            if part not in NAMES:
                raise SystemExit(f"unknown licence {part!r} in {expr!r}")
        if " AND " in text and " OR " in text:
            raise SystemExit(f"ambiguous licence expression: {expr}")
        sep = " and " if " AND " in text else " or "
        return sep.join(NAMES[p] for p in re.split(r" (?:OR|AND) ", text))

    m = re.fullmatch(r"\((.*)\) AND ([^()]+)", expr)
    if m:
        return f"{atom(m[1])}, and {atom(m[2])}"
    return atom(expr)


def holder(line):
    line = re.sub(r"\s+", " ", line).strip()
    line = re.sub(r"^Copyright(?!s) ?(\(c\)|©)? ?", "", line, flags=re.I)
    return re.sub(r"\. (See the COPYRIGHT|All rights reserved\.?)$", "", line, flags=re.I)


def licence_files(directory):
    return sorted(p for p in directory.rglob("*")
                  if p.is_file() and LICENSE_FILE.match(p.name)
                  and p.suffix not in (".rs", ".html"))


def normal(text):
    """Text without copyright lines, so that differing holders still compare."""
    lines = [line for line in text.splitlines()
             if not COPYRIGHT.match(line) and not re.match(r"^\s*(The )?MIT License( \(MIT\))?\s*$", line, re.I)]
    return re.sub(r"[^a-z0-9]+", " ", " ".join(lines).lower()).strip()


def indent(text):
    return "\n".join(" " + (line.rstrip() if line.strip() else ".") for line in text.strip().splitlines())


def main():
    for path in (VENDOR, ROOT / "debian" / "copyright"):
        if path.is_symlink():
            raise SystemExit(f"{path} is a symlink, stopping")
    meta = metadata(None)
    used = used_crates()
    crates = sorted((p for p in meta["packages"] if p["source"]),
                    key=lambda p: (p["name"], p["version"]))
    paras, stubs, unstated = [], [], []
    texts = {}
    for p in crates:
        directory = VENDOR / f"{p['name']}-{p['version']}"
        if not directory.is_dir():
            raise SystemExit(f"missing {directory}")
        real = (p["name"], p["version"]) in used
        if not real:
            stubs.append(directory.name)
        prune(directory, real)
        if not p["license"]:
            raise SystemExit(f"{p['name']} declares no licence")
        licence = to_dep5(p["license"])
        holders = []
        for f in licence_files(directory):
            # cesu8 ships the copyright file of the Rust compiler, which lists
            # code (bzip2, LLVM, hoedown) that the crate does not contain.
            if f.name == "COPYRIGHT-RUST.txt":
                continue
            text = f.read_text(errors="replace")
            # Licence files written as comments (untrusted).
            text = re.sub(r"(?m)^// ?", "", text)
            # ring's LICENSE-BoringSSL ends with licences of BoringSSL's test
            # and build tools, which ring does not contain.
            for line in text.split("Licenses for support code")[0].splitlines():
                m = COPYRIGHT.match(line)
                if m and "[" not in line and "{" not in line:
                    holders.append(m[1].strip())
            # The Unicode licence opens with the same sentence as MIT.
            is_mit = "UNICODE" not in f.name and "Permission is hereby granted, free of charge" in text
            if is_mit and "MIT" in p["license"]:
                # Keep only the permission text; compare without wrapping.
                body = text[text.index("Permission is hereby granted, free of charge"):]
                texts.setdefault("Expat", {}).setdefault(normal(body), (directory.name, body))
            if "unlicense" in f.name.lower():
                texts.setdefault("Unlicense", {}).setdefault(normal(text), (directory.name, text))
            if "LICENSE-UNICODE" == f.name:
                texts.setdefault("Unicode-3.0", {}).setdefault(normal(text), (directory.name, text))
            m = ISC_TEXT.search(text)
            if m and "ISC" in p["license"]:
                texts.setdefault("ISC", {}).setdefault(normal(m[0]), (directory.name, m[0]))
            if "BSD-3-Clause" in p["license"] and "Redistribution and use in source" in text:
                body = text[text.index("Redistribution and use in source"):]
                texts.setdefault("BSD-3-clause", {}).setdefault(normal(body), (directory.name, body))
            if "Zlib" in p["license"] and "This software is provided 'as-is'" in text:
                body = text[text.index("This software is provided 'as-is'"):]
                texts.setdefault("Zlib", {}).setdefault(normal(body), (directory.name, body))
            if "CDLA-Permissive-2.0" in p["license"] and "Data License Agreement - Permissive" in text:
                texts.setdefault("CDLA-Permissive-2.0", {}).setdefault(normal(text), (directory.name, text))
            m = re.search(r"--- LLVM Exceptions to the Apache 2.0 License ----(.*)", text, re.S)
            if m:
                texts.setdefault("LLVM", {}).setdefault(normal(m[1]), (directory.name, m[1]))
        for f in sorted(f for f in directory.rglob("*") if f.is_file() and f.suffix in SOURCES):
            head = f.read_text(errors="replace")[:6000]
            rel = f.relative_to(directory).as_posix()
            if (p["name"], rel) in SPECIAL:
                name = SPECIAL[(p["name"], rel)]
                lines = head[:head.index("*/")].lstrip("/* ").splitlines()
                clean = [re.sub(r"^ \* ?", "", line) for line in lines]
                first, body = clean[0], "\n".join(clean[1:])
                paras.append((f"vendor/{directory.name}/{rel}", [holder(first)], name, None))
                texts.setdefault(name, {}).setdefault(normal(body), (directory.name, body))
                continue
            for line in head.splitlines():
                m = COPYRIGHT.match(line)
                if m:
                    holders.append(m[1].strip())
        note = None
        holders = list(dict.fromkeys(holder(h) for h in holders))
        if not holders:
            if p["authors"]:
                holders = list(p["authors"])
                note = "No copyright notice in the crate; holders taken from its authors field."
            else:
                unstated.append(directory.name)
                holders = ["not stated in the crate"]
                note = ("The crate carries no copyright notice and no authors field; "
                        f"see {p['repository'] or 'crates.io'}.")
        elif all(re.fullmatch(r"[\d\s,-]+", h) for h in holders):
            note = "The crate's copyright notice gives years but names no holder."
        paras.append((f"vendor/{directory.name}/*", holders, licence, note))
        for (name, pattern), (who, terms, why) in COPIED.items():
            if name == p["name"] and real:
                paras.append((f"vendor/{directory.name}/{pattern}", who, terms, why))
    paras.sort(key=lambda x: x[0].rstrip("*"))
    # A more specific Files pattern must follow the crate's general one.
    paras.sort(key=lambda x: (x[0].split("/")[1], not x[0].endswith("/*")))
    variants = {k: list(v.values()) for k, v in texts.items()}
    for name, found in variants.items():
        if len(found) > 1:
            print(f"note: {name} has {len(found)} wordings:", [x[0] for x in found], file=sys.stderr)
    write(paras, variants, stubs, unstated)


def write(paras, variants, stubs, unstated):
    out = [
        "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/",
        "Upstream-Name: lotse",
        "Source: https://github.com/Der-Felix/lotse",
        # The copy of vis-network serves the code map of the website only;
        # it is minified and not built from its source here (DECISIONS 358).
        "Files-Excluded: docs/graph/vis-network",
        "Comment:\n Generated by scripts/vendor-finish.py; edit that script instead.\n"
        " docs/graph/vis-network, minified JavaScript of another project for the\n"
        " code map of the website, is not part of the Debian source.\n"
        " The vendor/ paragraphs come from the metadata and licence files of each\n"
        " crate. Crates that no Linux target uses are reduced to their manifest:\n"
        + "\n".join(f"  {s}" for s in stubs),
        "",
        "Files: *\nCopyright: 2026 Felix Möschen\nLicense: GPL-3.0-or-later\n"
        # DECISIONS 408: only the values of the colors are taken.
        "Comment: The color schemes of the terminal in src/theme.rs use the color\n"
        " values that their authors publish for terminals: Solarized (Ethan\n"
        " Schoonover), Dracula, Nord, Gruvbox and One Dark, each under the MIT\n"
        " license, and Tango (Tango Desktop Project), in the public domain. Only\n"
        " the values are taken, no code or files of these projects.",
        "",
        # As in the SPDX lines and REUSE.toml (DECISIONS 302).
        "Files: data/io.github.der_felix.lotse.metainfo.xml.in\n"
        " Cargo.lock\n"
        " packaging/lotse-archive-keyring.asc\n"
        "Copyright: 2026 Felix Möschen\nLicense: CC0-1.0",
        "",
        "Files: tests/fixtures/mobaxterm/*\n"
        "Copyright: 2026 Felix Möschen\nLicense: CC0-1.0\n"
        "Comment: Test data in the format of MobaXterm: files that MobaXterm wrote\n"
        " for sessions with invented names, hosts and users, shortened to what the\n"
        " import reads. Nothing of MobaXterm beyond its format.",
        "",
        "Files: data/icons/lotse/*\n"
        " docs/design/icons-sheet.png\n"
        " scripts/icon-sheet.py\n"
        "Copyright: 2026 Felix Möschen\nLicense: GPL-3.0-or-later\n"
        "Comment: Original drawings made for Lotse, not taken from another program\n"
        " or icon theme. The overview sheet is generated by scripts/icon-sheet.py.",
    ]
    licences = set()
    for files, holders, licence, note in paras:
        out.append("")
        out.append(f"Files: {files}")
        out.append("Copyright: " + "\n ".join(holders))
        out.append(f"License: {licence}")
        if note:
            out.append(f"Comment: {note}")
        licences |= set(re.split(r",? (?:or|and) ", licence))
    out += ["", "License: GPL-3.0-or-later\n"
            " This program is free software: you can redistribute it and/or modify\n"
            " it under the terms of the GNU General Public License as published by\n"
            " the Free Software Foundation, either version 3 of the License, or\n"
            " (at your option) any later version.\n .\n"
            " On Debian systems, the full text is in\n"
            " /usr/share/common-licenses/GPL-3."]
    licences.add("CC0-1.0")
    if "Apache-2.0 with LLVM exception" in licences:
        licences.add("Apache-2.0")
    for name in sorted(licences):
        out.append("")
        if name in COMMON:
            out.append(f"License: {name}\n On Debian systems, the full text of the {COMMON[name]}\n"
                       f" is in /usr/share/common-licenses/{name}.")
        elif name == "Apache-2.0 with LLVM exception":
            body = variants["LLVM"][0][1]
            out.append(f"License: {name}\n On Debian systems, the Apache License, Version 2.0 is in\n"
                       " /usr/share/common-licenses/Apache-2.0. The exception reads:\n .\n" + indent(body))
        else:
            if name not in variants:
                raise SystemExit(f"no text found for licence {name}")
            bodies = [b for _, b in variants[name]]
            extra = ""
            if len(bodies) > 1:
                extra = "\n .\n The wording of some crates differs slightly:\n .\n" + \
                    "\n .\n".join(indent(b) for b in bodies[1:])
            out.append(f"License: {name}\n" + indent(bodies[0]) + extra)
    target = ROOT / "debian" / "copyright"
    target.write_text("\n".join(out) + "\n")
    print(f"{len(paras)} paragraphs, {len(stubs)} stubbed crates, "
          f"{len(unstated)} crates without any named holder")


if __name__ == "__main__":
    main()
