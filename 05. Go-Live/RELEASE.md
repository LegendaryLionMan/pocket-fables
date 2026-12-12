# Go-Live & Release Checklist

Use this checklist before tagging and publishing a release to GitHub (`origin`).

## 1. Repository & Hygiene Readiness

- [ ] Confirm branch (`main`), remote (`origin`) and a clean `git status` (see [`04. Documentation/STRUCTURE-POLICY.md`](../04.%20Documentation/STRUCTURE-POLICY.md)).
- [ ] Confirm `project-status.json` reflects the release stage and focus.
- [ ] Confirm open defects in [`03. Testing/BUG_REPORT.md`](../03.%20Testing/BUG_REPORT.md) are resolved or deferred.
- [ ] Run the verification loop and log evidence in [`03. Testing/TESTING.md`](../03.%20Testing/TESTING.md):
  ```powershell
  $env:PYTHONPATH = "src"
  python -m pocket_fables.cli status
  python -m pocket_fables.cli doctor
  python -m pocket_fables.cli audit stories/2026-06-30_estrela-voou/narrative.json
  python -m pocket_fables.cli build-all
  python -m pytest tests/ -q
  python tools/qa_capture.py
  python tools/security_audit.py
  ```
- [ ] Visually inspect `04. Documentation/header-banner.png` and `qa_screenshots/*.png` if branding or UI changed.

## 2. SemVer Version Bump & Metadata Sync

Ask the owner before bumping (default `+1` patch). Sync the chosen version in:

- [ ] [`pyproject.toml`](../pyproject.toml) (`version = "X.Y.Z"`)
- [ ] [`src/pocket_fables/__init__.py`](../src/pocket_fables/__init__.py) (`__version__`)
- [ ] [`tools/branding.json`](../tools/branding.json) (`version` and the gold pill), then `python tools/render_branding.py`
- [ ] [`README.md`](../README.md) (release badge)
- [ ] [`CHANGELOG.md`](../CHANGELOG.md) (dated `## [vX.Y.Z] - YYYY-MM-DD` section)
- [ ] Mirrored skills identical in `.agents/skills/` and `.github/skills/`

## 3. Publish & Verify Release

- [ ] Merge the verified PR into `main`.
- [ ] Tag and push:
  ```powershell
  git tag -a vX.Y.Z -m "Release vX.Y.Z"
  git push origin main --follow-tags
  ```
- [ ] Pushing the tag runs `.github/workflows/release.yml`: it checks the tag matches the package version, takes the notes from the `## [vX.Y.Z]` CHANGELOG section, runs `python -m pocket_fables.cli export` and attaches every story (named by `meta.json` `download_name`). Confirm the release and its asset appear.
- [ ] Confirm CI and the **Publish storybooks (GitHub Pages)** workflow pass on `main`, open https://legendarylionman.github.io/pocket-fables/ on a phone, and update `project-status.json`.
