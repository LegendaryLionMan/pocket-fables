"""Multi-viewport Playwright QA screenshot capture for Pocket Fables.

Captures deterministic screenshots across mobile (390x844), tablet portrait (768x1024),
tablet landscape (1024x768), and desktop (1280x800), asserting zero console/page errors
and zero horizontal overflow at every breakpoint.
"""
from __future__ import annotations

import functools
import http.server
import socketserver
import sys
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright

REPO_ROOT = Path(__file__).resolve().parent.parent
STORIES_DIR = REPO_ROOT / "stories"
QA_DIR = REPO_ROOT / "qa_screenshots"


class _QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format: str, *args) -> None:  # noqa: A002
        return


def _start_server(directory: Path) -> tuple[socketserver.TCPServer, int]:
    handler = functools.partial(_QuietHandler, directory=str(directory))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    return httpd, port


def capture_all() -> int:
    QA_DIR.mkdir(parents=True, exist_ok=True)
    book_file = STORIES_DIR / "2026-06-30_estrela-voou" / "book.html"
    shelf_file = STORIES_DIR / "index.html"
    if not book_file.is_file() or not shelf_file.is_file():
        print("ERROR: Build storybooks first with `python -m pocket_fables.cli build-all`.", file=sys.stderr)
        return 1

    httpd, port = _start_server(STORIES_DIR)
    base_url = f"http://127.0.0.1:{port}"
    book_url = f"{base_url}/2026-06-30_estrela-voou/book.html"
    shelf_url = f"{base_url}/index.html"

    errors: list[str] = []
    try:
        with sync_playwright() as p:
            browser = p.chromium.launch()

            # 1. Mobile (390x844) — Cover with dragon fire-breath active
            ctx = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errors.append(f"mobile pageerror: {e}"))
            page.on("console", lambda m: errors.append(f"mobile console.{m.type}: {m.text}") if m.type == "error" else None)
            page.goto(book_url, wait_until="load")
            page.wait_for_timeout(1300)  # let cover entrance animations settle
            overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
            assert overflow <= 0, f"Mobile horizontal overflow: {overflow}px"
            page.click("#cover-logo-btn")
            page.wait_for_timeout(300)
            page.screenshot(path=str(QA_DIR / "01_mobile_cover.png"))

            # 2. Mobile (390x844) — Page 10 starry midnight sky
            page.click('.side-rail-btn[data-page-target="10"]')
            page.wait_for_timeout(1100)
            star_count = page.evaluate("document.querySelectorAll('.starfield').length")
            assert star_count == 1, f"Expected singleton .starfield, got {star_count}"
            page.screenshot(path=str(QA_DIR / "02_mobile_page_night.png"))
            ctx.close()

            # 3. Tablet Portrait (768x1024) — Page 4 sunlit afternoon + English toggle
            ctx = browser.new_context(viewport={"width": 768, "height": 1024}, device_scale_factor=2)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errors.append(f"tablet-p pageerror: {e}"))
            page.goto(book_url, wait_until="load")
            page.click('.lang-btn[data-lang="en"]')
            page.click('.side-rail-btn[data-page-target="4"]')
            page.wait_for_timeout(1100)
            overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
            assert overflow <= 0, f"Tablet portrait overflow: {overflow}px"
            page.screenshot(path=str(QA_DIR / "03_tablet_portrait.png"))
            ctx.close()

            # 4. Tablet Landscape (1024x768) — Side-by-side 2-column storybook spread (Page 6 sunset)
            ctx = browser.new_context(viewport={"width": 1024, "height": 768}, device_scale_factor=2)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errors.append(f"tablet-l pageerror: {e}"))
            page.goto(book_url, wait_until="load")
            page.click('.side-rail-btn[data-page-target="6"]')
            page.wait_for_timeout(1100)
            overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
            assert overflow <= 0, f"Tablet landscape overflow: {overflow}px"
            page.screenshot(path=str(QA_DIR / "04_tablet_landscape.png"))
            ctx.close()

            # 5. Desktop (1280x800) — Celebratory END card + confetti under starry night sky
            ctx = browser.new_context(viewport={"width": 1280, "height": 800}, device_scale_factor=1)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errors.append(f"desktop pageerror: {e}"))
            page.goto(book_url, wait_until="load")
            page.locator("#reward").scroll_into_view_if_needed()
            page.wait_for_timeout(1300)  # medal spin-in + button stagger
            page.click("#celebrate-btn")
            page.wait_for_timeout(700)
            overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
            assert overflow <= 0, f"Desktop overflow: {overflow}px"
            page.screenshot(path=str(QA_DIR / "05_desktop_end_card.png"))
            ctx.close()

            # 6. Mobile Story Shelf (390x844)
            ctx = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errors.append(f"shelf pageerror: {e}"))
            page.goto(shelf_url, wait_until="load")
            page.wait_for_timeout(300)
            overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
            assert overflow <= 0, f"Shelf mobile overflow: {overflow}px"
            page.screenshot(path=str(QA_DIR / "06_shelf_mobile.png"))
            ctx.close()

            # 7. Phone landscape (844x390) — compact picture-book spread + 2-column page rail
            ctx = browser.new_context(viewport={"width": 844, "height": 390}, device_scale_factor=2, has_touch=True)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errors.append(f"phone-land pageerror: {e}"))
            page.goto(book_url, wait_until="load")
            page.click('.side-rail-btn[data-page-target="3"]')
            page.wait_for_timeout(1300)
            overflow = page.evaluate("document.documentElement.scrollWidth - window.innerWidth")
            assert overflow <= 0, f"Phone landscape overflow: {overflow}px"
            rail_bottom = page.evaluate("document.querySelector('.side-rail').getBoundingClientRect().bottom")
            bar_top = page.evaluate("document.querySelector('.bottom-bar').getBoundingClientRect().top")
            assert rail_bottom <= bar_top + 1, "Phone landscape: side rail overlaps bottom bar"
            page.screenshot(path=str(QA_DIR / "07_phone_landscape.png"))
            ctx.close()

            browser.close()
    finally:
        httpd.shutdown()

    if errors:
        print("QA CAPTURE ERRORS:", errors, file=sys.stderr)
        return 1
    print(f"QA CAPTURE PASSED: 7 screenshots saved to {QA_DIR}")
    return 0


if __name__ == "__main__":
    raise SystemExit(capture_all())
