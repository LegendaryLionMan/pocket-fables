---
name: security-and-deps
description: >-
  Run the blocking release Security Gate (credentials check, .gitignore completeness &
  tracked-ignored verification, static checks, workflow hardening, and CycloneDX SBOM),
  manage time-boxed .security-ignore.json waivers, inspect dependency health & licenses,
  and toggle opt-in dependency PRs.
---

# Security Gate, Credentials/.gitignore Audit & Opt-In Dependencies

## 1. Local & Release Security Gate (`src/bin/security.rs`)

Run before every commit and automatically as a **blocking job** in `.github/workflows/release.yml` (via `security-scan.yml`) before every GitHub Release:

```powershell
# Offline PR/pre-commit check (credentials + .gitignore + static + workflows)
cargo run --bin security -- --offline

# Full report (needs cargo-audit and zizmor) + CycloneDX 1.5 SBOM export (clean .tmp/ before commit)
cargo run --bin security -- --out .tmp/SECURITY-REPORT.md --sbom-out .tmp/sbom.cdx.json
```

What blocks at `high` / `critical` on every release:
1. **Credentials Check**: forbids `.env`, `.env.*` (except `.env.example`/`.sample`/`.template`), `*.pem`, `*.key`, `*.p12`, `*.pfx`, `credentials*.json`, `*service-account*.json`, `secrets.*`, `.pypirc`, `.npmrc`, `id_rsa*`, `id_ed25519*`, private-key blocks, credentialed URIs, hardcoded secret/token literals, and `gitleaks` hits.
2. **`.gitignore` Completeness & Tracked-Ignored Verification**: checks that `.gitignore` ignores all mandatory secret/credential patterns (`high`) and build/runtime patterns (`medium`), and checks `git ls-files -i -c --exclude-standard` for tracked files matching `.gitignore`.
3. **Vulnerability & Static Checks**: `cargo audit`, servers bound to `0.0.0.0`, unsafe HTML injection, external assets in offline `dist/*.html`, and GitHub Actions script-injection / missing `permissions:` / `zizmor`.

### Time-Boxed Waivers (`.security-ignore.json`)

Never silence a real credential or vulnerability. For rare reviewed exceptions (non-credential):
```json
[
  {
    "id": "workflows.missing_permissions:.github/workflows/example.yml",
    "reason": "Reviewed upstream workflow syntax",
    "expires_at": "2027-03-01"
  }
]
```
Expired waivers automatically raise a blocking `high` (`expired_security_waiver`) failure.

## 2. Opt-In Dependency Checks (`src/bin/deps-check.rs`)

Automated dependency PRs are **OFF by default** (`"auto_pr": false` in `tools/deps-policy.json` and `open-pull-requests-limit: 0` in `.github/dependabot.yml`) so dormant projects stay noise-free.

- Inspect offline: `cargo run --bin deps-check -- --offline --markdown`
- Inspect live crates.io / license / cooldown status: `cargo run --bin deps-check -- --markdown`
- Enable automated safe non-major PRs per project (any one of):
  1. Set `"auto_pr": true` in `tools/deps-policy.json`
  2. Set repo variable `DEPS_AUTO_PR=true` (`gh variable set DEPS_AUTO_PR --body true`)
  3. Trigger **Actions -> Dependency Check -> Run workflow -> `open_pr: true`**

## 3. Reviews for Rust and the Browser

- Bind servers only to `127.0.0.1`, and keep served files inside their folder (`src/server.rs`).
- Escape story texts before they enter a page (`builder::escape`), and keep `</` escaped in the story data.
- Limit `unsafe` to `crates/reader-wasm/src/dom.rs`. The bridge must only read and write the memory range it receives.
- Pass arguments to programs as a list. Never build a shell command from story text.

## 4. GitHub Security Features

Dependabot alerts, secret scanning, push protection and CodeQL default setup are repository settings of the owner. Ask before changing them.
