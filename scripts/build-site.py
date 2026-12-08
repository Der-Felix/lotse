#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Builds the documentation site of Lotse for GitHub Pages.
#
# Usage: scripts/build-site.py [--graph] OUT_DIR
#
# Reads the pages named in docs/site/pages.txt, turns their Markdown into
# HTML with python3-markdown (Debian's package), puts each into
# docs/site/template.html with the navigation, and writes them, the
# stylesheet, the logo and the pictures they show into OUT_DIR, which must
# not exist yet or be empty.
#
# --graph, for the website only (scripts/release.sh): also the code map of
# docs/graph (scripts/code-map.sh), as graph.html, with the vis-network it
# loads from vis-network/ beside it. Not for the pages in the package, and
# it stops if graph.html would load anything from another server.
#
# Raw HTML in the Markdown is not allowed: the build stops. Links to other
# pages (NAME.md, also for a page whose source is elsewhere) become links to
# NAME.html and must name a page and, after
# "#", a heading that exists; links to other files of the repository go to
# GitHub. Pictures must be files of the repository.

import html
import re
import shutil
import sys
from pathlib import Path

import markdown

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "docs" / "site"
REPO = "https://github.com/Der-Felix/lotse"
LOGO = ROOT / "data/icons/hicolor/scalable/apps/io.github.der_felix.lotse.svg"
GRAPH = ROOT / "docs" / "graph"
# What graph.html may load: the copy of vis-network beside it, nothing else.
GRAPH_SOURCES = {"vis-network/vis-network.min.js"}
GRAPH_FILES = ["vis-network.min.js", "LICENSE-MIT", "LICENSE-APACHE-2.0"]
# Python-Markdown keeps raw HTML, and character references, in its stash.
ENTITY = re.compile(r"&(#[0-9]+|#x[0-9a-fA-F]+|[A-Za-z][A-Za-z0-9]*);\Z")
# The SPDX line at the top of a page, with the blank line after it.
SPDX = re.compile(r"<!-- SPDX-License-Identifier: [^\n]* -->\n\n?")
EXTERNAL = re.compile(r"[A-Za-z][A-Za-z0-9+.-]*:")
# The only schemes a link may have: no javascript: or data: on this site.
ALLOWED = re.compile(r"(https|mailto):")


class Stop(Exception):
    pass


