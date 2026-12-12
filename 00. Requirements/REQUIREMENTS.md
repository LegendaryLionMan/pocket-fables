# Requirements

## Product brief

Pocket Fables turns a short story idea into a **single autonomous, offline HTML storybook** (`book.html`) that a parent can email, AirDrop or open offline on a phone or tablet. Each book carries consistent illustrations, PT-PT / EN / DE narration with read-along highlighting, optional background music and an animated video montage, with no external files.

- **Primary user**: a parent or educator creating bedtime stories for young children (ages 3–8).
- **Smallest useful workflow**: write or generate `narrative.json` → generate illustrations and narration with MiniMax `mmx` → `pocket-fables build-all` → share `book.html`.
- **Non-goals**: hosted accounts, cloud storage, user tracking, or any runtime dependency on a CDN or server.

| ID | Requirement | Acceptance |
| :--- | :--- | :--- |
| **PF-001** | Every `book.html` runs fully standalone. | Zero `@import`, zero external JS/CSS/font URLs, zero relative media paths; images, audio and music are embedded once (no duplicated base64 payloads). Verified by `tests/test_builder.py`. |
| **PF-002** | The reader works cleanly on phones (portrait and landscape), tablets and desktop. | 0px horizontal overflow, ≥ 44×44 px tap targets, side rail never overlapping the bottom bar, at `360–430px` phones, `844×390` phone landscape, `768–1024px` tablets and `1280–1920px` desktop. Verified by `tests/test_story_e2e.py` and `tools/qa_capture.py`. |
| **PF-003** | Animations delight without hiding content. | All motion stops under `prefers-reduced-motion` and in print, and every page card stays visible. Verified by `tests/test_story_e2e.py::test_reduced_motion_and_print_keep_all_content_visible`. |
| **PF-004** | Portuguese stories use European Portuguese only. | `python -m pocket_fables.cli audit <narrative.json>` reports 0 PT-BR drift flags and 0 stray CJK characters. Verified by `tests/test_audit.py` and CI. |
| **PF-005** | PT-PT narration sounds European. | Direct `t2a_v2` HTTPS with `speech-2.8-hd`, `Portuguese_AngryMan`, `voice_modify.intensity = -1`, `speed = 1.0` and the `"Fala com sotaque de Portugal. "` prefix. Verified by `tests/test_builder.py::test_narrate_body_preserves_pt_accent_and_voice_modify`. |
| **PF-006** | All MiniMax calls use the pinned latest models. | `src/pocket_fables/mmx.py` pins `MiniMax-M4`, `MiniMax-H3-Image`, `MiniMax-H3`, `speech-2.8-hd`, `asr-1.0`, `MiniMax-VLM` and `music-3.0`, and blocks `music-2.6` and older. Verified by `tests/test_mmx.py`. |
| **PF-007** | Read-to-me playback is predictable. | Auto-advance is cancelled by pause, mode switch or manual navigation; the progress slider is keyboard and pointer seekable. Verified by `tests/test_story_e2e.py::test_keyboard_slider_and_autoadvance_guards`. |
| **PF-008** | The published site installs as an app and works offline. | Chrome reports 0 installability errors (`Page.getInstallabilityErrors`); manifest has standalone display and 192/512/maskable icons; after one online visit the shelf and an opened book load offline; the downloadable `book.html` contains no manifest or service worker. Verified by `tests/test_site.py`. |
| **PF-009** | Every merged PR is released: 1–4 PRs → patch, 5+ → minor, major only with the owner's approval. | `tests/test_auto_release.py` covers the rule; the release commit keeps all version fields in sync (`test_version_consistency_across_project_metadata`). |
| **TPL-002** | Repository governance stays tidy across AI harnesses. | `tests/test_project_hygiene.py` enforces the root allowlist, `project-status.json` schema, version parity and byte-identical `.agents/skills/` ↔ `.github/skills/`. |
| **TPL-003** | No secrets or personal paths are committed. | `python tools/security_audit.py` reports 0 findings; paths resolve through `src/pocket_fables/paths.py`. |
