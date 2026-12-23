# Contributing to Pocket Fables

Thanks for contributing to **Pocket Fables**!

## Development Setup

```powershell
git clone https://github.com/LegendaryLionMan/pocket-fables.git
cd pocket-fables
rustup target add wasm32-unknown-unknown
cargo run -- status
```

The repository follows the `00`–`05` lifecycle layout from `LegendaryLionMan/legendarylionman-webapp-boilerplate`; see [`04. Documentation/STRUCTURE-POLICY.md`](../04.%20Documentation/STRUCTURE-POLICY.md).

## Mandatory Checks Before Opening a PR

1. Run `cargo run -- status` and `cargo run -- doctor` to confirm the stage and your environment.
2. Audit any Portuguese story text: `cargo run -- audit stories/<slug>/narrative.json`.
3. Rebuild autonomous HTML outputs: `cargo run -- build-all`.
4. Check format, lints and tests: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`.
5. Run the browser checks, and update the screenshots if UI/UX changed: `cargo run -- qa --capture qa_screenshots`.
6. Run the secret & hardcoded-path audit: `cargo run --bin security -- --offline`.

## Code & Content Standards

- **Zero hardcoded personal paths** (`C:\Users\<user>\...`) — always use `src/paths.rs`.
- **Zero external network dependencies** inside generated `book.html` files.
- **PT-PT European Portuguese** vocabulary must pass `audit` with 0 flags.
- Keep the repo root tidy: no stray `REPORT-*.md`, `PLAN-*.md`, logs or scratch files (use gitignored `.tmp/`).
- Update `README.md`, `AGENTS.md`, `CHANGELOG.md`, `04. Documentation/`, and the matching skill in both `.agents/skills/` and `.github/skills/` (byte-identical) whenever behavior or models change.
