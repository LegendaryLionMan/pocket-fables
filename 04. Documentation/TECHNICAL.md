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
 [2] PT-PT Vocabulary & CJK Audit (src/audit.rs)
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
 [6] Autonomous HTML Compiler (src/builder.rs)
        │
        ├──▶ stories/<slug>/book.html   (100% standalone, offline-ready)
        └──▶ stories/index.html         (responsive shelf with inline thumbnails)
```

---

## 2. Single-File Autonomous HTML Format

Legacy prototypes (`v12`) bloated to **62.2 MB** because illustrations were duplicated 4× (DOM + `pt`/`en`/`de` JS maps) and PT audio was duplicated 2× (DOM `data-audio` + JS `AUDIO_SRCS`).

`src/builder.rs` eliminates all duplication:
- **Illustrations (`images/p01..pNN.jpg`, `logo.jpg`)**: Embedded **once** as `data:image/jpeg;base64,...` inside the `<img>` tags in HTML (`loading="eager"` for pages 1–2, `loading="lazy"` for pages 3+).
- **Audio (`audio/{pt,en,de}/p01..pNN.mp3`)**: Embedded **once** per language inside `window.__STORY__.audio` and loaded dynamically onto `<audio id="narration">` on demand.
- **Music (`music/*.mp3`)**: Embedded **once** inside `window.__STORY__.music` (`<audio id="music" preload="none">`).
- **Video Montage (`videos/*montage*.mp4` + `*.gif` poster)**: Embedded **once** inside `<video id="video-frame" preload="none" poster="data:image/gif;base64,...">`.
- **Zero External Network Calls**: No Google Fonts `@import`, no CDN scripts, no external CSS. Uses rounded local/system font stacks (`ui-rounded`, `SF Pro Rounded`, `Nunito`, `Atkinson Hyperlegible`, `Segoe UI`, `system-ui`).

For the 10-page trilingual *Estrela* story (including 30 narration MP3s, 2 full music tracks, 11 illustrations, and a 17-second video montage), this cuts the standalone HTML from **62.2 MB → 44.1 MB** (~29% reduction) with 100% feature parity.

---

## 2b. Installable Site (PWA) on GitHub Pages

`cargo run -- build-site --out <dir>` (used by `.github/workflows/pages.yml`) assembles the published site and is the **only** place PWA pieces are added, so the downloadable `book.html` stays a standalone file:

| File | Purpose |
| :--- | :--- |
| `index.html` | Shelf + `<link rel="manifest">`, Apple touch icon and the service-worker registration (injected at `<!-- PWA-HEAD -->` / `<!-- PWA-BODY -->`) |
| `<slug>/book.html` | Each book with the same tags, pointing to `../manifest.webmanifest` and registering `../sw.js` with scope `../` |
| `manifest.webmanifest` | `display: standalone`, relative `start_url`/`scope` (`./`) for the `/pocket-fables/` sub-path, `orientation: any`, theme `#FFD93D`, 192/512 "any" + 512 maskable icons |
| `icons/` | Drawn by `cargo run -- icons` from Estrela's logo into `web/icons/` (round "any" icons with transparent corners; full-bleed maskable and Apple icons with the medallion inside the 80% safe zone) |
| `sw.js` | From `web/sw.js`: precaches the shelf, manifest and icons; books are cached on first open; pages network-first (new deploys arrive at once) with cache fallback; icons cache-first. The cache name has the version and a hash of the content. An update moves the books already opened to the new cache before deleting the old one |

Every page (download and site) carries an inline data-URI favicon from `web/icons/favicon-64.png`. `cargo run -- export --out <dir>` writes each story as `<meta.json download_name>` for GitHub Releases (`.github/workflows/release.yml`).

## 3. Interactive Runtime

The reader has three layers. Each one has a single task:

| Layer | Task |
| :--- | :--- |
| [`reader-core`](../crates/reader-core/src/reader.rs) | Decides everything: current page, page turns, highlight, language, audio, music and video. The `View` trait describes what it needs from the page. |
| [`reader-wasm`](../crates/reader-wasm/src/) | Implements `View` over the document and turns browser events into calls to the reader. |
| [`bridge.js`](../web/bridge.js) | Gives WebAssembly access to the DOM, media, timers and Web Audio. Holds no reading decision. |

`window.__STORY__` keeps the texts and recordings in JavaScript memory. WebAssembly asks for a text or tells the bridge to load a recording by its path, so media is never copied into the module.

Main guarantees:
- **1-based pages**: pages go from `1` to `N` everywhere. Only list lookups subtract one.
- **Automatic page turns in `Lê-me`**: after a narration ends, the reader waits 650 ms and reads the next page. The last page opens the ending with confetti. Pausing, choosing a page, changing the language or changing the mode cancels the wait.
- **One voice**: opening the video stops the narration, and the narration pauses the video.
- **Languages**: changing the language keeps the page, stops the voice and replaces all texts, labels, accessible names and recordings.
- **Scrolling**: the reader follows the most visible section, except while a narration plays or during its own scrolling.
- **Keyboard**: shortcuts ignore modifier keys, form fields and `<video>`. `Space` belongs to the focused control. The progress slider uses `←/→`, `Home` and `End` without turning pages.
- **Singleton sky**: `.starfield` (65 stars) and the clouds are created once and shown with `.visible`.
- **Start**: `<html data-reader="ready">` marks a working reader. If WebAssembly cannot start, the value is `failed` and all pages stay visible for reading.

`WebAssembly.instantiate` runs from embedded bytes, so a book also works from `file://`. A site with its own Content Security Policy must allow `'wasm-unsafe-eval'` and inline scripts to show a book.

## 3b. Animation System (v1.1)

All motion is CSS-driven and disappears under `prefers-reduced-motion: reduce` (global `animation/transition: none`) and in `@media print`.
- **Sky cross-fade**: `--sky-a/b/c` are registered with `@property` (`<color>`) and transitioned on `body`; `.sky-bg` paints `linear-gradient(var(--sky-a), var(--sky-b), var(--sky-c))`. Browsers without `@property` switch instantly.
- **Singleton ambient layers**: `.cloud-puffs` (pages 1–5), `.cloud-sweep` (5–7) and `.starfield` (8–10, with 2 `.shooting-star`s) are created once and toggled with `.visible`.
- **Scroll reveal**: an inline `<head>` script adds `html.reveal-on` only when `IntersectionObserver` exists; under `prefers-reduced-motion: no-preference`, `.page-card` / `.video-montage` / `.end-card` without `.in-view` start hidden and a one-shot observer adds `.in-view`. The reader marks its target page in view immediately and plays `.arrive`.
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

`src/mmx.rs` runs `mmx` on Windows, macOS and Linux:
- Resolves `mmx.cmd` via `POCKET_FABLES_MMX_CMD` → `PATH` → the npm folder of the user.
- Sets `MMX_CONFIG_DIR` to `~/.mmx` when it exists, so commands keep the login in non-interactive shells.
- **Never** combines `--quiet` with `--output json` on `text chat` (answers with only reasoning would print nothing).
- Uses the path separators of the operating system on all `--out`, `--out-dir`, `--image`, and `--messages-file` flags.
- Enforces `music-3.0` (`MiniMax-Music3`) and rejects legacy `music-2.6` and older models.
- Direct HTTPS POST (`src/narrate.rs`) to `https://api.minimax.io/v1/t2a_v2` preserves `voice_modify.{pitch, intensity, timbre}` and asserts MP3 size `>= 8,000` bytes to catch truncation.
- Retries a generation once, 20 seconds after exit code 6. Questions and text are not retried.
- Tests use local simulators for the command and both HTTP services. They need no account, key or paid call.
