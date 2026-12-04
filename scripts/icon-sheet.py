#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Draws an overview of Lotse's own symbols (data/icons/lotse): each at 16, 24
and 48 pixels, on a dark (#1b1e24) and on a light (#fcfcfc) ground. The 16
pixel row uses the simplified drawing of 16x16/apps where there is one.
Symbolic ones (name ending in -symbolic) are drawn in the color of the text,
as GTK paints them.

Needs python3-gi-cairo, gir1.2-rsvg-2.0 and gir1.2-pango-1.0.

Usage: scripts/icon-sheet.py [OUT.png]   (default: docs/design/icons-sheet.png)
"""
import sys
from pathlib import Path

import cairo
import gi

gi.require_version("Rsvg", "2.0")
gi.require_version("Pango", "1.0")
gi.require_version("PangoCairo", "1.0")
from gi.repository import Pango, PangoCairo, Rsvg  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "data" / "icons" / "lotse"
PREFIX = "io.github.der_felix.lotse."
SIZES = (16, 24, 48)
GROUNDS = (
    ("dark", (0x1B, 0x1E, 0x24), (0xD7, 0xDA, 0xE0)),
    ("light", (0xFC, 0xFC, 0xFC), (0x30, 0x34, 0x3B)),
)
# Each symbol gets a cell with its three sizes side by side and its name
# below; COLUMNS cells in a row.
COLUMNS = 10
CELL_W = 124
CELL_H = 78
LABEL = 64
def rgb(color):
    return tuple(value / 255 for value in color)


def text(ctx, x, y, words, color, size=9):
    layout = PangoCairo.create_layout(ctx)
    layout.set_font_description(Pango.FontDescription.from_string(f"Sans {size}"))
    layout.set_text(words, -1)
    ctx.set_source_rgb(*rgb(color))
    ctx.move_to(x, y)
    PangoCairo.show_layout(ctx, layout)


def drawing(name, size):
    small = ICONS / "16x16" / "apps" / f"{PREFIX}{name}.svg"
    if size == 16 and small.exists():
        return small
    return ICONS / "scalable" / "apps" / f"{PREFIX}{name}.svg"


def handle(name, size, fore):
    """The drawing; a symbolic one in the color of the text, as GTK does."""
    data = drawing(name, size).read_bytes()
    if name.endswith("-symbolic"):
        color = "#%02x%02x%02x" % fore
        data = data.replace(b"#222222", color.encode())
    return Rsvg.Handle.new_from_data(data)


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "docs" / "design" / "icons-sheet.png"
    files = sorted((ICONS / "scalable" / "apps").glob(PREFIX + "*.svg"))
    names = [path.name[len(PREFIX):-len(".svg")] for path in files]
    rows = (len(names) + COLUMNS - 1) // COLUMNS
    width = LABEL + CELL_W * COLUMNS
    band = 28 + rows * CELL_H
    surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, width, band * len(GROUNDS))
    ctx = cairo.Context(surface)
    for number, (ground, back, fore) in enumerate(GROUNDS):
        top = band * number
        ctx.set_source_rgb(*rgb(back))
        ctx.rectangle(0, top, width, band)
        ctx.fill()
        text(ctx, 4, top + 6, f"{ground}: 16, 24, 48 px", fore)
        for index, name in enumerate(names):
            x = LABEL + (index % COLUMNS) * CELL_W
            y = top + 28 + (index // COLUMNS) * CELL_H
            left = x + 4
            for size in SIZES:
                place = Rsvg.Rectangle()
                place.x = left
                place.y = y + 48 - size
                place.width = place.height = size
                handle(name, size, fore).render_document(ctx, place)
                left += size + 8
            text(ctx, x + 2, y + 52, name, fore, 7)
    out.parent.mkdir(parents=True, exist_ok=True)
    surface.write_to_png(str(out))
    print(out)


if __name__ == "__main__":
    main()
