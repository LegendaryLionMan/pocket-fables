# GitHub Copilot Instructions

This repository uses [`AGENTS.md`](../AGENTS.md) and [`04. Documentation/STRUCTURE-POLICY.md`](../04.%20Documentation/STRUCTURE-POLICY.md) as the **single canonical source of truth** across all AI coding harnesses.

Before editing any file:
1. Read [`AGENTS.md`](../AGENTS.md) for architecture invariants, MiniMax `mmx 1.0.31+` rules, PT-PT lockdown, multi-agent workspace tidiness, and the mandatory verification &amp; release gates.
2. Read [`04. Documentation/STRUCTURE-POLICY.md`](../04.%20Documentation/STRUCTURE-POLICY.md) to keep the repository root spotless (never leave scratch scripts, `REPORT-*.md`, `PLAN-*.md`, or logs at root).
3. Consult the relevant workflow skill in `.github/skills/` (mirrored identically in `.agents/skills/`).
4. Run `cargo test --workspace` and `cargo run --bin security -- --offline` before handing off.
