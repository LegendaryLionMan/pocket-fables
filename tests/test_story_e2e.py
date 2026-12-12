"""Playwright multi-viewport E2E UI & UX tests for the autonomous Estrela storybook."""
from __future__ import annotations

import functools
import http.server
import socketserver
import threading
from pathlib import Path

import pytest

# Playwright is a dev-only dependency; CI runs `-m "not browser"` without it installed,
# so skip this module cleanly instead of failing collection on the import.
sync_playwright = pytest.importorskip("playwright.sync_api").sync_playwright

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
        ("phone-landscape", 844, 390, True),
        ("tablet-portrait", 768, 1024, False),
        ("tablet-landscape", 1024, 768, True),
        ("desktop", 1280, 800, True),
        ("desktop-wide", 1920, 1080, True),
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

        # 3b. Side rail never sits under the bottom player bar
        rail_box = page.locator(".side-rail").bounding_box()
        assert rail_box["y"] + rail_box["height"] <= bar_box["y"] + 1, f"{label}: side rail overlaps bottom bar"

        # 3c. Every control (except compact rail dots) is at least 44x44 px
        page.wait_for_timeout(900)  # let the cover entrance animation (scale 0.96 -> 1) settle
        small = page.evaluate(
            """[...document.querySelectorAll('button, a[href], [role="slider"]')]
                 .filter(el => !el.classList.contains('side-rail-btn') && !el.classList.contains('skip-link'))
                 .filter(el => getComputedStyle(el).display !== 'none')
                 .map(el => [el.id || el.className, el.getBoundingClientRect()])
                 .filter(([, b]) => b.width > 0 && (b.width < 44 || b.height < 44))
                 .map(([n, b]) => n + ' ' + Math.round(b.width) + 'x' + Math.round(b.height))"""
        )
        assert small == [], f"{label}: tap targets under 44px: {small}"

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

        # 10. Golden star sticker actually follows a drag (regression: float animation overrode it)
        page.locator("#sticker").scroll_into_view_if_needed()
        page.wait_for_timeout(300)
        box0 = page.locator("#sticker").bounding_box()
        page.mouse.move(box0["x"] + box0["width"] / 2, box0["y"] + box0["height"] / 2)
        page.mouse.down()
        page.mouse.move(box0["x"] + box0["width"] / 2 + 40, box0["y"] + box0["height"] / 2 + 20, steps=6)
        page.mouse.up()
        page.wait_for_timeout(450)
        box1 = page.locator("#sticker").bounding_box()
        assert box1["x"] - box0["x"] > 25, f"{label}: sticker did not follow drag"

        assert errors == [], f"{label}: browser errors: {errors}"
        ctx.close()
        browser.close()


@pytest.mark.browser
def test_keyboard_slider_and_autoadvance_guards(story_server: str):
    book_url = f"{story_server}/2026-06-30_estrela-voou/book.html"
    active_dot = "document.querySelector('.side-rail-btn.active').dataset.pageTarget"
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.goto(book_url, wait_until="load")
        page.wait_for_timeout(300)

        # Space on a focused language button activates it instead of starting narration
        page.focus('.lang-btn[data-lang="en"]')
        page.keyboard.press("Space")
        assert page.evaluate("document.documentElement.lang") == "en"
        assert page.evaluate("document.getElementById('play-btn').dataset.state") == "paused"
        page.click('.lang-btn[data-lang="pt"]')

        # Progress slider is focusable and seeks with arrow keys without turning the page
        page.click('.side-rail-btn[data-page-target="2"]')
        page.wait_for_timeout(900)
        page.focus("#progress-wrap")
        page.keyboard.press("ArrowRight")
        assert page.evaluate("Math.round(document.getElementById('narration').currentTime)") == 5
        assert page.evaluate(active_dot) == "2"

        # Read-to-me auto-advance fires after a page ends...
        page.click('.side-rail-btn[data-page-target="3"]')
        page.wait_for_timeout(900)
        page.evaluate("document.getElementById('narration').dispatchEvent(new Event('ended'))")
        page.wait_for_timeout(1000)
        assert page.evaluate(active_dot) == "4"
        # ...but is cancelled when the reader switches mode during the 650 ms pause
        page.click('.side-rail-btn[data-page-target="3"]')
        page.wait_for_timeout(900)
        page.evaluate("document.getElementById('narration').dispatchEvent(new Event('ended'))")
        page.click('.mode-btn[data-mode="let-me-read"]')
        page.wait_for_timeout(1000)
        assert page.evaluate(active_dot) == "3"
        browser.close()


@pytest.mark.browser
def test_reduced_motion_and_print_keep_all_content_visible(story_server: str):
    book_url = f"{story_server}/2026-06-30_estrela-voou/book.html"
    hidden_js = (
        "[...document.querySelectorAll('.page-card,.end-card,.video-montage')]"
        ".filter(e => getComputedStyle(e).opacity !== '1').length"
    )
    with sync_playwright() as p:
        browser = p.chromium.launch()
        ctx = browser.new_context(viewport={"width": 390, "height": 844}, reduced_motion="reduce")
        page = ctx.new_page()
        page.goto(book_url, wait_until="load")
        page.wait_for_timeout(200)
        assert page.evaluate(hidden_js) == 0
        ctx.close()

        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.goto(book_url, wait_until="load")
        page.emulate_media(media="print")
        page.wait_for_timeout(100)
        assert page.evaluate(hidden_js.replace(",.video-montage", "")) == 0
        browser.close()
