# Changelog

All notable changes to **Pocket Fables** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/).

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
