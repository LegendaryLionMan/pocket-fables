# Technical Architecture — Pocket Fables

## 1. System Overview

Pocket Fables separates **story creation** (MiniMax `mmx 1.0.31+` multimodal generation + PT-PT quality gates) from **story presentation** (a zero-dependency, deduplicated, single-file autonomous HTML storybook optimized for mobile and tablet browsers).

```text
Topic + Age Band + Style
        │
        ▼
 [1] Narrative & Translations (MiniMax-M4 via mmx text chat)
        │
        ▼
 [2] PT-PT Vocabulary & CJK Audit (src/pocket_fables/audit.py)
        │
        ▼
 [3] Character-Consistent Illustrations (MiniMax-H3-Image via mmx image generate --image)
        │
        ▼
 [4] Multilingual Narration (speech-2.8-hd via direct t2a_v2 + voice_modify)
        │
        ▼
 [5] Optional Motion Montage (MiniMax-H3 via mmx video generate) & Music (music-3.0)
        │
        ▼
 [6] Autonomous HTML Compiler (src/pocket_fables/builder.py)
        │
        ├──▶ stories/<slug>/book.html   (100% standalone, offline-ready)
        └──▶ stories/index.html         (responsive shelf with inline thumbnails)
```

---

## 2. Single-File Autonomous HTML Format

Legacy prototypes (`v12`) bloated to **62.2 MB** because illustrations were duplicated 4× (DOM + `pt`/`en`/`de` JS maps) and PT audio was duplicated 2× (DOM `data-audio` + JS `AUDIO_SRCS`).

`src/pocket_fables/builder.py` eliminates all duplication:
- **Illustrations (`images/p01..pNN.jpg`, `logo.jpg`)**: Embedded **once** as `data:image/jpeg;base64,...` inside the `<img>` tags in HTML (`loading="eager"` for pages 1–2, `loading="lazy"` for pages 3+).
- **Audio (`audio/{pt,en,de}/p01..pNN.mp3`)**: Embedded **once** per language inside `window.__STORY__.audio` and loaded dynamically onto `<audio id="narration">` on demand.
- **Music (`music/*.mp3`)**: Embedded **once** inside `window.__STORY__.music` (`<audio id="music" preload="none">`).
- **Video Montage (`videos/*montage*.mp4` + `*.gif` poster)**: Embedded **once** inside `<video id="video-frame" preload="none" poster="data:image/gif;base64,...">`.
- **Zero External Network Calls**: No Google Fonts `@import`, no CDN scripts, no external CSS. Uses rounded local/system font stacks (`ui-rounded`, `SF Pro Rounded`, `Nunito`, `Atkinson Hyperlegible`, `Segoe UI`, `system-ui`).

For the 10-page trilingual *Estrela* story (including 30 narration MP3s, 2 full music tracks, 11 illustrations, and a 17-second video montage), this cuts the standalone HTML from **62.2 MB → 44.1 MB** (~29% reduction) with 100% feature parity.

---

## 2b. Installable Site (PWA) on GitHub Pages

`python -m pocket_fables.cli build-site --out <dir>` (used by `.github/workflows/pages.yml`) assembles the published site and is the **only** place PWA pieces are added, so the downloadable `book.html` stays a standalone file:

| File | Purpose |
| :--- | :--- |
| `index.html` | Shelf + `<link rel="manifest">`, Apple touch icon and the service-worker registration (injected at `<!-- PWA-HEAD -->` / `<!-- PWA-BODY -->`) |
| `<slug>/book.html` | Each book with the same tags, pointing to `../manifest.webmanifest` and registering `../sw.js` with scope `../` |
| `manifest.webmanifest` | `display: standalone`, relative `start_url`/`scope` (`./`) for the `/pocket-fables/` sub-path, `orientation: any`, theme `#FFD93D`, 192/512 "any" + 512 maskable icons |
| `icons/` | Rendered by `tools/render_icons.py` from Estrela's logo into `src/pocket_fables/pwa/` (round "any" icons with transparent corners; full-bleed maskable and Apple icons with the medallion inside the 80% safe zone) |
| `sw.js` | From `src/pocket_fables/pwa/sw.js`: precaches the shelf, manifest and icons; books are cached on first open; pages network-first (new deploys arrive at once) with cache fallback; icons cache-first. Cache name `pocket-fables-v<version>` (old caches deleted on activate) |

Every page (download and site) carries an inline data-URI favicon from `pwa/favicon-64.png`. `python -m pocket_fables.cli export --out <dir>` writes each story as `<meta.json download_name>` for GitHub Releases (`.github/workflows/release.yml`).

## 3. Interactive Runtime & Bug Fixes (v1.0.0)

