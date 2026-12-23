<p align="center">
  <img src="04.%20Documentation/header-banner.png" alt="Pocket Fables — Offline-First Illustrated & Narrated Kids' Stories" width="100%">
</p>

<h1 align="center">📚 Pocket Fables</h1>

<p align="center">
  <a href="https://legendarylionman.github.io/pocket-fables/"><img src="https://img.shields.io/badge/%F0%9F%93%96%20Read%20online-open%20in%20your%20browser-6BCB77?style=for-the-badge" alt="Read online in your browser"></a>
  <a href="https://github.com/LegendaryLionMan/pocket-fables/releases/latest/download/estrela-e-a-cidade-dos-comboios.html"><img src="https://img.shields.io/badge/%E2%AC%87%20Download-single%20HTML%20%C2%B7%2044%20MB-FFD93D?style=for-the-badge" alt="Download the storybook (single HTML file, 44 MB)"></a>
</p>

<p align="center">
  <b>Install it like an app:</b> on Android, open the site in Chrome and tap <i>Install app</i> (or <i>⋮ → Add to Home screen</i>); on iPhone/iPad use Safari's <i>Share → Add to Home Screen</i>. Stories you have opened once keep working offline.<br>
  <b>Read it right away:</b> <a href="https://legendarylionman.github.io/pocket-fables/">open the story shelf</a> on a phone, tablet or computer and tap <i>A Estrela e a Cidade dos Comboios</i> — narrated in Portuguese, English and German. To keep it offline or send it to someone, <a href="https://github.com/LegendaryLionMan/pocket-fables/releases/latest/download/estrela-e-a-cidade-dos-comboios.html">download the single HTML file</a> and open it in any browser.
</p>

<p align="center">
  An interactive, <strong>100% offline-capable children's storybook studio</strong> built for <strong>mobile phones and tablets</strong> — generating illustrated, narrated, multilingual (<code>PT-PT</code> / <code>EN</code> / <code>DE</code>) storybooks powered by <strong>MiniMax <code>mmx</code> (M4 · H3-Image · H3 Video · Speech 2.8 HD)</strong> and packaging each story into a single shareable HTML file that works anywhere with zero extra files.
</p>

<p align="center">
  <a href="https://github.com/LegendaryLionMan/pocket-fables/releases/tag/v2.0.0"><img src="https://img.shields.io/badge/release-v2.0.0-FFD93D?style=for-the-badge&logoColor=1A0A1A" alt="Release v2.0.0"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4D96FF?style=for-the-badge" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/MiniMax-M4%20%2B%20H3--Image%20%2B%20H3-FF6B9D?style=for-the-badge" alt="MiniMax M4 + H3">
  <img src="https://img.shields.io/badge/format-Autonomous%20Offline%20HTML-6BCB77?style=for-the-badge" alt="Autonomous Offline HTML">
</p>

<p align="center">
  <a href="#mobile--tablet-experience">Mobile &amp; Tablet Preview</a> ·
  <a href="#flagship-story-a-estrela-e-a-cidade-dos-comboios">Flagship Story</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#technical-deep-dive">Technical Deep Dive</a> ·
  <a href="#versioning--releases">Releases</a>
</p>

---

## Mobile & Tablet Experience

Every storybook adapts smoothly from compact phones (`360–430 px`) to portrait/landscape tablets (`768–1024 px`) and desktop screens, with a floating right-hand quick-jump page rail, a single-row always-visible bottom narration dock, and a 10-step scroll-driven sky gradient from morning dawn (`p1`) to starry midnight (`p10`):

| Mobile Cover & Fire-Breath (`390×844`) | Mobile Page Reading (`390×844`) | Tablet Portrait (`768×1024`) |
| :---: | :---: | :---: |
| <img src="qa_screenshots/01_mobile_cover.png" width="220" alt="Mobile Cover"> | <img src="qa_screenshots/02_mobile_page_night.png" width="220" alt="Mobile Starry Night Page"> | <img src="qa_screenshots/03_tablet_portrait.png" width="240" alt="Tablet Portrait"> |
| Interactive cover with tap-to-roar dragon fire-breath SVG, `Lê-me` / `Eu leio` toggle, and `PT / EN / DE` switcher. | Scroll-driven 10-step sky gradient with twinkling night stars, sentence highlight, and thumb-friendly bottom controls. | Cozy single-column portrait tablet layout with full time readout, scrubbable progress bar, and right page rail. |

