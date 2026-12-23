---
name: pocket-fables-mmx
description: Invoke MiniMax mmx 1.0.31+ across text (MiniMax-M4), image (MiniMax-H3-Image), video (MiniMax-H3), speech (speech-2.8-hd + direct t2a_v2), ASR (asr-1.0), vision (MiniMax-VLM), and music (music-3.0) in Pocket Fables.
---

# MiniMax `mmx` Integration Guide (`1.0.31+`) — Pocket Fables

1. **Always route multimodal calls through `src/mmx.rs` (or `src/narrate.rs` for PT-PT TTS)**:
   - Commands: `cargo run -- mmx <text|image|video|speech|transcribe|vision|search|music|quota>`. Add `--dry-run` first to read the exact arguments.
   - Pinned models (`cargo run -- models`):
     - **Text / Story / Localization**: `MiniMax-M4` (`MiniMax-M3.1-Flash` fast option)
     - **Illustrations**: `MiniMax-H3-Image` (`image-01` fallback)
     - **Video Clips**: `MiniMax-H3` (`MiniMax-Hailuo-2.3` legacy)
     - **Speech (TTS)**: `speech-2.8-hd` (`speech-2.8-turbo` option)
     - **ASR / Alignment**: `asr-1.0`
     - **Visual QA**: `MiniMax-VLM` (`mmx vision describe`)
     - **Music**: `music-3.0` (`MiniMax-Music3`, blocks `music-2.6` and older)
2. **CLI Flag & Windows Safety Rules**:
   - `mmx text chat`: **NEVER** combine `--quiet` with `--output json` (thinking-only responses print empty stdout). For long JSON prompts with braces/quotes, the prompt travels in a temporary `--messages-file` automatically.
   - `mmx image generate`: Use `--model MiniMax-H3-Image --aspect-ratio 3:2 --area 2K --output-format jpg` and pass `--image <character_ref.jpg>` (1–16 refs supported on H3-Image) to lock character appearance across all pages.
   - `mmx video generate`: Use `--model MiniMax-H3 --duration 5 --resolution 768P --ratio 16:9` with `--image` / `--reference-image`. Always run `cargo run -- mmx quota` first (video interval quota is 3/cycle).
   - `mmx speech synthesize` vs direct `t2a_v2`: On Windows, **always** use `cargo run -- narrate` (`src/narrate.rs`, `https://api.minimax.io/v1/t2a_v2`) for PT-PT narration so `voice_modify.intensity = -1` and the `"Fala com sotaque de Portugal. "` prefix are preserved and CLI truncation is avoided. Verify MP3 size `>= 8,000` bytes.
   - `mmx quota show`: Timestamps (`remains_time`, `end_time`) are in **milliseconds**; percentages are integers (`0..100`).
   - `mmx music`: Retired in upstream `mmx-cli >= 1.0.28`; configure `POCKET_FABLES_MUSIC_API_URL` for `MiniMax-Music3`.
3. **Preflight Check**:
   - Run `cargo run -- doctor` before any generation batch to confirm `mmx 1.0.31+`, valid auth, and available quota.
4. **Tests**: use the simulators in `tests/minimax.rs`. Never call the real service, an account or a paid model from a test.
