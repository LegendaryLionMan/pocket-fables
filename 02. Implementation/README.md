# Implementation Map

This stage folder documents how the production code is organized. The project is one Cargo workspace. The same commands work on Windows, macOS, Linux and CI.

## Source Roots

| Path | Role |
| :--- | :--- |
| [`crates/reader-core/`](../crates/reader-core/) | Reading logic, sentence splitting, sky steps and interface texts in Portuguese, English and German. No browser and no dependencies. |
| [`crates/reader-wasm/`](../crates/reader-wasm/) | Connects the reading logic to the page. Compiled to WebAssembly. |
| [`web/`](../web/) | Page templates, styles, JavaScript bridge, service worker, icons and banner template. |
| [`src/`](../src/) | Command line and library: books, shelf, site, MiniMax, audits, browser checks and branding. |
| [`src/bin/`](../src/bin/) | Release, security and dependency tools used by the workflows. |
| [`src/styles/`](../src/styles/) | Style prompts for new illustrations. |
| [`tests/`](../tests/) | Story and site tests, MiniMax simulator tests and project rules. |
| [`stories/`](../stories/) | Story sources and the generated shelf, `stories/index.html`. |
| [`tools/`](../tools/) | Settings for releases, branding and dependency policy. |

`stories/*/book.html` is generated and gitignored; it is attached to GitHub Releases.

## How a book is built

1. `build.rs` compiles `reader-core` and `reader-wasm` to WebAssembly.
2. The command line stores that module, the templates and the icons inside its own executable.
3. `build` reads a story folder and encodes each media file once.
4. It fills `web/book.html` and writes one HTML file.

Therefore a finished executable builds books without Rust, a network or other files of this repository.

## Common Development Commands

```powershell
cargo run -- status        # Lifecycle stage & focus from project-status.json
cargo run -- doctor        # mmx 1.0.31+, auth, quota & pinned models
cargo run -- build-all     # Build every book.html + stories/index.html
cargo run -- serve         # Preview the shelf at http://127.0.0.1:8000
cargo run -- build-site    # Installable GitHub Pages site in dist/site
cargo run -- export        # Shareable books named for release download in dist/
```

Run `cargo install --path .` to use the shorter `pocket-fables <command>`.

See [`MODULES.md`](MODULES.md) for module boundaries, [`RUST-MIGRATION.md`](RUST-MIGRATION.md) for the move from Python and [`04. Documentation/TECHNICAL.md`](../04.%20Documentation/TECHNICAL.md) for the architecture.
