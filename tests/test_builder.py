"""Unit tests for the autonomous HTML storybook & shelf builder."""
from __future__ import annotations

import json
import re
from pathlib import Path

from pocket_fables.builder import build_shelf_index, build_story_book, load_story_bundle
from pocket_fables.narrate import build_t2a_body
from pocket_fables.paths import STORIES_DIR


def test_narrate_body_preserves_pt_accent_and_voice_modify():
    body = build_t2a_body("Era uma vez.", lang="pt")
    assert body["model"] == "speech-2.8-hd"
    assert body["text"].startswith("Fala com sotaque de Portugal. ")
    assert body["voice_setting"]["voice_id"] == "Portuguese_AngryMan"
    assert body["voice_modify"]["intensity"] == -1
    assert body["voice_setting"]["speed"] == 1.0

    en_body = build_t2a_body("Once upon a time.", lang="en")
    assert not en_body["text"].startswith("Fala com")


def test_synthetic_story_builds_completely_offline_and_deduplicated(tmp_path: Path):
    sdir = tmp_path / "demo-story"
    (sdir / "images").mkdir(parents=True)
    (sdir / "audio" / "pt").mkdir(parents=True)
    (sdir / "audio" / "en").mkdir(parents=True)
    (sdir / "narrative.json").write_text(
        json.dumps({"page_01": "Olá mundo! Que dia bonito.", "page_02": "Fim da história."}),
        encoding="utf-8",
    )
    (sdir / "narrative_en.json").write_text(
        json.dumps({"page_01": "Hello world! What a nice day.", "page_02": "The end."}),
        encoding="utf-8",
    )
    (sdir / "meta.json").write_text(
        json.dumps({"title": "Demo Story", "languages": ["pt", "en"], "age_band": "4-6"}),
        encoding="utf-8",
    )
    (sdir / "audio" / "pt" / "p01.mp3").write_bytes(b"ID3FAKEPT1" * 20)
    (sdir / "audio" / "en" / "p01.mp3").write_bytes(b"ID3FAKEEN1" * 20)

    out = build_story_book(sdir)
    html = out.read_text(encoding="utf-8")

    # Zero external font/CDN URLs (ignoring inline SVG XML namespace URI)
    assert "fonts.googleapis.com" not in html
    without_svg_ns = html.replace("http://www.w3.org/2000/svg", "")
    assert "http://" not in without_svg_ns and "https://" not in without_svg_ns
    # Chrome Android Reading Mode meta tags present
    assert '<meta name="theme-color"' in html
    assert '<meta name="color-scheme" content="light">' in html
    # No duplicate data-page-target attribute or mojibake ??
    assert html.count('data-page-target="1"') == 1
    assert ">??</button>" not in html
    # Audio is NOT duplicated in article data-audio attributes
    assert "data-audio=" not in html
    # Illustration light sweep: a soft CSS band, never a hard-edged SVG rect,
    # and no mix-blend-mode (Chromium blends it against a shifted, zooming img).
    assert '<span class="overlay-light-leak" aria-hidden="true"></span>' in html
    assert '<svg class="overlay-light-leak"' not in html
    leak_css = html.split(".overlay-light-leak {", 1)[1].split("}", 1)[0]
    assert "mix-blend-mode:" not in leak_css
    assert "linear-gradient(90deg" in leak_css

    shelf = build_shelf_index(tmp_path)
    shelf_html = shelf.read_text(encoding="utf-8")
    assert "Demo Story" in shelf_html
    assert "demo-story/book.html" in shelf_html


def test_estrela_bundle_assets_and_deduplication():
    sdir = STORIES_DIR / "2026-06-30_estrela-voou"
    bundle = load_story_bundle(sdir)
    assert bundle["page_count"] == 10
    assert set(bundle["languages"]) == {"pt", "en", "de"}
    assert len(bundle["images"]) == 10
    assert len(bundle["audio"]["pt"]) == 10
    assert len(bundle["audio"]["en"]) == 10
    assert len(bundle["audio"]["de"]) == 10
    assert len(bundle["music"]) == 2
    assert bundle["video"].startswith("data:video/mp4;base64,")

    book_html = sdir / "book.html"
    if not book_html.is_file():
        build_story_book(sdir, book_html)
    raw = book_html.read_text(encoding="utf-8")
    # 10 page images + 1 logo = 11 JPEG data URIs (down from 42 in legacy v12!)
    jpg_uris = re.findall(r"data:image/jpeg;base64,", raw)
    assert len(jpg_uris) == 11
    # 30 narration MP3s + 2 music MP3s = 32 audio data URIs (down from 42 in legacy v12!)
    mp3_uris = re.findall(r"data:audio/mpeg;base64,", raw)
    assert len(mp3_uris) == 32
