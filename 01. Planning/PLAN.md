# Plan and decisions

## Milestones

| Milestone | Result |
| :--- | :--- |
| **Foundation (`v1.0.0`)** | MiniMax M4 / H3 pipeline, PT-PT audit, autonomous single-file reader, flagship story *A Estrela e a Cidade dos Comboios*, shelf index, CI and QA captures. |
| **Reader polish (`v1.1.0`)** | Scroll-reveal and sky cross-fade animations, phone-landscape layout, keyboard-seekable progress slider, cancellable auto-advance, draggable sticker and 10 UX fixes. |
| **Boilerplate alignment & GitHub Pages (`v1.1.0`)** | Adopt the `legendarylionman-webapp-boilerplate` `00`–`05` lifecycle layout, harness pointer files, mirrored `.agents/skills/`, PR/issue templates, `project-status.json` and hygiene tests. |
| **Installable app & automatic releases (`v1.1.1`)** | GitHub Pages site as a PWA (manifest, Estrela icons, offline service worker) added only by `build-site`; tag-triggered release workflow with CHANGELOG notes and the exported book. |
| **Rust and WebAssembly** | Command line, reader, browser checks and release tools moved from Python and JavaScript to Rust, with the same stories, formats and commands ([record](../02.%20Implementation/RUST-MIGRATION.md)). |
| **Next** | More stories, per-story music, and optional MiniMax-VLM visual QA of generated illustrations (see [`IDEAS.md`](IDEAS.md)). |

Every slice maps to requirement IDs in [`00. Requirements/REQUIREMENTS.md`](../00.%20Requirements/REQUIREMENTS.md). Keep the active stage and focus current in [`project-status.json`](../project-status.json).

## Architecture decisions

| Decision | Rationale and revisit condition |
| :--- | :--- |
| **Generated reader instead of a `site/` folder** | The reader page lives in `web/` and its logic in `crates/`. `src/builder.rs` combines them with a story into `book.html`, so each book is one self-contained file. |
| **Own JavaScript bridge instead of `wasm-bindgen`** | About 200 readable lines replace a generated file and an extra build tool, and media stays out of WebAssembly memory. Revisit if the reader needs many more browser functions. |
| **`stories/` as canonical content root** | Each story folder holds `narrative*.json`, `meta.json` and its media, so stories can be copied or archived independently. `book.html` is gitignored and attached to GitHub Releases. |
| **Single docs home (`04. Documentation/`)** | Matches the boilerplate and avoids a split between a separate docs folder and the lifecycle folders (moved from the old docs folder on 2026-12-12). |
| **MiniMax is required here** | This is an AI storybook studio, so `mmx` is a core dependency for generation; building and testing existing stories still works offline without it. |
| **Byte-identical `.agents/skills/` and `.github/skills/`** | Keeps every AI harness on the same workflows; enforced by `tests/project.rs`. |

## Stage handoffs

- **`00` → `01`**: User flow, acceptance criteria and non-goals written with stable IDs.
- **`01` → `02`**: Slice, risks and test approach recorded here.
- **`02` → `03`**: `pocket-fables build-all` succeeds and `doctor` passes.
- **`03` → `04`**: `cargo test`, `qa` and `security` evidence logged in [`03. Testing/TESTING.md`](../03.%20Testing/TESTING.md).
- **`04` → `05`**: `README.md`, `AGENTS.md`, `04. Documentation/*`, `CHANGELOG.md` and mirrored skills match the implementation.
- **`05` → next**: Version bump, tag and GitHub Release recorded in [`05. Go-Live/RELEASE.md`](../05.%20Go-Live/RELEASE.md).