| Tablet Landscape Spread (`1024×768`) | Celebratory END Card & Video (`1280×800`) | Story Shelf (`stories/index.html`) |
| :---: | :---: | :---: |
| <img src="qa_screenshots/04_tablet_landscape.png" width="260" alt="Tablet Landscape Spread"> | <img src="qa_screenshots/05_desktop_end_card.png" width="260" alt="END Celebration Card"> | <img src="qa_screenshots/06_shelf_mobile.png" width="220" alt="Story Shelf"> |
| Side-by-side picture-book spread (illustration left, large dyslexia-friendly typography right) on wide tablets & desktop. | Embedded animated video montage + celebratory Estrela medal, draggable golden star sticker, confetti & replay button. | Responsive shelf listing every story in `stories/` with inline covers and age badges. |

| Phone Landscape (`844×390`) |
| :---: |
| <img src="qa_screenshots/07_phone_landscape.png" width="420" alt="Phone Landscape Spread"> |
| Compact side-by-side spread with a two-column page rail that stays clear of the player bar. |

Gentle motion brings each page to life — the sky cross-fades between pages, clouds drift by day and shooting stars cross the night, page cards and comic bubbles pop in as you scroll, the active sentence is swept with a highlighter, and the END medal spins in. Everything switches off automatically when the device asks for reduced motion.

---

## Flagship Story: *A Estrela e a Cidade dos Comboios*

