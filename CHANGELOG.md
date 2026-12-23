# Changelog

All notable changes to **Pocket Fables** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [v2.0.0] - 2026-12-23

### Changed
- **Rust and WebAssembly edition**: the command line, reader, browser checks, documentation checks, release tools and security gate are now Rust. Stories, commands, file names, formats and the design stay the same. The project no longer needs Python. See [`RUST-MIGRATION.md`](02.%20Implementation/RUST-MIGRATION.md) for the parity table, equivalent commands and measurements.
- Commands now run with `cargo run -- <command>`, or `pocket-fables <command>` after `cargo install --path .`. Development needs Rust stable with the `wasm32-unknown-unknown` target.
- Adopted parts of WebApp Boilerplate `v2.0.0`: release, security and dependency tools and their workflows.
- CI also builds, tests and checks the books in a browser on Windows.

### Added
- `serve` previews the shelf on this computer, `check-site` examines a built site, `mmx` runs each MiniMax action with `--dry-run`, and `qa --measure` measures a book.
- MiniMax tests use local simulators, so they need no account, key or paid request.

### Fixed
- An update of the installed app keeps the stories already opened for offline reading.
- All pages stay visible if the interactive reader cannot start.
- `build-site` refuses to empty a folder that is not an earlier site.
- A failed narration no longer replaces the previous recording.

### Removed
- The Python package `pocket_fables`, its tools and `pyproject.toml`. They remain available in tag `v1.1.6`.

