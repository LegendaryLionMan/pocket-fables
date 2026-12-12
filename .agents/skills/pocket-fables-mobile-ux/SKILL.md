---
name: pocket-fables-mobile-ux
description: Design and maintain mobile-first and tablet-first UI/UX, Chrome Reading Mode, accessibility, and single-file autonomous HTML invariants in Pocket Fables.
---

# Mobile & Tablet Storybook UI/UX Guide — Pocket Fables

Follow these non-negotiable UI/UX rules whenever editing `src/pocket_fables/builder.py`:

## 1. Autonomous Offline Contract
- **Zero external URLs** in `book.html`: never add `@import url('https://fonts.googleapis.com/...')`, external `<script src>`, or relative image/audio URLs.
- **Zero duplicate base64 payloads**: store each illustration once in the DOM, each language's audio once in `window.__STORY__.audio`, and music once in `window.__STORY__.music`.

## 2. Responsive Breakpoints & Safe Areas
- **Compact Phones (`<= 680px`, tested down to `360×800` & `390×844`)**:
  - Single-column card (illustration `3:2` on top, legible `1.12rem+` text below).
  - Fixed single-row `.bottom-bar` with `padding-bottom: calc(8px + env(safe-area-inset-bottom, 0px))` and `>= 44×44 px` tap targets (`prev`, `next`, `play`, circular `music`).
  - Floating right-side `.side-rail` (`right: 5px`, `32px` numbered dots) with `.stage` right-padding reserving clean clearance so rail never overlaps text.
- **Tablet Portrait (`681px–899px`, e.g. `768×1024`)**:
  - Full time readout (`0:00 / 0:18`), pill music button with icon + label, generous centered reading stage.
- **Phone Landscape (`orientation: landscape` and `max-height: 540px` and `min-width: 560px`, e.g. `844×390`)**:
  - Compact cover, two-column spread, 60px bottom bar, and a **two-column `.side-rail`** centred in the space above the bar (it must never overlap `.bottom-bar`).
- **Tablet Landscape & Desktop (`>= 900px`, e.g. `1024×768` & `1280×800`)**:
  - Two-column picture-book spread (`grid-template-columns: minmax(0, 1.32fr) minmax(0, 1fr)`), illustration left and cozy reading panel right.
  - `>= 1360px`: stage widens to `1160px`.
- Put every `:hover` style inside `@media (hover: hover)` so it doesn't stick after a tap on touch screens.
- Respect `env(safe-area-inset-left/right)` on `.stage`, `.bottom-bar` and `.side-rail` (notched phones in landscape).

## 2b. Animation Rules
- Every animation must vanish under `prefers-reduced-motion: reduce` and in `@media print`; content must never stay hidden when animations are off (scroll-reveal hiding lives inside `@media (prefers-reduced-motion: no-preference)` and requires `html.reveal-on`).
- Never animate `transform` on an element whose `transform` is also set inline or by `:hover`/`:active` with `fill-mode: both|forwards` — split into wrapper + inner element (see `#sticker` / `.sticker-float`) or use `backwards`.
- Only the current page card runs looping animations (bubble wiggle, chip nudge); other cards animate once on reveal.

## 3. Core Interactive Features
- **10-Step Scroll-Driven Sky Gradient**: `page-bg-1` (dawn) → `page-bg-10` (midnight stars) driven by `IntersectionObserver` + `goToPage()`. Keep `.starfield` and `.cloud-sweep` as **singletons** toggled via `.visible` class (never leak DOM nodes).
- **Cover Fire-Breath SVG**: Keep `.cover` `overflow: visible` (clip sparkles inside `.cover-sparkles`) so the dragon fire-breath SVG erupts cleanly without clipping.
- **Read-to-Me Auto-Advance**: `ended` handler must automatically advance to `cur + 1` and call `audio.play()` in `read-to-me` mode, and trigger confetti + scroll to `#reward` on the final page.
- **Celebratory END Card (`#reward`)**: Always reachable at the end of the story (even in `Eu leio` mode), featuring Estrela's custom SVG medal, draggable star (`touch-action: none`; outer `#sticker` moves, inner `.sticker-float` animates; double-tap resets), Replay, Celebrate, and Back-to-Shelf buttons.
- **Progress Slider**: `#progress-wrap` is `role="slider"` + `tabindex="0"` with pointer drag-scrub and `←/→/Home/End`; its keydown must `stopPropagation()` so the page-turn shortcuts don't fire.
- **Auto-Advance**: store the read-to-me page-turn timeout and clear it in `stopNarration()` and on mode change.
- **Chrome for Android Reading Mode & A11y**: Preserve `<meta name="theme-color">`, `<meta name="color-scheme" content="light">`, semantic landmarks, `aria-pressed`/`aria-current`/`aria-valuenow`, keyboard shortcuts (`Space`, `←/→`, `Home`, `End`), `prefers-reduced-motion`, `prefers-contrast: more`, and `@media print`.
- **Illustration overlays**: keep `.overlay-light-leak` a soft horizontal gradient with transparent edges and no `mix-blend-mode` (it ghosts over the zooming image in Chromium); animate it only on the current page.
- **Installable site (PWA)**: manifest, Apple touch icon and service-worker registration are injected only by `site.py` (`build-site`) at the `<!-- PWA-HEAD -->` / `<!-- PWA-BODY -->` markers; keep `book.html` free of them. After changing the shelf or books, confirm Chrome still reports 0 installability errors.
