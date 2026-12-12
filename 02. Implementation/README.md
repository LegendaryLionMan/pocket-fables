# Implementation Map

This stage folder documents how the production code is organized. Python code, stories and tooling stay at standard, space-free roots so `pyproject.toml`, `pip install -e .`, `pytest` and the CLI work the same on Windows, macOS, Linux and CI.

## Source Roots

| Path | Role | Key Entry Points |
| :--- | :--- | :--- |
| [`src/pocket_fables/`](../src/pocket_fables/) | Production Python package | [`cli.py`](../src/pocket_fables/cli.py), [`builder.py`](../src/pocket_fables/builder.py) (reader HTML/CSS/JS + shelf), [`mmx.py`](../src/pocket_fables/mmx.py), [`narrate.py`](../src/pocket_fables/narrate.py), [`audit.py`](../src/pocket_fables/audit.py), [`paths.py`](../src/pocket_fables/paths.py), [`styles/`](../src/pocket_fables/styles/) |
| [`stories/`](../stories/) | Canonical story sources and the generated shelf | `stories/<date>_<slug>/narrative*.json`, `meta.json`, `images/`, `audio/`, `music/`, `videos/`; `stories/index.html` |
| [`tools/`](../tools/) | Repo automation, branding and verification | [`qa_capture.py`](../tools/qa_capture.py), [`render_branding.py`](../tools/render_branding.py) + [`branding.json`](../tools/branding.json), [`security_audit.py`](../tools/security_audit.py) |
| `dist/` *(gitignored)* | Optional exported builds | — |

`stories/*/book.html` is generated and gitignored; it is attached to GitHub Releases.

## Common Development Commands

```powershell
$env:PYTHONPATH = "src"
python -m pocket_fables.cli status        # Lifecycle stage & focus from project-status.json
python -m pocket_fables.cli doctor        # mmx 1.0.31+, auth, quota & pinned models
python -m pocket_fables.cli build-all     # Build every book.html + stories/index.html
python -m pocket_fables.cli build-site    # Installable GitHub Pages site in dist/site
python -m pocket_fables.cli export        # Shareable books named for release download in dist/
```

See [`MODULES.md`](MODULES.md) for module boundaries and [`04. Documentation/TECHNICAL.md`](../04.%20Documentation/TECHNICAL.md) for the architecture.
