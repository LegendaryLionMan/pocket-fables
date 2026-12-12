# Contributing to Pocket Fables

Thanks for contributing to **Pocket Fables**!

## Development Setup

```powershell
git clone https://github.com/LegendaryLionMan/pocket-fables.git
cd pocket-fables
pip install -e ".[dev]"
python -m playwright install chromium
```

The repository follows the `00`–`05` lifecycle layout from `LegendaryLionMan/legendarylionman-webapp-boilerplate`; see [`04. Documentation/STRUCTURE-POLICY.md`](../04.%20Documentation/STRUCTURE-POLICY.md).

## Mandatory Checks Before Opening a PR

1. Run `python -m pocket_fables.cli status` and `python -m pocket_fables.cli doctor` to confirm the stage and your environment.
2. Audit any Portuguese story text: `python -m pocket_fables.cli audit stories/<slug>/narrative.json`.
3. Rebuild autonomous HTML outputs: `python -m pocket_fables.cli build-all`.
4. Run the full test suite (unit, project hygiene, Playwright E2E): `python -m pytest tests/ -q`.
5. Regenerate multi-viewport QA screenshots if UI/UX changed: `python tools/qa_capture.py`.
6. Run the secret & hardcoded-path audit: `python tools/security_audit.py`.

## Code & Content Standards

- **Zero hardcoded personal paths** (`C:\Users\<user>\...`) — always use `pocket_fables.paths`.
- **Zero external network dependencies** inside generated `book.html` files.
- **PT-PT European Portuguese** vocabulary must pass `audit.py` with 0 flags.
- Keep the repo root tidy: no stray `REPORT-*.md`, `PLAN-*.md`, logs or scratch files (use gitignored `.tmp/`).
- Update `README.md`, `AGENTS.md`, `CHANGELOG.md`, `04. Documentation/`, and the matching skill in both `.agents/skills/` and `.github/skills/` (byte-identical) whenever behavior or models change.
