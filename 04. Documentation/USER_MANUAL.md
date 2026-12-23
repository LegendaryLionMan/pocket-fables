# User Manual — Pocket Fables

## 1. Reading Stories on Mobile & Tablet

Every Pocket Fables story compiles into a single self-contained HTML file (for example, `stories/2026-06-30_estrela-voou/book.html`).

- **Read online**: Open https://legendarylionman.github.io/pocket-fables/ on any phone, tablet or computer and tap a story — nothing to download. The site is rebuilt from `main` on every push.
- **Install as an app**: On **Android**, open the site in Chrome and tap **Install app** (or **⋮ → Add to Home screen**). On **iPhone / iPad**, open it in Safari and tap **Share → Add to Home Screen**. Pocket Fables then opens full-screen from its Estrela icon. The shelf is saved at install time and each story is saved the first time you open it, so open every story once while online to read it later without internet (each story is about 44 MB). Stories you have opened stay saved when the app is updated.
- **Open anywhere**: Transfer the single `.html` file to an iPhone, Android phone, iPad, or Android tablet via AirDrop, email, WhatsApp, Files, or OneDrive and tap to open it in Safari or Chrome — **no internet connection or app install needed**.
- **Two Reading Modes**:
  - **Lê-me / Read to me / Lies mir vor**: Tap **▶** on the bottom bar (or **🔊 Ouvir página** on any page) to hear the narrator read aloud with synchronized sentence highlighting and automatic page turns.
  - **Eu leio / I read / Ich lese**: Read at your own pace without automatic audio highlighting.
- **Instant Language Switch (`PT` / `EN` / `DE`)**: Switch languages anytime from the cover pills to swap the title, page text, comic bubbles, UI buttons, and voice narration.
- **Interactive Surprises**:
  - Tap **Estrela's circular portrait** on the cover to make her breathe animated dragon fire!
  - Scroll from Page 1 to Page 10 to watch the sky shift from soft morning dawn to afternoon sun, sunset clouds, and starry midnight.
  - Tap **🎵 Música** in the bottom bar for gentle background music while reading.
  - At the bottom of the story, watch the embedded **17-second animated Estrela video**, drag the **golden Estrela medal** (double-tap it to send it home), and trigger celebratory confetti!
- **Scrub the narration**: Drag along the progress bar to jump within a page's narration; with a keyboard, focus it and use `←` / `→` (±5 s), `Home` and `End`.
- **Any screen, any orientation**: Phones show one page per card; turning a phone sideways switches to a compact side-by-side picture-book spread; tablets in landscape and computers show the full spread.
- **Calmer motion**: If the device has *Reduce motion* turned on, all animations (page reveals, clouds, stars, confetti) are switched off automatically.
- **Print / Save as PDF**: Use your browser's Print menu to print cleanly with one story page per sheet.

---

## 2. Managing & Creating Stories

### Prepare a Computer

Install [Rust](https://rustup.rs) and run these commands once, inside the project folder:

```powershell
rustup target add wasm32-unknown-unknown
cargo install --path .
```

The second command adds `pocket-fables` to your computer, so you can write `pocket-fables build-all` instead of `cargo run -- build-all`.

### Check Your Setup

```powershell
cargo run -- doctor
```

Verify that `mmx 1.0.31+` is installed, authenticated, and pinned to `MiniMax-M4`, `MiniMax-H3-Image`, `MiniMax-H3`, and `speech-2.8-hd`.

### Audit Portuguese (PT-PT) Text

```powershell
cargo run -- audit stories/2026-06-30_estrela-voou/narrative.json
```

Returns `"verdict": "PASS"` when 0 Brazilian-Portuguese drift terms and 0 stray CJK characters are present.

### Rebuild All Storybooks & Shelf

```powershell
cargo run -- build-all
```

Generates fresh `book.html` files for every story under `stories/` and updates `stories/index.html`.

### Preview

```powershell
cargo run -- serve
```

Open the address it shows. Only your own computer can reach it.

### Adding a New Story

Create a new folder under `stories/<YYYY-MM-DD_slug>/` with:
- `meta.json` (titles, subtitles, age band, comic bubbles)
- `narrative.json` (PT-PT `page_01`..`page_NN`), plus optional `narrative_en.json`, `narrative_de.json`
- `images/logo.jpg` and `images/p01.jpg`..`pNN.jpg` (generated via `MiniMax-H3-Image`)
- `audio/pt/p01.mp3`..`pNN.mp3` (plus optional `audio/en/`, `audio/de/`)
- Optional `music/*.mp3` and `videos/*montage*.mp4` + `videos/*.gif`

Then run `cargo run -- build-all` to package it into an autonomous shareable HTML book!
