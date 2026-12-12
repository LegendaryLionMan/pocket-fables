"""Installable GitHub Pages site (PWA) and release export tests."""
from __future__ import annotations

import json
from pathlib import Path

import pytest

from pocket_fables import __version__
from pocket_fables.builder import build_story_book
from pocket_fables.cli import download_name
from pocket_fables.site import ICON_FILES, PWA_DIR, build_manifest, build_site


def _make_story(root: Path, slug: str = "demo-story") -> Path:
    sdir = root / slug
    (sdir / "images").mkdir(parents=True)
    (sdir / "narrative.json").write_text(
        json.dumps({"page_01": "Olá mundo! Que dia bonito.", "page_02": "Fim da história."}), encoding="utf-8"
    )
    (sdir / "meta.json").write_text(
        json.dumps({"title": "Demo Story", "languages": ["pt"], "download_name": "demo-story.html"}),
        encoding="utf-8",
    )
    return sdir


def test_manifest_is_installable_shape():
    m = build_manifest()
    assert m["display"] == "standalone"
    assert m["start_url"] == "./" and m["scope"] == "./"
    assert m["lang"] == "pt-PT"
    purposes = {(i["sizes"], i["purpose"]) for i in m["icons"]}
    assert ("192x192", "any") in purposes and ("512x512", "any") in purposes
    assert ("512x512", "maskable") in purposes


def test_build_site_adds_pwa_only_to_site_copies(tmp_path: Path):
    stories = tmp_path / "stories"
    sdir = _make_story(stories)
    site = build_site(tmp_path / "site", stories)

    for name in ("index.html", "manifest.webmanifest", "sw.js", ".nojekyll", "demo-story/book.html"):
        assert (site / name).is_file(), name
    for icon in ICON_FILES:
        assert (site / "icons" / icon).is_file(), icon

    manifest = json.loads((site / "manifest.webmanifest").read_text(encoding="utf-8"))
    for icon in manifest["icons"]:
        assert (site / icon["src"]).is_file()

    shelf = (site / "index.html").read_text(encoding="utf-8")
    assert '<link rel="manifest" href="manifest.webmanifest">' in shelf
    assert "navigator.serviceWorker.register('sw.js'" in shelf
    assert f"v{__version__}" in shelf

    site_book = (site / "demo-story" / "book.html").read_text(encoding="utf-8")
    assert '<link rel="manifest" href="../manifest.webmanifest">' in site_book
    assert "navigator.serviceWorker.register('../sw.js', { scope: '../' })" in site_book
    assert '<link rel="apple-touch-icon" href="../icons/apple-touch-icon.png">' in site_book

    sw = (site / "sw.js").read_text(encoding="utf-8")
    assert f"const CACHE = 'pocket-fables-v{__version__}';" in sw
    assert "__SHELL__" not in sw and '"./index.html"' in sw

    # The shareable single-file book stays standalone: no manifest, icons or service worker.
    standalone = (sdir / "book.html").read_text(encoding="utf-8")
    assert "manifest.webmanifest" not in standalone
    assert "serviceWorker" not in standalone
    assert "apple-touch-icon" not in standalone
    assert 'rel="icon" type="image/png"' in standalone and 'href="data:image/png;base64,' in standalone


def test_download_name_from_meta_and_validation(tmp_path: Path):
    sdir = _make_story(tmp_path)
    assert download_name(sdir) == "demo-story.html"
    (sdir / "meta.json").write_text(json.dumps({"download_name": "../evil.html"}), encoding="utf-8")
    with pytest.raises(ValueError):
        download_name(sdir)
    (sdir / "meta.json").write_text(json.dumps({}), encoding="utf-8")
    assert download_name(sdir) == "demo-story.html"


def test_flagship_story_download_name_matches_readme_link():
    from pocket_fables.paths import REPO_ROOT

    sdir = REPO_ROOT / "stories" / "2026-06-30_estrela-voou"
    name = download_name(sdir)
    readme = (REPO_ROOT / "README.md").read_text(encoding="utf-8")
    assert f"releases/latest/download/{name}" in readme


def test_icons_have_expected_sizes_and_transparency():
    Image = pytest.importorskip("PIL.Image")
    expected = {
        "icon-192.png": (192, True),
        "icon-512.png": (512, True),
        "icon-maskable-512.png": (512, False),
        "apple-touch-icon.png": (180, False),
        "favicon-64.png": (64, True),
    }
    for name, (size, round_) in expected.items():
        with Image.open(PWA_DIR / name) as im:
            assert im.size == (size, size), name
            rgba = im.convert("RGBA")
            corner_alpha = rgba.getpixel((0, 0))[3]
            # "any" icons are round (transparent corners); maskable / apple are full bleed.
            assert (corner_alpha == 0) == round_, name
            assert rgba.getpixel((size // 2, size // 2))[3] == 255, name


def test_build_story_book_unchanged_entrypoint(tmp_path: Path):
    sdir = _make_story(tmp_path)
    out = build_story_book(sdir, tmp_path / "out" / "x.html")
    assert out.is_file()
