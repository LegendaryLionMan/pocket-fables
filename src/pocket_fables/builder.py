"""Self-contained, offline-capable HTML storybook & shelf builder for Pocket Fables.

Produces a single autonomous ``book.html`` containing all illustrations, multilingual
narratives & audio (PT/EN/DE), background music tracks, and embedded video montage
with zero duplication and zero external file or network dependencies.
"""
from __future__ import annotations

import base64
import html
import json
import re
from pathlib import Path
from typing import Any

from . import __version__
from .paths import PACKAGE_DIR, list_story_dirs

PAGE_PALETTES: list[dict[str, str]] = [
    {"bg": "#FFF3F7", "border": "#FF6B9D", "accent": "#FFD93D", "accent2": "#6BCB77", "ink": "#1A0A1A"},
    {"bg": "#F2FCF5", "border": "#4ECDC4", "accent": "#FFD93D", "accent2": "#4D96FF", "ink": "#0F1F18"},
    {"bg": "#F0F7FF", "border": "#4D96FF", "accent": "#FFD93D", "accent2": "#FF6B9D", "ink": "#0E1629"},
    {"bg": "#FFFBEB", "border": "#FF9F5B", "accent": "#FF6B9D", "accent2": "#4D96FF", "ink": "#1F140A"},
    {"bg": "#F7F2FF", "border": "#9D6BFF", "accent": "#FFD93D", "accent2": "#6BCB77", "ink": "#180E29"},
    {"bg": "#FFF5F0", "border": "#FF7B54", "accent": "#FFD93D", "accent2": "#4D96FF", "ink": "#21110A"},
    {"bg": "#FFF0F6", "border": "#E85D9A", "accent": "#FFD93D", "accent2": "#9D6BFF", "ink": "#1E0B1A"},
    {"bg": "#F3F0FF", "border": "#7C5CFF", "accent": "#FFD93D", "accent2": "#FF9F5B", "ink": "#140E2B"},
    {"bg": "#EEF4FF", "border": "#3B82F6", "accent": "#FFD93D", "accent2": "#FF6B9D", "ink": "#0E172A"},
    {"bg": "#FFF9EB", "border": "#F59E0B", "accent": "#9D6BFF", "accent2": "#4D96FF", "ink": "#1A1207"},
]

DEFAULT_BUBBLES: dict[str, dict[str, str]] = {
    "pt": {"1": "WOW!", "2": "Olá!", "3": "UOOOH!", "4": "Tão grande!", "5": "Olá!", "6": "Giro!", "7": "ZUUUM!", "8": "Amigos!", "9": "Lindo…", "10": "★ FIM ★"},
    "en": {"1": "WOW!", "2": "Hello!", "3": "WHOA!", "4": "So big!", "5": "Hi!", "6": "So cool!", "7": "ZOOOM!", "8": "Friends!", "9": "Lovely…", "10": "★ END ★"},
    "de": {"1": "WOW!", "2": "Hallo!", "3": "BOAH!", "4": "So groß!", "5": "Hi!", "6": "Cool!", "7": "ZUUUM!", "8": "Freunde!", "9": "Schön…", "10": "★ ENDE ★"},
}


def encode_data_uri(path: Path, mime_override: str | None = None) -> str:
    """Encode a local file as a base64 data URI (empty string if missing)."""
    if not path.is_file():
        return ""
    ext = path.suffix.lower().lstrip(".")
    mime = mime_override or {
        "jpg": "image/jpeg",
        "jpeg": "image/jpeg",
        "png": "image/png",
        "webp": "image/webp",
        "gif": "image/gif",
        "mp3": "audio/mpeg",
        "wav": "audio/wav",
        "mp4": "video/mp4",
        "webm": "video/webm",
    }.get(ext, "application/octet-stream")
    b64 = base64.b64encode(path.read_bytes()).decode("ascii")
    return f"data:{mime};base64,{b64}"


def split_sentences(text: str) -> list[str]:
    """Split story paragraph into read-along sentences preserving punctuation."""
    parts = re.split(r"(?<=[.!?…»\"])\s+", text.strip())
    merged: list[str] = []
    for part in parts:
        p = part.strip()
        if not p:
            continue
        if merged and len(p) <= 3:
            merged[-1] = f"{merged[-1]} {p}"
        else:
            merged.append(p)
    return merged or ([text.strip()] if text.strip() else [])


def make_svg_fallback_uri(page_num: int, title: str) -> str:
    """Return an inline SVG data URI fallback when an illustration file is missing."""
    safe_title = html.escape(title)
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 540">'
        '<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">'
        '<stop offset="0%" stop-color="#FFEAA7"/><stop offset="100%" stop-color="#FF9F5B"/>'
        '</linearGradient></defs>'
        '<rect width="800" height="540" rx="24" fill="url(#g)"/>'
        '<circle cx="660" cy="110" r="56" fill="#FFD93D"/>'
        f'<text x="400" y="260" text-anchor="middle" font-family="system-ui,sans-serif" '
        f'font-size="36" font-weight="800" fill="#1A0A1A">{safe_title}</text>'
        f'<text x="400" y="315" text-anchor="middle" font-family="system-ui,sans-serif" '
        f'font-size="24" font-weight="700" fill="#4A2C1A">Página {page_num}</text>'
        '</svg>'
    )
    return "data:image/svg+xml;base64," + base64.b64encode(svg.encode("utf-8")).decode("ascii")


def load_story_bundle(story_dir: Path) -> dict[str, Any]:
    """Load narrative JSONs, metadata, images, audio, music, and video from ``story_dir``."""
    story_dir = Path(story_dir)
    meta_path = story_dir / "meta.json"
    meta: dict[str, Any] = json.loads(meta_path.read_text(encoding="utf-8")) if meta_path.is_file() else {}

    narratives: dict[str, dict[str, str]] = {}
    pt_path = story_dir / "narrative.json"
    if not pt_path.is_file():
        raise FileNotFoundError(f"Missing narrative.json in {story_dir}")
    narratives["pt"] = json.loads(pt_path.read_text(encoding="utf-8"))

    for extra_lang in ("en", "de", "es", "fr"):
        extra_path = story_dir / f"narrative_{extra_lang}.json"
        if extra_path.is_file():
            narratives[extra_lang] = json.loads(extra_path.read_text(encoding="utf-8"))

    langs = list(narratives.keys())
    page_keys = sorted(k for k in narratives["pt"] if k.startswith("page_"))
    page_count = len(page_keys)

    # Deduplicated illustrations (stored once, shared across languages)
    images_dir = story_dir / "images"
    images: dict[str, str] = {}
    title_default = meta.get("title") or story_dir.name
    for idx in range(1, page_count + 1):
        img_uri = ""
        for ext in ("jpg", "jpeg", "png", "webp"):
            cand = images_dir / f"p{idx:02d}.{ext}"
            if cand.is_file():
                img_uri = encode_data_uri(cand)
                break
        images[str(idx)] = img_uri or make_svg_fallback_uri(idx, title_default)

    logo_uri = ""
    for ext in ("jpg", "jpeg", "png", "webp"):
        cand = images_dir / f"logo.{ext}"
        if cand.is_file():
            logo_uri = encode_data_uri(cand)
            break
    if not logo_uri and images:
        logo_uri = images["1"]

    # Deduplicated audio per language (stored once in JS payload, never duplicated in DOM)
    audio_root = story_dir / "audio"
    audio: dict[str, dict[str, str]] = {}
    for lang in langs:
        lang_audio: dict[str, str] = {}
        for idx in range(1, page_count + 1):
            candidates = [
                audio_root / lang / f"p{idx:02d}.mp3",
                audio_root / f"p{idx:02d}.mp3" if lang == "pt" else Path("__missing__"),
            ]
            for cand in candidates:
                if cand.is_file():
                    lang_audio[str(idx)] = encode_data_uri(cand, "audio/mpeg")
                    break
        audio[lang] = lang_audio

    # Background music tracks
    music_dir = story_dir / "music"
    music_tracks: list[str] = []
    if music_dir.is_dir():
        for mp3 in sorted(music_dir.glob("*.mp3")):
            music_tracks.append(encode_data_uri(mp3, "audio/mpeg"))

    # Embedded video montage + preview poster
    videos_dir = story_dir / "videos"
    video_uri = ""
    video_poster_uri = ""
    if videos_dir.is_dir():
        montage_candidates = sorted(videos_dir.glob("*montage*.mp4")) or sorted(videos_dir.glob("*.mp4"))
        if montage_candidates:
            video_uri = encode_data_uri(montage_candidates[0], "video/mp4")
        gif_candidates = sorted(videos_dir.glob("*.gif"))
        if gif_candidates:
            video_poster_uri = encode_data_uri(gif_candidates[0], "image/gif")
    if not video_poster_uri and images:
        video_poster_uri = images.get("3") or images["1"]

    titles = meta.get("titles") or {lang: title_default for lang in langs}
    subtitles = meta.get("subtitle") or {
        "pt": "Uma história interativa Pocket Fables",
        "en": "An interactive Pocket Fables story",
        "de": "Eine interaktive Pocket Fables Geschichte",
    }
    bubbles = meta.get("comic_bubbles") or DEFAULT_BUBBLES

    return {
        "slug": meta.get("slug") or story_dir.name,
        "title": title_default,
        "titles": titles,
        "subtitles": subtitles,
        "age_band": meta.get("age_band", "5-7"),
        "languages": langs,
        "default_lang": meta.get("default_lang", "pt"),
        "page_count": page_count,
        "narratives": narratives,
        "images": images,
        "logo": logo_uri,
        "audio": audio,
        "music": music_tracks,
        "video": video_uri,
        "video_poster": video_poster_uri,
        "bubbles": bubbles,
    }


def favicon_link_tag() -> str:
    """Inline data-URI favicon (Estrela medallion) — keeps every page standalone."""
    icon = PACKAGE_DIR / "pwa" / "favicon-64.png"
    if not icon.is_file():
        return ""
    return f'<link rel="icon" type="image/png" sizes="64x64" href="{encode_data_uri(icon)}">'


def _safe_json_for_script(obj: Any) -> str:
    """Serialize JSON safely for embedding inside a ``<script>`` tag."""
    return json.dumps(obj, ensure_ascii=False).replace("</", "<\\/")


