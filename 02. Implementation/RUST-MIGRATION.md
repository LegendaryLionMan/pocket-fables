# Migration to Rust and WebAssembly

This record compares the last Python version, `v1.1.6` (`632d46f`), with the Rust version. The work follows [issue 20](https://github.com/LegendaryLionMan/pocket-fables/issues/20).

The story sources did not change. [`tests/story-sources.sha256`](../tests/story-sources.sha256) holds the hash of each file, taken from `v1.1.6`, and a test compares them.

## Result

The page of the flagship book has the same HTML, styles and story data in both versions. Only the reader script differs. The generated shelf is identical byte for byte.

| Measure | Python `v1.1.6` | Rust | Change |
| :--- | ---: | ---: | :--- |
| Book size | 46,275,689 bytes | 46,363,768 bytes | +88 KB (0.2%): the WebAssembly module |
| Start of the command line (`models`) | 2,469 ms | 62 ms | 40 times faster |
| `build-all` | 4,073 ms | 723 ms | 5.6 times faster |
| Book opens from disk | 1,020–1,039 ms | 913 ms | About 11% faster |
| First sound after pressing play | 1.4–1.6 ms | 1.6 ms | Same |
| Script memory with the book open | 27.8 MB | 27.8 MB | Same |
| Memory of the page process | 211–219 MB | 215–236 MB | About 8 MB more, within the variation between runs |

Conditions: one Windows 11 computer on 2026-12-23, optimised Rust build, Microsoft Edge without a window, 390×844. Values are medians of 9 runs (start) or 5 runs (build and book). Page memory has 3 runs of each version. The command times varied: Python started in 0.9 to 3.1 seconds, and Rust in 0.04 to 0.85 seconds.

## Parity by feature

| Feature | Python origin | Rust destination | Test |
| :--- | :--- | :--- | :--- |
| Paths and environment variables | `paths.py` | [`paths.rs`](../src/paths.rs) | `paths` tests |
| Commands and exit codes | `cli.py` | [`main.rs`](../src/main.rs) | `commands_work_without_minimax` |
| PT-BR vocabulary and CJK audit | `audit.py` | [`audit.rs`](../src/audit.rs) | `audit` tests, with negative cases |
| Book, placeholders and escaping | `builder.py` | [`builder.rs`](../src/builder.rs), [`book.html`](../web/book.html), [`book.css`](../web/book.css) | `tests/stories.rs` |
| Shelf | `builder.py` | [`builder.rs`](../src/builder.rs), [`shelf.html`](../web/shelf.html) | `committed_shelf_is_current` |
| Page turns, highlight, slider and keyboard | `BOOK_JS` | [`reader.rs`](../crates/reader-core/src/reader.rs) | `reader-core` tests; `qa --only keyboard` |
| Narration, languages, music and video | `BOOK_JS` | [`reader.rs`](../crates/reader-core/src/reader.rs), [`page.rs`](../crates/reader-wasm/src/page.rs) | `reader-core` tests; `qa --only playback` |
| Stars, confetti, fire and star sticker | `BOOK_JS` | [`page.rs`](../crates/reader-wasm/src/page.rs), [`app.rs`](../crates/reader-wasm/src/app.rs) | `qa --only layout` |
| Interface texts in three languages | `BOOK_JS` | [`i18n.rs`](../crates/reader-core/src/i18n.rs) | `reader-core` tests; `qa --only layout` |
| Installable site and service worker | `site.py`, `pwa/` | [`site.rs`](../src/site.rs), [`sw.js`](../web/sw.js) | `tests/stories.rs`; `qa --only installed` |
| Text, image, video, speech, alignment, vision, search, music and quota | `mmx.py` | [`mmx.rs`](../src/mmx.rs) | `mmx` tests; `tests/minimax.rs` |
| PT-PT narration and cache | `narrate.py` | [`narrate.rs`](../src/narrate.rs) | `narrate` tests; `tests/minimax.rs` |
| Browser checks and captures | `test_story_e2e.py`, `qa_capture.py` | [`qa.rs`](../src/qa.rs), [`browser.rs`](../src/browser.rs) | `qa --capture qa_screenshots` |
| Documentation checks | `check_documentation.py` | [`documentation.rs`](../src/documentation.rs) | `documentation` tests |
| Banner and icons | `render_branding.py`, `render_icons.py` | [`branding.rs`](../src/branding.rs) | `branding` tests |
| Release on merge | `auto_release.py` | [`release.rs`](../src/bin/release.rs) | `cargo test --bin release` |
| Security gate, secret scan and SBOM | `security_gate.py`, `security_audit.py` | [`security.rs`](../src/bin/security.rs) | `cargo test --bin security` |
| Dependency health | `deps_check.py` | [`deps-check.rs`](../src/bin/deps-check.rs) | `cargo test --bin deps-check` |

## Equivalent commands

Commands of `pocket-fables` keep their names, options, output and exit codes.

| Before | Now |
| :--- | :--- |
| `pip install -e ".[dev]"` | `rustup target add wasm32-unknown-unknown`; optionally `cargo install --path .` |
| `python -m pocket_fables.cli <command>` | `cargo run -- <command>` |
| Library functions such as `image_generate()` | `cargo run -- mmx image`, `text`, `video`, `speech`, `transcribe`, `vision`, `search`, `music` or `quota` |
| `build_shelf_index()` | `cargo run -- build-shelf` |
| `python -m pytest tests/ -q` | `cargo test --workspace` and `cargo run -- qa` |
| `python tools/qa_capture.py` | `cargo run -- qa --capture qa_screenshots` |
| `python tools/check_documentation.py [--advisory]` | `cargo run -- docs-check [--advisory]` |
| `python tools/render_branding.py` | `cargo run -- branding` |
| `python tools/render_icons.py` | `cargo run -- icons` |
| `python tools/security_audit.py` and `security_gate.py` | `cargo run --bin security -- [--offline]` |
| `python tools/deps_check.py` | `cargo run --bin deps-check -- [--offline] --markdown` |
| `python tools/auto_release.py <step>` | `cargo run --bin release -- <step>` |

New commands: `serve` previews a folder on this computer, `check-site` examines a built site, and `qa --measure` measures a book.

## JavaScript that remains

| File | Why it is not Rust |
| :--- | :--- |
| [`web/bridge.js`](../web/bridge.js) | WebAssembly cannot reach the page, media, timers or sound by itself. The file starts the module and exposes those functions. |
| [`web/sw.js`](../web/sw.js) | Browsers start service workers from JavaScript. It handles installation, offline reading and updates. |
| One line in [`web/book.html`](../web/book.html) | It prepares the entrance of the pages before the first paint, which happens before WebAssembly loads. |
| `window.__STORY__` in each book | Story texts and recordings as data. |
| Registration in [`src/site.rs`](../src/site.rs) | It registers the service worker, only in the site copies. |

The checks in `src/qa.rs` contain expressions that run inside the test browser. They are not part of any book.

Books use the rounded and reading fonts already on each device. No font file is embedded, as in earlier versions.

## Behaviour that improved

These points differ from `v1.1.6` on purpose:

- An update of the installed app keeps the stories already opened. Before, it deleted them until the next visit online.
- Each deployment has its own cache name, also when the version stays the same.
- If the reader cannot start, all pages stay visible.
- `build-site` refuses to empty a folder that is not an earlier site.
- An invalid or truncated narration leaves the previous recording in place.

The tests of `v1.1.6` passed before the migration (87 tests), so no earlier defect was carried over as a regression.

## Boilerplate adoption

Compared with [WebApp Boilerplate](https://github.com/LegendaryLionMan/legendarylionman-webapp-boilerplate) `v2.0.0`, revision `c8952012a6b888d02f28276f7af75995f1f89bc2`, on 2026-12-23. This is a **partial adoption** made by hand. The upgrade command was not used, because it does not support a move from 1.x to 2.x.

| Part | Decision |
| :--- | :--- |
| `src/bin/release.rs` and its modules, `src/bin/deps-check.rs`, `src/bin/security.rs` | Adopted without changes |
| `security/scanners.rs`, `security/sbom.rs` | Adopted. They also examine `crates/` and `web/`, and leave the project's own crates out of the SBOM. |
| `deps-check.yml`, `security-scan.yml`, `dependabot.yml`, `.editorconfig`, `GLOSSARY.md` | Adopted without changes |
| `auto-release.yml` | Adopted. The wait for the owner names version `1.1.6` and accepts any chosen bump. |
| `release.yml`, `ci.yml` | Adapted: storybooks as release files, browser checks inside `test-and-audit`, and a Windows job |
| `src/wasm.rs`, `browser.rs`, `server.rs`, `qa.rs`, `documentation.rs`, `mmx.rs`, `branding.rs` | Same approach, written for the books, their checks and this studio's MiniMax contract |
| Structure, writing and visual guides, contribution files | Kept in this project's version, with Rust commands |
| `security-and-deps` skill | Kept in this project's version, with the Rust checks added |
| `generator.rs`, `webapp.toml`, `site/`, `web.rs` | Not applicable: books come from `stories/`, not from a site folder |
| `codeql.yml` | Not adopted: the repository uses the CodeQL default setup, and both cannot run together |
| `fleet-check.yml`, `siblings.json`, boilerplate manifest and `boilerplate-*` skills | Not applicable: tools to maintain the template itself |

`project-status.json` keeps `1.1.10` as the last complete synchronization. It lists `v2.0.0` under `pending`, with each template file that this project has in its own version or does not use. No merge conflict is waiting for a decision. Future upgrades must compare these files by hand, because the project has no boilerplate manifest.

## Limits of the evidence

- Screen sizes, reduced motion, contrast and airplane mode were emulated in Chromium browsers.
- Nobody has tested this version on a physical iPhone, iPad or Android device, or in Safari. Safari 15 or later has the browser functions that the reader needs, but only a device can confirm sound, installation and storage limits.
- MiniMax was tested with local simulators. No paid request was made.

To go back to an earlier version, follow [the release guide](../05.%20Go-Live/RELEASE.md#4-going-back-to-an-earlier-version).
