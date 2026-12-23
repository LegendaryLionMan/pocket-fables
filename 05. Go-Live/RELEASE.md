# Go-Live & Release Checklist

Releases are automatic: every merged PR publishes a release — fewer than 5 PRs in the release → patch (`v1.1.1` → `v1.1.2`), 5 or more PRs → minor (`v1.1.4` → `v1.2.0`); the major number changes only with the owner's approval.

| Event | What happens |
| :--- | :--- |
| PR merged into `main` | `.github/workflows/auto-release.yml` runs `cargo run --bin release -- prepare` (adapted from the WebApp Boilerplate; this repository's version fields, CHANGELOG format, checks and publish workflows are in `tools/release.json`): counts the PRs merged since the last `v*` tag, bumps the version (1–4 PRs → patch, 5+ → minor), moves `CHANGELOG.md` `[Unreleased]` into `## [vX.Y.Z] - date` with a **Pull requests** list, rebuilds the shelf footer, checks version parity, opens the pull request `release: vX.Y.Z`, merges it into `main` once the required checks pass (`main` is protected) and tags the merge |
| Release pull request open | Opened with the repository secret `RELEASE_TOKEN` (the owner's fine-grained personal access token: Contents, Pull requests and Workflows read and write), so `ci.yml` and `pages.yml` run on it like on any pull request and report the required `test-and-audit` and `build` checks. The job updates the branch when `main` moved, merges once the checks pass and stops on a failed check or a conflict. Without the secret GitHub holds those checks on every release until the owner clicks *Approve and run workflows* |
| Any PR that changes the version | CI step *Versions are bumped only by the release workflow* fails it — the rule holds whichever harness, LLM or person wrote the PR. Only the workflow's own release pull request passes (branch `release/vX.Y.Z`, title `release: vX.Y.Z`, a higher version) |
| Tag created | The same job starts `release.yml` on the tag (GitHub Release with the CHANGELOG notes + `estrela-e-a-cidade-dos-comboios.html`) and `pages.yml` (site with the new footer) |
| Major release | Only with the owner's approval: **Actions → Release on merge → Run workflow → bump: major** |

> [!WARNING]
> Only the repository owner should create or enter `RELEASE_TOKEN` on GitHub. Never paste tokens into chats, issues, or tracked files.

Several PRs merged while a release is running are picked up together by the next run (5 or more → minor). A run that finds no new PR does nothing.

The first Rust release is an exception. While `Cargo.toml` has version `1.1.6`, a merge creates no release. It still updates the site on GitHub Pages, as every merge does. The owner runs *Release on merge* by hand and chooses the bump: `major` publishes `v2.0.0`. Releases are automatic again after that.

Use the checklist below for each PR before merging, and to check a release afterwards.

## 1. Repository & Hygiene Readiness

- [ ] Confirm branch (`main`), remote (`origin`) and a clean `git status` (see [`04. Documentation/STRUCTURE-POLICY.md`](../04.%20Documentation/STRUCTURE-POLICY.md)).
- [ ] Confirm `project-status.json` reflects the release stage and focus.
- [ ] Confirm open defects in [`03. Testing/BUG_REPORT.md`](../03.%20Testing/BUG_REPORT.md) are resolved or deferred.
- [ ] Run the verification loop and log evidence in [`03. Testing/TESTING.md`](../03.%20Testing/TESTING.md):
  ```powershell
    cargo run -- status
  cargo run -- doctor
  cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json
  cargo run -- build-all
  cargo test --workspace
  cargo run -- qa --capture qa_screenshots
  cargo run --bin security -- --offline
  ```
- [ ] Visually inspect `04. Documentation/header-banner.png` and `qa_screenshots/*.png` if branding or UI changed.

## 2. Release on Merge & In the PR

```mermaid
flowchart LR
    PR["Merge feature PR to main"] --> Auto["auto-release.yml\nbump files & CHANGELOG"]
    Auto --> RelPR["release/vX.Y.Z PR\nrequired CI checks"]
    RelPR --> Tag["Tag vX.Y.Z on merge SHA"]
    Tag --> Gate["release.yml\nverify + security-gate (SHA bound)"]
    Gate --> Pub["Publish GitHub Release + Pages"]
```

Written flow: each merged PR triggers `auto-release.yml`, opens and verifies `release/vX.Y.Z`, tags the merge SHA, runs `release.yml` (`verify` + SHA-bound `security-gate` + `publish` storybooks, SBOM, and attestation), and deploys GitHub Pages.

- [ ] Describe the change under `## [Unreleased]` in [`CHANGELOG.md`](../CHANGELOG.md) (the release moves it into the version section; with no notes the PR titles are used).
- [ ] Do **not** change version numbers or push tags: the release workflow owns `Cargo.toml`, `Cargo.lock`, `tools/branding.json` `version` and the README badge.
- [ ] Mirrored skills identical in `.agents/skills/` and `.github/skills/`.

## 3. After the Merge

- [ ] **Release on merge** succeeded: the `release: vX.Y.Z` pull request is merged into `main` and tagged; pull `main` before starting new work.
- [ ] **Release** published `vX.Y.Z` with its notes and the attached story; the README Download link (`releases/latest/download/…`) returns it.
- [ ] **Publish storybooks (GitHub Pages)** passed; the shelf footer shows the new version. Open https://legendarylionman.github.io/pocket-fables/ on a phone when the UI changed.
- [ ] If the workflow failed (for example the release pull request could not be merged within 30 minutes), fix the cause and re-run it from the Actions tab or run *Release on merge* by hand with `bump: auto`; a release that was merged but not tagged is finished by the next run.

## 4. Going back to an earlier version

Published books never change, so a book that someone downloaded keeps working.

1. If a release has a defect, open a pull request with `git revert -m 1 <merge commit>`.
2. Describe the correction under `## [Unreleased]`.
3. Merge it after the checks pass. The release workflow publishes a new version.
4. If the site must be repaired before that, run *Publish storybooks (GitHub Pages)* on `main` after the merge.

The last Python version is tag `v1.1.6`. To read or build it, use `git worktree add ../pocket-fables-1.1.6 v1.1.6`. Never move or delete a published tag.
