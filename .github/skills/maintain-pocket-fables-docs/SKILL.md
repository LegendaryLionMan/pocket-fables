---
name: maintain-pocket-fables-docs
description: Mandatory documentation sync and semantic version release gate for Pocket Fables whenever UI/UX, MiniMax models, CLI commands, or stories change.
---

# Documentation Sync & Release Gate — Pocket Fables

## 1. Automatic Documentation Sync Gate
Whenever you modify `src/pocket_fables/*`, story formats, mobile/tablet UI, or MiniMax `mmx` model pins, update all matching docs **in the same commit cycle**:
- **`README.md`**: Update quick-start commands, feature table, QA screenshot previews, model matrix, and release badge.
- **`AGENTS.md`**: Update invariants, `mmx` model pins, directory map, and verification commands.
- **`docs/TECHNICAL.md` & `docs/USER_MANUAL.md`**: Keep architecture diagrams, file sizes, controls, and authoring instructions accurate.
- **`.github/skills/*`**: Keep `pocket-fables-mmx`, `pocket-fables-story-pipeline`, `pocket-fables-mobile-ux`, and `pocket-fables-qa` synced with actual code.
- **Privacy Check**: Run `python tools/security_audit.py` to guarantee zero API keys or hardcoded `C:\Users\...` paths exist in any tracked file.

## 2. Semantic Versioning & GitHub Release Gate
Before pushing a release to `origin`:
1. Bump version in `pyproject.toml`, `src/pocket_fables/__init__.py`, and `README.md` release badge (`vMAJOR.MINOR.PATCH`).
2. Add a dated `## [vX.Y.Z] - YYYY-MM-DD` section to `CHANGELOG.md`.
3. Rebuild fresh autonomous HTMLs (`python -m pocket_fables.cli build-all`) and copy shareable builds to `dist/` for release attachment.
4. Commit, push branch + tag `vX.Y.Z`, and publish via:
   ```powershell
   gh release create vX.Y.Z dist/*.html --title "Pocket Fables vX.Y.Z" --notes-file ...
   ```
