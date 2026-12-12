---
name: maintain-pocket-fables-docs
description: Mandatory documentation sync and semantic version release gate for Pocket Fables whenever UI/UX, MiniMax models, CLI commands, or stories change.
---

# Documentation Sync & Release Gate — Pocket Fables

## 1. Automatic Documentation Sync Gate
Whenever you modify `src/pocket_fables/*`, story formats, mobile/tablet UI, or MiniMax `mmx` model pins, update all matching docs **in the same commit cycle**:
- **`README.md`**: Update quick-start commands, feature table, QA screenshot previews, model matrix, and release badge.
- **`AGENTS.md`**: Update invariants, `mmx` model pins, directory map, and verification commands.
- **`04. Documentation/TECHNICAL.md` & `04. Documentation/USER_MANUAL.md`**: Keep architecture diagrams, file sizes, controls, and authoring instructions accurate.
- **Lifecycle docs (`00`–`05`)**: Keep requirement IDs in `00. Requirements/REQUIREMENTS.md`, decisions in `01. Planning/PLAN.md`, the source map in `02. Implementation/`, evidence and `BUG-###` entries in `03. Testing/`, and the release checklist in `05. Go-Live/RELEASE.md` current. Update `project-status.json` (`stage`, `focus`) when the focus changes.
- **Skills**: Keep `pocket-fables-mmx`, `pocket-fables-story-pipeline`, `pocket-fables-mobile-ux`, `pocket-fables-qa`, and this skill synced with actual code, and edit `.agents/skills/<name>/SKILL.md` and `.github/skills/<name>/SKILL.md` **identically** (`tests/test_project_hygiene.py` checks byte parity).
- **Structure**: Follow `04. Documentation/STRUCTURE-POLICY.md` — no new root files or folders outside the allowlist; scratch goes in gitignored `.tmp/`.
- **Privacy Check**: Run `python tools/security_audit.py` to guarantee zero API keys or hardcoded `C:\Users\<user>\...` paths exist in any tracked file.

## 2. Semantic Versioning & GitHub Release Gate
Before pushing a release to `origin`:
1. Ask the owner whether to bump (default `+1` patch), then bump the version in `pyproject.toml`, `src/pocket_fables/__init__.py`, `tools/branding.json` (then `python tools/render_branding.py`), and the `README.md` release badge (`vMAJOR.MINOR.PATCH`).
2. Add a dated `## [vX.Y.Z] - YYYY-MM-DD` section to `CHANGELOG.md`.
3. Rebuild fresh autonomous HTMLs (`python -m pocket_fables.cli build-all`) and copy shareable builds to `dist/` for release attachment.
4. Commit, push branch + tag `vX.Y.Z`, and publish via:
   ```powershell
   gh release create vX.Y.Z dist/*.html --title "Pocket Fables vX.Y.Z" --notes-file ...
   ```
5. Pushing the tag triggers `.github/workflows/release.yml`, which publishes the release automatically; only run `gh release create` by hand if that workflow cannot.
6. Follow the full checklist in `05. Go-Live/RELEASE.md`.
