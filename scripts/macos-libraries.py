#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Puts the libraries of Homebrew into Lotse.app, for scripts/macos-app.sh -s.

Usage: scripts/macos-libraries.py APP

Copies every library that the program needs into Contents/Frameworks, lets
them find each other there, and adds the schemas and symbols of GTK, the
translations of the libraries, and their licences. Prints the oldest macOS
that all of them run on. Does not sign: every changed file has to be signed
again afterwards.
"""

import concurrent.futures
import os
import pathlib
import re
import shutil
import subprocess
import sys

BREW = pathlib.Path(os.environ.get("HOMEBREW_PREFIX", "/opt/homebrew"))
INSIDE = "@executable_path/../Frameworks/"
SYSTEM = ("/usr/lib/", "/System/")
DOMAINS = ("gtk40", "libadwaita", "glib20", "vte-2.91")


def stop(message):
    sys.exit(f"macos-libraries.py: {message}")


def run(*command):
    done = subprocess.run([str(part) for part in command], capture_output=True, text=True)
    if done.returncode:
        stop(f"{command[0]} failed: {done.stderr.strip()}")
    return done.stdout


def look(file):
    """The names of the libraries it loads, its rpaths, its oldest macOS."""
    commands = run("otool", "-l", file)
    loads = re.findall(r"cmd LC_(?:LOAD|LOAD_WEAK|REEXPORT)_DYLIB\n.*\n\s+name (\S+)", commands)
    rpaths = re.findall(r"cmd LC_RPATH\n.*\n\s+path (\S+)", commands)
    oldest = re.search(r"\sminos (\S+)", commands) or re.search(
        r"cmd LC_VERSION_MIN_MACOSX\n.*\n\s+version (\S+)", commands)
    if not oldest:
        stop(f"no macOS version in {file}")
    return loads, rpaths, tuple(int(part) for part in oldest[1].split("."))


def find(name, file, rpaths):
    """The file that NAME means when FILE loads it."""
    def place(path):
        return pathlib.Path(path.replace("@loader_path", str(file.parent)))
    if name.startswith("@rpath/"):
        places = [place(path) / name[7:] for path in rpaths]
        places += [file.parent / name[7:], BREW / "lib" / name[7:]]
    else:
        places = [place(name)]
    for path in places:
        if path.exists():
            return path.resolve()
    stop(f"{file} needs {name}, which was not found")


def keg(file):
    """The folder of the Homebrew package a file belongs to."""
    parts = file.resolve().parts
    if "Cellar" not in parts:
        stop(f"{file} is not from Homebrew")
    return pathlib.Path(*parts[:parts.index("Cellar") + 3])


def main():
    if len(sys.argv) != 2:
        stop("usage: scripts/macos-libraries.py APP")
    contents = pathlib.Path(sys.argv[1]).resolve() / "Contents"
    program = contents / "MacOS" / "lotse"
    frameworks = contents / "Frameworks"
    resources = contents / "Resources"
    frameworks.mkdir()

    # NTLM of FreeRDP asks for MD4, which is in the legacy provider of OpenSSL:
    # of the same OpenSSL that the program loads.
    seen, names, changes, oldest = {}, {}, {}, (0,)
    todo = [program]
    while todo:
        file = todo.pop()
        if file in seen:
            continue
        loads, rpaths, version = look(file)
        oldest = max(oldest, version)
        seen[file] = rpaths
        changes[file] = []
        for name in loads:
            if name.startswith(SYSTEM):
                continue
            library = find(name, file, rpaths)
            if library == file:
                continue
            if names.setdefault(library.name, library) != library:
                stop(f"two libraries named {library.name}")
            changes[file] += ["-change", name, INSIDE + library.name]
            todo.append(library)
            if library.name.startswith("libcrypto."):
                legacy = library.parent / "ossl-modules" / "legacy.dylib"
                names[legacy.name] = legacy
                todo.append(legacy)

    def take(file):
        copy = program
        change = list(changes[file])
        if file != program:
            copy = frameworks / file.name
            shutil.copyfile(file, copy)
            copy.chmod(0o755)
            change += ["-id", INSIDE + file.name]
        for path in dict.fromkeys(seen[file]):
            change += ["-delete_rpath", path]
        # It warns that the signature is no longer valid; that comes later.
        run("install_name_tool", *change, copy)
        run("codesign", "--force", "--sign", "-", copy)
        text = run("otool", "-l", copy)
        if re.search(r"\n\s+(?:name|path) (?:@rpath|@loader_path|/opt/|/usr/local/)", text):
            stop(f"{copy} still names a library outside the bundle")

    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        list(pool.map(take, seen))

    # What GTK reads: its schemas (the file chooser) and the symbols.
    schemas = resources / "share/glib-2.0/schemas"
    schemas.mkdir(parents=True)
    for schema in (BREW / "share/glib-2.0/schemas").glob("org.gtk.gtk4.*.gschema.xml"):
        shutil.copyfile(schema, schemas / schema.name)
    run(BREW / "bin/glib-compile-schemas", "--strict", schemas)
    icons = resources / "share/icons"
    shutil.copytree((BREW / "share/icons/Adwaita").resolve(), icons / "Adwaita",
                    ignore=shutil.ignore_patterns("cursors", "icon-theme.cache"))
    repo = pathlib.Path(__file__).resolve().parent.parent
    shutil.copytree(repo / "data/icons/hicolor", icons / "hicolor")
    shutil.copyfile(BREW / "share/icons/hicolor/index.theme", icons / "hicolor/index.theme")

    for language in (resources / "locale").iterdir():
        for domain in DOMAINS:
            messages = BREW / "share/locale" / language.name / "LC_MESSAGES" / f"{domain}.mo"
            if messages.exists():
                shutil.copyfile(messages, language / "LC_MESSAGES" / f"{domain}.mo")

    kegs = {keg(file) for file in seen if file != program}
    kegs |= {keg(BREW / "share/icons/Adwaita/index.theme"), keg(BREW / "share/icons/hicolor/index.theme")}
    licenses = resources / "licenses"
    licenses.mkdir()
    shutil.copyfile(repo / "LICENSE", licenses / "LICENSE")
    without = []
    for folder in sorted(kegs):
        texts = [file for file in folder.iterdir()
                 if re.match(r"(?i)(copying|licen[cs]e|copyright|l?gpl)", file.name)]
        if not texts:
            without.append(folder.parent.name)
        for text in texts:
            to = licenses / folder.parent.name
            to.mkdir(exist_ok=True)
            if text.is_dir():
                shutil.copytree(text, to / text.name)
            else:
                shutil.copyfile(text, to / text.name)
    (licenses / "third-party.txt").write_text(
        "Lotse for macOS contains files of these Homebrew packages, in these\n"
        "versions. Where their sources are: https://formulae.brew.sh/\n\n"
        + "".join(f"{folder.parent.name} {folder.name}\n" for folder in sorted(kegs)))
    if without:
        print("no licence text in: " + " ".join(without), file=sys.stderr)
    print(f"{len(seen) - 1} libraries", file=sys.stderr)
    print(".".join(str(part) for part in oldest))


main()
