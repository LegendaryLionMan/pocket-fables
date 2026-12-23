# AI Agent Quick-Start Guide — Pocket Fables

Pocket Fables is a **local-first, multimodal children's storybook studio** powered by Rust, WebAssembly and **MiniMax `mmx` (`1.0.31+`)**. Each generated story compiles into a **single autonomous, offline-capable HTML file** (`book.html`) designed for **mobile phones and tablets** — complete with embedded illustrations, multi-language narration (`PT-PT`, `EN`, `DE`), background music, interactive animations, and video montage with zero external files required.

---

## 1. Non-Negotiable Invariants

1. **100% Autonomous Shareable HTML (`src/builder.rs`)**:
   - Every generated `book.html` MUST run completely standalone when emailed, AirDropped, or opened offline on a phone or tablet — **zero external fonts (`@import`), zero external JS/CSS CDNs, zero relative media file dependencies**.
   - PWA pieces (manifest link, Apple touch icon, service-worker registration) are added **only** by `build-site` to the GitHub Pages copies (`src/site.rs`); never emit them from `render_book`. The only icon inside `book.html` is the inline data-URI favicon.
   - Never duplicate base64 media payloads: illustrations live once in the DOM, per-language audio lives once in `window.__STORY__.audio`, and music tracks live once in `window.__STORY__.music`.