BOOK_CSS = r"""
/* === TOKENS & BASE === */
:root {
  --radius: 24px;
  --radius-sm: 14px;
  --ink: #1A0A1A;
  --ink-soft: #432C44;
  --surface: #FFFFFF;
  --gold: #FFD93D;
  --coral: #FF6B9D;
  --sky: #4D96FF;
  --mint: #6BCB77;
  --violet: #9D6BFF;
  --rail-w: 52px;
  --bar-h: 74px;
  --font-display: ui-rounded, "SF Pro Rounded", "Nunito", "Fredoka", "Segoe UI", system-ui, -apple-system, sans-serif;
  --font-body: "Atkinson Hyperlegible", ui-rounded, "Nunito", "Segoe UI", system-ui, -apple-system, sans-serif;
}

*, *::before, *::after { box-sizing: border-box; }

html {
  -webkit-text-size-adjust: 100%;
  scroll-behavior: smooth;
  font-size: 16px;
}

body {
  font-family: var(--font-body);
  color: var(--ink);
  margin: 0;
  min-height: 100vh;
  line-height: 1.65;
  -webkit-tap-highlight-color: transparent;
  overflow-x: hidden;
  background: #B8E4F9;
}

/* === 10-STEP TIME-OF-DAY SKY GRADIENT (Fixed GPU layer — mobile Safari & Chrome safe) ===
   Registered colour properties let the gradient cross-fade smoothly between pages
   (browsers without @property simply switch instantly). */
@property --sky-a { syntax: '<color>'; inherits: true; initial-value: #B8E4F9; }
@property --sky-b { syntax: '<color>'; inherits: true; initial-value: #EAF8FF; }
@property --sky-c { syntax: '<color>'; inherits: true; initial-value: #FFE9A0; }
body {
  --sky-a: #B8E4F9; --sky-b: #EAF8FF; --sky-c: #FFE9A0;
  transition: --sky-a 1.1s ease, --sky-b 1.1s ease, --sky-c 1.1s ease;
}
.sky-bg {
  position: fixed;
  inset: 0;
  z-index: 0;
  pointer-events: none;
  background: linear-gradient(180deg, var(--sky-a) 0%, var(--sky-b) 52%, var(--sky-c) 100%);
}
body.page-bg-1  { --sky-a: #B8E4F9; --sky-b: #EAF8FF; --sky-c: #FFE9A0; }
body.page-bg-2  { --sky-a: #9AD6F5; --sky-b: #D9F2FF; --sky-c: #FFF7DC; }
body.page-bg-3  { --sky-a: #7EC8F2; --sky-b: #C2EAFA; --sky-c: #FFF5D1; }
body.page-bg-4  { --sky-a: #62B6EB; --sky-b: #B2E0F7; --sky-c: #FFECC7; }
body.page-bg-5  { --sky-a: #5BAAD6; --sky-b: #FFD68A; --sky-c: #FFAB6B; }
body.page-bg-6  { --sky-a: #FF9E5E; --sky-b: #FFB77D; --sky-c: #FF7C82; }
body.page-bg-7  { --sky-a: #F56B7A; --sky-b: #C86DD7; --sky-c: #6D2E8F; }
body.page-bg-8  { --sky-a: #7B3FA0; --sky-b: #442C7A; --sky-c: #1A1A4E; }
body.page-bg-9  { --sky-a: #3B1F73; --sky-b: #191B5E; --sky-c: #0C0E36; }
body.page-bg-10 { --sky-a: #161A54; --sky-b: #0B0E38; --sky-c: #050724; }

/* Daytime puffy clouds (singleton layer, pages 1–5) */
.cloud-puffs {
  position: fixed;
  inset: 0;
  pointer-events: none;
  z-index: 0;
  overflow: hidden;
  opacity: 0;
  transition: opacity 1s ease;
}
.cloud-puffs.visible { opacity: 1; }
.cloud-puffs span {
  position: absolute;
  left: -220px;
  width: 120px;
  height: 40px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.75);
  box-shadow: 34px -18px 0 6px rgba(255, 255, 255, 0.75), 70px -4px 0 2px rgba(255, 255, 255, 0.75);
  animation: puffDrift 48s linear infinite;
}
.cloud-puffs span:nth-child(1) { top: 9%; }
.cloud-puffs span:nth-child(2) { top: 34%; transform: scale(0.7); animation-duration: 64s; animation-delay: -22s; opacity: 0.8; }
.cloud-puffs span:nth-child(3) { top: 62%; transform: scale(0.85); animation-duration: 56s; animation-delay: -40s; opacity: 0.65; }
@keyframes puffDrift {
  from { translate: 0 0; }
  to { translate: calc(100vw + 440px) 0; }
}

/* === SINGLETON AMBIENT SKY LAYERS (No DOM Leak) === */
.starfield {
  position: fixed;
  inset: 0;
  pointer-events: none;
  z-index: 0;
  overflow: hidden;
  opacity: 0;
  transition: opacity 0.9s ease;
}
.starfield.visible { opacity: 1; }
.starfield .star {
  position: absolute;
  width: 2.5px;
  height: 2.5px;
  background: #FFFDF5;
  border-radius: 50%;
  animation: twinkle 3s ease-in-out infinite;
}
.starfield .star.lg { width: 4px; height: 4px; }
.starfield .star.xl { width: 5px; height: 5px; box-shadow: 0 0 8px #FFF, 0 0 14px #FFD93D; }
@keyframes twinkle {
  0%, 100% { opacity: 0.25; transform: scale(0.8); }
  50% { opacity: 1; transform: scale(1.25); }
}
.starfield .shooting-star {
  position: absolute;
  top: 12%;
  left: 70%;
  width: 110px;
  height: 2px;
  border-radius: 2px;
  background: linear-gradient(90deg, rgba(255,255,255,0), #FFF 70%, #FFE97A);
  opacity: 0;
  transform: rotate(-24deg);
  animation: shootingStar 7s ease-in 2s infinite;
}
.starfield .shooting-star:nth-of-type(2) { top: 30%; left: 35%; animation-duration: 11s; animation-delay: 5.5s; }
@keyframes shootingStar {
  0%, 86% { opacity: 0; translate: 0 0; }
  88% { opacity: 1; }
  100% { opacity: 0; translate: -260px 116px; }
}

.cloud-sweep {
  position: fixed;
  top: 16%;
  left: -320px;
  width: 320px;
  height: 68px;
  background: linear-gradient(90deg, transparent, rgba(255,255,255,0.45), transparent);
  border-radius: 50%;
  filter: blur(18px);
  pointer-events: none;
  z-index: 0;
  opacity: 0;
  transition: opacity 0.8s ease;
  animation: cloudSweep 20s linear infinite;
}
.cloud-sweep.visible { opacity: 1; }
@keyframes cloudSweep {
  0% { transform: translateX(0); }
  100% { transform: translateX(calc(100vw + 640px)); }
}

/* === SKIP LINK === */
.skip-link {
  position: absolute;
  left: -10000px;
  top: 0;
  padding: 14px 22px;
  background: var(--gold);
  color: var(--ink);
  font-weight: 800;
  border-radius: 0 0 16px 0;
  z-index: 1000;
  text-decoration: none;
}
.skip-link:focus { left: 0; outline: 4px solid var(--ink); }

/* === STAGE === */
.stage {
  position: relative;
  z-index: 2;
  max-width: 980px;
  margin: 0 auto;
  padding: clamp(14px, 2.5vw, 28px);
  padding-left: max(clamp(14px, 2.5vw, 28px), env(safe-area-inset-left, 0px));
  padding-right: calc(var(--rail-w) + 22px + env(safe-area-inset-right, 0px));
  padding-bottom: calc(var(--bar-h) + 56px + env(safe-area-inset-bottom, 0px));
}

/* === RIGHT FLOATING SIDE RAIL === */
.side-rail {
  position: fixed;
  right: max(8px, env(safe-area-inset-right, 0px));
  top: 50%;
  transform: translateY(-50%);
  z-index: 40;
  background: rgba(255, 255, 255, 0.92);
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  border: 3px solid var(--ink);
  border-radius: 999px;
  padding: 6px 4px;
  box-shadow: 0 5px 0 var(--ink), 0 10px 24px rgba(0, 0, 0, 0.16);
  max-height: calc(100dvh - 120px);
  overflow-y: auto;
  scrollbar-width: none;
}
.side-rail::-webkit-scrollbar { display: none; }
.side-rail__buttons {
  display: flex;
  flex-direction: column;
  gap: 5px;
  align-items: center;
}
.side-rail-btn {
  width: 36px;
  height: 36px;
  border-radius: 50%;
  border: 2px solid var(--ink);
  background: #FFF;
  color: var(--ink);
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 0.8rem;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition: transform 0.15s ease, background 0.15s ease, color 0.15s ease;
  padding: 0;
  flex-shrink: 0;
}
@media (hover: hover) {
  .side-rail-btn:hover { background: #FFF3B0; transform: scale(1.08); }
}
.side-rail-btn.active {
  background: var(--gold);
  color: var(--ink);
  transform: scale(1.14);
  box-shadow: 0 2px 0 var(--ink);
  animation: dotPop 0.45s cubic-bezier(0.2, 1.6, 0.4, 1);
}
@keyframes dotPop {
  0% { transform: scale(0.8); }
  100% { transform: scale(1.14); }
}
.side-rail-btn[data-done="1"]:not(.active) {
  background: var(--mint);
  color: #07290D;
}
.side-rail-btn:focus-visible { outline: 3px solid var(--sky); outline-offset: 2px; }

/* === COVER HEADER === */
.cover {
  text-align: center;
  padding: clamp(20px, 3.5vw, 34px) clamp(16px, 3vw, 28px) clamp(24px, 4vw, 34px);
  background: linear-gradient(135deg, #FFD93D 0%, #FF9F5B 52%, #FF6B9D 100%);
  border: 4px solid var(--ink);
  border-radius: var(--radius);
  color: var(--ink);
  margin-bottom: 24px;
  box-shadow: 0 8px 0 var(--ink), 0 18px 40px rgba(30, 15, 45, 0.22);
  position: relative;
  overflow: visible;
  animation: coverIn 0.75s cubic-bezier(0.2, 1.25, 0.4, 1) both;
}
@keyframes coverIn {
  0% { opacity: 0; transform: translateY(-18px) scale(0.96); }
  100% { opacity: 1; transform: none; }
}
@keyframes riseIn {
  0% { opacity: 0; transform: translateY(14px); }
  100% { opacity: 1; transform: none; }
}
.cover-sparkles {
  position: absolute;
  inset: 0;
  border-radius: calc(var(--radius) - 4px);
  overflow: hidden;
  pointer-events: none;
}
.cover-sparkles::before {
  content: "";
  position: absolute;
  inset: -40%;
  background:
    radial-gradient(circle at 20% 42%, rgba(255,255,255,0.45) 0 4px, transparent 5px),
    radial-gradient(circle at 78% 30%, rgba(255,255,255,0.45) 0 3.5px, transparent 4.5px),
    radial-gradient(circle at 52% 82%, rgba(255,255,255,0.45) 0 5px, transparent 6px),
    radial-gradient(circle at 86% 74%, rgba(255,255,255,0.4) 0 3px, transparent 4px);
  animation: sparkleDrift 4s ease-in-out infinite alternate;
}
@keyframes sparkleDrift {
  0% { transform: translate(0, 0); }
  100% { transform: translate(16px, -14px); }
}

.cover-top-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  margin-bottom: 10px;
  position: relative;
  z-index: 4;
}
.shelf-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: rgba(255, 255, 255, 0.88);
  color: var(--ink);
  border: 2.5px solid var(--ink);
  border-radius: 999px;
  padding: 6px 14px;
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 0.88rem;
  text-decoration: none;
  box-shadow: 0 3px 0 var(--ink);
  min-height: 44px;
  transition: transform 0.15s ease, background 0.15s ease;
}
@media (hover: hover) {
  .shelf-pill:hover { background: #FFF; transform: translateY(-1px); }
}
.shelf-pill:active { transform: translateY(2px); box-shadow: 0 1px 0 var(--ink); }

.age-pill {
  display: inline-flex;
  align-items: center;
  background: var(--ink);
  color: var(--gold);
  border-radius: 999px;
  padding: 6px 12px;
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 0.82rem;
}

/* === COVER DRAGON LOGO + VIVID FIRE-BREATH SVG === */
.cover-logo-wrap {
  position: relative;
  width: 152px;
  height: 152px;
  margin: 4px auto 14px;
  z-index: 6;
}
.cover-logo-btn {
  display: block;
  width: 152px;
  height: 152px;
  padding: 0;
  border-radius: 50%;
  border: 5px solid var(--ink);
  background: #FFF7ED;
  cursor: pointer;
  position: relative;
  z-index: 8;
  overflow: hidden;
  box-shadow: 0 5px 0 var(--ink), 0 10px 26px rgba(120, 40, 10, 0.25);
  transition: transform 0.18s ease, box-shadow 0.2s ease;
}
.cover-logo-btn:focus-visible { outline: 4px solid #FFF; outline-offset: 4px; }
.cover-logo-btn img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  animation: logoBounce 3.2s ease-in-out infinite;
}
.cover.firing .cover-logo-btn {
  box-shadow: 0 0 0 5px #FFD93D, 0 0 28px rgba(255, 85, 0, 0.95);
}
.cover.firing .cover-logo-btn img {
  animation: dragonRoar 0.35s ease-in-out infinite alternate;
}
@keyframes logoBounce {
  0%, 100% { transform: scale(1.02) rotate(-1.5deg); }
  50% { transform: scale(1.06) rotate(1.5deg); }
}
@keyframes dragonRoar {
  0% { transform: scale(1.04) rotate(-3deg); }
  100% { transform: scale(1.09) rotate(3deg); }
}

.tap-fire-hint {
  display: inline-block;
  margin-bottom: 8px;
  background: rgba(255, 255, 255, 0.9);
  border: 2px solid var(--ink);
  border-radius: 999px;
  padding: 3px 12px;
  font-size: 0.82rem;
  font-weight: 800;
  color: #B43200;
  box-shadow: 0 2px 0 var(--ink);
  position: relative;
  z-index: 4;
  animation: hintBob 1.8s ease-in-out 1s infinite;
}
@keyframes hintBob {
  0%, 100% { transform: translateY(0) rotate(-1deg); }
  50% { transform: translateY(-4px) rotate(1deg); }
}
.cover.firing .tap-fire-hint { animation-play-state: paused; }

/* Multi-layered Flame Plume erupting outward & upward-right from Estrela's portrait */
.cover-flame {
  position: absolute;
  top: 50%;
  left: 50%;
  width: 195px;
  height: 136px;
  transform: translate(0%, -48%) scale(0.25) rotate(-8deg);
  transform-origin: 14% 55%;
  pointer-events: none;
  z-index: 12;
  opacity: 0;
  filter: drop-shadow(0 0 10px rgba(255, 68, 0, 0.95)) drop-shadow(0 0 22px rgba(255, 217, 61, 0.9));
  transition: opacity 0.2s ease, transform 0.28s cubic-bezier(0.2, 1.35, 0.4, 1);
}
.cover.firing .cover-flame {
  opacity: 1;
  transform: translate(16%, -52%) scale(1.0) rotate(-6deg);
}
.cover-flame svg { width: 100%; height: 100%; overflow: visible; }
.cover.firing .cover-flame .flame-outer { animation: flameSurge 0.22s ease-in-out infinite alternate; transform-origin: 15% 55%; }
.cover.firing .cover-flame .flame-mid { animation: flameFlicker 0.16s ease-in-out infinite alternate; transform-origin: 15% 55%; }
.cover.firing .cover-flame .flame-sparks circle { animation: sparkFly 0.45s ease-out infinite; }
@keyframes flameSurge {
  0% { transform: scaleX(0.92) scaleY(0.95); }
  100% { transform: scaleX(1.1) scaleY(1.06); }
}
@keyframes flameFlicker {
  0% { transform: scaleX(0.95) skewY(-3deg); }
  100% { transform: scaleX(1.06) skewY(3deg); }
}
@keyframes sparkFly {
  0% { transform: translate(0, 0) scale(1); opacity: 1; }
  100% { transform: translate(26px, -16px) scale(0.3); opacity: 0; }
}

.cover h1 {
  font-family: var(--font-display);
  font-size: clamp(1.55rem, 4.2vw, 2.45rem);
  margin: 4px 0 8px;
  line-height: 1.12;
  font-weight: 900;
  letter-spacing: -0.015em;
  text-shadow: 0 3px 0 rgba(255, 255, 255, 0.9), 0 5px 14px rgba(0, 0, 0, 0.12);
  position: relative;
  z-index: 4;
  animation: riseIn 0.6s ease-out 0.2s both;
}
.cover p.subtitle {
  margin: 0;
  font-size: clamp(0.98rem, 2.4vw, 1.18rem);
  font-weight: 700;
  color: var(--ink);
  position: relative;
  z-index: 4;
  animation: riseIn 0.6s ease-out 0.32s both;
}

/* === MODE & LANGUAGE TOGGLES === */
.cover-toggles {
  display: flex;
  gap: 12px;
  justify-content: center;
  flex-wrap: wrap;
  margin-top: 18px;
  position: relative;
  z-index: 4;
}
.mode-toggle, .lang-toggle {
  display: inline-flex;
  gap: 4px;
  background: rgba(255, 255, 255, 0.42);
  border: 2.5px solid var(--ink);
  border-radius: 999px;
  padding: 4px;
  box-shadow: 0 3px 0 var(--ink);
  animation: riseIn 0.55s ease-out 0.44s both;
}
.lang-toggle { animation-delay: 0.54s; }
.mode-btn, .lang-btn {
  background: transparent;
  border: 0;
  padding: 8px 16px;
  border-radius: 999px;
  cursor: pointer;
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 0.96rem;
  color: var(--ink);
  min-height: 44px;
  min-width: 44px;
  transition: background 0.15s ease, color 0.15s ease, transform 0.12s ease;
}
.mode-btn.active, .lang-btn.active {
  background: var(--ink);
  color: var(--gold);
}
.mode-btn:active, .lang-btn:active { transform: scale(0.94); }
.mode-btn:focus-visible, .lang-btn:focus-visible { outline: 3px solid var(--sky); outline-offset: 2px; }

/* === STORY PAGE CARDS === */
.page-card {
  background: var(--card-bg, #FFF);
  border: 4px solid var(--ink);
  border-radius: var(--radius);
  margin-bottom: 24px;
  padding: clamp(14px, 2.5vw, 24px);
  box-shadow: 0 8px 0 var(--ink), 0 16px 32px rgba(15, 10, 35, 0.16);
  position: relative;
  display: grid;
  grid-template-columns: 1fr;
  gap: clamp(14px, 2.2vw, 24px);
  align-items: center;
  scroll-margin-top: 18px;
  transition: opacity 0.6s ease, transform 0.65s cubic-bezier(0.2, 1.15, 0.4, 1), box-shadow 0.25s ease;
}
.page-card.is-current {
  box-shadow: 0 8px 0 var(--ink), 0 0 0 4px var(--gold), 0 18px 36px rgba(15, 10, 35, 0.22);
}

/* Scroll-reveal: only armed when JS adds .reveal-on to <html> and motion is welcome,
   so content is never hidden for reduced-motion users, print, or no-JS. */
@media (prefers-reduced-motion: no-preference) {
  .reveal-on .page-card:not(.in-view),
  .reveal-on .video-montage:not(.in-view),
  .reveal-on .end-card:not(.in-view) {
    opacity: 0;
    transform: translateY(40px) scale(0.97) rotate(-0.6deg);
  }
}
.video-montage, .end-card {
  transition: opacity 0.6s ease, transform 0.65s cubic-bezier(0.2, 1.15, 0.4, 1);
}
.page-card.in-view .page-num-badge { animation: badgeSpin 0.7s cubic-bezier(0.2, 1.4, 0.4, 1) 0.15s both; }
.page-card.in-view .page-text-wrap { animation: riseIn 0.6s ease-out 0.18s both; }
.page-card.in-view .comic-bubble { animation: bubblePop 0.6s cubic-bezier(0.2, 1.6, 0.4, 1) 0.3s both; }
.page-card.is-current .comic-bubble {
  animation: bubblePop 0.6s cubic-bezier(0.2, 1.6, 0.4, 1) 0.1s both, bubbleWiggle 2.6s ease-in-out 0.9s infinite;
}
.page-card.arrive { animation: cardArrive 0.7s cubic-bezier(0.2, 1.3, 0.4, 1); }
@keyframes badgeSpin {
  0% { opacity: 0; transform: rotate(-200deg) scale(0.2); }
  100% { opacity: 1; transform: none; }
}
@keyframes bubblePop {
  0% { opacity: 0; transform: scale(0.2) rotate(-18deg); }
  100% { opacity: 1; transform: scale(1) rotate(3deg); }
}
@keyframes bubbleWiggle {
  0%, 100% { transform: scale(1) rotate(3deg); }
  50% { transform: scale(1.07) rotate(-3deg); }
}
@keyframes cardArrive {
  0% { transform: scale(0.965); }
  55% { transform: scale(1.012); }
  100% { transform: scale(1); }
}

/* Tablet Landscape & Desktop Side-by-Side Storybook Spread */
@media (min-width: 900px) {
  .page-card {
    grid-template-columns: minmax(0, 1.32fr) minmax(0, 1fr);
    padding: 24px;
  }
}

.page-illustration-wrap {
  position: relative;
  border-radius: 18px;
  overflow: hidden;
  border: 3.5px solid var(--ink);
  background: #1A0A1A;
  aspect-ratio: 3 / 2;
  box-shadow: 0 4px 0 var(--ink);
}
.page-illustration-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transform: scale(1.01);
  transition: transform 0.45s ease;
}
.page-card.is-current .page-illustration-img {
  animation: gentleZoom 16s ease-in-out infinite alternate;
}
@keyframes gentleZoom {
  0% { transform: scale(1.0); }
  100% { transform: scale(1.06); }
}

/* Soft golden light sweep across the illustration of the page being read.
   The band fades to fully transparent at both edges (no hard seams) and
   rests off-image between sweeps; the wrap's overflow:hidden clips it. */
.overlay-light-leak {
  position: absolute;
  top: 0;
  bottom: 0;
  left: 0;
  width: 55%;
  pointer-events: none;
  /* Plain alpha blending on purpose: a blend mode over the zooming <img>
     makes Chromium blend against a shifted backdrop (visible seams/ghosting). */
  background: linear-gradient(90deg,
    rgba(255, 248, 215, 0) 0%,
    rgba(255, 244, 200, 0.10) 30%,
    rgba(255, 250, 225, 0.26) 50%,
    rgba(255, 244, 200, 0.10) 70%,
    rgba(255, 248, 215, 0) 100%);
  transform: translateX(-105%);
  z-index: 1;
}
.page-card.is-current .overlay-light-leak {
  animation: lightLeak 9s ease-in-out 1.2s infinite;
}
@keyframes lightLeak {
  0% { transform: translateX(-105%); }
  45%, 100% { transform: translateX(190%); }
}

.page-num-badge {
  position: absolute;
  top: 10px;
  left: 10px;
  width: 40px;
  height: 40px;
  border-radius: 50%;
  background: var(--gold);
  color: var(--ink);
  border: 3px solid var(--ink);
  font-family: var(--font-display);
  font-weight: 900;
  font-size: 1.05rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 3px 0 var(--ink);
  z-index: 4;
}

.comic-bubble {
  position: absolute;
  top: 10px;
  right: 10px;
  background: #FFF;
  color: var(--ink);
  border: 3px solid var(--ink);
  border-radius: 999px;
  padding: 5px 14px;
  font-family: var(--font-display);
  font-weight: 900;
  font-size: 0.92rem;
  box-shadow: 0 3px 0 var(--ink);
  z-index: 4;
  transform: rotate(3deg);
}

.page-text-wrap {
  background: #FFFFFF;
  border: 3px solid var(--ink);
  border-radius: 18px;
  padding: clamp(14px, 2.2vw, 22px);
  box-shadow: 0 4px 0 rgba(26, 10, 26, 0.12);
}
.page-text {
  margin: 0;
  font-size: clamp(1.12rem, 2.2vw, 1.32rem);
  line-height: 1.72;
  font-weight: 600;
  color: var(--ink);
}
.sentence {
  display: inline;
  padding: 2px 4px;
  border-radius: 8px;
  /* Highlighter-pen sweep: the marker grows left→right when a sentence becomes active */
  background-image: linear-gradient(#FFE566, #FFE566);
  background-repeat: no-repeat;
  background-position: 0 0;
  background-size: 0% 100%;
  transition: background-size 0.5s ease, box-shadow 0.25s ease;
  -webkit-box-decoration-break: clone;
  box-decoration-break: clone;
}
.sentence.sent-active {
  background-size: 100% 100%;
  box-shadow: 0 2px 0 rgba(26, 10, 26, 0.18);
}

/* Tap page card play shortcut */
.page-play-chip {
  margin-top: 12px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: var(--card-accent, #FFD93D);
  color: var(--ink);
  border: 2.5px solid var(--ink);
  border-radius: 999px;
  padding: 6px 14px;
  min-height: 44px;
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 0.92rem;
  cursor: pointer;
  box-shadow: 0 3px 0 var(--ink);
  transition: transform 0.12s ease;
}
.page-play-chip:active { transform: translateY(2px); box-shadow: 0 1px 0 var(--ink); }
@media (hover: hover) {
  .page-play-chip:hover { transform: translateY(-2px) rotate(-1deg); }
}
.page-card.is-current .page-play-chip { animation: chipNudge 3.2s ease-in-out 1.2s infinite; }
@keyframes chipNudge {
  0%, 82%, 100% { transform: none; }
  86% { transform: translateY(-3px) rotate(-2deg); }
  92% { transform: translateY(0) rotate(2deg); }
}

/* === VIDEO MONTAGE SECTION === */
.video-montage {
  background: linear-gradient(135deg, #1E1338 0%, #341E5C 100%);
  color: #FFF;
  border: 4px solid var(--gold);
  border-radius: var(--radius);
  padding: clamp(18px, 3vw, 28px);
  margin: 26px 0;
  box-shadow: 0 8px 0 var(--ink);
  text-align: center;
}
.video-montage.in-view { animation: goldGlow 3s ease-in-out 0.6s infinite; }
@keyframes goldGlow {
  0%, 100% { box-shadow: 0 8px 0 var(--ink), 0 0 0 rgba(255, 217, 61, 0); }
  50% { box-shadow: 0 8px 0 var(--ink), 0 0 28px rgba(255, 217, 61, 0.55); }
}
.video-montage__title {
  font-family: var(--font-display);
  margin: 0 0 8px;
  color: var(--gold);
  font-size: clamp(1.35rem, 3.2vw, 1.85rem);
  font-weight: 900;
}
.video-montage__sub {
  margin: 0 0 16px;
  color: rgba(255, 255, 255, 0.9);
  font-size: 1rem;
}
.video-montage__actions {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 12px;
}
.video-player {
  width: 100%;
  max-width: 720px;
  margin: 18px auto 0;
  border: 3px solid var(--gold);
  border-radius: 16px;
  background: #000;
  display: none;
}
.video-player.open { display: block; }

/* === CELEBRATORY END / REWARD CARD === */
.end-card {
  background: linear-gradient(135deg, #FFD93D 0%, #FFAE6D 48%, #FF78A8 100%);
  border: 4px solid var(--ink);
  border-radius: var(--radius);
  padding: clamp(22px, 4vw, 36px) clamp(16px, 3vw, 28px);
  margin: 26px 0;
  text-align: center;
  box-shadow: 0 8px 0 var(--ink), 0 18px 40px rgba(0, 0, 0, 0.22);
  position: relative;
  overflow: hidden;
}
.end-card.celebrating { animation: endPop 0.55s cubic-bezier(0.2, 1.3, 0.4, 1); }
@keyframes endPop {
  0% { transform: scale(0.92); }
  60% { transform: scale(1.03); }
  100% { transform: scale(1); }
}
.end-card__badge {
  display: inline-block;
  background: var(--ink);
  color: var(--gold);
  border-radius: 999px;
  padding: 5px 16px;
  font-family: var(--font-display);
  font-weight: 900;
  font-size: 0.9rem;
  letter-spacing: 0.04em;
  margin-bottom: 10px;
  position: relative;
  overflow: hidden;
}
.end-card__badge::after {
  content: "";
  position: absolute;
  top: 0;
  bottom: 0;
  left: -60%;
  width: 40%;
  background: linear-gradient(100deg, transparent, rgba(255, 255, 255, 0.55), transparent);
  transform: skewX(-18deg);
  animation: badgeShine 3.4s ease-in-out 1s infinite;
}
@keyframes badgeShine {
  0%, 60% { left: -60%; }
  100% { left: 130%; }
}
.end-card h2 {
  font-family: var(--font-display);
  margin: 0 0 8px;
  font-size: clamp(1.6rem, 4.2vw, 2.35rem);
  font-weight: 900;
  color: var(--ink);
  text-shadow: 0 2px 0 rgba(255,255,255,0.8);
}
.end-card p {
  margin: 0 auto 14px;
  max-width: 520px;
  font-size: 1.08rem;
  font-weight: 700;
  color: var(--ink);
}

.sticker-wrap {
  display: flex;
  justify-content: center;
  margin: 14px 0 18px;
}
/* Outer .sticker carries the drag translate (inline style); the inner .sticker-float carries
   the idle float animation — keeping them on separate elements stops the CSS animation from
   overriding the drag transform. */
.sticker {
  width: 168px;
  height: 168px;
  cursor: grab;
  user-select: none;
  -webkit-user-select: none;
  touch-action: none;
  position: relative;
  z-index: 3;
  transition: transform 0.35s cubic-bezier(0.2, 1.4, 0.4, 1);
}
.sticker.dragging { cursor: grabbing; transition: none; }
.sticker-float {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  filter: drop-shadow(0 6px 0 rgba(26, 10, 26, 0.28));
  animation: stickerFloat 3.4s ease-in-out infinite;
}
.sticker-float svg { width: 100%; height: 100%; }
.end-card.in-view .sticker-float {
  animation: medalIn 0.9s cubic-bezier(0.2, 1.4, 0.4, 1) 0.25s both, stickerFloat 3.4s ease-in-out 1.15s infinite;
}
.sticker.dragging .sticker-float { animation-play-state: paused; filter: drop-shadow(0 14px 6px rgba(26, 10, 26, 0.3)); }
@keyframes stickerFloat {
  0%, 100% { transform: translateY(0) rotate(-3deg); }
  50% { transform: translateY(-8px) rotate(3deg); }
}
@keyframes medalIn {
  0% { opacity: 0; transform: scale(0.2) rotate(-300deg); }
  70% { opacity: 1; transform: scale(1.12) rotate(8deg); }
  100% { opacity: 1; transform: translateY(0) rotate(-3deg); }
}

.cta-btn {
  background: #FFF;
  border: 3.5px solid var(--ink);
  color: var(--ink);
  font-family: var(--font-display);
  font-weight: 900;
  font-size: 1.02rem;
  padding: 12px 24px;
  border-radius: 999px;
  cursor: pointer;
  box-shadow: 0 5px 0 var(--ink);
  min-height: 52px;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  transition: transform 0.12s ease, background 0.15s ease;
}
.cta-btn--primary { background: var(--gold); }
@media (hover: hover) {
  .cta-btn:hover { background: var(--gold); transform: translateY(-2px); }
  .cta-btn--primary:hover { background: #FFE673; }
}
.end-card.in-view .end-card__actions > * { animation: riseIn 0.5s ease-out backwards; }
.end-card.in-view .end-card__actions > :nth-child(1) { animation-delay: 0.3s; }
.end-card.in-view .end-card__actions > :nth-child(2) { animation-delay: 0.38s; }
.end-card.in-view .end-card__actions > :nth-child(3) { animation-delay: 0.46s; }
.cta-btn:active { transform: translateY(3px); box-shadow: 0 2px 0 var(--ink); }
.cta-btn:focus-visible { outline: 4px solid var(--sky); outline-offset: 3px; }

.end-card__actions {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 12px;
}

.confetti {
  position: fixed;
  inset: 0;
  pointer-events: none;
  z-index: 9999;
  overflow: hidden;
}
.confetti span {
  position: absolute;
  top: -20px;
  width: 12px;
  height: 12px;
  animation: confettiFall 2.8s cubic-bezier(0.3, 0.1, 0.6, 1) forwards;
}
@keyframes confettiFall {
  0% { transform: translate(0, 0) rotate(0deg); opacity: 1; }
  35% { transform: translate(var(--drift, 0px), 36vh) rotate(260deg); opacity: 1; }
  70% { transform: translate(calc(var(--drift, 0px) * -0.6), 72vh) rotate(520deg); opacity: 1; }
  100% { transform: translate(calc(var(--drift, 0px) * 0.4), 108vh) rotate(720deg); opacity: 0; }
}

/* === SINGLE-ROW ALWAYS-VISIBLE BOTTOM PLAYER BAR === */
.bottom-bar {
  position: fixed;
  bottom: 0;
  left: 0;
  right: 0;
  z-index: 50;
  background: rgba(255, 255, 255, 0.96);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-top: 3.5px solid var(--ink);
  box-shadow: 0 -4px 18px rgba(0, 0, 0, 0.14);
  padding: 8px 12px calc(8px + env(safe-area-inset-bottom, 0px));
  padding-left: max(12px, env(safe-area-inset-left, 0px));
  padding-right: max(12px, env(safe-area-inset-right, 0px));
}
.bottom-bar__inner {
  max-width: 920px;
  margin: 0 auto;
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: nowrap;
}
.pn {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
}
.pn button {
  width: 46px;
  height: 46px;
  border-radius: 50%;
  border: 3px solid var(--ink);
  background: #FFF;
  color: var(--ink);
  font-size: 1.15rem;
  font-weight: 900;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 3px 0 var(--ink);
  transition: transform 0.12s ease, background 0.15s ease;
}
@media (hover: hover) {
  .pn button:hover:not(:disabled) { background: var(--gold); }
}
.pn button:active:not(:disabled) { transform: translateY(2px); box-shadow: 0 1px 0 var(--ink); }
.pn button:disabled { opacity: 0.35; cursor: not-allowed; box-shadow: none; }

.audio-bar {
  display: flex;
  align-items: center;
  gap: 10px;
  flex: 1 1 auto;
  min-width: 0;
}
.play-btn {
  width: 54px;
  height: 54px;
  min-width: 54px;
  border-radius: 50%;
  border: 3.5px solid var(--ink);
  background: var(--gold);
  color: var(--ink);
  font-size: 1.35rem;
  font-weight: 900;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 4px 0 var(--ink);
  transition: transform 0.12s ease, background 0.15s ease;
  flex-shrink: 0;
  position: relative;
}
.play-btn[data-state="playing"] { background: var(--mint); }
.play-btn:active { transform: translateY(2px); box-shadow: 0 1px 0 var(--ink); }
.play-btn[data-state="playing"]::after {
  content: "";
  position: absolute;
  inset: -7px;
  border-radius: 50%;
  border: 3px solid var(--mint);
  pointer-events: none;
  animation: playPulse 1.5s ease-out infinite;
}
@keyframes playPulse {
  0% { transform: scale(0.85); opacity: 0.9; }
  100% { transform: scale(1.3); opacity: 0; }
}

/* Progress: the outer element is a 44px-tall touch/keyboard slider; the inner track is the visual bar */
.progress {
  flex: 1 1 auto;
  min-width: 60px;
  height: 44px;
  display: flex;
  align-items: center;
  cursor: pointer;
  touch-action: none;
  position: relative;
  outline: none;
}
.progress-track {
  flex: 1 1 auto;
  height: 16px;
  background: #EDE4F0;
  border: 2.5px solid var(--ink);
  border-radius: 999px;
  overflow: hidden;
  position: relative;
}
.progress:focus-visible .progress-track { outline: 3px solid var(--sky); outline-offset: 3px; }
.progress-bar {
  height: 100%;
  width: 0%;
  background: linear-gradient(90deg, var(--coral), var(--gold));
  border-radius: 999px;
  transition: width 0.1s linear;
}
.bottom-bar.is-playing .progress-bar {
  background:
    repeating-linear-gradient(-45deg, rgba(255,255,255,0.28) 0 8px, transparent 8px 16px),
    linear-gradient(90deg, var(--coral), var(--gold));
  background-size: 22.6px 22.6px, 100% 100%;
  animation: barStripes 0.9s linear infinite;
}
@keyframes barStripes {
  from { background-position: 0 0, 0 0; }
  to { background-position: 22.6px 0, 0 0; }
}
.time-readout {
  font-variant-numeric: tabular-nums;
  font-family: var(--font-display);
  font-size: 0.86rem;
  font-weight: 800;
  color: var(--ink-soft);
  white-space: nowrap;
  flex-shrink: 0;
}

.music-btn {
  min-width: 48px;
  height: 48px;
  padding: 0 14px;
  border-radius: 999px;
  border: 3px solid var(--ink);
  background: #FFF;
  color: var(--ink);
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 0.95rem;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  box-shadow: 0 3px 0 var(--ink);
  flex-shrink: 0;
  white-space: nowrap;
}
.music-btn.active { background: var(--violet); color: #FFF; }
.music-icon { display: inline-block; }
.music-btn.active .music-icon { animation: noteBob 0.9s ease-in-out infinite alternate; }
@keyframes noteBob {
  0% { transform: translateY(1px) rotate(-10deg); }
  100% { transform: translateY(-3px) rotate(10deg); }
}
.music-btn:active { transform: translateY(2px); box-shadow: 0 1px 0 var(--ink); }

.pn button:focus-visible, .play-btn:focus-visible, .music-btn:focus-visible {
  outline: 3px solid var(--sky);
  outline-offset: 2px;
}

/* === MOBILE REFINEMENTS (<= 680px) === */
@media (max-width: 680px) {
  :root { --rail-w: 44px; --bar-h: 72px; }
  .stage {
    padding: 12px calc(var(--rail-w) + 14px) calc(var(--bar-h) + 28px + env(safe-area-inset-bottom, 0px)) 10px;
  }
  .side-rail { right: 5px; padding: 4px 3px; }
  .side-rail-btn { width: 32px; height: 32px; font-size: 0.74rem; }
  .cover-logo-wrap, .cover-logo-btn { width: 128px; height: 128px; }
  .cover-flame { width: 148px; height: 108px; }
  .time-readout { display: none; }
  .music-btn { width: 48px; padding: 0; border-radius: 50%; }
  .music-btn .music-label { display: none; }
  .pn button { width: 44px; height: 44px; }
  .play-btn { width: 52px; height: 52px; min-width: 52px; }
  .bottom-bar__inner { gap: 7px; }
}

/* Phones: tighter card padding so illustrations get more width */
@media (max-width: 480px) {
  .page-card { padding: 10px; gap: 12px; }
  .page-text-wrap { padding: 12px 12px 14px; }
  .page-illustration-wrap { border-radius: 14px; }
}

/* Very small phones (<= 375px) */
@media (max-width: 375px) {
  .cover-toggles { gap: 8px; }
  .mode-btn, .lang-btn { padding: 8px 11px; font-size: 0.88rem; }
  .bottom-bar { padding-left: 8px; padding-right: 8px; }
  .pn { gap: 4px; }
}

/* Phones in landscape (short viewports): picture-book spread, compact cover & bar,
   two-column page rail that fits above the player bar */
@media (orientation: landscape) and (max-height: 540px) and (min-width: 560px) {
  :root { --rail-w: 76px; --bar-h: 60px; }
  .stage { padding-top: 10px; padding-bottom: calc(var(--bar-h) + 24px + env(safe-area-inset-bottom, 0px)); }
  .cover { padding: 12px 16px 16px; margin-bottom: 16px; }
  .cover-logo-wrap, .cover-logo-btn { width: 96px; height: 96px; }
  .cover-logo-wrap { margin-bottom: 8px; }
  .cover-flame { width: 128px; height: 90px; }
  .cover h1 { font-size: 1.45rem; }
  .cover-toggles { margin-top: 10px; }
  .page-card {
    grid-template-columns: minmax(0, 1.05fr) minmax(0, 1fr);
    padding: 12px;
    gap: 12px;
    align-items: start;
    scroll-margin-top: 8px;
  }
  .page-illustration-wrap { max-height: calc(100dvh - var(--bar-h) - 48px); }
  .page-text { font-size: 1.02rem; line-height: 1.55; }
  .page-text-wrap { padding: 12px; }
  .page-play-chip { margin-top: 8px; }
  .bottom-bar { padding-top: 5px; padding-bottom: calc(5px + env(safe-area-inset-bottom, 0px)); }
  .play-btn { width: 46px; height: 46px; min-width: 46px; }
  .music-btn { height: 44px; }
  .side-rail {
    top: calc((100dvh - var(--bar-h)) / 2);
    max-height: calc(100dvh - var(--bar-h) - 20px);
    border-radius: 22px;
    padding: 5px;
  }
  .side-rail__buttons { display: grid; grid-template-columns: repeat(2, 30px); gap: 4px; }
  .side-rail-btn { width: 30px; height: 30px; font-size: 0.72rem; }
  .sticker { width: 124px; height: 124px; }
  .end-card h2 { font-size: 1.5rem; }
}

/* Large desktops: use the extra width for bigger illustrations */
@media (min-width: 1360px) {
  .stage { max-width: 1160px; }
  .bottom-bar__inner { max-width: 1040px; }
}

/* === ACCESSIBILITY, HIGH CONTRAST & PRINT === */
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation: none !important; transition: none !important; }
  html { scroll-behavior: auto; }
}

@media (prefers-contrast: more) {
  .page-card, .cover, .end-card, .bottom-bar, .side-rail { border-width: 4px; }
  .sentence.sent-active { background: #FFD400; outline: 2px solid #000; }
}

@media print {
  body { background: #FFF !important; }
  .side-rail, .bottom-bar, .skip-link, .starfield, .cloud-sweep, .cloud-puffs, .overlay-light-leak,
  .confetti, .page-play-chip, .cover-toggles, .video-montage, .shelf-pill, .tap-fire-hint {
    display: none !important;
  }
  *, *::before, *::after { animation: none !important; transition: none !important; }
  .page-card, .end-card, .page-text-wrap { opacity: 1 !important; transform: none !important; }
  .stage { padding: 0; max-width: 100%; }
  .page-card {
    box-shadow: none !important;
    border: 2px solid #333;
    break-after: page;
    page-break-after: always;
    grid-template-columns: 1fr;
  }
}
"""

