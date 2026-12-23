#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes how the Finder shows the disk image, for scripts/macos-app.sh -m.

Usage: scripts/macos-window.py FOLDER VOLUME

Writes FOLDER/.DS_Store: the size of the window, the places of Lotse.app and
Applications, and .background/background.tiff behind them, for an image named
VOLUME. The Finder itself could write it, but only on a desktop and with the
permission to control it, and it would note the path of the image on the Mac
that made it.

The format is not documented by Apple; this is the least that the Finder
reads: one block with all entries, sorted, in the allocator around it.
"""

import pathlib
import plistlib
import struct
import sys

SIZE = (640, 400)
TITLE_BAR = 28
PLACES = {"Applications": (480, 186), "Lotse.app": (160, 186)}
PICTURE = (".background", "background.tiff")


def alias(volume):
    """An old alias to the picture, found by its path: the numbers of files
    and the dates in it stay 0."""
    folder, name = PICTURE
    head = struct.pack(
        ">h28pI2shI64pII4s4shhI2s10x", 0, volume.encode(), 0, b"H+", 0, 0,
        name.encode(), 0, 0, b"", b"", -1, -1, 0, b"")

    def wide(text):
        return struct.pack(">H", len(text)) + text.encode("utf-16-be")
    tags = b""
    for tag, value in (
            (0, folder.encode()),
            (2, f"{volume}:{folder}:{name}".encode()),
            (14, wide(name)),
            (15, wide(volume)),
            (18, f"/{folder}/{name}".encode()),
            (19, f"/Volumes/{volume}".encode())):
        tags += struct.pack(">hH", tag, len(value)) + value + b"\0" * (len(value) % 2)
    tags += struct.pack(">hH", -1, 0)
    return struct.pack(">4xHh", 8 + len(head) + len(tags), 2) + head + tags


def entries(volume):
    def blob(data):
        return b"blob" + struct.pack(">I", len(data)) + data

    def plist(values):
        return blob(plistlib.dumps(values, fmt=plistlib.FMT_BINARY))
    window = {
        "WindowBounds": "{{200, 200}, {%d, %d}}" % (SIZE[0], SIZE[1] + TITLE_BAR),
        "ShowSidebar": False, "ContainerShowSidebar": False, "ShowToolbar": False,
        "ShowStatusBar": False, "ShowPathbar": False, "ShowTabView": False,
        "PreviewPaneVisibility": False,
    }
    icons = {
        "viewOptionsVersion": 1, "arrangeBy": "none", "iconSize": 112.0, "textSize": 13.0,
        "labelOnBottom": True, "showIconPreview": True, "showItemInfo": False,
        "gridSpacing": 100.0, "gridOffsetX": 0.0, "gridOffsetY": 0.0,
        "backgroundType": 2, "backgroundImageAlias": alias(volume),
        "backgroundColorRed": 1.0, "backgroundColorGreen": 1.0, "backgroundColorBlue": 1.0,
    }
    yield ".", b"bwsp", plist(window)
    yield ".", b"icvl", b"type" + b"icnv"
    yield ".", b"icvp", plist(icons)
    yield ".", b"vSrn", b"long" + struct.pack(">I", 1)
    for name, place in sorted(PLACES.items()):
        yield name, b"Iloc", blob(struct.pack(">II", *place) + b"\xff" * 6 + b"\0\0")


def store(records):
    page = 4096
    node = struct.pack(">II", 0, len(records))
    for name, code, value in records:
        node += struct.pack(">I", len(name)) + name.encode("utf-16-be") + code + value
    if len(node) > page:
        sys.exit("macos-window.py: the entries do not fit into one block")
    tree = struct.pack(">5I", 2, 0, len(records), 1, page)
    # Blocks: 0 the list of blocks, 1 the head of the tree, 2 the entries.
    # Place and size of each, the size as a power of two in the low five bits.
    blocks = [2048 | 11, 32 | 5, 4096 | 12]
    index = struct.pack(">II", len(blocks), 0)
    index += struct.pack(">256I", *blocks, *[0] * (256 - len(blocks)))
    index += struct.pack(">I", 1) + b"\x04DSDB" + struct.pack(">I", 1)
    for width in range(32):
        free = [] if width < 6 or width in (11, 12) or width == 31 else [1 << width]
        index += struct.pack(f">I{len(free)}I", len(free), *free)
    data = bytearray(8192)
    data[0:20] = struct.pack(">4sIII4x", b"Bud1", 2048, 2048, 2048)
    data[32:32 + len(tree)] = tree
    data[2048:2048 + len(index)] = index
    data[4096:4096 + len(node)] = node
    return struct.pack(">I", 1) + bytes(data)


def main():
    if len(sys.argv) != 3:
        sys.exit("usage: scripts/macos-window.py FOLDER VOLUME")
    folder = pathlib.Path(sys.argv[1])
    for name in (*PLACES, "/".join(PICTURE)):
        if not (folder / name).exists():
            sys.exit(f"macos-window.py: no {name} in {folder}")
    (folder / ".DS_Store").write_bytes(store(list(entries(sys.argv[2]))))


main()
