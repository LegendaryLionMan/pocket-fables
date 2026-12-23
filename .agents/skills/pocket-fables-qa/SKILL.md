---
name: pocket-fables-qa
description: Run the Rust tests, multi-viewport browser checks and screenshots, security gate, and visual UI/UX verification for Pocket Fables.
---

# Pocket Fables QA & Browser Validation Guide

Run this full verification loop before shipping any change to the reader, builder, story narratives, or media assets:

## 1. Automated Verification Suite
```powershell
cargo run -- doctor
cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json
cargo run -- build-all
cargo run -- build-site    # installable PWA site in dist/site
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -- qa --capture qa_screenshots
cargo run --bin security -- --offline
```

Use `cargo run -- qa --only <name>` to repeat one group: `playback`, `standalone`, `installed`, `keyboard`, `accessibility`, `shelf` or `layout`. `CHROME_BIN` selects the browser.

## 2. Multi-Viewport Matrix (Mandatory)
`cargo run -- qa` must verify **0 console errors**, **0 uncaught page errors**, and **0px horizontal overflow** (`document.documentElement.scrollWidth <= window.innerWidth`) across:
- **Mobile (`390×844` iPhone / `412×915` Android)** — Cover + Fire-breath, Page 1 dawn & Page 10 starry night, single-row bottom bar fit, right side-rail clearance, Story Shelf.
- **Mobile `360×800`** and **Phone Landscape (`844×390`)** — compact 2-column spread, 2-column page rail clear of the bottom bar.
- **Tablet Portrait (`768×1024`)** — Full bottom bar with time readout, language switcher (`PT` → `EN` → `DE`), scrubbable progress bar.
- **Tablet Landscape (`1024×768`)** — Side-by-side 2-column storybook spread verification.
- **Desktop (`1280×800`)** — Video montage open/close, END medal card + confetti celebration, keyboard nav.

## 3. Interactive Functional Probes
The checks in `src/qa.rs` cover these probes. Repeat them by hand on a physical phone or tablet when the reader changes:
1. Click cover dragon portrait → `.cover.firing` activates and `.cover-flame` is visible & unclipped.
2. Switch `PT` → `EN` → `DE` → `#title`, `#subtitle`, `.page-text`, `.comic-bubble`, `#video-btn`, and `#reward` all translate with zero mojibake.
3. Click Next / Side-rail page `10` → `body` transitions to `page-bg-10`, `.starfield` becomes `.visible` with exactly **1** `.starfield` element in DOM.
4. Click `Eu leio` → active sentence highlight clears cleanly; switch back to `Lê-me` → highlight restores.
5. Click `▶` Play → audio loads valid `data:audio/mpeg` source, `aria-valuenow` updates cleanly.
6. Click `🎵` Music toggle → icon toggles cleanly without overflowing mobile circular button.
7. Click Video toggle → `<video>` opens with embedded MP4 source & poster, button toggles to Hide label in active language.
8. Drag the END-card star → it follows the pointer (bounding box moves).
9. Focus a `.lang-btn` and press `Space` → language switches, narration does **not** start; focus `#progress-wrap` and press `→` → audio seeks +5 s without turning the page.
10. Turn on reduced motion, and print → every `.page-card` / `.end-card` has computed `opacity: 1`.
11. Inspect regenerated `qa_screenshots/*.png` visually to catch clipping, overlap, or contrast issues. Wait ≥ 1.2 s after load or scroll before capturing so entrance animations have settled.