Key architectural guarantees in `BOOK_JS`:
- **Consistent 1-Based Page Indexing**: `cur`, `goToPage(p)`, `highlightSentence(p, sentIdx)`, and `IntersectionObserver` all use 1-based page numbers (`1..N`), converting to `p - 1` strictly inside array lookups.
- **Seamless Auto-Advance in `Lê-me` Mode**: When `<audio id="narration">` fires `ended` in `read-to-me` mode, the runtime marks the page complete in `completedSet`, waits 650 ms, calls `goToPage(cur + 1, { scroll: true, autoplay: true })`, and triggers the confetti celebration upon finishing the last page.
- **Singleton Sky Layers**: `.starfield` (65 twinkling stars) and `.cloud-sweep` are created once and toggled via CSS `.visible` opacity transitions — zero DOM leaks while scrolling.
- **Full I18N Reactivity**: Switching `PT` / `EN` / `DE` atomically updates `document.title`, `#title`, `#subtitle`, all 10 paragraphs, all 10 comic speech bubbles, mode/player/video/end-card labels, ARIA labels, `document.documentElement.lang`, and switches the narration source while cleanly pausing active playback.
- **Null-Safe Controls & Scrubbable Progress**: All DOM queries are guarded; `#progress-wrap` is a `role="slider"` (44px hit area around the 16px `.progress-track`) supporting pointer drag-scrub and `←/→/Home/End`, updating `aria-valuenow` / `aria-valuetext`.
- **Cancellable Auto-Advance**: the 650 ms read-to-me page turn is stored in `advanceTimer` and cleared by `stopNarration()` and mode changes; `audio` `play`/`pause` events keep the play button in sync and pause the video montage.
- **Scroll Tracking**: the page observer keeps a `Map` of every section's latest ratio and is ignored while narration plays, so indicators never drift from the page being read.
- **Keyboard Safety**: global shortcuts ignore modifier keys, form fields and `<video>`, and `Space` is left to a focused button/link/slider.

## 3b. Animation System (v1.1)

All motion is CSS-driven and disappears under `prefers-reduced-motion: reduce` (global `animation/transition: none`) and in `@media print`.
- **Sky cross-fade**: `--sky-a/b/c` are registered with `@property` (`<color>`) and transitioned on `body`; `.sky-bg` paints `linear-gradient(var(--sky-a), var(--sky-b), var(--sky-c))`. Browsers without `@property` switch instantly.
- **Singleton ambient layers**: `.cloud-puffs` (pages 1–5), `.cloud-sweep` (5–7) and `.starfield` (8–10, with 2 `.shooting-star`s) are created once and toggled with `.visible`.
- **Scroll reveal**: a `<head>` script adds `html.reveal-on` only when `IntersectionObserver` exists; under `prefers-reduced-motion: no-preference`, `.page-card` / `.video-montage` / `.end-card` without `.in-view` start hidden and a one-shot observer adds `.in-view`. `goToPage()` marks its target in view immediately and plays `.arrive`.
- **Sticker drag**: `#sticker` carries the inline drag `transform`; the inner `.sticker-float` carries the idle float/spin-in animation, so the animation never overrides the drag.
- **Illustration light sweep**: `.overlay-light-leak` is a `<span>` with a horizontal (`90deg`) gradient that is fully transparent at both edges, animated only on `.page-card.is-current` and resting off-image between sweeps. Do not add `mix-blend-mode` to it: over the `gentleZoom` image Chromium blends against a shifted backdrop and shows seams and ghost outlines. Angled gradients also leave a hard edge where the box is clipped.
- Use `animation-fill-mode: backwards` (not `both`) on elements that also have hover/active transforms, or the finished animation will pin `transform` and block them.

## 3c. Responsive Breakpoints

| Range | Layout |
| :--- | :--- |
| `≤ 480px` | Tighter card padding for larger illustrations |
| `≤ 680px` | Phone: circular music button, no time readout, 32px rail dots |
| `landscape and height ≤ 540px and width ≥ 560px` | Phone landscape: compact cover, 2-column spread, 2-column rail above a 60px bar |
| `≥ 900px` | Tablet landscape & desktop 2-column spread |
| `≥ 1360px` | Wide desktop: 1160px stage |

---

## 4. MiniMax `mmx 1.0.31+` Integration Details

`src/pocket_fables/mmx.py` wraps `mmx` portably on Windows/macOS/Linux:
- Resolves `mmx.cmd` via `POCKET_FABLES_MMX_CMD` → `shutil.which` → `%APPDATA%\npm\mmx.cmd` (avoiding Windows `CreateProcess` `PATHEXT` failures).
- Sets `MMX_CONFIG_DIR` from `Path.home() / ".mmx"` so subprocesses never lose auth in non-interactive shells.
- Enforces `text_chat` **never** combining `--quiet` with `--output json` (preventing empty stdout on thinking-only responses).
- Uses native Windows backslash paths (`Path`) on all `--out`, `--out-dir`, `--image`, and `--messages-file` flags.
- Enforces `music-3.0` (`MiniMax-Music3`) and rejects legacy `music-2.6` and older models.
- Direct HTTPS POST (`src/pocket_fables/narrate.py`) to `https://api.minimax.io/v1/t2a_v2` preserves `voice_modify.{pitch, intensity, timbre}` and asserts MP3 size `>= 8,000` bytes to catch truncation.
