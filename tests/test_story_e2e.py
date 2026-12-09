"""Playwright multi-viewport E2E UI & UX tests for the autonomous Estrela storybook."""
from __future__ import annotations

import functools
import http.server
import socketserver
import threading
from pathlib import Path

import pytest
from playwright.sync_api import sync_playwright

from pocket_fables.builder import build_shelf_index, build_story_book
from pocket_fables.paths import STORIES_DIR


class _QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format: str, *args) -> None:  # noqa: A002
        return


@pytest.fixture(scope="module")
def story_server():
    sdir = STORIES_DIR / "2026-06-30_estrela-voou"
    build_story_book(sdir)
    build_shelf_index(STORIES_DIR)
    handler = functools.partial(_QuietHandler, directory=str(STORIES_DIR))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    yield f"http://127.0.0.1:{port}"
    httpd.shutdown()


@pytest.mark.browser
@pytest.mark.parametrize(
    "label,width,height,expect_two_col",
    [
        ("mobile-360", 360, 800, False),
        ("mobile-390", 390, 844, False),
        ("mobile-412", 412, 915, False),
        ("tablet-portrait", 768, 1024, False),
        ("tablet-landscape", 1024, 768, True),
        ("desktop", 1280, 800, True),
    ],
)
def test_responsive_layout_and_interactions(story_server: str, label: str, width: int, height: int, expect_two_col: bool):
    book_url = f"{story_server}/2026-06-30_estrela-voou/book.html"
    errors: list[str] = []

    with sync_playwright() as p:
        browser = p.chromium.launch()
        ctx = browser.new_context(viewport={"width": width, "height": height})
        page = ctx.new_page()
        page.on("pageerror", lambda e: errors.append(f"pageerror: {e}"))
        page.on("console", lambda m: errors.append(f"console.{m.type}: {m.text}") if m.type == "error" else None)

        page.goto(book_url, wait_until="load")
        page.wait_for_timeout(250)

        # 1. Zero horizontal overflow
        overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
        assert overflow <= 0, f"{label}: horizontal overflow of {overflow}px"

        # 2. Bottom bar fits in a single row inside viewport
        bar_box = page.locator(".bottom-bar").bounding_box()
        assert bar_box is not None
        assert bar_box["height"] <= 90, f"{label}: bottom-bar wrapped ({bar_box['height']}px tall)"
        assert bar_box["y"] + bar_box["height"] <= height + 2

        # 3. Tablet landscape / desktop renders 2-column spread
        cols = page.evaluate(
            "getComputedStyle(document.querySelector('.page-card')).gridTemplateColumns.split(' ').length"
        )
        if expect_two_col:
            assert cols == 2, f"{label}: expected 2-column spread, got {cols}"
        else:
            assert cols == 1, f"{label}: expected 1-column card, got {cols}"

        # 4. Fire-breath SVG activates on cover portrait tap
        page.click("#cover-logo-btn")
        page.wait_for_timeout(150)
        assert page.evaluate("document.getElementById('cover').classList.contains('firing')")

        # 5. Language switching updates title, comic bubble, and page text
        page.click('.lang-btn[data-lang="en"]')
        assert "City of Trains" in page.locator("#title").text_content()
        assert "Once upon a time" in page.locator("#page-text-1").text_content()
        page.click('.lang-btn[data-lang="de"]')
        assert "Stadt der Züge" in page.locator("#title").text_content()
        assert "Es war einmal" in page.locator("#page-text-1").text_content()
        page.click('.lang-btn[data-lang="pt"]')
        assert "Cidade dos Comboios" in page.locator("#title").text_content()

        # 6. Navigate to page 10 -> night sky + singleton starfield
        page.click('.side-rail-btn[data-page-target="10"]')
        page.wait_for_timeout(300)
        assert page.evaluate("document.body.classList.contains('page-bg-10')")
        assert page.evaluate("document.querySelectorAll('.starfield').length") == 1
        assert page.evaluate("document.getElementById('starfield').classList.contains('visible')")

        # 7. Mode toggle clears highlights in 'let-me-read' mode
        page.click('.mode-btn[data-mode="let-me-read"]')
        assert page.evaluate("document.querySelectorAll('.sentence.sent-active').length") == 0
        page.click('.mode-btn[data-mode="read-to-me"]')
        assert page.evaluate("document.querySelectorAll('.sentence.sent-active').length") == 1

        # 8. Music & Video toggles work without errors
        page.click("#music-btn")
        assert page.evaluate("document.getElementById('music-btn').classList.contains('active')")
        page.click("#music-btn")
        page.click("#video-btn")
        assert page.evaluate("document.getElementById('video-frame').classList.contains('open')")
        page.click("#video-btn")

        # 9. Celebrate button spawns confetti cleanly
        page.click("#celebrate-btn")
        assert page.evaluate("document.querySelectorAll('#confetti span').length") == 80

        assert errors == [], f"{label}: browser errors: {errors}"
        ctx.close()
        browser.close()