def read_pages():
    pages = []
    listed = SITE / "pages.txt"
    for number, line in enumerate(listed.read_text(encoding="utf-8").splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        parts = line.split()
        if len(parts) > 2 or not re.fullmatch(r"[a-z0-9-]+", parts[0]):
            raise Stop(f"{listed}:{number}: expected NAME [SOURCE]")
        source = SITE / (parts[1] if len(parts) == 2 else parts[0] + ".md")
        if parts[0] in (name for name, _ in pages):
            raise Stop(f"{listed}:{number}: the page {parts[0]} is named twice")
        pages.append((parts[0], source.resolve()))
    if not pages or pages[0][0] != "index":
        raise Stop(f"{listed}: the first page must be index")
    return pages


def version():
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    found = re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', text, re.M | re.S)
    if not found:
        raise Stop("Cargo.toml: no version in [workspace.package]")
    return found.group(1)


def convert(source):
    text = source.read_text(encoding="utf-8")
    # The licence line of the file is not part of the page.
    found = SPDX.match(text)
    if found:
        text = text[found.end():]
    first = text.split("\n", 1)[0]
    if not first.startswith("# "):
        raise Stop(f"{source}:1: a page starts with its title as '# Title'")
    md = markdown.Markdown(
        extensions=["tables", "toc", "sane_lists"],
        output_format="html",
    )
    body = md.convert(text)
    for block in md.htmlStash.rawHtmlBlocks:
        if not ENTITY.match(str(block)):
            raise Stop(f"{source}: raw HTML is not allowed: {str(block)[:60]!r}")
    ids = set()

    def walk(tokens):
        for token in tokens:
            ids.add(token["id"])
            walk(token["children"])

    walk(md.toc_tokens)
    return first[2:].strip(), body, ids


def inside_repo(path, source):
    try:
        return path.relative_to(ROOT)
    except ValueError:
        raise Stop(f"{source}: {path} is outside the repository") from None


def copy_graph(out):
    """The code map and its vis-network, checked to load nothing else."""
    page = GRAPH / "graph.html"
    if not page.is_file():
        raise Stop(f"{page}: missing; scripts/code-map.sh makes it")
    text = page.read_text(encoding="utf-8")
    sources = set(re.findall(r"<script[^>]*\bsrc=[\"']([^\"']*)[\"']", text))
    if sources != GRAPH_SOURCES:
        raise Stop(f"{page}: loads {sorted(sources)}, expected {sorted(GRAPH_SOURCES)}")
    if re.search(r"<(link|img|iframe)[^>]*\b(href|src)=[\"']https?:", text):
        raise Stop(f"{page}: loads a file from another server")
    shutil.copyfile(page, out / "graph.html")
    (out / "vis-network").mkdir()
    for name in GRAPH_FILES:
        shutil.copyfile(GRAPH / "vis-network" / name, out / "vis-network" / name)


def main(argv):
    with_graph = "--graph" in argv[1:2]
    if with_graph:
        argv = argv[:1] + argv[2:]
    if len(argv) != 2:
        raise Stop("usage: scripts/build-site.py [--graph] OUT_DIR")
    out = Path(argv[1])
    if out.exists() and (not out.is_dir() or any(out.iterdir())):
        raise Stop(f"{out}: exists and is not an empty folder")

    pages = read_pages()
    by_source = {source: name for name, source in pages}
    template = (SITE / "template.html").read_text(encoding="utf-8")
    done = {}
    for name, source in pages:
        done[name] = (source,) + convert(source)

    pictures = {}
    anchors = []

    def rewrite(source, body):
        def link(found):
            href = html.unescape(found.group(1))
            if EXTERNAL.match(href) and not ALLOWED.match(href):
                raise Stop(f"{source}: links may only be https: or mailto: ({href})")
            if EXTERNAL.match(href) or href.startswith("#"):
                if href.startswith("#"):
                    anchors.append((source, by_source[source], href[1:]))
                return found.group(0)
            path, _, fragment = href.partition("#")
            target = (source.parent / path).resolve()
            # A page is named NAME.md in docs/site/, also one whose source
            # is elsewhere (configuration.md for ../FORMATS.md).
            if target.parent == SITE and target.suffix == ".md" and target.stem in done:
                target = done[target.stem][0]
            if target in by_source:
                page = by_source[target]
                if fragment:
                    anchors.append((source, page, fragment))
                new = page + ".html" + ("#" + fragment if fragment else "")
            elif target.exists():
                kind = "tree" if target.is_dir() else "blob"
                new = f"{REPO}/{kind}/main/{inside_repo(target, source)}"
            else:
                raise Stop(f"{source}: link to a missing file: {href}")
            return f'href="{html.escape(new)}"'

        def picture(found):
            src = html.unescape(found.group(1))
            if EXTERNAL.match(src):
                raise Stop(f"{source}: pictures from other servers are not allowed: {src}")
            target = (source.parent / src).resolve()
            inside_repo(target, source)
            if not target.is_file():
                raise Stop(f"{source}: missing picture: {src}")
            if pictures.get(target.name, target) != target:
                raise Stop(f"{source}: two pictures named {target.name}")
            pictures[target.name] = target
            return f'src="images/{html.escape(target.name)}"'

        body = re.sub(r'href="([^"]*)"', link, body)
        return re.sub(r'src="([^"]*)"', picture, body)

    bodies = {name: rewrite(source, body) for name, (source, _, body, _) in done.items()}
    for source, page, fragment in anchors:
        if fragment not in done[page][3]:
            raise Stop(f"{source}: no heading #{fragment} on {page}")

    out.mkdir(parents=True, exist_ok=True)
    (out / "images").mkdir()
    the_version = version()
    for name, (source, title, _, _) in done.items():
        items = []
        for other, (_, other_title, _, _) in done.items():
            current = ' aria-current="page"' if other == name else ""
            items.append(
                f'<li><a href="{other}.html"{current}>{html.escape(other_title)}</a></li>'
            )
        nav = "<ul>\n" + "\n".join(items) + "\n</ul>"
        full = "Lotse" if name == "index" else f"{title} - Lotse"
        page = (
            template.replace("@TITLE@", html.escape(full))
            .replace("@VERSION@", html.escape(the_version))
            .replace("@NAV@", nav)
            .replace("@CONTENT@", bodies[name])
        )
        (out / f"{name}.html").write_text(page, encoding="utf-8")
    shutil.copyfile(SITE / "style.css", out / "style.css")
    shutil.copyfile(LOGO, out / "logo.svg")
    for file_name, target in sorted(pictures.items()):
        shutil.copyfile(target, out / "images" / file_name)
    if with_graph:
        copy_graph(out)
    # GitHub Pages serves the files as they are, without Jekyll.
    (out / ".nojekyll").write_text("", encoding="utf-8")
    graph = " and the code map" if with_graph else ""
    print(f"build-site.py: {len(done)} pages, {len(pictures)} pictures{graph} in {out}")


if __name__ == "__main__":
    try:
        main(sys.argv)
    except Stop as stop:
        print(f"build-site.py: {stop}", file=sys.stderr)
        sys.exit(1)
