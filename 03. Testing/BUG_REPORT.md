# Bug report

Use this file to resume a debug session, track defects, and keep the evidence behind each fix. Record release and acceptance checks in [`TESTING.md`](TESTING.md) and link them from findings when relevant.

## During a debug session

1. Read the active findings before testing. Update the matching case when a defect is already recorded. Assign the next unused `BUG-###` ID to a new finding and keep the ID if it is closed or reopened.
2. Record what you tested, what you saw, and how to repeat it. Distinguish source inspection, unit tests, Playwright E2E runs, and manual browser checks. Include the Git revision or working changes and viewport/OS setup.
3. Update the finding and active index together. Add a short debug-session entry with the affected IDs, what changed, and the next useful check.
4. Close a defect as fixed only after the relevant retest passes. Record the fix revision and outcome. If a retest is still pending, mark it **Fixed, retest pending**.

**Status:** `Open`, `Fixed, retest pending`, `Deferred`, or `Closed`.

**Severity:** `Critical` (data loss or unusable app), `High` (blocked core workflow), `Medium` (important issue with workaround), `Low` (minor or cosmetic).

Keep credentials, `.env` values, and raw logs out of Git. Keep project findings and debug sessions below `<!-- project-bug-log -->

## Active findings

| ID | Title | Severity | Status | Next action |
| :--- | :--- | :--- | :--- | :--- |
| *(none open)* | — | — | — | — |

## Finding details

### BUG-001

**Title.** Phone landscape: side rail overlapped the bottom player bar and page cards were taller than the viewport.
**Current state.** Medium, Closed (2026-12-12, `9b4d5a6`).
**Impact.** PF-002 on `844×390` phones.
**Reproduction.** Open `book.html` at `844×390`; rail bottom 330px > bar top 317px.
**Fix and retest.** Landscape media query with two-column rail and compact cards; `tests/test_story_e2e.py[phone-landscape]` passes.

### BUG-002

**Title.** Sticker could not be dragged (CSS animation overrode the inline transform).
**Current state.** Low, Closed (2026-12-12, `9b4d5a6`).
**Impact.** End-card reward interaction.
**Fix and retest.** Drag moved to a wrapper, animation on an inner `.sticker-float`; E2E asserts > 25px movement.

### BUG-003

**Title.** Space on a focused language button started narration; progress bar was not keyboard reachable.
**Current state.** Medium, Closed (2026-12-12, `9b4d5a6`).
**Impact.** PF-007 keyboard accessibility.
**Fix and retest.** Global key handler leaves Space to focused controls; progress is a `role="slider"` with arrow/Home/End seek. `test_keyboard_slider_and_autoadvance_guards` passes.

### BUG-004

**Title.** Auto-advance fired after pause, mode switch or OS/headset pause.
**Current state.** Medium, Closed (2026-12-12, `a33187d`).
**Impact.** PF-007.
**Fix and retest.** `cancelAutoAdvance()` on pause, mode switch and navigation; E2E checks the page stays put.

### BUG-005

**Title.** CI failed at collection: `ModuleNotFoundError: playwright` in `tests/test_story_e2e.py`.
**Current state.** High, Closed (2026-12-12, `a33187d`).
**Impact.** CI on every PR.
**Fix and retest.** `pytest.importorskip("playwright.sync_api")`; CI-equivalent run 13 passed / 1 skipped.

### BUG-006

**Title.** README banner showed black wedges outside its rounded corners.
**Current state.** Low, Closed (2026-12-12).
**Impact.** README presentation on GitHub light theme.
**Diagnosis.** `render_branding.py` painted the page `#070b16` behind the rounded card and saved an opaque PNG.
**Fix and retest.** Transparent page background and `omit_background=True`; corner pixels have alpha 0.

## Debug sessions

### 2026-12-12 · Reader review, CI and boilerplate alignment

- **Scope.** Headless Chromium at 9 viewports (360–1920px, phone landscape), CI run on PR #1.
- **Result.** BUG-001 to BUG-006 fixed; `pytest` and `security_audit.py` pass.
- **Handoff.** Verify on a real iPhone/Android device and an iPad.
