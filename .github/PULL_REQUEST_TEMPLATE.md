## Summary

Describe what this PR changes in 1–3 sentences.

## Type of Change

- [ ] Feature
- [ ] Bug fix
- [ ] Reader UI / Responsive UX (Phone / Tablet / Desktop)
- [ ] Story content (narrative, illustrations, narration, music, video)
- [ ] Documentation / Agent Skills
- [ ] Refactor / Tooling / CI

## Verification Checklist

- [ ] `python -m pocket_fables.cli status` and `doctor` passed
- [ ] `python -m pocket_fables.cli audit <narrative.json>` reports 0 PT-BR drift and 0 CJK (if Portuguese text changed)
- [ ] `python -m pocket_fables.cli build-all` produced standalone `book.html` files
- [ ] `python -m pytest tests/ -q` passed (unit + hygiene + Playwright E2E)
- [ ] `python tools/security_audit.py` reported 0 secrets / 0 hardcoded user paths
- [ ] Visually inspected `qa_screenshots/*.png` (if UI changed) and `04. Documentation/header-banner.png` (if branding changed)
- [ ] Repo root is tidy (no stray `REPORT-*.md`, `PLAN-*.md`, logs, or scratch files)
- [ ] Updated `README.md`, `AGENTS.md`, `CHANGELOG.md`, `04. Documentation/`, and synced `.agents/skills/` + `.github/skills/` (if applicable)