BOOK_JS = r"""
(function () {
  'use strict';

  const STORY = window.__STORY__;
  const PAGE_COUNT = STORY.page_count;
  const $ = (id) => document.getElementById(id);

  let cur = 1;
  let curLang = STORY.default_lang || 'pt';
  let mode = 'read-to-me';
  let musicOn = false;
  let curTrack = 0;
  let lastSentIdx = -1;
  let programmaticScrollUntil = 0;
  let advanceTimer = null;
  const completedSet = new Set();
  const REDUCED_MOTION = !!(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches);
  const SCROLL_BEHAVIOR = REDUCED_MOTION ? 'auto' : 'smooth';

  const audio = $('narration');
  const musicAudio = $('music');
  const playBtn = $('play-btn');
  const prevBtn = $('prev-btn');
  const nextBtn = $('next-btn');
  const musicBtn = $('music-btn');
  const progressWrap = $('progress-wrap');
  const progressBar = $('progress-bar');
  const timeEl = $('time-readout');
  const pages = Array.from(document.querySelectorAll('article.page-card'));
  const dots = Array.from(document.querySelectorAll('.side-rail-btn'));
  const starfield = $('starfield');
  const cloudSweep = $('cloud-sweep');
  const cloudPuffs = $('cloud-puffs');
  const bottomBar = document.querySelector('.bottom-bar');
  const coverEl = $('cover');
  const coverLogoBtn = $('cover-logo-btn');
  const videoBtn = $('video-btn');
  const videoFrame = $('video-frame');
  const endCard = $('reward');
  let sentenceSpans = pages.map((p) => Array.from(p.querySelectorAll('.sentence')));

  const I18N = {
    pt: {
      read_to_me: 'Lê-me',
      let_me_read: 'Eu leio',
      prev: 'Página anterior',
      next: 'Próxima página',
      play_label: 'Tocar ou pausar narração',
      progress_label: 'Progresso da narração',
      music_on: 'Música',
      music_off: 'Sem música',
      music_aria: 'Ativar ou desativar música de fundo',
      listen_page: '🔊 Ouvir página',
      tap_fire: '🔥 Toca na Estrela!',
      watch_video: '▶ Ver a Estrela em movimento',
      hide_video: '▲ Esconder vídeo',
      video_title: '★ Vídeo: a Estrela em movimento! ★',
      video_sub: 'Carrega no botão para ver a Estrela a voar pela cidade dos comboios.',
      end_badge: '★ MISSÃO CUMPRIDA ★',
      finish_title: 'Acabaste a história!',
      finish_text: 'Parabéns, pequeno explorador! Arrasta a estrela dourada ou lê a aventura outra vez.',
      read_again: '▶ Ler de novo',
      celebrate: '🎉 Celebrar!',
      back: '↩ Prateleira',
      back_full: '↩ Voltar à prateleira',
      age_prefix: 'Idades',
      rail_label: 'Seletor rápido de página',
      rail_btn: 'Ir para página {p}',
      page_num: 'Página {p} de {n}',
      img_alt: 'Ilustração da página {p}',
      sticker_hint: 'Arrasta a estrela!',
      player_region: 'Controlo de narração',
      nav_group: 'Navegação entre páginas',
      mode_group: 'Modo de leitura',
      lang_group: 'Idioma',
      skip: 'Saltar para a história',
    },
    en: {
      read_to_me: 'Read to me',
      let_me_read: 'I read',
      prev: 'Previous page',
      next: 'Next page',
      play_label: 'Play or pause narration',
      progress_label: 'Narration progress',
      music_on: 'Music',
      music_off: 'Mute',
      music_aria: 'Toggle background music',
      listen_page: '🔊 Listen',
      tap_fire: '🔥 Tap Estrela!',
      watch_video: '▶ Watch Estrela in motion',
      hide_video: '▲ Hide video',
      video_title: '★ Video: Estrela in motion! ★',
      video_sub: 'Tap the button to watch Estrela soar above the city of trains.',
      end_badge: '★ STORY COMPLETE ★',
      finish_title: 'You finished the story!',
      finish_text: 'Well done, little explorer! Drag the golden star or read the adventure again.',
      read_again: '▶ Read again',
      celebrate: '🎉 Celebrate!',
      back: '↩ Shelf',
      back_full: '↩ Back to shelf',
      age_prefix: 'Ages',
      rail_label: 'Quick page selector',
      rail_btn: 'Go to page {p}',
      page_num: 'Page {p} of {n}',
      img_alt: 'Illustration for page {p}',
      sticker_hint: 'Drag the star!',
      player_region: 'Narration controls',
      nav_group: 'Page navigation',
      mode_group: 'Reading mode',
      lang_group: 'Language',
      skip: 'Skip to the story',
    },
    de: {
      read_to_me: 'Lies mir vor',
      let_me_read: 'Ich lese',
      prev: 'Vorherige Seite',
      next: 'Nächste Seite',
      play_label: 'Vorlesung abspielen oder pausieren',
      progress_label: 'Vorlesungsfortschritt',
      music_on: 'Musik',
      music_off: 'Stumm',
      music_aria: 'Hintergrundmusik umschalten',
      listen_page: '🔊 Anhören',
      tap_fire: '🔥 Tippe auf Estrela!',
      watch_video: '▶ Estrela in Bewegung ansehen',
      hide_video: '▲ Video ausblenden',
      video_title: '★ Video: Estrela in Bewegung! ★',
      video_sub: 'Tippe auf den Knopf, um Estrela über die Zugstadt fliegen zu sehen.',
      end_badge: '★ GESCHICHTE GESCHAFFT ★',
      finish_title: 'Du hast die Geschichte beendet!',
      finish_text: 'Super gemacht, kleiner Entdecker! Zieh den goldenen Stern oder lies noch einmal.',
      read_again: '▶ Noch einmal lesen',
      celebrate: '🎉 Feiern!',
      back: '↩ Regal',
      back_full: '↩ Zurück zum Regal',
      age_prefix: 'Alter',
      rail_label: 'Seitenauswahl',
      rail_btn: 'Gehe zu Seite {p}',
      page_num: 'Seite {p} von {n}',
      img_alt: 'Illustration zu Seite {p}',
      sticker_hint: 'Zieh den Stern!',
      player_region: 'Vorlesungssteuerung',
      nav_group: 'Seitennavigation',
      mode_group: 'Lesemodus',
      lang_group: 'Sprache',
      skip: 'Zur Geschichte springen',
    },
  };

  function dict() { return I18N[curLang] || I18N.pt; }

  // Gentle Web Audio SFX (zero external files)
  let sfxCtx = null;
  function playSfx(kind) {
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!sfxCtx) sfxCtx = new AC();
      if (sfxCtx.state === 'suspended') sfxCtx.resume().catch(() => {});
      const now = sfxCtx.currentTime;
      const notes = kind === 'complete' ? [523.25, 659.25, 783.99, 1046.5]
                  : kind === 'fire' ? [220, 330, 440]
                  : [587.33, 880];
      notes.forEach((freq, i) => {
        const osc = sfxCtx.createOscillator();
        const gain = sfxCtx.createGain();
        osc.type = kind === 'fire' ? 'triangle' : 'sine';
        osc.frequency.setValueAtTime(freq, now + i * 0.08);
        gain.gain.setValueAtTime(0.0001, now + i * 0.08);
        gain.gain.exponentialRampToValueAtTime(0.06, now + i * 0.08 + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + i * 0.08 + 0.24);
        osc.connect(gain);
        gain.connect(sfxCtx.destination);
        osc.start(now + i * 0.08);
        osc.stop(now + i * 0.08 + 0.26);
      });
    } catch (_) {}
  }

  function fmtTime(sec) {
    if (!isFinite(sec) || sec < 0) return '0:00';
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    return m + ':' + String(s).padStart(2, '0');
  }

  function getPageAudio(p) {
    return (STORY.audio[curLang] && STORY.audio[curLang][String(p)]) ||
           (STORY.audio.pt && STORY.audio.pt[String(p)]) || '';
  }

  function getPageText(p) {
    const key = 'page_' + String(p).padStart(2, '0');
    return (STORY.narratives[curLang] && STORY.narratives[curLang][key]) ||
           (STORY.narratives.pt && STORY.narratives.pt[key]) || '';
  }

  function getPageBubble(p) {
    const b = STORY.bubbles[curLang] || STORY.bubbles.pt || {};
    return b[String(p)] || '';
  }

  // Build singleton twinkling starfield once
  function initStarfield() {
    if (!starfield || starfield.childElementCount > 0) return;
    const frag = document.createDocumentFragment();
    for (let i = 0; i < 65; i++) {
      const s = document.createElement('div');
      s.className = 'star' + (i % 7 === 0 ? ' xl' : i % 3 === 0 ? ' lg' : '');
      s.style.top = ((i * 19.3) % 85) + '%';
      s.style.left = ((i * 37.7) % 98) + '%';
      s.style.animationDelay = ((i % 9) * 0.35) + 's';
      s.style.animationDuration = (2.2 + (i % 4) * 0.6) + 's';
      frag.appendChild(s);
    }
    for (let k = 0; k < 2; k++) {
      const shoot = document.createElement('span');
      shoot.className = 'shooting-star';
      frag.appendChild(shoot);
    }
    starfield.appendChild(frag);
  }

  const BG_CLASSES = Array.from({ length: 10 }, (_, i) => 'page-bg-' + (i + 1));
  function applySkyForPage(p) {
    const clamped = Math.max(1, Math.min(10, Math.round((p / PAGE_COUNT) * 10)));
    document.body.classList.remove(...BG_CLASSES);
    document.body.classList.add('page-bg-' + clamped);
    if (starfield) starfield.classList.toggle('visible', clamped >= 8);
    if (cloudSweep) cloudSweep.classList.toggle('visible', clamped >= 5 && clamped <= 7);
    if (cloudPuffs) cloudPuffs.classList.toggle('visible', clamped <= 5);
  }

  function highlightSentence(pageNum, sentIdx) {
    const targetIdx = pageNum - 1;
    sentenceSpans.forEach((arr, pi) => {
      arr.forEach((el, si) => {
        el.classList.toggle('sent-active', mode === 'read-to-me' && pi === targetIdx && si === sentIdx);
      });
    });
  }

  function updateProgressUI(pct, elapsed, duration) {
    const clamped = Math.max(0, Math.min(100, pct));
    if (progressBar) progressBar.style.width = clamped + '%';
    const readout = fmtTime(elapsed) + ' / ' + fmtTime(duration);
    if (progressWrap) {
      progressWrap.setAttribute('aria-valuenow', String(Math.round(clamped)));
      progressWrap.setAttribute('aria-valuetext', readout);
    }
    if (timeEl) timeEl.textContent = readout;
  }

  function setPlayBtnState(playing) {
    if (bottomBar) bottomBar.classList.toggle('is-playing', playing);
    if (!playBtn) return;
    playBtn.textContent = playing ? '❚❚' : '▶';
    playBtn.dataset.state = playing ? 'playing' : 'paused';
  }

  function cancelAutoAdvance() {
    if (advanceTimer) { clearTimeout(advanceTimer); advanceTimer = null; }
  }

  function markInView(el) {
    if (el && !el.classList.contains('in-view')) el.classList.add('in-view');
  }

  function playArrive(card) {
    if (!card || REDUCED_MOTION) return;
    card.classList.remove('arrive');
    void card.offsetWidth;
    card.classList.add('arrive');
  }

  function updateActiveIndicators(p) {
    dots.forEach((d, i) => {
      const isCur = (i + 1) === p;
      d.classList.toggle('active', isCur);
      d.setAttribute('aria-current', isCur ? 'true' : 'false');
      d.setAttribute('data-done', completedSet.has(i + 1) ? '1' : '0');
    });
    pages.forEach((card, i) => card.classList.toggle('is-current', (i + 1) === p));
    if (prevBtn) prevBtn.disabled = (p <= 1);
    if (nextBtn) nextBtn.disabled = (p >= PAGE_COUNT);
    applySkyForPage(p);
  }

  function loadPageAudio(p) {
    const src = getPageAudio(p);
    if (audio && src && audio.dataset.loadedKey !== (curLang + ':' + p)) {
      audio.src = src;
      audio.dataset.loadedKey = curLang + ':' + p;
      audio.currentTime = 0;
    }
  }

  function goToPage(p, opts) {
    const options = opts || {};
    if (p < 1 || p > PAGE_COUNT) return;
    cur = p;
    lastSentIdx = -1;
    updateActiveIndicators(p);
    highlightSentence(p, 0);
    loadPageAudio(p);
    updateProgressUI(0, 0, audio && isFinite(audio.duration) ? audio.duration : 0);

    const card = pages[p - 1];
    markInView(card);
    if (options.scroll !== false && card) {
      programmaticScrollUntil = Date.now() + 900;
      card.scrollIntoView({ behavior: SCROLL_BEHAVIOR, block: 'center' });
      playArrive(card);
    }
    if (options.autoplay && audio) {
      audio.play().then(() => {
        setPlayBtnState(true);
      }).catch(() => {
        setPlayBtnState(false);
      });
    }
  }

  function stopNarration() {
    cancelAutoAdvance();
    if (audio && !audio.paused) audio.pause();
    setPlayBtnState(false);
  }

  function splitJsSentences(text) {
    const raw = text.trim().split(/(?<=[.!?…»"])\s+/).filter(Boolean);
    const out = [];
    for (const part of raw) {
      if (out.length && part.length <= 3) out[out.length - 1] += ' ' + part;
      else out.push(part);
    }
    return out;
  }

  function applyLanguage(lang) {
    curLang = lang;
    stopNarration();
    document.documentElement.lang = lang === 'pt' ? 'pt-PT' : lang;
    const d = dict();

    const titleEl = $('title');
    if (titleEl) titleEl.textContent = (STORY.titles && STORY.titles[lang]) || STORY.title;
    document.title = (STORY.titles && STORY.titles[lang]) || STORY.title;

    const subEl = $('subtitle');
    if (subEl) subEl.textContent = (STORY.subtitles && STORY.subtitles[lang]) || '';

    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      if (d[key] !== undefined) el.textContent = d[key];
    });
    document.querySelectorAll('[data-i18n-aria]').forEach((el) => {
      const key = el.getAttribute('data-i18n-aria');
      if (key === 'rail_btn') {
        const p = el.getAttribute('data-page-target') || '';
        el.setAttribute('aria-label', d.rail_btn.replace('{p}', p));
      } else if (key === 'page_num') {
        const p = el.getAttribute('data-page-num') || '';
        el.setAttribute('aria-label', d.page_num.replace('{p}', p).replace('{n}', String(PAGE_COUNT)));
      } else if (d[key] !== undefined) {
        el.setAttribute('aria-label', d[key]);
      }
    });
    const stickerEl = $('sticker');
    if (stickerEl) stickerEl.setAttribute('title', d.sticker_hint);

    // Update page paragraphs & comic bubbles
    pages.forEach((card, i) => {
      const pNum = i + 1;
      const txtEl = card.querySelector('.page-text');
      if (txtEl) {
        const sents = splitJsSentences(getPageText(pNum));
        txtEl.textContent = '';
        sents.forEach((s, j) => {
          const span = document.createElement('span');
          span.className = 'sentence';
          span.dataset.s = String(j);
          span.textContent = s;
          txtEl.appendChild(span);
          if (j < sents.length - 1) txtEl.appendChild(document.createTextNode(' '));
        });
      }
      const bubbleEl = card.querySelector('.comic-bubble');
      if (bubbleEl) bubbleEl.textContent = getPageBubble(pNum);
      const imgEl = card.querySelector('.page-illustration-img');
      if (imgEl && d.img_alt) imgEl.setAttribute('alt', d.img_alt.replace('{p}', String(pNum)));
    });
    sentenceSpans = pages.map((p) => Array.from(p.querySelectorAll('.sentence')));
    highlightSentence(cur, 0);

    // Update video button label if currently open
    if (videoBtn && videoFrame) {
      videoBtn.textContent = videoFrame.classList.contains('open') ? d.hide_video : d.watch_video;
    }
    updateMusicBtnUI();
    if (audio) {
      delete audio.dataset.loadedKey;
      loadPageAudio(cur);
    }
  }

  function updateMusicBtnUI() {
    if (!musicBtn) return;
    const d = dict();
    const icon = musicBtn.querySelector('.music-icon');
    const lbl = musicBtn.querySelector('.music-label');
    if (icon) icon.textContent = musicOn ? '🔊' : '🎵';
    if (lbl) lbl.textContent = musicOn ? d.music_off : d.music_on;
    musicBtn.classList.toggle('active', musicOn);
    musicBtn.setAttribute('aria-pressed', musicOn ? 'true' : 'false');
  }

  function triggerCelebration() {
    playSfx('complete');
    if (endCard) {
      endCard.classList.remove('celebrating');
      void endCard.offsetWidth;
      endCard.classList.add('celebrating');
    }
    const container = $('confetti');
    if (!container) return;
    container.textContent = '';
    const colors = ['#FF6B9D', '#FFD93D', '#6BCB77', '#4D96FF', '#FF9F5B', '#9D6BFF'];
    for (let i = 0; i < 80; i++) {
      const c = document.createElement('span');
      c.style.left = (Math.random() * 100) + 'vw';
      c.style.background = colors[i % colors.length];
      c.style.animationDelay = (Math.random() * 1.4) + 's';
      c.style.animationDuration = (2.1 + Math.random() * 1.6) + 's';
      c.style.borderRadius = i % 3 === 0 ? '50%' : '3px';
      if (i % 4 === 1) { c.style.width = '8px'; c.style.height = '16px'; }
      c.style.setProperty('--drift', Math.round((Math.random() - 0.5) * 140) + 'px');
      container.appendChild(c);
    }
    setTimeout(() => { container.textContent = ''; }, 5000);
  }

  // Audio events
  if (audio) {
    audio.addEventListener('loadedmetadata', () => {
      updateProgressUI(0, 0, audio.duration);
    });

    audio.addEventListener('timeupdate', () => {
      if (!audio.duration || !pages[cur - 1]) return;
      const elapsed = audio.currentTime;
      const progress = elapsed / audio.duration;
      updateProgressUI(progress * 100, elapsed, audio.duration);

      const sents = sentenceSpans[cur - 1];
      if (sents && sents.length && mode === 'read-to-me') {
        const idx = Math.min(Math.floor(progress * sents.length), sents.length - 1);
        if (idx !== lastSentIdx) {
          lastSentIdx = idx;
          highlightSentence(cur, idx);
        }
      }
    });

    // Keep the play button honest when the OS / headset / another app pauses audio
    audio.addEventListener('play', () => {
      setPlayBtnState(true);
      if (videoFrame && !videoFrame.paused) videoFrame.pause();
    });
    // Any external pause (OS, headset, another app) also cancels a pending read-to-me page turn.
    // Browsers fire 'pause' before 'ended', so this never cancels the timer 'ended' arms next.
    audio.addEventListener('pause', () => { setPlayBtnState(false); cancelAutoAdvance(); });

    audio.addEventListener('ended', () => {
      completedSet.add(cur);
      updateActiveIndicators(cur);
      updateProgressUI(100, audio.duration, audio.duration);
      setPlayBtnState(false);
      cancelAutoAdvance();

      if (cur < PAGE_COUNT && mode === 'read-to-me') {
        const next = cur + 1;
        advanceTimer = setTimeout(() => {
          advanceTimer = null;
          if (mode === 'read-to-me') goToPage(next, { scroll: true, autoplay: true });
        }, 650);
      } else if (cur === PAGE_COUNT) {
        markInView(endCard);
        triggerCelebration();
        if (endCard) {
          programmaticScrollUntil = Date.now() + 900;
          endCard.scrollIntoView({ behavior: SCROLL_BEHAVIOR, block: 'center' });
        }
      }
    });
  }

  // Player & navigation controls
  if (playBtn) {
    playBtn.addEventListener('click', () => {
      loadPageAudio(cur);
      if (audio.paused) {
        cancelAutoAdvance();
        audio.play().then(() => {
          setPlayBtnState(true);
          if (pages[cur - 1]) {
            programmaticScrollUntil = Date.now() + 900;
            pages[cur - 1].scrollIntoView({ behavior: SCROLL_BEHAVIOR, block: 'center' });
          }
        }).catch(() => setPlayBtnState(false));
      } else {
        stopNarration();
      }
    });
  }

  // Scrubbable progress slider: tap, drag (touch/mouse/pen) and keyboard (←/→ ±5 s, Home/End)
  if (progressWrap && audio) {
    const track = progressWrap.querySelector('.progress-track') || progressWrap;
    let scrubbing = false;
    const seekToClientX = (clientX) => {
      if (!audio.duration || !isFinite(audio.duration)) return;
      const rect = track.getBoundingClientRect();
      const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
      audio.currentTime = ratio * audio.duration;
      updateProgressUI(ratio * 100, audio.currentTime, audio.duration);
    };
    progressWrap.addEventListener('pointerdown', (e) => {
      scrubbing = true;
      try { progressWrap.setPointerCapture(e.pointerId); } catch (_) {}
      seekToClientX(e.clientX);
    });
    progressWrap.addEventListener('pointermove', (e) => { if (scrubbing) seekToClientX(e.clientX); });
    const endScrub = () => { scrubbing = false; };
    progressWrap.addEventListener('pointerup', endScrub);
    progressWrap.addEventListener('pointercancel', endScrub);
    progressWrap.addEventListener('keydown', (e) => {
      if (!audio.duration || !isFinite(audio.duration)) return;
      let t = null;
      if (e.key === 'ArrowRight' || e.key === 'ArrowUp') t = audio.currentTime + 5;
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') t = audio.currentTime - 5;
      else if (e.key === 'Home') t = 0;
      else if (e.key === 'End') t = audio.duration - 0.05;
      if (t === null) return;
      e.preventDefault();
      e.stopPropagation();
      audio.currentTime = Math.max(0, Math.min(audio.duration, t));
      updateProgressUI((audio.currentTime / audio.duration) * 100, audio.currentTime, audio.duration);
    });
  }

  if (prevBtn) prevBtn.addEventListener('click', () => { stopNarration(); playSfx('turn'); goToPage(cur - 1); });
  if (nextBtn) nextBtn.addEventListener('click', () => { stopNarration(); playSfx('turn'); goToPage(cur + 1); });
  dots.forEach((d, i) => d.addEventListener('click', () => { stopNarration(); playSfx('turn'); goToPage(i + 1); }));

  // Per-page quick listen button
  document.querySelectorAll('.page-play-chip').forEach((btn) => {
    btn.addEventListener('click', () => {
      const p = parseInt(btn.dataset.page, 10);
      if (!isNaN(p)) {
        stopNarration();
        goToPage(p, { scroll: false, autoplay: true });
      }
    });
  });

  // Mode toggle
  document.querySelectorAll('.mode-btn').forEach((b) => {
    b.addEventListener('click', () => {
      mode = b.dataset.mode;
      if (mode !== 'read-to-me') cancelAutoAdvance();
      document.querySelectorAll('.mode-btn').forEach((x) => {
        const active = x === b;
        x.classList.toggle('active', active);
        x.setAttribute('aria-pressed', active ? 'true' : 'false');
      });
      highlightSentence(cur, 0);
    });
  });

  // Language toggle
  document.querySelectorAll('.lang-btn').forEach((b) => {
    b.addEventListener('click', () => {
      const lang = b.dataset.lang;
      document.querySelectorAll('.lang-btn').forEach((x) => {
        const active = x === b;
        x.classList.toggle('active', active);
        x.setAttribute('aria-pressed', active ? 'true' : 'false');
      });
      applyLanguage(lang);
    });
  });

  // Cover dragon tap -> fire-breath animation + SFX
  if (coverLogoBtn && coverEl) {
    let fireTimer = null;
    coverLogoBtn.addEventListener('click', () => {
      playSfx('fire');
      coverEl.classList.remove('firing');
      void coverEl.offsetWidth;
      coverEl.classList.add('firing');
      clearTimeout(fireTimer);
      fireTimer = setTimeout(() => coverEl.classList.remove('firing'), 2400);
    });
  }

  // Video toggle
  if (videoBtn && videoFrame) {
    videoBtn.addEventListener('click', () => {
      const isOpen = videoFrame.classList.toggle('open');
      const d = dict();
      if (isOpen) {
        stopNarration();
        videoBtn.textContent = d.hide_video;
        videoFrame.play().catch(() => {});
        programmaticScrollUntil = Date.now() + 900;
        videoFrame.scrollIntoView({ behavior: SCROLL_BEHAVIOR, block: 'center' });
      } else {
        videoFrame.pause();
        videoBtn.textContent = d.watch_video;
      }
    });
  }

  // Background music
  if (musicAudio && STORY.music && STORY.music.length) {
    musicAudio.src = STORY.music[0];
    musicAudio.volume = 0.32;
    musicAudio.addEventListener('ended', () => {
      curTrack = (curTrack + 1) % STORY.music.length;
      musicAudio.src = STORY.music[curTrack];
      if (musicOn) musicAudio.play().catch(() => {});
    });
  } else if (musicBtn) {
    musicBtn.style.display = 'none';
  }
  if (musicBtn) {
    musicBtn.addEventListener('click', () => {
      if (!STORY.music || !STORY.music.length) return;
      musicOn = !musicOn;
      if (musicOn) musicAudio.play().catch(() => {});
      else musicAudio.pause();
      updateMusicBtnUI();
    });
  }

  // End card actions
  const readAgainBtn = $('read-again');
  if (readAgainBtn) {
    readAgainBtn.addEventListener('click', () => {
      stopNarration();
      completedSet.clear();
      goToPage(1, { scroll: true, autoplay: false });
    });
  }
  const celebrateBtn = $('celebrate-btn');
  if (celebrateBtn) {
    celebrateBtn.addEventListener('click', () => triggerCelebration());
  }

  // Draggable star sticker (outer element moves; inner .sticker-float keeps its idle animation)
  const sticker = $('sticker');
  if (sticker) {
    let dragging = false, ox = 0, oy = 0, dx = 0, dy = 0;
    const place = (scale) => {
      sticker.style.transform = `translate(${dx}px, ${dy}px)` + (scale ? ` scale(${scale})` : '');
    };
    sticker.addEventListener('pointerdown', (e) => {
      dragging = true;
      ox = e.clientX - dx;
      oy = e.clientY - dy;
      sticker.classList.add('dragging');
      try { sticker.setPointerCapture(e.pointerId); } catch (_) {}
      place(1.1);
    });
    sticker.addEventListener('pointermove', (e) => {
      if (!dragging) return;
      dx = e.clientX - ox;
      dy = e.clientY - oy;
      place(1.1);
    });
    const drop = () => {
      if (!dragging) return;
      dragging = false;
      sticker.classList.remove('dragging');
      place(0);
      playSfx('turn');
    };
    sticker.addEventListener('pointerup', drop);
    sticker.addEventListener('pointercancel', drop);
    // Double-tap / double-click sends the star home
    sticker.addEventListener('dblclick', () => { dx = 0; dy = 0; place(0); });
  }

  // Keyboard navigation (never hijack keys meant for a focused control)
  document.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const t = e.target;
    if (t && t.closest && t.closest('input, textarea, select, video, [contenteditable=""], [contenteditable="true"]')) return;
    const onControl = !!(t && t.closest && t.closest('button, a[href], [role="slider"]'));
    if (e.key === ' ' || e.key === 'k') {
      if (onControl && e.key === ' ') return;
      e.preventDefault();
      if (playBtn) playBtn.click();
    }
    else if (e.key === 'ArrowRight' || e.key === 'PageDown') { e.preventDefault(); stopNarration(); goToPage(cur + 1); }
    else if (e.key === 'ArrowLeft' || e.key === 'PageUp') { e.preventDefault(); stopNarration(); goToPage(cur - 1); }
    else if (e.key === 'Home') { e.preventDefault(); stopNarration(); goToPage(1); }
    else if (e.key === 'End') { e.preventDefault(); stopNarration(); goToPage(PAGE_COUNT); }
  });

  // Scroll-driven passive page & sky tracking via IntersectionObserver
  // IntersectionObserver only reports entries that *changed*, so keep the latest ratio of every
  // watched section and pick the most visible one overall. While narration is playing the
  // indicators stay on the page being read (scrolling around must not desync cur/prev/next).
  const vidSec = document.querySelector('.video-montage');
  if ('IntersectionObserver' in window) {
    const ratios = new Map();
    const obs = new IntersectionObserver((entries) => {
      for (const entry of entries) ratios.set(entry.target, entry.isIntersecting ? entry.intersectionRatio : 0);
      if (Date.now() < programmaticScrollUntil) return;
      if (audio && !audio.paused) return;
      let bestEl = null, bestRatio = 0;
      ratios.forEach((r, el) => { if (r > bestRatio) { bestRatio = r; bestEl = el; } });
      if (!bestEl) return;
      const pNum = (bestEl === endCard || bestEl === vidSec) ? PAGE_COUNT : parseInt(bestEl.dataset.page, 10);
      if (isNaN(pNum) || pNum === cur) return;
      cur = pNum;
      lastSentIdx = -1;
      loadPageAudio(cur);
      updateActiveIndicators(cur);
      highlightSentence(cur, 0);
    }, { rootMargin: '-25% 0px -45% 0px', threshold: [0, 0.15, 0.35, 0.6] });
    pages.forEach((p) => obs.observe(p));
    if (endCard) obs.observe(endCard);
    if (vidSec) obs.observe(vidSec);

    // One-shot scroll-reveal entrance animations
    const revealObs = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          markInView(entry.target);
          revealObs.unobserve(entry.target);
        }
      }
    }, { rootMargin: '0px 0px -8% 0px', threshold: 0.08 });
    pages.concat([vidSec, endCard].filter(Boolean)).forEach((el) => revealObs.observe(el));
    document.documentElement.classList.add('reveal-on');
  } else {
    pages.concat([vidSec, endCard].filter(Boolean)).forEach(markInView);
  }

  // Initialize
  initStarfield();
  applyLanguage(curLang);
  updateActiveIndicators(1);
  loadPageAudio(1);
})();
"""


