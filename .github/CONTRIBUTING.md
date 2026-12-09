# Contributing to Pocket Fables

Thanks for contributing to **Pocket Fables**!

## Development Setup

```powershell
git clone https://github.com/LegendaryLionMan/pocket-fables.git
cd pocket-fables
pip install -e ".[dev]"
```

## Mandatory Checks Before Opening a PR

1. Run `python -m pocket_fables.cli doctor` to confirm your environment.
2. Audit any Portuguese story text: `python -m pocket_fables.cli audit stories/<slug>/narrative.json`.
3. Rebuild autonomous HTML outputs: `python -m pocket_fables.cli build-all`.
4. Run the full test suite: `python -m pytest tests/ -q`.
5. Regenerate multi-viewport QA screenshots if UI/UX changed: `python tools/qa_capture.py`.
6. Run the secret & hardcoded-path audit: `python tools/security_audit.py`.

## Code & Content Standards

- **Zero hardcoded personal paths** (`C:\Users\...`) — always use `pocket_fables.paths`.
- **Zero external network dependencies** inside generated `book.html` files.
- **PT-PT European Portuguese** vocabulary must pass `audit.py` with 0 flags.
- Update `README.md`, `AGENTS.md`, `CHANGELOG.md`, and `.github/skills/` whenever behavior or models change.
