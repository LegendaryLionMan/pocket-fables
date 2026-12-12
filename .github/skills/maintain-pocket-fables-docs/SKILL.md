---
name: maintain-pocket-fables-docs
description: Mandatory documentation sync and semantic version release gate for Pocket Fables whenever UI/UX, MiniMax models, CLI commands, or stories change.
---

# Documentation Sync & Release Gate — Pocket Fables

## 1. Automatic Documentation Sync Gate
Whenever you modify `src/pocket_fables/*`, story formats, mobile/tablet UI, or MiniMax `mmx` model pins, update all matching docs **in the same commit cycle**:
- **`README.md`**: Update quick-start commands, feature table, QA screenshot previews, and model matrix (the release badge is bumped by the release workflow).
- **`AGENTS.md`**: Update invariants, `mmx` model pins, directory map, and verification commands.
- **`04. Documentation/TECHNICAL.md` & `04. Documentation/USER_MANUAL.md`**: Keep architecture diagrams, file sizes, controls, and authoring instructions accurate.
- **Lifecycle docs (`00`–`05`)**: Keep requirement IDs in `00. Requirements/REQUIREMENTS.md`, decisions in `01. Planning/PLAN.md`, the source map in `02. Implementation/`, evidence and `BUG-###` entries in `03. Testing/`, and the release checklist in `05. Go-Live/RELEASE.md` current. Update `project-status.json` (`stage`, `focus`) when the focus changes.
- **Skills**: Keep `pocket-fables-mmx`, `pocket-fables-story-pipeline`, `pocket-fables-mobile-ux`, `pocket-fables-qa`, and this skill synced with actual code, and edit `.agents/skills/<name>/SKILL.md` and `.github/skills/<name>/SKILL.md` **identically** (`tests/test_project_hygiene.py` checks byte parity).
- **Structure**: Follow `04. Documentation/STRUCTURE-POLICY.md` — no new root files or folders outside the allowlist; scratch goes in gitignored `.tmp/`.
- **Privacy Check**: Run `python tools/security_audit.py` to guarantee zero API keys or hardcoded `C:\Users\<user>\...` paths exist in any tracked file.

## 2. Semantic Versioning & GitHub Release Gate
Releases happen on merge: every merged PR publishes a release — fewer than 5 PRs in the release → patch (`v1.1.1` → `v1.1.2`), 5 or more PRs → minor (`v1.1.4` → `v1.2.0`); the major number changes only with the owner's approval.
1. In each PR, describe the change under `## [Unreleased]` in `CHANGELOG.md`. Do not edit version numbers or push tags.
2. After the merge, `.github/workflows/auto-release.yml` (`tools/auto_release.py`) bumps `pyproject.toml`, `__init__.py`, `tools/branding.json` and the README badge, dates the CHANGELOG section with the PR list, rebuilds the shelf footer, opens the pull request `release: vX.Y.Z`, merges it once the required checks pass (`main` is protected), tags it and starts `release.yml` + `pages.yml`.
3. Check the three runs passed and pull `main` before new work.
4. A major bump only with the owner's approval: they run **Release on merge** with `bump: major`.
5. Follow the full checklist in `05. Go-Live/RELEASE.md`.