def render_book_html(bundle: dict[str, Any], *, shelf_href: str = "../index.html") -> str:
    """Render a complete, autonomous single-file HTML storybook from ``bundle``."""
    page_count = bundle["page_count"]
    default_lang = bundle["default_lang"]
    title = html.escape(bundle["titles"].get(default_lang) or bundle["title"])
    subtitle = html.escape(bundle["subtitles"].get(default_lang, ""))
    desc = html.escape(bundle["narratives"][default_lang].get("page_01", "")[:160])
    age_band = html.escape(str(bundle.get("age_band", "5-7")))

    # Side rail buttons
    rail_btns = []
    for i in range(1, page_count + 1):
        rail_btns.append(
            f'<button class="side-rail-btn" type="button" data-page-target="{i}" '
            f'data-i18n-aria="rail_btn" aria-label="Ir para página {i}">{i:02d}</button>'
        )

    # Language buttons
    lang_btns = []
    for lang in bundle["languages"]:
        active_cls = " active" if lang == default_lang else ""
        pressed = "true" if lang == default_lang else "false"
        lang_btns.append(
            f'<button class="lang-btn{active_cls}" type="button" data-lang="{html.escape(lang)}" '
            f'aria-pressed="{pressed}">{html.escape(lang.upper())}</button>'
        )

    # Story pages
    page_cards = []
    for i in range(1, page_count + 1):
        pal = PAGE_PALETTES[(i - 1) % len(PAGE_PALETTES)]
        img_uri = bundle["images"][str(i)]
        text = bundle["narratives"][default_lang].get(f"page_{i:02d}", "")
        sents = split_sentences(text)
        sent_html = " ".join(
            f'<span class="sentence" data-s="{j}">{html.escape(s)}</span>'
            for j, s in enumerate(sents)
        )
        bubble_text = html.escape(
            (bundle["bubbles"].get(default_lang) or bundle["bubbles"].get("pt") or {}).get(str(i), "")
        )
        page_cards.append(
            f"""<article class="page-card" id="page-{i}" data-page="{i}" style="--card-bg:{pal['bg']};--card-accent:{pal['accent']};">
  <figure class="page-illustration-wrap" style="margin:0;">
    <img class="page-illustration-img" src="{img_uri}" alt="Ilustração da página {i}" decoding="async" loading="{'eager' if i <= 2 else 'lazy'}">
    <span class="overlay-light-leak" aria-hidden="true"></span>
    <span class="page-num-badge" data-i18n-aria="page_num" data-page-num="{i}" aria-label="Página {i} de {page_count}">{i}</span>
    <span class="comic-bubble" aria-hidden="true">{bubble_text}</span>
  </figure>
  <div class="page-text-wrap">
    <p class="page-text" id="page-text-{i}">{sent_html}</p>
    <button class="page-play-chip" type="button" data-page="{i}" data-i18n="listen_page">🔊 Ouvir página</button>
  </div>
</article>"""
        )

    # Video montage section (only if video exists)
    video_section = ""
    if bundle.get("video"):
        video_section = f"""
<section class="video-montage" aria-labelledby="video-heading">
  <h2 id="video-heading" class="video-montage__title" data-i18n="video_title">★ Vídeo: a Estrela em movimento! ★</h2>
  <p class="video-montage__sub" data-i18n="video_sub">Carrega no botão para ver a Estrela a voar pela cidade dos comboios.</p>
  <div class="video-montage__actions">
    <button id="video-btn" class="cta-btn cta-btn--primary" type="button" data-i18n="watch_video">▶ Ver a Estrela em movimento</button>
    <a href="{html.escape(shelf_href)}" class="cta-btn" data-i18n="back_full">↩ Voltar à prateleira</a>
  </div>
  <video id="video-frame" class="video-player" controls playsinline preload="none" poster="{bundle['video_poster']}">
    <source src="{bundle['video']}" type="video/mp4">
  </video>
</section>"""

    # Runtime JS bundle (deduplicated: images are already in DOM; JS stores text, audio, music, metadata)
    js_payload = {
        "slug": bundle["slug"],
        "title": bundle["title"],
        "titles": bundle["titles"],
        "subtitles": bundle["subtitles"],
        "default_lang": default_lang,
        "languages": bundle["languages"],
        "page_count": page_count,
        "narratives": bundle["narratives"],
        "audio": bundle["audio"],
        "music": bundle["music"],
        "bubbles": bundle["bubbles"],
    }

    return f"""<!DOCTYPE html>
<html lang="pt-PT">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="theme-color" content="#FFD93D">
<meta name="color-scheme" content="light">
<meta name="supported-color-schemes" content="light">
<title>{title}</title>
{favicon_link_tag()}
<!-- PWA-HEAD -->
<meta name="description" content="{desc}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta property="og:type" content="book">
<meta property="og:locale" content="pt_PT">
<style>{BOOK_CSS}</style>
<script>if ('IntersectionObserver' in window) document.documentElement.classList.add('reveal-on');</script>
</head>
<body class="page-bg-1">
<a href="#main" class="skip-link" data-i18n="skip">Saltar para a história</a>

<div class="sky-bg" aria-hidden="true"></div>
<div class="cloud-puffs visible" id="cloud-puffs" aria-hidden="true"><span></span><span></span><span></span></div>
<div class="starfield" id="starfield" aria-hidden="true"></div>
<div class="cloud-sweep" id="cloud-sweep" aria-hidden="true"></div>

<aside class="side-rail" id="side-rail" data-i18n-aria="rail_label" aria-label="Seletor rápido de página">
  <div class="side-rail__buttons">
    {"".join(rail_btns)}
  </div>
</aside>

<div class="stage">
  <header class="cover" id="cover" role="banner">
    <div class="cover-sparkles" aria-hidden="true"></div>
    <div class="cover-top-row">
      <a class="shelf-pill" href="{html.escape(shelf_href)}" data-i18n="back">↩ Prateleira</a>
      <span class="age-pill"><span data-i18n="age_prefix">Idades</span>&nbsp;{age_band}</span>
    </div>

    <div class="cover-logo-wrap">
      <div class="cover-flame" aria-hidden="true">
        <svg viewBox="0 0 240 165" xmlns="http://www.w3.org/2000/svg">
          <defs>
            <linearGradient id="pfFlameOuter" x1="0%" y1="50%" x2="100%" y2="50%">
              <stop offset="0%" stop-color="#FF3B00"/>
              <stop offset="45%" stop-color="#FF7A00"/>
              <stop offset="85%" stop-color="#FFD93D"/>
              <stop offset="100%" stop-color="#FFF6B3" stop-opacity="0"/>
            </linearGradient>
            <linearGradient id="pfFlameMid" x1="0%" y1="50%" x2="100%" y2="50%">
              <stop offset="0%" stop-color="#FFFDF0"/>
              <stop offset="35%" stop-color="#FFE652"/>
              <stop offset="80%" stop-color="#FF8C00"/>
              <stop offset="100%" stop-color="#FF4500" stop-opacity="0"/>
            </linearGradient>
          </defs>
          <path class="flame-outer" d="M 18 86 C 54 44, 118 18, 224 44 C 194 62, 186 70, 232 84 C 186 98, 198 110, 218 128 C 122 146, 56 126, 18 86 Z" fill="url(#pfFlameOuter)" stroke="#B82900" stroke-width="3" stroke-linejoin="round"/>
          <path class="flame-mid" d="M 24 86 C 56 58, 114 44, 188 64 C 166 76, 166 92, 188 106 C 114 124, 56 112, 24 86 Z" fill="url(#pfFlameMid)"/>
          <ellipse cx="64" cy="86" rx="34" ry="16" fill="#FFFFFF" opacity="0.92"/>
          <g class="flame-sparks">
            <circle cx="152" cy="40" r="5" fill="#FFF7B0"/>
            <circle cx="190" cy="54" r="4" fill="#FFD93D"/>
            <circle cx="176" cy="118" r="5" fill="#FF9F5B"/>
            <circle cx="212" cy="92" r="3.5" fill="#FFFFFF"/>
          </g>
        </svg>
      </div>
      <button id="cover-logo-btn" class="cover-logo-btn" type="button" aria-label="Estrela — tocar para soltar fogo mágico">
        <img src="{bundle['logo']}" alt="Estrela — capa">
      </button>
    </div>

    <div class="tap-fire-hint" data-i18n="tap_fire">🔥 Toca na Estrela!</div>
    <h1 id="title">{title}</h1>
    <p class="subtitle" id="subtitle">{subtitle}</p>

    <div class="cover-toggles">
      <div class="mode-toggle" role="group" data-i18n-aria="mode_group" aria-label="Modo de leitura">
        <button class="mode-btn active" type="button" data-mode="read-to-me" data-i18n="read_to_me" aria-pressed="true">Lê-me</button>
        <button class="mode-btn" type="button" data-mode="let-me-read" data-i18n="let_me_read" aria-pressed="false">Eu leio</button>
      </div>
      <div class="lang-toggle" role="group" data-i18n-aria="lang_group" aria-label="Idioma">
        {"".join(lang_btns)}
      </div>
    </div>
  </header>

  <main id="main" aria-labelledby="title">
    {"".join(page_cards)}
    {video_section}

    <section class="end-card" id="reward" aria-labelledby="end-heading">
      <div class="end-card__badge" data-i18n="end_badge">★ MISSÃO CUMPRIDA ★</div>
      <h2 id="end-heading" data-i18n="finish_title">Acabaste a história!</h2>
      <p data-i18n="finish_text">Parabéns, pequeno explorador! Arrasta a estrela dourada ou lê a aventura outra vez.</p>
      <div class="sticker-wrap">
        <div class="sticker" id="sticker" role="img" aria-label="Medalha da Estrela" title="Arrasta a estrela!">
          <div class="sticker-float">
          <svg viewBox="0 0 200 200" width="168" height="168" xmlns="http://www.w3.org/2000/svg">
            <defs>
              <radialGradient id="pfMedalGold" cx="45%" cy="35%" r="60%">
                <stop offset="0%" stop-color="#FFF9C4"/>
                <stop offset="55%" stop-color="#FFD93D"/>
                <stop offset="100%" stop-color="#F59E0B"/>
              </radialGradient>
            </defs>
            <polygon points="100,10 124,66 186,70 138,110 154,172 100,138 46,172 62,110 14,70 76,66"
                     fill="url(#pfMedalGold)" stroke="#1A0A1A" stroke-width="6" stroke-linejoin="round"/>
            <circle cx="100" cy="102" r="36" fill="#8CD4F8" stroke="#1A0A1A" stroke-width="4"/>
            <polygon points="84,72 78,54 94,68" fill="#FFD93D" stroke="#1A0A1A" stroke-width="3"/>
            <polygon points="100,66 100,48 110,66" fill="#FFD93D" stroke="#1A0A1A" stroke-width="3"/>
            <polygon points="116,72 122,54 106,68" fill="#FFD93D" stroke="#1A0A1A" stroke-width="3"/>
            <circle cx="88" cy="98" r="5" fill="#1A0A1A"/>
            <circle cx="112" cy="98" r="5" fill="#1A0A1A"/>
            <circle cx="86" cy="96" r="2" fill="#FFF"/>
            <circle cx="110" cy="96" r="2" fill="#FFF"/>
            <path d="M 88 112 Q 100 122 112 112" stroke="#1A0A1A" stroke-width="3.5" fill="none" stroke-linecap="round"/>
          </svg>
          </div>
        </div>
      </div>
      <div class="end-card__actions">
        <button id="read-again" class="cta-btn cta-btn--primary" type="button" data-i18n="read_again">▶ Ler de novo</button>
        <button id="celebrate-btn" class="cta-btn" type="button" data-i18n="celebrate">🎉 Celebrar!</button>
        <a href="{html.escape(shelf_href)}" class="cta-btn" data-i18n="back_full">↩ Voltar à prateleira</a>
      </div>
    </section>
  </main>
</div>

<div class="confetti" id="confetti" aria-hidden="true"></div>

<aside class="bottom-bar" role="region" data-i18n-aria="player_region" aria-label="Controlo de narração">
  <div class="bottom-bar__inner">
    <div class="pn" role="group" data-i18n-aria="nav_group" aria-label="Navegação entre páginas">
      <button id="prev-btn" type="button" data-i18n-aria="prev" aria-label="Página anterior" disabled>◀</button>
      <button id="next-btn" type="button" data-i18n-aria="next" aria-label="Próxima página">▶</button>
    </div>
    <div class="audio-bar">
      <button id="play-btn" class="play-btn" type="button" data-state="paused" data-i18n-aria="play_label" aria-label="Tocar ou pausar narração">▶</button>
      <div class="progress" id="progress-wrap" role="slider" tabindex="0" data-i18n-aria="progress_label" aria-label="Progresso da narração" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" aria-valuetext="0:00 / 0:00">
        <div class="progress-track"><div class="progress-bar" id="progress-bar"></div></div>
      </div>
      <span class="time-readout" id="time-readout" aria-live="off">0:00 / 0:00</span>
    </div>
    <button id="music-btn" class="music-btn" type="button" aria-pressed="false" data-i18n-aria="music_aria" aria-label="Ativar ou desativar música de fundo">
      <span class="music-icon" aria-hidden="true">🎵</span>
      <span class="music-label">Música</span>
    </button>
  </div>
</aside>

<audio id="narration" preload="metadata"></audio>
<audio id="music" preload="none"></audio>

<script>window.__STORY__ = {_safe_json_for_script(js_payload)};</script>
<script>{BOOK_JS}</script>
<!-- PWA-BODY -->
</body>
</html>
"""


