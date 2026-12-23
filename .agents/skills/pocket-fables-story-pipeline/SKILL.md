---
name: pocket-fables-story-pipeline
description: End-to-end workflow to generate, audit, illustrate, narrate, animate, and compile a new autonomous multilingual kids' storybook in Pocket Fables.
---

# Pocket Fables Story Generation Pipeline

Use this workflow when creating a new children's storybook under `stories/<YYYY-MM-DD_slug>/`.

## 1. Narrative & Multilingual Localization (`MiniMax-M4`)
1. Choose a style prompt from `src/styles/` (`fairy-tale.md`, `picture-book.md`, or `cartoon.md`) and age band (`3-5`, `5-7`, `6-8`).
2. Run `cargo run -- mmx text --system "..." --prompt "..."` with an explicit **European Portuguese (`PT-PT`)** system prompt forbidding PT-BR terms (`trem`, `ônibus`, `celular`, `a gente`, `legal`, `sorvete`, `suco`).
3. Save `narrative.json` (`{"page_01": "...", ..., "page_10": "..."}`).
4. Run the hard PT-PT lockdown & CJK integrity gate:
   ```powershell
   cargo run -- audit stories/<slug>/narrative.json
   ```
   Fix any flagged terms until `"verdict": "PASS"` (`0` flags).
5. Generate `narrative_en.json` and `narrative_de.json` plus localized `titles`, `subtitles`, and `comic_bubbles` in `meta.json` using `MiniMax-M4`.

## 2. Character-Consistent Illustrations (`MiniMax-H3-Image`)
1. First generate a hero character portrait (`images/logo.jpg`, `1:1`) establishing exact character cues (colors, proportions, style).
2. Generate `images/p01.jpg`..`images/pNN.jpg` (`3:2`, `--area 2K`, `--output-format jpg`) with `cargo run -- mmx image --prompt "..." --image images/logo.jpg --out images/p01.jpg` so the character stays consistent across every spread.
3. Inspect generated illustrations with `cargo run -- mmx vision --image <file>` or visual review.

## 3. Multilingual Narration (`speech-2.8-hd`)
1. Synthesize `audio/pt/p01.mp3`..`pNN.mp3` with `cargo run -- narrate --text "..." -o audio/pt/p01.mp3 --cache-dir .tmp/audio-cache` (`Portuguese_AngryMan`, `intensity=-1`, `speed=1.0`, PT accent prefix).
2. Synthesize `audio/en/` (`English_expressive_narrator`) and `audio/de/` (`German_FriendlyMan`).
3. Verify every MP3 is `>= 8,000` bytes (catches truncated responses).

## 4. Optional Video Montage (`MiniMax-H3`) & Music (`music-3.0`)
1. Run `cargo run -- mmx quota` first.
2. Generate 2–3 short 5s clips with `cargo run -- mmx video --prompt "..." --image images/p03.jpg --out <clip>.mp4` and join them with a video editor or `ffmpeg` into `videos/<slug>-montage.mp4` + `videos/<slug>-preview.gif` poster.

## 5. Compile Autonomous Offline HTML & Shelf
```powershell
cargo run -- build-all
```
Verify the output `stories/<slug>/book.html` works completely standalone offline and run `pocket-fables-qa` before committing.