2. **Mobile & Tablet-First UI/UX**:
   - Floating right-side page rail (`.side-rail`) and fixed single-row bottom player bar (`.bottom-bar`) with `env(safe-area-inset-*)` support must stay visible with **0px horizontal overflow** across `360px`–`430px` phones (portrait **and landscape**, where the rail becomes two columns and must not overlap the bar), `768px`–`1024px` tablets (portrait & landscape), and `1280px`–`1920px` desktop.
   - All animations must switch off under `prefers-reduced-motion` and in print without leaving content hidden (see the mobile-UX skill's animation rules).
   - All tap targets on controls (`prev`, `next`, `play`, `music`, `mode`, `lang`, `page-play-chip`) must be at least `44×44 px` (except compact numbered side-rail dots).
   - Scroll-driven 10-step sky gradient (`page-bg-1` morning → `page-bg-10` starry midnight) must use a singleton `.starfield` container (never append duplicate starfields on scroll).
   - Chrome for Android Reading Mode meta tags (`theme-color`, `color-scheme`, `supported-color-schemes`), `prefers-reduced-motion`, `prefers-contrast: more`, and 1-page-per-sheet `@media print` CSS must remain intact.
3. **PT-PT (European Portuguese) Vocabulary Lockdown (`src/audit.rs`)**:
   - All Portuguese stories must pass `cargo run -- audit <narrative.json>` with **0 PT-BR drift flags and 0 stray CJK characters**.
   - PT-PT narration uses direct HTTPS POST to `https://api.minimax.io/v1/t2a_v2` (`src/narrate.rs`) with `Portuguese_AngryMan`, `voice_modify.intensity = -1`, `speed = 1.0`, and the `"Fala com sotaque de Portugal. "` prefix.
4. **Windows Path, Process & Secret Safety**:
   - Never hardcode personal user paths (`C:\Users\<user>\...`); always resolve via `src/paths.rs`.
   - Never commit API keys, tokens, `.env*`, or user credentials. `mmx` reads auth from `~/.mmx/config.json` outside the repo, and `doctor` masks keys.
5. **Rust and WebAssembly**:
   - Reading decisions live in `crates/reader-core` (no dependencies, tested natively). `crates/reader-wasm` binds them to the page. `web/bridge.js` only exposes browser functions: never put reading logic, texts or state there.
   - JavaScript stays limited to `web/bridge.js`, `web/sw.js` and the inline snippets listed in [`RUST-MIGRATION.md`](02.%20Implementation/RUST-MIGRATION.md#javascript-that-remains). The project uses no Python, Node or bundler.
   - `build.rs` compiles the reader with `rustc`, so the reader crates must stay free of dependencies.
6. **Clear Docs & Accessible Visuals (`TPL-007–009`)**:
   - Follow [`04. Documentation/WRITING-GUIDE.md`](04.%20Documentation/WRITING-GUIDE.md), [`VISUAL-GUIDE.md`](04.%20Documentation/VISUAL-GUIDE.md), and [`GLOSSARY.md`](04.%20Documentation/GLOSSARY.md). Run `cargo run -- docs-check` (blocking) plus `--advisory` (review tips) when editing docs or UI.

---

## 2. MiniMax `mmx` Multimodality (`1.0.31+`)

Always route multimodal calls through `src/mmx.rs` (`cargo run -- mmx --help`; never invoke raw `mmx` ad-hoc with stale models or flags). Add `--dry-run` to see a command without running it:

| Modality | Mechanism | Pinned Latest Model | Key Rules |
| :--- | :--- | :--- | :--- |
| **Story Text & Translation** | `mmx text chat` | **`MiniMax-M4`** (`MiniMax-M3.1-Flash` fast fallback) | NEVER combine `--quiet` with `--output json` on `text chat`; multi-line prompts travel in a temporary `--messages-file` |
| **Illustrations** | `mmx image generate` | **`MiniMax-H3-Image`** (`image-01` fallback) | Use `--aspect-ratio 3:2 --area 2K --output-format jpg` and `--image <ref>` (1–16 character consistency refs) |
| **Animated Video** | `mmx video generate` | **`MiniMax-H3`** (`MiniMax-Hailuo-2.3` legacy) | 4–15s, `--resolution 768P`/`2K`, `--ratio 16:9`, `--image` / `--reference-image`; check quota before batching |
| **Narration (TTS)** | Direct `t2a_v2` / `mmx speech synthesize` | **`speech-2.8-hd`** (`speech-2.8-turbo` option) | Use `narrate` (direct API) for PT-PT (`voice_modify.intensity=-1` + avoids Windows CLI truncation) |
| **Word/Sentence Alignment** | `mmx speech transcribe` | **`asr-1.0`** | `--response-format verbose_json --timestamp-level word` |
| **Visual QA** | `mmx vision describe` | **`MiniMax-VLM`** | Illustration consistency & mobile screenshot review |
| **Research** | `mmx search query` | MiniMax Web Search | Fact-checking age-appropriate educational themes (`--q`) |
| **Background Music** | `MiniMax-Music3` HTTP endpoint | **`music-3.0`** | Upstream `mmx-cli` retired `mmx music`; set `POCKET_FABLES_MUSIC_API_URL`. Never allow `music-2.6` or older. |

---

## 3. Repository Layout

This repository follows the `LegendaryLionMan/legendarylionman-webapp-boilerplate` `00`–`05` lifecycle layout. [`04. Documentation/STRUCTURE-POLICY.md`](04.%20Documentation/STRUCTURE-POLICY.md) is the canonical structure policy, and `tests/project.rs` enforces the root allowlist.

```text
pocket-fables/
├── project-status.json      # Lifecycle stage (00-05), focus, boilerplate lineage & GitHub topics (`status`)
├── AGENTS.md                # This guide (CLAUDE.md, GEMINI.md, .github/copilot-instructions.md are thin pointers)
├── 00. Requirements/        # REQUIREMENTS.md — stable PF-### requirement IDs
├── 01. Planning/            # PLAN.md (milestones & decisions), IDEAS.md
├── 02. Implementation/      # README.md (source map), MODULES.md
├── 03. Testing/             # TESTING.md (evidence matrix), BUG_REPORT.md (BUG-### log)
├── 04. Documentation/       # TECHNICAL.md, USER_MANUAL.md, STRUCTURE-POLICY.md, HARNESS-RULES.md, SKILLS.md, header-banner.png
├── 05. Go-Live/             # RELEASE.md — SemVer tag & GitHub Release checklist
├── Cargo.toml · build.rs    # Rust workspace; build.rs compiles the reader to WebAssembly
├── crates/                  # reader-core (reading logic) + reader-wasm (browser bindings)
├── src/                     # CLI and library: builder, site (PWA), mmx, narrate, audit, paths, qa, documentation, branding, styles/; bin/ (release, security, deps-check)
├── web/                     # book.html, book.css, bridge.js, shelf.html, sw.js, icons/, branding/
├── stories/                 # Canonical story source folders (narrative*.json, meta.json, images/, audio/, music/, videos/) + index.html
├── tests/                   # stories.rs, minimax.rs (local simulator), project.rs (structure & parity)
├── tools/                   # release.json, branding.json, deps-policy.json
├── qa_screenshots/          # Browser captures (phone, phone landscape, tablet, desktop)
├── .agents/skills/          # Agent skills (byte-identical mirror of .github/skills/)
├── .github/                 # skills/, workflows/ci.yml + pages.yml (installable GitHub Pages site) + auto-release.yml (merge → version bump + tag) + release.yml (tag → release), PR & issue templates, CONTRIBUTING.md, copilot-instructions.md
└── .tmp/ · dist/            # (gitignored) scratch, raw MiniMax dumps & exported builds
```

---

## 4. Mandatory Verification Loop

```powershell
cargo run -- status                                     # Lifecycle stage & focus
cargo run -- doctor                                     # Verify mmx 1.0.31+, auth & pinned M4/H3 models
cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json
cargo run -- build-all                                  # Build autonomous book.html + stories/index.html
cargo run -- build-site                                 # Installable PWA site in dist/site (manifest, icons, service worker)
cargo run -- docs-check                                 # Doc links, alt/SVG/Mermaid text equivalents
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                                  # Unit, contract & project tests
cargo run -- qa --capture qa_screenshots                # Browser checks + mobile, tablet & desktop captures
cargo run --bin security -- --offline                 # Secrets, personal paths, .gitignore & workflows
```

### Automatic Documentation & Release Gates
- **Doc Sync Gate**: Whenever UI/UX, CLI flags, MiniMax models, or pipeline steps change, update `README.md`, `AGENTS.md`, `CHANGELOG.md`, `04. Documentation/TECHNICAL.md`, `04. Documentation/USER_MANUAL.md`, the relevant `00`–`05` stage docs, and the matching skill in **both** `.agents/skills/` and `.github/skills/` in the same cycle.
- **Release-on-Merge Rule** (overrides the global "ask before bumping" gate for patch/minor): every merged PR publishes a release — fewer than 5 PRs in the release → patch (`v1.1.1` → `v1.1.2`), 5 or more PRs → minor (`v1.1.4` → `v1.2.0`); the major number changes only with the owner's approval. `.github/workflows/auto-release.yml` does it after each merge into `main`: `cargo run --bin release` (adapted from the WebApp Boilerplate, configured by `tools/release.json`) counts the PRs since the last `v*` tag, bumps `Cargo.toml`, `Cargo.lock`, `tools/branding.json` and `README.md`, moves `CHANGELOG.md` `[Unreleased]` into the dated section with the PR list, rebuilds the shelf footer, opens the pull request `release: vX.Y.Z` (`release/vX.Y.Z`), merges it once the required checks pass (`main` is protected), tags the merge and starts `release.yml` (GitHub Release + book) and `pages.yml`. Agents never bump versions or push tags by hand; write changes under `## [Unreleased]` in each PR. This holds for every harness and LLM because GitHub enforces it: `main` is protected (pull request + required `test-and-audit` and `build` checks), the CI step *Versions are bumped only by the release workflow* fails any PR that changes the version, and the release workflow starts the required checks on its own release pull request. A **major** bump needs the owner: they run *Release on merge* by hand with `bump: major` (checklist: [`05. Go-Live/RELEASE.md`](05.%20Go-Live/RELEASE.md)).

---

## 5. Included Agent Skills (`.agents/skills/` ≡ `.github/skills/`)

Read the matching skill before modifying its subsystem:
- [`pocket-fables-mmx`](.github/skills/pocket-fables-mmx/SKILL.md)
- [`pocket-fables-story-pipeline`](.github/skills/pocket-fables-story-pipeline/SKILL.md)
- [`pocket-fables-mobile-ux`](.github/skills/pocket-fables-mobile-ux/SKILL.md)
- [`pocket-fables-qa`](.github/skills/pocket-fables-qa/SKILL.md)
- [`maintain-pocket-fables-docs`](.github/skills/maintain-pocket-fables-docs/SKILL.md)