- **Location:** [`stories/2026-06-30_estrela-voou/`](stories/2026-06-30_estrela-voou/)
- **Languages:** European Portuguese (`PT-PT` audited, 0 PT-BR drift flags), English (`EN`), and German (`DE`) — full text + full per-page narration audio in all 3 languages
- **Embedded Media:** 10 Pixar/Cartoon Network-style illustrations + cover portrait, 30 narration MP3s, 2 gentle background music tracks, and a 17-second animated Estrela video montage
- **Autonomous Single-File Output:** Run `cargo run --release -- build-all` (or download the prebuilt HTML from the [v2.0.0 Release](https://github.com/LegendaryLionMan/pocket-fables/releases/tag/v2.0.0)) to get a **single standalone HTML file (~44 MB)** that opens directly in Safari, Chrome, Edge, or Firefox with **zero internet and zero extra files**.

---

## Quick Start

### Prerequisites

- [Rust](https://rustup.rs) stable with the WebAssembly target: `rustup target add wasm32-unknown-unknown`
- Chrome, Chromium or Edge for the browser checks (`CHROME_BIN` selects another executable)
- [MiniMax `mmx` CLI](https://www.npmjs.com/package/mmx-cli) (`1.0.31+`, authenticated via `mmx auth login`), only to generate new stories, images, narration, or videos

### Install, Build & Verify

```powershell
# 1. Clone the studio and add the WebAssembly target
git clone https://github.com/LegendaryLionMan/pocket-fables.git
cd pocket-fables
rustup target add wasm32-unknown-unknown

# 2. Check MiniMax mmx 1.0.31+ installation, auth, quota & pinned M4/H3 models
cargo run -- doctor

# 3. Audit PT-PT vocabulary & text integrity (0 PT-BR drift / 0 CJK leaks)
cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json

# 4. Build autonomous book.html for every story + stories/index.html shelf
cargo run -- build-all

# 5. Run the unit and contract tests, browser checks with captures, and security gate
cargo test --workspace
cargo run -- qa --capture qa_screenshots
cargo run --bin security -- --offline
```

---

## Technical Deep Dive

<details>
<summary><strong>1. Architecture, Repository Layout &amp; AI Agent Skills</strong></summary>

See [`AGENTS.md`](AGENTS.md), [`04. Documentation/TECHNICAL.md`](04.%20Documentation/TECHNICAL.md), and [`04. Documentation/USER_MANUAL.md`](04.%20Documentation/USER_MANUAL.md) for complete invariants and usage guides.

| Layer | Files | Purpose |
| :--- | :--- | :--- |
| **Multimodal Engine** | [`src/mmx.rs`](src/mmx.rs) | Unified `mmx 1.0.31+` wrapper pinned to `MiniMax-M4`, `MiniMax-H3-Image`, `MiniMax-H3`, `speech-2.8-hd`, `asr-1.0`, `MiniMax-VLM`, and `music-3.0` |
| **Autonomous Builder** | [`src/builder.rs`](src/builder.rs) | Deduplicated base64 single-file HTML storybook & story shelf generator with mobile/tablet UX & Chrome Reading Mode |
| **PT-PT Narration** | [`src/narrate.rs`](src/narrate.rs) | Direct MiniMax `t2a_v2` HTTPS client preserving `voice_modify.intensity=-1` and European Portuguese accent prefixing |
| **PT-PT Lockdown** | [`src/audit.rs`](src/audit.rs) | Unicode-safe PT-BR drift & stray CJK character detector |
| **CLI & Paths** | [`src/main.rs`](src/main.rs), [`src/paths.rs`](src/paths.rs) | Portable path resolution and every command (`cargo run -- --help`) |
| **Interactive reader** | [`crates/reader-core/`](crates/reader-core/), [`crates/reader-wasm/`](crates/reader-wasm/), [`web/`](web/) | Reading logic in Rust, compiled to WebAssembly; HTML, CSS and a small JavaScript bridge to the browser |
| **QA & Security** | [`src/qa.rs`](src/qa.rs), [`src/bin/security.rs`](src/bin/security.rs) | Browser checks at 10 screen sizes, offline and installed + secret, path and workflow scanner |
| **Installable site (PWA)** | [`src/site.rs`](src/site.rs), [`web/sw.js`](web/sw.js), [`web/icons/`](web/icons/) | `build-site` adds the web app manifest, Estrela app icons and an offline service worker to the GitHub Pages copy only |
| **Branding** | [`src/branding.rs`](src/branding.rs), [`tools/branding.json`](tools/branding.json) | Renders the transparent-corner `1120×360 @ 2x` README banner and the app icons |

#### Repository Layout

The repository follows the [`legendarylionman-webapp-boilerplate`](https://github.com/LegendaryLionMan/legendarylionman-webapp-boilerplate) `00`–`05` lifecycle structure (lineage recorded in [`project-status.json`](project-status.json); run `cargo run -- status`):

```text
pocket-fables/
├── 00. Requirements/      # REQUIREMENTS.md — product brief & stable requirement IDs
├── 01. Planning/          # PLAN.md (milestones & decisions), IDEAS.md
├── 02. Implementation/    # README.md (source map), MODULES.md
├── 03. Testing/           # TESTING.md (evidence matrix), BUG_REPORT.md
├── 04. Documentation/     # TECHNICAL.md, USER_MANUAL.md, STRUCTURE-POLICY.md, HARNESS-RULES.md, SKILLS.md, header-banner.png
├── 05. Go-Live/           # RELEASE.md — release-on-merge rule & checklist
├── src/                   # Rust CLI and library (builder, mmx, narrate, audit, qa) + release & security tools
├── crates/                # reader-core (reading logic) and reader-wasm (browser bindings)
├── web/                   # Reader HTML, CSS, JavaScript bridge, service worker and icons
├── stories/               # Story sources + generated index.html shelf
├── tests/  tools/  qa_screenshots/
├── .agents/skills/        # Agent skills (byte-identical mirror of .github/skills/)
└── .github/               # CI, PR & issue templates, copilot-instructions.md, skills/
```

#### Included Agent Skills (`.agents/skills/` ≡ `.github/skills/`)

- [MiniMax `mmx` Multimodality (`M4` / `H3`)](.github/skills/pocket-fables-mmx/SKILL.md)
- [End-to-End Story Generation Pipeline](.github/skills/pocket-fables-story-pipeline/SKILL.md)
- [Mobile & Tablet Storybook UI/UX](.github/skills/pocket-fables-mobile-ux/SKILL.md)
- [Multi-Viewport Browser QA](.github/skills/pocket-fables-qa/SKILL.md)
- [Maintain Documentation & Releases](.github/skills/maintain-pocket-fables-docs/SKILL.md)

</details>

<details>
<summary><strong>2. MiniMax <code>mmx 1.0.31+</code> Multimodal Model Matrix</strong></summary>

| Modality | Default Model | Notes |
| :--- | :--- | :--- |
| **Story Writing & Translation** | `MiniMax-M4` | High-craft PT-PT European Portuguese narrative + EN/DE localization (`MiniMax-M3.1-Flash` fast option) |
| **Page Illustrations** | `MiniMax-H3-Image` | `--aspect-ratio 3:2 --area 2K --output-format jpg` + `--image` (1–16 character reference images for consistency) |
| **Animated Video Clips** | `MiniMax-H3` | 4–15s clips (`--resolution 768P`/`2K`, `--ratio 16:9`, first-frame & reference-image support) |
| **Voice Narration (TTS)** | `speech-2.8-hd` | Direct `t2a_v2` POST for PT-PT (`Portuguese_AngryMan`, `intensity=-1`, `speed=1.0`, PT accent prefix) |
| **Read-Along Alignment** | `asr-1.0` | `mmx speech transcribe --response-format verbose_json --timestamp-level word` |
| **Visual QA** | `MiniMax-VLM` | `mmx vision describe` for character consistency & UI inspection |
| **Background Music** | `music-3.0` | Open-weights `MiniMax-Music3` via `POCKET_FABLES_MUSIC_API_URL` (blocks legacy `music-2.6` and older) |

</details>

---

## Versioning & Releases

Pocket Fables follows [Semantic Versioning](https://semver.org/) (`vMAJOR.MINOR.PATCH`) via Git tags and [GitHub Releases](https://github.com/LegendaryLionMan/pocket-fables/releases).

- Current release: **[`v2.0.0`](https://github.com/LegendaryLionMan/pocket-fables/releases/tag/v2.0.0)** — see [`CHANGELOG.md`](CHANGELOG.md) for full details.
- Prebuilt autonomous HTML storybooks (ready to email or open offline on mobile/tablet) are attached directly to GitHub Releases.
- Every push to `main` rebuilds the shelf and storybooks and publishes them to **[GitHub Pages](https://legendarylionman.github.io/pocket-fables/)** as an installable app (`.github/workflows/pages.yml`).
- **Every merged PR is released automatically** (`.github/workflows/auto-release.yml`): fewer than 5 PRs in a release bump the patch (`v1.1.1` → `v1.1.2`), 5 or more bump the minor (`v1.2.0`); the major number changes only with the owner's approval. The release gets notes from `CHANGELOG.md`, the list of PRs, and every story attached (`.github/workflows/release.yml`).

## License

Licensed under the [MIT License](LICENSE).

---

## Related repos

<!-- related-repos:start -->
This project is created from boilerplate `v1.0.1` and adopts parts of the Rust edition, `v2.0.0` ([comparison](02.%20Implementation/RUST-MIGRATION.md#boilerplate-adoption)).

| Repository | What it is |
| :--- | :--- |
| [**WebApp Boilerplate**](https://github.com/LegendaryLionMan/legendarylionman-webapp-boilerplate) | Reusable GitHub template for offline-capable web apps in Rust and WebAssembly. |
| [IA Leilões](https://github.com/LegendaryLionMan/ia-leiloes) | Portuguese real-estate auction dashboard with a map by municipality, search and filters, and a comparison with residential sale prices per m² (Leaflet + SQLite). |
| [Grundkenntnistest Zürich](https://github.com/LegendaryLionMan/grundkenntnistest-zurich) | Print-ready card game with all 350 questions of the Zurich naturalisation knowledge test, plus an installable offline quiz app (GitHub Pages and a single HTML file). |
| [Sonic Sounds](https://github.com/LegendaryLionMan/sonic-sounds) | Local-first music-album design and production studio: 3-pane workspace, persistent cassette header player, 6 themes and a MiniMax mmx pipeline (Quart + SQLite + plain JS). |
<!-- related-repos:end -->
