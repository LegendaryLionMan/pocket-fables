# Testing and evidence

Run all verification commands from the repository root. Record observed evidence with the date, tested revision, environment, command and result. Track defects in [`BUG_REPORT.md`](BUG_REPORT.md).

## Requirement-to-Check Matrix

| Requirement | Check | Command or observation |
| :--- | :--- | :--- |
| **PF-001** | Standalone, deduplicated `book.html` | `cargo test --test stories`; `cargo run -- qa --only standalone` opens the file from disk without a network |
| **PF-002** | Phone, phone-landscape, tablet & desktop layout | `cargo run -- qa --only layout`; inspect `qa_screenshots/*.png` |
| **PF-003** | Reduced motion, more contrast & print keep content visible | `cargo run -- qa --only accessibility` |
| **PF-004** | PT-PT vocabulary lockdown | `cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json` and `cargo test audit` |
| **PF-005** | PT-PT narration request body | `cargo test narrate` and `cargo test --test minimax` |
| **PF-006** | Pinned MiniMax models & music policy | `cargo test mmx` |
| **PF-007** | Page turns, languages, pause, slider, music & video | `cargo test -p reader-core`; `cargo run -- qa --only playback` and `--only keyboard` |
| **PF-008** | Installable site, offline reading & update | `cargo test --test stories`; `cargo run -- qa --only installed` |
| **PF-009** | Release on merge | `cargo test --bin release`; after a merge, *Release on merge*, *Release* and *Pages* runs succeed |
| **TPL-002** | Root tidiness, lifecycle files, version & skill parity | `cargo test --test project` |
| **TPL-003** | No secrets or personal paths | `cargo run --bin security -- --offline` |

## Standard Verification Loop

Start from a clean checkout with Rust stable and Chrome, Chromium or Edge.

```powershell
rustup target add wasm32-unknown-unknown
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p reader-wasm --target wasm32-unknown-unknown -- -D warnings
cargo test --locked --workspace
cargo build --locked --release
cargo run --locked -- build-all
cargo run --locked -- qa --capture qa_screenshots
cargo run --locked -- docs-check
cargo run --locked --bin security -- --offline
```

CI (`.github/workflows/ci.yml`) runs this loop on Linux, and the tests, books and browser checks on Windows. No test uses an account, a key or a paid service.

`cargo run -- qa --measure <book.html>` reports the size, opening time, delay to the first sound and script memory of a book.

The browser checks emulate screen sizes. They do not replace a physical phone or tablet, Safari or a screen reader.

<!-- project-evidence-log -->

## Project evidence

| Date | Scope | Result |
| :--- | :--- | :--- |
| 2026-12-09 | `v1.0.0` release (`43fd686`) | Unit tests, PT-PT audit and security audit passed in CI. |
| 2026-12-12 | Reader animations & UX fixes (`9b4d5a6`, `a33187d`) | `pytest` 23 passed; 9-viewport probe: 0 overflow, 0 small targets, 0 rail/bar overlap, 0 console errors; 7 QA screenshots; security audit 0 findings. |
| 2026-12-12 | `v1.1.0` release (boilerplate structure, light-sweep fix, GitHub Pages) | `status`, `doctor`, PT-PT `audit` PASS, `build-all` (44.12 MB), `pytest` all passed, `qa_capture.py` 7 screenshots, `security_audit.py` 0 findings; Pages deploy succeeded on `main`. |
| 2026-12-12 | `v1.1.1` release (installable PWA site, release workflow) | PT-PT `audit` PASS, `build-all`, `pytest` 38 passed, `security_audit.py` 0 findings; live site: Chrome `Page.getInstallabilityErrors` = `[]`, service worker active, manifest without errors. |
| 2026-12-23 | Rust and WebAssembly edition, Windows 11 (`564089a`) | Clean clone: 99 Rust tests passed. Build, site, export and `check-site` passed without Python, Node or npm in `PATH`. 16 browser checks and 7 captures passed in Microsoft Edge. Security gate: 0 findings. Release rehearsal to `v2.0.0` passed in a temporary clone. Measurements: [`RUST-MIGRATION.md`](../02.%20Implementation/RUST-MIGRATION.md#result). Physical devices and Safari: not tested. |
