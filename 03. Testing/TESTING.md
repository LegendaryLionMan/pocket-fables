# Testing and evidence

Run all verification commands from the repository root. Record observed evidence with the date, tested revision, environment, command and result. Track defects in [`BUG_REPORT.md`](BUG_REPORT.md).

## Requirement-to-Check Matrix

| Requirement | Check | Command or observation |
| :--- | :--- | :--- |
| **PF-001** | Standalone, deduplicated `book.html` | `python -m pytest tests/test_builder.py -q` |
| **PF-002** | Phone, phone-landscape, tablet & desktop layout | `python -m pytest tests/test_story_e2e.py -q` and `python tools/qa_capture.py` (inspect `qa_screenshots/*.png`) |
| **PF-003** | Reduced motion & print keep content visible | `tests/test_story_e2e.py::test_reduced_motion_and_print_keep_all_content_visible` |
| **PF-004** | PT-PT vocabulary lockdown | `python -m pocket_fables.cli audit stories/2026-06-30_estrela-voou/narrative.json` and `tests/test_audit.py` |
| **PF-005** | PT-PT narration request body | `tests/test_builder.py::test_narrate_body_preserves_pt_accent_and_voice_modify` |
| **PF-006** | Pinned MiniMax models & music policy | `python -m pytest tests/test_mmx.py -q` |
| **PF-007** | Slider seek & auto-advance guards | `tests/test_story_e2e.py::test_keyboard_slider_and_autoadvance_guards` |
| **PF-008** | Installable site & offline | `python -m pytest tests/test_site.py -q`; `build-site` then a Chromium check of `Page.getInstallabilityErrors` and an offline reload |
| **PF-009** | Release on merge | `python -m pytest tests/test_auto_release.py -q`; after a merge, *Release on merge*, *Release* and *Pages* runs succeed |
| **TPL-002** | Root tidiness, lifecycle files, version & skill parity | `python -m pytest tests/test_project_hygiene.py -q` |
| **TPL-003** | No secrets or personal paths | `python tools/security_audit.py` |

## Standard Verification Loop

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

CI (`.github/workflows/ci.yml`) runs the same loop without Playwright (`-m "not browser"`); the browser module skips itself when Playwright is missing.

<!-- project-evidence-log -->

## Project evidence

| Date | Scope | Result |
| :--- | :--- | :--- |
| 2026-12-09 | `v1.0.0` release (`43fd686`) | Unit tests, PT-PT audit and security audit passed in CI. |
| 2026-12-12 | Reader animations & UX fixes (`9b4d5a6`, `a33187d`) | `pytest` 23 passed; 9-viewport probe: 0 overflow, 0 small targets, 0 rail/bar overlap, 0 console errors; 7 QA screenshots; security audit 0 findings. |
| 2026-12-12 | `v1.1.0` release (boilerplate structure, light-sweep fix, GitHub Pages) | `status`, `doctor`, PT-PT `audit` PASS, `build-all` (44.12 MB), `pytest` all passed, `qa_capture.py` 7 screenshots, `security_audit.py` 0 findings; Pages deploy succeeded on `main`. |
| 2026-12-12 | `v1.1.1` release (installable PWA site, release workflow) | PT-PT `audit` PASS, `build-all`, `pytest` 38 passed, `security_audit.py` 0 findings; live site: Chrome `Page.getInstallabilityErrors` = `[]`, service worker active, manifest without errors. |