### Pull requests
- feat!: move the studio and the reader to Rust and WebAssembly (#21)

## [v1.1.6] - 2026-12-17

### Changed
- **Boilerplate Upgrade (`v1.1.6` → `v1.1.10`)**:
  - Synced `tools/auto_release.py`, `tools/security_gate.py`, `tools/deps_check.py`, `.github/workflows/{auto-release,deps-check,release,security-scan}.yml`, and matching tests (adding CycloneDX SBOM provenance/validation, fail-closed `deps_check` guards, and tag-SHA binding across `verify`, `security-gate`, and `publish`).
  - Added [`04. Documentation/WRITING-GUIDE.md`](04.%20Documentation/WRITING-GUIDE.md), [`VISUAL-GUIDE.md`](04.%20Documentation/VISUAL-GUIDE.md), [`GLOSSARY.md`](04.%20Documentation/GLOSSARY.md), `tools/check_documentation.py`, and `tests/test_documentation.py` wired into `.github/workflows/ci.yml`, plus Rule 8 in `04. Documentation/HARNESS-RULES.md`.

### Pull requests
- chore(boilerplate): upgrade to webapp boilerplate v1.1.10 (#17)

## [v1.1.5] - 2026-12-16

### Changed
- fix(release): preserve release-storybooks artifact path in publish (#15)

## [v1.1.4] - 2026-12-16

### Added
- **Blocking Release Security Gate, Credentials Check & `.gitignore` Verification** (`tools/security_gate.py`, `.github/workflows/security-scan.yml`, `.github/workflows/release.yml`): blocks Critical/High findings on every release, checks credentials and mandatory `.gitignore` patterns, generates CycloneDX SBOM (`sbom-<tag>.cdx.json`) and `SECURITY-REPORT-<tag>.md`, and attaches SLSA provenance attestation (`actions/attest-build-provenance`).
- **Opt-In Dependency Check** (`tools/deps_check.py`, `tools/deps-policy.json`, `.github/workflows/deps-check.yml`, `.github/workflows/dependency-review.yml`, `.github/dependabot.yml`): report-only weekly summary by default (`"auto_pr": false`, Dependabot `open-pull-requests-limit: 0`), plus hardened `.gitignore` and synced `security-and-deps` skill (boilerplate `v1.1.6`).

### Pull requests
- chore: add blocking release security gate & opt-in deps check (#13)

## [v1.1.3] - 2026-12-12

### Changed
- The release tool is now the shared WebApp Boilerplate version (`tools/auto_release.py`, `.github/workflows/auto-release.yml`, `tests/test_auto_release.py`), identical in every sibling repository; this repository's version fields, CHANGELOG format, checks and publish workflows are in `tools/release.json`. The CI version guard runs `tools/auto_release.py guard`.
- Release pull requests are opened with the repository secret `RELEASE_TOKEN` (the owner's fine-grained token), so their checks run without a manual approval; the CI version check lets through only the release workflow's own pull request (`release/vX.Y.Z`, titled `release: vX.Y.Z`, with a higher version).

### Pull requests
- chore(release): use the shared WebApp Boilerplate release tool (#9)
- fix(release): open release PRs with RELEASE_TOKEN so their checks run (#11)

## [v1.1.2] - 2026-12-12

### Fixed
- CI's version guard no longer rejects the release workflow's own `release/vX.Y.Z` pull request (opened by `github-actions[bot]`); every other pull request is still rejected if it changes the version.
- Release workflow: a retry force-updates its own `release/vX.Y.Z` branch instead of failing on the one an interrupted run left behind, and the tag goes on the release pull request's merge commit even if `main` moved meanwhile. "Allow GitHub Actions to create and approve pull requests" is now on in the repository settings (needed to open the release pull request).

### Added
- **Release on merge** (`.github/workflows/auto-release.yml`, `tools/auto_release.py`): every PR merged into `main` publishes a release. Fewer than 5 PRs in the release → patch, 5 or more → minor; the major number only by hand with the owner's approval (`bump: major`). The workflow bumps every version field, moves `[Unreleased]` into the dated section with the list of PRs, rebuilds the shelf footer, tags, and starts the GitHub Release and Pages deploy. `release.yml` can now also be started on a tag by hand. The release commit goes through a `release/vX.Y.Z` pull request that the workflow merges once the required checks pass, so `main` can stay protected; a run interrupted after the merge is finished (tag and publish) by the next run.
- `tests/test_auto_release.py`: bump rule, version arithmetic, CHANGELOG roll-over and version-field updates.
- **Works with any harness or LLM**: the rule is enforced by GitHub, not by instructions. The release runs as a GitHub Action, CI fails any pull request that changes the version by hand, and the shared harness rules (`04. Documentation/HARNESS-RULES.md`, installed for Claude Code, Codex, Gemini/Antigravity, OpenCode and Kilo Code) state it.
- The release workflow starts the required checks (`test-and-audit`, `build`) on its own `release/vX.Y.Z` pull request with `workflow_dispatch`, because pull requests opened with `GITHUB_TOKEN` start no workflows; it re-runs them when the branch is updated and stops at once on a failed check or a conflict.

### Changed
- The banner's gold pill reads `MIT · Installable app` instead of the version, so releases made on GitHub's runners never leave a stale banner (the README badge shows the version).
- **Related repos:** the README ends with a section that links the WebApp Boilerplate and the other public projects built with it. The block between `<!-- related-repos:start -->` and `<!-- related-repos:end -->` is rendered from the boilerplate registry `tools/siblings.json` (`python tools/boilerplate_upgrade.py related --repo LegendaryLionMan/pocket-fables --dir <checkout> --write`, run from the boilerplate checkout) and is not edited by hand.

### Pull requests
- docs: Related repos section linking the WebApp Boilerplate (#3)
- Release on every merged PR (1–4 PRs patch, 5+ minor) (#4)
- fix(release): retry over a leftover release branch; tag the release merge (#5)
- fix(ci): let the release workflow's own PRs pass the version guard (#7)

## [v1.1.1] - 2026-12-12

### Added
- **Installable app (PWA)** on GitHub Pages: web app manifest, Estrela app icons (round "any", full-bleed maskable and Apple touch icon) and a service worker, so Android Chrome offers **Install app** and iOS can **Add to Home Screen**. The shelf is precached; each book is cached on first open and then reads offline. Added only to the published site by the new `pocket-fables build-site` command; the downloadable `book.html` stays a standalone file.
- `tools/render_icons.py` renders the icons from Estrela's logo into `src/pocket_fables/pwa/`; every page now has an inline data-URI favicon.
- `pocket-fables export` writes each story as its `meta.json` `download_name` (e.g. `estrela-e-a-cidade-dos-comboios.html`).
- `.github/workflows/release.yml`: pushing a `vX.Y.Z` tag publishes the GitHub Release with the CHANGELOG notes and every story attached (and fails if the tag and package version differ).
- The shelf shows the version (e.g. `Pocket Fables v1.1.1`) linking to its release.
- `tests/test_site.py`: manifest shape, site-only PWA injection, standalone book, icon sizes and transparency, download names.

### Changed
- GitHub Actions moved to current majors (`checkout@v7`, `setup-python@v7`, `configure-pages@v6`, `upload-pages-artifact@v5`, `deploy-pages@v5`) and Python 3.14 in CI.
- `pyproject.toml` uses the SPDX `license = "MIT"` + `license-files` form (the TOML-table form is deprecated by setuptools from 2027-02-18).

## [v1.1.0] - 2026-12-12

### Added
- **Reader animations** (all switched off under `prefers-reduced-motion` and in print): smooth sky cross-fade between pages (registered `@property` colours), drifting daytime clouds (pages 1–5), shooting stars at night, cover entrance + bobbing "Toca na Estrela!" hint, one-shot scroll-reveal of page cards with spinning page badge, popping/wiggling comic bubbles, "arrive" bounce when jumping to a page, highlighter-pen sweep on the active sentence, pulsing play button + striped progress bar while narrating, bobbing music note, END medal spin-in, badge shine, staggered END buttons, swaying confetti, and staggered shelf cards.
- **Phone landscape layout** (`orientation: landscape` and height ≤ 540px): compact cover, side-by-side spread, and a two-column page rail that sits clear of the player bar.
- Wider stage on large desktops (≥ 1360px) for bigger illustrations; tighter card padding on phones ≤ 480px.
- Progress bar is now a real slider: drag to scrub on touch/mouse/pen, `←/→` seek ±5 s, `Home/End`, with a 44px-tall hit area.
- Double-tap the golden star sticker to send it home.
- E2E tests for phone landscape (844×390) and 1920×1080, 44px tap targets, rail/bar overlap, sticker drag, keyboard slider, auto-advance cancel, and reduced-motion/print visibility; QA capture adds `07_phone_landscape.png`.
- **Boilerplate-aligned repository structure** (from `LegendaryLionMan/legendarylionman-webapp-boilerplate` v1.0.1): `00. Requirements/`, `01. Planning/`, `02. Implementation/`, `03. Testing/`, `04. Documentation/` (STRUCTURE-POLICY, HARNESS-RULES, SKILLS), `05. Go-Live/`; `project-status.json` with stage, focus, boilerplate lineage and GitHub topics; `CLAUDE.md`, `GEMINI.md` and `.github/copilot-instructions.md` pointers; `.agents/skills/` byte-identical mirror; PR and issue templates; `.editorconfig`.
- `pocket-fables status` command (lifecycle stage, focus, stories, boilerplate lineage).
- `tests/test_project_hygiene.py`: root allowlist, required governance files, `project-status.json` schema, skill parity, version parity, no stale `docs/` links, transparent banner corners, clean security audit.
- `tools/branding.json` drives the README banner texts, pills and version.
- GitHub repository topics.
- **GitHub Pages**: `.github/workflows/pages.yml` builds every `book.html` and the shelf from the committed story sources, checks they are self-contained, and publishes them to https://legendarylionman.github.io/pocket-fables/ on every push to `main` (pull requests build only).
- README opens with **📖 Read online** (GitHub Pages) and **⬇ Download** (latest release's single-file HTML) buttons.

### Changed
- `docs/` moved to `04. Documentation/`.
- `tools/security_audit.py` adopts the boilerplate's generic scanner (no personal username in the pattern; also catches macOS/Linux home paths, more token formats and credentialed DB URIs).
- CI also runs `status` and `models`; `.gitignore` follows the boilerplate (raw MiniMax dumps go in `.tmp/`).

### Fixed
- Dragging the END-card star did nothing (its float animation overrode the drag transform).
- `Space` on a focused button or link started narration instead of activating that control.
- In phone landscape the page rail overlapped the bottom bar and each page card was taller than the visible area.
- `↩ Prateleira` pill was 40px tall (below the 44px tap-target rule); hover styles stuck after tapping on touch screens.
- The 650 ms read-to-me auto-advance could not be cancelled — pausing, switching mode or language right after a page ended still turned the page and resumed playback.
- Scrolling while narration played moved the page indicators away from the page being read; the scroll tracker also only compared sections whose visibility had just changed.
- The play button stayed in "playing" state when the OS, a headset or another app paused the audio; narration and the video montage could play at the same time.
- Illustrations for pages 3+ now actually use `loading="lazy"` (documented but missing); the montage video choice is now deterministic (sorted).
- Skip link and language group label now translate; smooth scrolling honours `prefers-reduced-motion`.
- An external `pause` (OS, headset) now also cancels a pending read-to-me page turn.
- CI: `tests/test_story_e2e.py` is skipped via `pytest.importorskip` when Playwright isn't installed, instead of failing test collection.
- `.gitattributes` pins text files to LF, so Windows checkouts (`core.autocrlf`) no longer break the byte-identical skill-parity check.
- README banner showed black wedges outside its rounded corners; it is now rendered with a transparent background (`omit_background`).
- The golden light sweep over the illustrations showed hard-edged pale rectangles and ghosted outlines (an angled SVG gradient clipped by its own box, blended with `mix-blend-mode: screen` over the zooming image). It is now a soft horizontal band that fades to nothing at both edges, uses plain transparency, sweeps only across the page being read and rests off-image between sweeps.

## [v1.0.0] - 2026-12-09

### Added
- **Clean Modular Python Package (`src/pocket_fables/`)**:
  - `mmx.py`: Unified MiniMax `mmx` (`1.0.31+`) multimodal client pinned to **`MiniMax-M4`** (text/story generation), **`MiniMax-H3-Image`** (illustrations with 1–16 character reference images), **`MiniMax-H3`** (video clips), **`speech-2.8-hd`** (TTS), **`asr-1.0`** (transcription/alignment), **`MiniMax-VLM`** (visual QA), and **`music-3.0`** policy enforcement.
  - `builder.py`: Deduplicated single-file autonomous HTML storybook & shelf generator (`stories/<slug>/book.html` + `stories/index.html`) with zero external fonts or file dependencies.
  - `narrate.py`: Direct MiniMax `t2a_v2` HTTPS narration client preserving `voice_modify.intensity = -1` and European Portuguese (`PT-PT`) accent prefixing with disk caching.
  - `audit.py`: Unicode-safe `PT-PT` vocabulary lockdown and stray-CJK integrity auditor.
  - `cli.py`: `pocket-fables` CLI (`doctor`, `models`, `audit`, `build`, `build-all`, `narrate`).
- **Flagship Story — *A Estrela e a Cidade dos Comboios* (`2026-06-30_estrela-voou`)**:
  - 10 illustrated pages, full 3-language narration & text (`PT-PT`, `EN`, `DE`), 2 background music tracks, and embedded 17s video montage — all compiled into a single autonomous offline HTML file (~44.1 MB, down from 62.2 MB).
  - Upgraded cover dragon **fire-breath SVG** animation + Web Audio SFX, **10-step scroll-driven time-of-day sky gradient** (dawn → midday → sunset → starry night), **celebratory END medal card** with draggable star & confetti, **tablet side-by-side storybook spread** (`>= 900px`), **mobile single-row fixed player bar** with safe-area insets, and **Chrome for Android Reading Mode** metadata.
- **Automated Testing, QA & Project Governance**:
  - `tests/`: Unit & Playwright E2E test suites covering `mmx` M4/H3 commands, PT-PT audit, deduplicated builder, and multi-viewport UI/UX checks.
  - `tools/qa_capture.py` & `tools/security_audit.py`: Deterministic mobile, tablet (portrait & landscape), and desktop screenshots plus secret/hardcoded-path scanner.
  - Complete project docs (`README.md`, `AGENTS.md`, `SECURITY.md`, `docs/USER_MANUAL.md`, `docs/TECHNICAL.md`, `.github/CONTRIBUTING.md`) and 5 `.github/skills/` workflows.

### Fixed
- Eliminated 12 bugs inherited from legacy `v12` prototypes: null `timeEl` crash during audio playback, `"??"` mojibake on music button, 1-based vs 0-based sentence highlight offset, `.starfield` DOM node leak on scroll, duplicate `data-page-target` HTML attributes, duplicate SVG `id="mascot-glow"` bloat, 4× base64 image & 2× audio duplication, broken auto-play advance in `Lê-me` mode, untranslated title/comic bubbles/video toggle text on language switch, non-scrubbable progress bar, external Google Fonts offline stall, and clipped fire-breath / unreachable END card.