def build_story_book(story_dir: Path, output_path: Path | None = None, *, shelf_href: str = "../index.html") -> Path:
    """Build a self-contained single-file HTML storybook for ``story_dir``."""
    story_dir = Path(story_dir)
    bundle = load_story_bundle(story_dir)
    out = Path(output_path) if output_path is not None else (story_dir / "book.html")
    out.parent.mkdir(parents=True, exist_ok=True)
    rendered = render_book_html(bundle, shelf_href=shelf_href)
    out.write_text(rendered, encoding="utf-8")
    return out


def build_shelf_index(stories_root: Path, output_path: Path | None = None) -> Path:
    """Build the responsive Pocket Fables story shelf ``index.html`` with inline thumbnails."""
    stories_root = Path(stories_root)
    out = Path(output_path) if output_path is not None else (stories_root / "index.html")
    story_dirs = list_story_dirs(stories_root)

    cards_html = []
    for sdir in story_dirs:
        meta_path = sdir / "meta.json"
        meta = json.loads(meta_path.read_text(encoding="utf-8")) if meta_path.is_file() else {}
        title = html.escape(meta.get("title") or sdir.name)
        pages = meta.get("pages") or len(
            [k for k in json.loads((sdir / "narrative.json").read_text(encoding="utf-8")) if k.startswith("page_")]
        )
        langs = meta.get("languages") or ["pt"]
        langs_str = ", ".join(l.upper() for l in langs)
        age = html.escape(str(meta.get("age_band", "5-7")))

        thumb_uri = ""
        for cand in (sdir / "images" / "logo.jpg", sdir / "images" / "logo.png", sdir / "images" / "p01.jpg"):
            if cand.is_file():
                thumb_uri = encode_data_uri(cand)
                break
        if not thumb_uri:
            thumb_uri = make_svg_fallback_uri(1, title)

        href = f"{sdir.name}/book.html"
        cards_html.append(
            f"""<a class="story-card" href="{html.escape(href)}">
  <div class="story-thumb-wrap">
    <img class="story-thumb" src="{thumb_uri}" alt="Capa: {title}">
    <span class="story-badge">{age} anos</span>
  </div>
  <div class="story-body">
    <h2 class="story-title">{title}</h2>
    <p class="story-meta">{pages} páginas · {html.escape(langs_str)} · Offline</p>
    <span class="story-cta">📖 Ler agora</span>
  </div>
</a>"""
        )

    shelf_html = f"""<!DOCTYPE html>
<html lang="pt-PT">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <meta name="theme-color" content="#FFD93D">
  <meta name="color-scheme" content="light">
  <title>Pocket Fables — Prateleira de Histórias</title>
  {favicon_link_tag()}
  <!-- PWA-HEAD -->
  <style>
    :root {{
      --ink: #1A0A1A;
      --gold: #FFD93D;
      --font-display: ui-rounded, "SF Pro Rounded", "Nunito", "Fredoka", "Segoe UI", system-ui, sans-serif;
    }}
    *, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
    body {{
      font-family: var(--font-display);
      background: linear-gradient(135deg, #FFD93D 0%, #FFAE6D 50%, #FF78A8 100%);
      background-attachment: fixed;
      color: var(--ink);
      min-height: 100vh;
      padding: clamp(20px, 4vw, 44px) clamp(14px, 3vw, 28px);
      padding-left: max(clamp(14px, 3vw, 28px), env(safe-area-inset-left, 0px));
      padding-right: max(clamp(14px, 3vw, 28px), env(safe-area-inset-right, 0px));
      padding-bottom: calc(clamp(20px, 4vw, 44px) + env(safe-area-inset-bottom, 0px));
    }}
    .container {{ max-width: 980px; margin: 0 auto; }}
    .hero {{ text-align: center; margin-bottom: 32px; }}
    .brand-pill {{
      display: inline-block;
      background: var(--ink);
      color: var(--gold);
      border-radius: 999px;
      padding: 6px 16px;
      font-weight: 900;
      font-size: 0.9rem;
      letter-spacing: 0.04em;
      margin-bottom: 12px;
    }}
    h1 {{
      font-size: clamp(2rem, 5.5vw, 3.2rem);
      font-weight: 900;
      text-shadow: 0 3px 0 #FFF, 0 5px 0 rgba(26,10,26,0.18);
      margin-bottom: 8px;
    }}
    .subtitle {{ font-size: clamp(1rem, 2.5vw, 1.25rem); font-weight: 700; opacity: 0.9; }}
    .stories {{
      display: flex;
      flex-wrap: wrap;
      justify-content: center;
      gap: 24px;
    }}
    .story-card {{
      width: min(100%, 360px);
      background: #FFF;
      border: 4px solid var(--ink);
      border-radius: 24px;
      overflow: hidden;
      text-decoration: none;
      color: var(--ink);
      box-shadow: 0 8px 0 var(--ink), 0 16px 32px rgba(0,0,0,0.16);
      display: flex;
      flex-direction: column;
      transition: transform 0.16s ease, box-shadow 0.16s ease;
    }}
    .story-card {{ animation: shelfIn 0.6s cubic-bezier(0.2, 1.25, 0.4, 1) backwards; }}
    .story-card:nth-child(2) {{ animation-delay: 0.08s; }}
    .story-card:nth-child(3) {{ animation-delay: 0.16s; }}
    .story-card:nth-child(n+4) {{ animation-delay: 0.24s; }}
    .story-card:focus-visible {{
      transform: translateY(-4px);
      box-shadow: 0 12px 0 var(--ink), 0 20px 38px rgba(0,0,0,0.2);
      outline: 4px solid #4D96FF;
      outline-offset: 4px;
    }}
    @media (hover: hover) {{
      .story-card:hover {{
        transform: translateY(-4px) rotate(-0.6deg);
        box-shadow: 0 12px 0 var(--ink), 0 20px 38px rgba(0,0,0,0.2);
      }}
      .story-card:hover .story-thumb {{ transform: rotate(-6deg) scale(1.04); }}
    }}
    .story-card:active {{ transform: translateY(2px); box-shadow: 0 4px 0 var(--ink); }}
    @keyframes shelfIn {{
      from {{ opacity: 0; transform: translateY(24px) scale(0.96); }}
      to {{ opacity: 1; transform: none; }}
    }}
    @media (prefers-reduced-motion: reduce) {{
      *, *::before, *::after {{ animation: none !important; transition: none !important; }}
    }}
    .story-thumb-wrap {{
      position: relative;
      aspect-ratio: 4 / 3;
      background: radial-gradient(circle, #FFFDF0 0%, #FFEAA7 100%);
      border-bottom: 3.5px solid var(--ink);
      padding: 16px;
      display: flex;
      align-items: center;
      justify-content: center;
    }}
    .story-thumb {{
      height: 100%;
      width: auto;
      max-width: 100%;
      aspect-ratio: 1 / 1;
      border-radius: 50%;
      border: 4px solid var(--ink);
      object-fit: cover;
      display: block;
      box-shadow: 0 4px 0 rgba(26,10,26,0.2);
      transition: transform 0.3s cubic-bezier(0.2, 1.4, 0.4, 1);
    }}
    .story-badge {{
      position: absolute;
      top: 12px;
      right: 12px;
      background: var(--ink);
      color: var(--gold);
      font-weight: 900;
      font-size: 0.82rem;
      padding: 5px 12px;
      border-radius: 999px;
    }}
    .story-body {{ padding: 20px; display: flex; flex-direction: column; gap: 10px; flex: 1; }}
    .story-title {{ font-size: 1.38rem; font-weight: 900; line-height: 1.2; }}
    .story-meta {{ font-size: 0.95rem; font-weight: 700; color: #554257; }}
    .story-cta {{
      margin-top: auto;
      align-self: flex-start;
      background: var(--gold);
      color: var(--ink);
      font-weight: 900;
      padding: 10px 22px;
      border-radius: 999px;
      border: 3px solid var(--ink);
      box-shadow: 0 3px 0 var(--ink);
      min-height: 44px;
      display: inline-flex;
      align-items: center;
    }}
    .footer-note {{
      text-align: center;
      margin-top: 34px;
      padding: 16px 20px;
      background: rgba(255,255,255,0.65);
      border: 3px solid var(--ink);
      border-radius: 18px;
      font-weight: 800;
    }}
    .version-note {{ text-align: center; margin-top: 14px; font-size: 0.85rem; font-weight: 700; }}
    .version-note a {{ color: var(--ink); opacity: 0.7; text-decoration: none; display: inline-block; padding: 12px 8px; min-height: 44px; }}
    .version-note a:hover, .version-note a:focus-visible {{ opacity: 1; text-decoration: underline; }}
  </style>
</head>
<body>
  <main class="container">
    <header class="hero">
      <div class="brand-pill">POCKET FABLES</div>
      <h1>📚 Prateleira de Histórias</h1>
      <p class="subtitle">Escolhe uma história para começar a leitura no telemóvel ou tablet</p>
    </header>
    <section class="stories" aria-label="Histórias disponíveis">
      {"".join(cards_html)}
    </section>
    <p class="footer-note">✨ Cada história funciona 100% offline num único ficheiro HTML partilhável ✨</p>
    <p class="version-note"><a href="https://github.com/LegendaryLionMan/pocket-fables/releases/tag/v{__version__}">Pocket Fables v{__version__}</a></p>
  </main>
  <!-- PWA-BODY -->
</body>
</html>
"""
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(shelf_html, encoding="utf-8")
    return out
