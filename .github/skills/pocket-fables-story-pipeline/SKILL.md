---
name: pocket-fables-story-pipeline
description: End-to-end workflow to generate, audit, illustrate, narrate, animate, and compile a new autonomous multilingual kids' storybook in Pocket Fables.
---

# Pocket Fables Story Generation Pipeline

Use this workflow when creating a new children's storybook under `stories/<YYYY-MM-DD_slug>/`.

## 1. Narrative & Multilingual Localization (`MiniMax-M4`)
1. Choose a style prompt from `src/pocket_fables/styles/` (`fairy-tale.md`, `picture-book.md`, or `cartoon.md`) and age band (`3-5`, `5-7`, `6-8`).
2. Call `pocket_fables.mmx.text_chat(..., model="MiniMax-M4", use_messages_file=True)` with an explicit **European Portuguese (`PT-PT`)** system prompt forbidding PT-BR terms (`trem`, `ônibus`, `celular`, `a gente`, `legal`, `sorvete`, `suco`).
3. Save `narrative.json` (`{"page_01": "...", ..., "page_10": "..."}`).
4. Run the hard PT-PT lockdown & CJK integrity gate:
   ```powershell
   python -m pocket_fables.cli audit stories/<slug>/narrative.json
   ```
   Fix any flagged terms until `"verdict": "PASS"` (`0` flags).
5. Generate `narrative_en.json` and `narrative_de.json` plus localized `titles`, `subtitles`, and `comic_bubbles` in `meta.json` using `MiniMax-M4`.

## 2. Character-Consistent Illustrations (`MiniMax-H3-Image`)
1. First generate a hero character portrait (`images/logo.jpg`, `1:1`) establishing exact character cues (colors, proportions, style).
2. Generate `images/p01.jpg`..`images/pNN.jpg` (`3:2`, `--area 2K`, `--output-format jpg`) passing `ref_images=[logo_path]` to `pocket_fables.mmx.image_generate()` so the character stays consistent across every spread.
3. Inspect generated illustrations with `vision_describe()` or visual review.

## 3. Multilingual Narration (`speech-2.8-hd`)
1. Synthesize `audio/pt/p01.mp3`..`pNN.mp3` via `pocket_fables.narrate.synthesize_one()` (`Portuguese_AngryMan`, `intensity=-1`, `speed=1.0`, PT accent prefix).
2. Synthesize `audio/en/` (`English_expressive_narrator`) and `audio/de/` (`German_FriendlyMan`).
3. Verify every MP3 is `>= 8,000` bytes (catches truncated responses).

## 4. Optional Video Montage (`MiniMax-H3`) & Music (`music-3.0`)
1. Check `quota_show()` first.
2. Generate 2–3 short 5s clips via `pocket_fables.mmx.video_generate(model="MiniMax-H3", image=page_img, resolution="768P", ratio="16:9")` and concatenate into `videos/<slug>-montage.mp4` + `videos/<slug>-preview.gif` poster.

## 5. Compile Autonomous Offline HTML & Shelf
```powershell
python -m pocket_fables.cli build-all
```
Verify the output `stories/<slug>/book.html` works completely standalone offline and run `pocket-fables-qa` before committing.
