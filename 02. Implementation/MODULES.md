# Core Modules

| Module | Source | Verification Command |
| :--- | :--- | :--- |
| **Portable paths & CLI** | [`paths.py`](../src/pocket_fables/paths.py), [`cli.py`](../src/pocket_fables/cli.py) | `python -m pocket_fables.cli status` and `doctor` |
| **Autonomous reader builder** | [`builder.py`](../src/pocket_fables/builder.py) | `python -m pocket_fables.cli build-all` and `python -m pytest tests/test_builder.py -q` |
| **Mobile / tablet / desktop reader UI** | `BOOK_CSS` / `BOOK_JS` in [`builder.py`](../src/pocket_fables/builder.py) | `python -m pytest tests/test_story_e2e.py -q` and `python tools/qa_capture.py` |
| **PT-PT vocabulary audit** | [`audit.py`](../src/pocket_fables/audit.py) | `python -m pocket_fables.cli audit stories/2026-06-30_estrela-voou/narrative.json` |
| **MiniMax `mmx 1.0.31+` client** | [`mmx.py`](../src/pocket_fables/mmx.py), [`narrate.py`](../src/pocket_fables/narrate.py) | `python -m pytest tests/test_mmx.py -q` and `python -m pocket_fables.cli doctor` |
| **Installable site (PWA)** | [`site.py`](../src/pocket_fables/site.py), [`pwa/`](../src/pocket_fables/pwa/) | `python -m pocket_fables.cli build-site` and `python -m pytest tests/test_site.py -q` |
| **App icons** | [`render_icons.py`](../tools/render_icons.py) | `python tools/render_icons.py` |
| **Branding banner** | [`render_branding.py`](../tools/render_branding.py), [`branding.json`](../tools/branding.json) | `python tools/render_branding.py` |

## MiniMax policy

MiniMax is a **core** dependency of this studio for generating new stories, but building, testing and reading existing stories never calls it. Route every call through `src/pocket_fables/mmx.py` and read [`pocket-fables-mmx`](../.agents/skills/pocket-fables-mmx/SKILL.md) before changing model or flag behaviour.
