# Agent Skill Inventory

Project workflow skills live identically in `.agents/skills/` (Antigravity / Gemini, Codex, OpenCode) and `.github/skills/` (GitHub Copilot / Kilo Code). `tests/test_project_hygiene.py` enforces byte-for-byte parity between both directories.

| Skill | Canonical Path | Scope |
| :--- | :--- | :--- |
| **`pocket-fables-mmx`** | [`.agents/skills/pocket-fables-mmx/SKILL.md`](../.agents/skills/pocket-fables-mmx/SKILL.md) | MiniMax `mmx 1.0.31+` model matrix (`M4`, `H3-Image`, `H3`, `speech-2.8-hd`, `asr-1.0`, `VLM`, `music-3.0`), Windows CLI safeguards and quota checks. |
| **`pocket-fables-story-pipeline`** | [`.agents/skills/pocket-fables-story-pipeline/SKILL.md`](../.agents/skills/pocket-fables-story-pipeline/SKILL.md) | Story authoring: narrative, translations, illustrations, narration, alignment, music, video and build. |
| **`pocket-fables-mobile-ux`** | [`.agents/skills/pocket-fables-mobile-ux/SKILL.md`](../.agents/skills/pocket-fables-mobile-ux/SKILL.md) | Reader layout across phones, phone landscape, tablets and desktop; animation, accessibility and print rules. |
| **`pocket-fables-qa`** | [`.agents/skills/pocket-fables-qa/SKILL.md`](../.agents/skills/pocket-fables-qa/SKILL.md) | Full `pytest`, multi-viewport `tools/qa_capture.py`, behaviour probes, `security_audit.py` and visual review. |
| **`maintain-pocket-fables-docs`** | [`.agents/skills/maintain-pocket-fables-docs/SKILL.md`](../.agents/skills/maintain-pocket-fables-docs/SKILL.md) | Documentation sync, `00`–`05` stage hygiene, mirrored skill parity and the SemVer tag + GitHub Release gate. |
| **`security-and-deps`** | [`.agents/skills/security-and-deps/SKILL.md`](../.agents/skills/security-and-deps/SKILL.md) | Blocking release security gate, credentials & `.gitignore` verification, `.security-ignore.json` waivers, and opt-in dependency health (`tools/deps_check.py`). |
