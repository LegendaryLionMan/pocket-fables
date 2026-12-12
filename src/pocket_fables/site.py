"""Installable web site (PWA) build for GitHub Pages.

``build_site()`` assembles the published site from the same autonomous books that
``build-all`` produces, and only *there* adds the Progressive Web App pieces:

- ``manifest.webmanifest`` + ``icons/`` (from ``src/pocket_fables/pwa/``)
- ``sw.js`` (service worker: precached shelf, books cached on first open)
- ``<link rel="manifest">``, Apple touch icon and the service-worker registration,
  injected into the site copies of the shelf and every book.

The single-file ``book.html`` that people download stays fully standalone: it never
references the manifest, icons or service worker (only an inline data-URI favicon).
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

from . import __version__
from .builder import build_shelf_index, build_story_book
from .paths import PACKAGE_DIR, STORIES_DIR, list_story_dirs

PWA_DIR = PACKAGE_DIR / "pwa"
ICON_FILES = ("icon-192.png", "icon-512.png", "icon-maskable-512.png", "apple-touch-icon.png")
THEME_COLOR = "#FFD93D"
BACKGROUND_COLOR = "#FFD93D"
PWA_HEAD_MARK = "<!-- PWA-HEAD -->"
PWA_BODY_MARK = "<!-- PWA-BODY -->"


def build_manifest() -> dict:
    return {
        "id": "./",
        "name": "Pocket Fables — Histórias da Estrela",
        "short_name": "Pocket Fables",
        "description": (
            "Livros de histórias ilustrados e narrados para crianças, em português, "
            "inglês e alemão. Funcionam sem internet depois de abertos uma vez."
        ),
        "lang": "pt-PT",
        "dir": "ltr",
        "start_url": "./",
        "scope": "./",
        "display": "standalone",
        "orientation": "any",
        "background_color": BACKGROUND_COLOR,
        "theme_color": THEME_COLOR,
        "categories": ["books", "kids", "education"],
        "icons": [
            {"src": "icons/icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any"},
            {"src": "icons/icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any"},
            {"src": "icons/icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"},
        ],
    }


def pwa_head_tags(prefix: str) -> str:
    """Head tags for a page that lives ``prefix`` away from the site root ("" or "../")."""
    return (
        f'<link rel="manifest" href="{prefix}manifest.webmanifest">\n'
        f'<link rel="apple-touch-icon" href="{prefix}icons/apple-touch-icon.png">\n'
        '<meta name="mobile-web-app-capable" content="yes">\n'
        '<meta name="apple-mobile-web-app-capable" content="yes">\n'
        '<meta name="apple-mobile-web-app-title" content="Pocket Fables">\n'
        '<meta name="apple-mobile-web-app-status-bar-style" content="default">\n'
    )


def pwa_register_script(prefix: str) -> str:
    # Service workers need a secure context: https (GitHub Pages) or a loopback dev host.
    return (
        "<script>\n"
        "if ('serviceWorker' in navigator && (location.protocol === 'https:' ||\n"
        "    location.hostname === 'localhost' || location.hostname === '127.0.0.1')) {\n"
        "  window.addEventListener('load', function () {\n"
        f"    navigator.serviceWorker.register('{prefix}sw.js', {{ scope: '{prefix or './'}' }}).catch(function () {{}});\n"
        "  });\n"
        "}\n"
        "</script>\n"
    )


def inject_pwa(page_html: str, prefix: str) -> str:
    """Add the manifest/icon tags and service-worker registration to a built page."""
    head = pwa_head_tags(prefix)
    body = pwa_register_script(prefix)
    if PWA_HEAD_MARK in page_html:
        page_html = page_html.replace(PWA_HEAD_MARK, PWA_HEAD_MARK + "\n" + head, 1)
    else:
        i = page_html.index("</head>")
        page_html = page_html[:i] + head + page_html[i:]
    if PWA_BODY_MARK in page_html:
        page_html = page_html.replace(PWA_BODY_MARK, PWA_BODY_MARK + "\n" + body, 1)
    else:
        i = page_html.rindex("</body>")
        page_html = page_html[:i] + body + page_html[i:]
    return page_html


def render_service_worker(shell: list[str]) -> str:
    template = (PWA_DIR / "sw.js").read_text(encoding="utf-8")
    return (
        template.replace("__CACHE__", f"pocket-fables-v{__version__}")
        .replace("__SHELL__", json.dumps(shell))
    )


def build_site(out_dir: Path, stories_root: Path | None = None, *, rebuild: bool = True) -> Path:
    """Build the installable GitHub Pages site into ``out_dir`` and return it."""
    stories_root = Path(stories_root) if stories_root is not None else STORIES_DIR
    out_dir = Path(out_dir)
    if out_dir.exists():
        shutil.rmtree(out_dir)
    (out_dir / "icons").mkdir(parents=True)

    story_dirs = list_story_dirs(stories_root)
    for sdir in story_dirs:
        book = sdir / "book.html"
        if rebuild or not book.is_file():
            build_story_book(sdir)
        target = out_dir / sdir.name / "book.html"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(inject_pwa(book.read_text(encoding="utf-8"), "../"), encoding="utf-8")

    shelf = build_shelf_index(stories_root) if rebuild else stories_root / "index.html"
    (out_dir / "index.html").write_text(inject_pwa(shelf.read_text(encoding="utf-8"), ""), encoding="utf-8")

    for name in ICON_FILES:
        shutil.copyfile(PWA_DIR / name, out_dir / "icons" / name)
    (out_dir / "manifest.webmanifest").write_text(
        json.dumps(build_manifest(), ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    shell = ["./", "./index.html", "./manifest.webmanifest"] + [f"./icons/{n}" for n in ICON_FILES]
    (out_dir / "sw.js").write_text(render_service_worker(shell), encoding="utf-8")
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")
    return out_dir
