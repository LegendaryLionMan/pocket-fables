# Core Modules

| Module | Source | Verification command |
| :--- | :--- | :--- |
| **Reading logic** | [`reader-core`](../crates/reader-core/src/) | `cargo test -p reader-core` |
| **Browser bindings** | [`reader-wasm`](../crates/reader-wasm/src/), [`bridge.js`](../web/bridge.js) | `cargo clippy -p reader-wasm --target wasm32-unknown-unknown` and `cargo run -- qa` |
| **Reader page and styles** | [`book.html`](../web/book.html), [`book.css`](../web/book.css) | `cargo run -- qa --capture qa_screenshots` |
| **Book and shelf builder** | [`builder.rs`](../src/builder.rs) | `cargo test --test stories` and `cargo run -- build-all` |
| **Installable site (PWA)** | [`site.rs`](../src/site.rs), [`sw.js`](../web/sw.js), [`icons/`](../web/icons/) | `cargo run -- build-site` and `cargo run -- check-site dist/site` |
| **Paths and CLI** | [`paths.rs`](../src/paths.rs), [`main.rs`](../src/main.rs) | `cargo run -- status` and `cargo run -- --help` |
| **PT-PT vocabulary audit** | [`audit.rs`](../src/audit.rs) | `cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json` |
| **MiniMax `mmx 1.0.31+` client** | [`mmx.rs`](../src/mmx.rs), [`narrate.rs`](../src/narrate.rs) | `cargo test --test minimax` and `cargo run -- doctor` |
| **Browser checks** | [`qa.rs`](../src/qa.rs), [`browser.rs`](../src/browser.rs), [`server.rs`](../src/server.rs) | `cargo run -- qa` |
| **Documentation checks** | [`documentation.rs`](../src/documentation.rs) | `cargo run -- docs-check` |
| **Banner and icons** | [`branding.rs`](../src/branding.rs), [`banner.html`](../web/branding/banner.html), [`branding.json`](../tools/branding.json) | `cargo run -- branding` and `cargo run -- icons` |
| **Release on merge** | [`release.rs`](../src/bin/release.rs), [`release.json`](../tools/release.json) | `cargo run --bin release -- check-current` |
| **Security gate and SBOM** | [`security.rs`](../src/bin/security.rs) | `cargo run --bin security -- --offline` |
| **Dependency health** | [`deps-check.rs`](../src/bin/deps-check.rs), [`deps-policy.json`](../tools/deps-policy.json) | `cargo run --bin deps-check -- --offline --markdown` |

## MiniMax policy

MiniMax is a **core** dependency of this studio for generating new stories, but building, testing and reading existing stories never calls it. Route every call through [`src/mmx.rs`](../src/mmx.rs) or [`src/narrate.rs`](../src/narrate.rs), and read [`pocket-fables-mmx`](../.agents/skills/pocket-fables-mmx/SKILL.md) before changing model or flag behaviour.
