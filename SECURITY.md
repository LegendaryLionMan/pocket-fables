# Security Policy

## Reporting a Vulnerability

If you discover a security or privacy issue in **Pocket Fables**, please contact the maintainer directly rather than filing a public GitHub issue.

## Threat Model

Pocket Fables is a **local-first children's storybook generator** producing static, self-contained HTML files that run completely offline in mobile, tablet, and desktop browsers.

| In scope | Out of scope |
| :--- | :--- |
| API key / secret leakage via Git history or CLI diagnostics | Multi-tenant cloud hosting |
| Safe HTML/JSON escaping in generated storybooks (XSS prevention) | Server-side authentication |
| Zero external tracking, analytics, or network requests in generated `book.html` | Third-party browser extensions |

## Secret-Handling Rules

1. **Never commit secrets or personal paths.** API keys, tokens, `.env*`, `*.key`, and hardcoded local profile paths (`C:\Users\<user>\...`) must never appear in tracked files.
2. **Use user-local CLI credentials.** MiniMax `mmx` stores credentials in `~/.mmx/config.json` (outside the repository), and `pocket-fables doctor` masks key previews.
3. **Offline-safe generated HTML.** Built `book.html` files embed all media inline and make zero third-party network calls.

## Automated Verification

Run the built-in secret and path scanner before every commit:

```powershell
cargo run --bin security -- --offline
```
