---
name: pocket-fables-qa
description: Run automated pytest, Playwright multi-viewport QA screenshots, security hygiene scans, and live browser UI/UX verification for Pocket Fables.
---

# Pocket Fables QA & Browser Validation Guide

Run this full verification loop before shipping any change to `builder.py`, story narratives, or media assets:

## 1. Automated Verification Suite
```powershell
$env:PYTHONPATH = "src"
python -m pocket_fables.cli doctor
python -m pocket_fables.cli audit stories/2026-06-30_estrela-voou/narrative.json
python -m pocket_fables.cli build-all
python -m pocket_fables.cli build-site    # installable PWA site in dist/site
python -m pytest tests/ -q
python tools/qa_capture.py
python tools/security_audit.py
```

## 2. Multi-Viewport Matrix (Mandatory)
Every Playwright & live browser check must verify **0 console errors**, **0 uncaught page errors**, and **0px horizontal overflow** (`document.documentElement.scrollWidth <= window.innerWidth`) across:
- **Mobile (`390×844` iPhone / `412×915` Android)** — Cover + Fire-breath, Page 1 dawn & Page 10 starry night, single-row bottom bar fit, right side-rail clearance, Story Shelf.
- **Mobile `360×800`** and **Phone Landscape (`844×390`)** — compact 2-column spread, 2-column page rail clear of the bottom bar.
- **Tablet Portrait (`768×1024`)** — Full bottom bar with time readout, language switcher (`PT` → `EN` → `DE`), scrubbable progress bar.
- **Tablet Landscape (`1024×768`)** — Side-by-side 2-column storybook spread verification.
- **Desktop (`1280×800`)** — Video montage open/close, END medal card + confetti celebration, keyboard nav.

## 3. Interactive Functional Probes
1. Click cover dragon portrait → `.cover.firing` activates and `.cover-flame` is visible & unclipped.
2. Switch `PT` → `EN` → `DE` → `#title`, `#subtitle`, `.page-text`, `.comic-bubble`, `#video-btn`, and `#reward` all translate with zero mojibake.
3. Click Next / Side-rail page `10` → `body` transitions to `page-bg-10`, `.starfield` becomes `.visible` with exactly **1** `.starfield` element in DOM.
4. Click `Eu leio` → active sentence highlight clears cleanly; switch back to `Lê-me` → highlight restores.
5. Click `▶` Play → audio loads valid `data:audio/mpeg` source, no `timeEl` TypeError, `aria-valuenow` updates cleanly.
6. Click `🎵` Music toggle → icon toggles cleanly without overflowing mobile circular button.
7. Click Video toggle → `<video>` opens with embedded MP4 source & poster, button toggles to Hide label in active language.
8. Drag the END-card star → it follows the pointer (bounding box moves).
9. Focus a `.lang-btn` and press `Space` → language switches, narration does **not** start; focus `#progress-wrap` and press `→` → audio seeks +5 s without turning the page.
10. Emulate `reduced_motion="reduce"` and `media="print"` → every `.page-card` / `.end-card` has computed `opacity: 1`.
11. Inspect regenerated `qa_screenshots/*.png` visually to catch clipping, overlap, or contrast issues. Wait ≥ 1.2 s after load or scroll before capturing so entrance animations have settled.
