# Repository Structure & Multi-Agent Tidiness Policy

This policy keeps repositories organized when multiple humans, AI harnesses (Antigravity/Gemini, Claude Code, Codex, VS Code GitHub Copilot, Kilo Code, OpenCode, Hermes, MiniMax), and cloud sessions collaborate over time.

---

## 1. Canonical Directory Ownership

```text
<repo-root>/
├── project-status.json             # Active lifecycle stage (00-05) & current focus manifest
├── AGENTS.md                       # Single canonical agent guide & invariants
├── CLAUDE.md                       # Thin pointer -> AGENTS.md (Claude Code)
├── GEMINI.md                       # Thin pointer -> AGENTS.md (Gemini / Antigravity)
├── README.md                       # Project showcase, screenshots & Quick Start
├── CHANGELOG.md                    # Keep a Changelog (SemVer release history)
├── SECURITY.md                     # Threat model & secret-handling rules
├── LICENSE                         # MIT License
├── Cargo.toml · Cargo.lock         # Rust workspace, version & locked dependencies
├── build.rs                        # Compiles the reader to WebAssembly
├── .editorconfig                   # Cross-OS encoding & formatting rules
├── .gitattributes                  # Forces LF for text files in every checkout
├── .gitignore                      # Excludes build, dist, caches, secrets & scratch
│
├── 00. Requirements/               # REQUIREMENTS.md (product brief & stable requirement IDs)
├── 01. Planning/                   # PLAN.md (milestones & decisions) & IDEAS.md
├── 02. Implementation/             # README.md (source map), MODULES.md & RUST-MIGRATION.md (parity & boilerplate adoption)
├── 03. Testing/                    # TESTING.md (evidence matrix) & BUG_REPORT.md (debug log)
├── 04. Documentation/              # TECHNICAL.md, USER_MANUAL.md, WRITING-GUIDE.md, VISUAL-GUIDE.md, GLOSSARY.md (+ optional GLOSSARY-LOCAL.md), STRUCTURE-POLICY.md, HARNESS-RULES.md, SKILLS.md, header-banner.png
├── 05. Go-Live/                    # RELEASE.md (SemVer release & publishing checklist)
│
├── .agents/skills/<name>/SKILL.md  # Auto-discovered by Antigravity (local & cloud)
├── .github/
│   ├── copilot-instructions.md     # Thin pointer -> AGENTS.md (GitHub Copilot)
│   ├── skills/<name>/SKILL.md      # Byte-identical mirror of .agents/skills/
│   ├── workflows/ci.yml            # Automated CI (Rust tests, lints, browser checks, PT-PT audit & security gate)
│   ├── workflows/pages.yml         # Builds the installable site (build-site) and publishes to GitHub Pages from main
│   ├── workflows/auto-release.yml  # Merge into main → version bump (1–4 PRs patch, 5+ minor), tag, release + Pages
│   ├── workflows/release.yml       # Tag vX.Y.Z → GitHub Release with CHANGELOG notes + exported books
│   ├── CONTRIBUTING.md             # Contributor setup & PR checks
│   ├── PULL_REQUEST_TEMPLATE.md    # PR verification checklist
│   └── ISSUE_TEMPLATE/             # Structured bug & feature templates
│
├── crates/                         # reader-core (reading logic) & reader-wasm (browser bindings)
├── src/                            # Command line & library; bin/ holds the release, security & dependency tools
├── web/                            # Reader & shelf templates, styles, JavaScript bridge, service worker & icons
├── stories/                        # Canonical story sources (<date>_<slug>/narrative*.json, meta.json, media) + index.html shelf
├── tools/                          # Settings: release.json, branding.json, deps-policy.json
├── tests/                          # Story, site, MiniMax simulator & project rule tests
├── qa_screenshots/                 # Browser captures referenced in README.md
├── target/                         # (gitignored) Rust build output
├── dist/                           # (gitignored) Optional exported builds
└── .tmp/                           # (gitignored) Scratch & raw MiniMax generation dumps
```

---

## 2. Mandatory Organization Rules

1. **One Canonical Source of Truth Per Document Class**:
   - Update `README.md`, `AGENTS.md`, `CHANGELOG.md`, `04. Documentation/TECHNICAL.md`, and `04. Documentation/USER_MANUAL.md` in place.
   - Never duplicate rules across `CLAUDE.md`, `GEMINI.md`, or `.github/copilot-instructions.md` — keep those as thin pointers to `AGENTS.md`.
2. **Strict Repo-Root Allowlist (Enforced in CI)**:
   - Only approved project files may live at repository root (`tests/project.rs` fails automatically if unlisted files appear at root).
3. **Generated Books Stay Out of Git**:
   - `stories/*/book.html` is rebuilt by `pocket-fables build-all` and attached to GitHub Releases; never commit it.
4. **Ephemeral Scratch Goes Outside Tracked Folders**:
   - Place temporary test scripts, scratch JSON, debug dumps, or exploratory screenshots in the OS temp folder or gitignored `.tmp/`. Delete scratch artifacts before finishing a session.
5. **Synced Skills Parity**:
   - Whenever updating a skill, update both `.agents/skills/<name>/SKILL.md` and `.github/skills/<name>/SKILL.md` identically so Antigravity, Copilot, Codex, OpenCode, and Kilo Code stay 100% aligned.
6. **Clean Multi-Agent Handoff**:
   - Before ending a turn or handing work to another model/harness:
     - Check `git status` — zero stray untracked clutter, `.log`, `.bak`, or `.tmp` files.
     - Run `cargo test --workspace`, `cargo run -- docs-check` and `cargo run --bin security -- --offline`.
     - Sync docs, glossary terms, & `CHANGELOG.md` in the same commit cycle.

---

## 3. Forbidden Antipatterns (Never Repeat These)

| ID | Antipattern | Why It Hurts | Required Practice |
| :--- | :--- | :--- | :--- |
| **AP1** | Multiple `PLAN-*.md` or `*-v2.md` files at root | Next LLM reads stale plan & contradicts current design | Keep the single active plan in `01. Planning/PLAN.md` and ideas in `01. Planning/IDEAS.md` |
| **AP2** | `REPORT-*.md` / `NOTES-*.md` / `HANDOFF-*.md` at root | Pollutes root directory and goes stale immediately | Log defects/handoffs in `03. Testing/BUG_REPORT.md` and lasting changes in `CHANGELOG.md` / `04. Documentation/TECHNICAL.md` |
| **AP3** | Ad-hoc `temp_*.rs`, `debug_*.html`, `*.png` at root | Confuses users and leaks into commits | Use the OS temp folder or gitignored `.tmp/` and clean up before handoff |
| **AP4** | Orphan full-repo snapshot directories (`*-backup/`, `*-copy/`) | Massive bloat and duplicate symbol search noise | Rely on Git branches/tags — never copy folders inside the repo |
| **AP5** | Hardcoded user profile paths (`C:\Users\<user>\...`) | Breaks on other PCs, CI, and cloud sessions | Always use `src/paths.rs`, the home folder from the environment or a temporary folder |
| **AP6** | Divergent `.agents/skills/` vs `.github/skills/` | Different harnesses follow contradictory instructions | Edit both identically; verified automatically by `tests/project.rs` |
