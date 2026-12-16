"""PT-PT & multilingual narration synthesis via MiniMax Speech 2.8 HD.

Uses direct HTTPS POST to ``https://api.minimax.io/v1/t2a_v2`` so ``voice_modify``
knobs (``pitch``, ``intensity``, ``timbre``) are preserved (softening
``Portuguese_AngryMan`` at ``intensity=-1`` for gentle kids' bedtime narration)
and Windows CLI truncation is avoided.
"""
from __future__ import annotations

import hashlib
import json
import urllib.request
from pathlib import Path
from typing import Any

from .mmx import LATEST_MODELS, resolve_api_key

API_URL = "https://api.minimax.io/v1/t2a_v2"

DEFAULT_VOICES: dict[str, dict[str, Any]] = {
    "pt": {
        "voice_id": "Portuguese_AngryMan",
        "intensity": -1,
        "speed": 1.0,
        "language_boost": "Portuguese",
        "accent_prefix": "Fala com sotaque de Portugal. ",
    },
    "en": {
        "voice_id": "English_expressive_narrator",
        "intensity": 0,
        "speed": 1.0,
        "language_boost": "English",
        "accent_prefix": "",
    },
    "de": {
        "voice_id": "German_FriendlyMan",
        "intensity": 0,
        "speed": 1.0,
        "language_boost": "German",
        "accent_prefix": "",
    },
}

DEFAULT_MODEL = LATEST_MODELS["speech"]
DEFAULT_SAMPLE_RATE = 32000
DEFAULT_BITRATE = 128000
DEFAULT_FORMAT = "mp3"
MIN_VALID_MP3_BYTES = 8000


def build_t2a_body(
    text: str,
    *,
    lang: str = "pt",
    voice_id: str | None = None,
    intensity: int | None = None,
    speed: float | None = None,
    model: str = DEFAULT_MODEL,
) -> dict[str, Any]:
    """Build the full MiniMax ``t2a_v2`` JSON request body."""
    preset = DEFAULT_VOICES.get(lang, DEFAULT_VOICES["en"])
    v_id = voice_id or preset["voice_id"]
    v_int = preset["intensity"] if intensity is None else intensity
    v_spd = preset["speed"] if speed is None else speed
    prefix = preset["accent_prefix"] if lang == "pt" else ""

    return {
        "model": model,
        "text": prefix + text,
        "voice_setting": {
            "voice_id": v_id,
            "speed": v_spd,
            "vol": 1.0,
            "pitch": 0,
        },
        "voice_modify": {
            "pitch": 0,
            "intensity": v_int,
            "timbre": 0,
        },
        "audio_setting": {
            "sample_rate": DEFAULT_SAMPLE_RATE,
            "bitrate": DEFAULT_BITRATE,
            "format": DEFAULT_FORMAT,
            "channel": 1,
        },
        "language_boost": preset["language_boost"],
    }


def cache_key(text: str, body: dict[str, Any]) -> str:
    """Compute a deterministic cache filename from text and non-text API params."""
    params = {k: v for k, v in body.items() if k != "text"}
    p_hash = hashlib.md5(json.dumps(params, sort_keys=True).encode("utf-8"), usedforsecurity=False).hexdigest()[:12]
    t_hash = hashlib.md5(text.encode("utf-8"), usedforsecurity=False).hexdigest()
    voice_id = body.get("voice_setting", {}).get("voice_id", "voice")
    return f"{t_hash}_{voice_id}_{p_hash}.mp3"


def call_t2a_api(api_key: str, body: dict[str, Any], timeout: int = 60) -> bytes:
    """POST ``body`` to MiniMax ``t2a_v2`` and decode returned hex-encoded MP3 bytes."""
    payload = json.dumps(body).encode("utf-8")
    req = urllib.request.Request(
        API_URL,
        data=payload,
        headers={
            "Content-Type": "application/json",
            "Authorization": f"Bearer {api_key}",
        },
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        raw = resp.read()
    try:
        parsed = json.loads(raw)
    except json.JSONDecodeError:
        return raw
    audio_hex = parsed.get("data", {}).get("audio") or parsed.get("audio")
    if not audio_hex:
        raise RuntimeError(f"MiniMax t2a_v2 response missing audio data: {parsed}")
    audio_bytes = bytes.fromhex(audio_hex)
    if len(audio_bytes) < MIN_VALID_MP3_BYTES:
        raise RuntimeError(
            f"Suspiciously small MP3 ({len(audio_bytes)} bytes < {MIN_VALID_MP3_BYTES}); "
            "possible truncation."
        )
    return audio_bytes


def synthesize_one(
    text: str,
    output_path: Path,
    *,
    lang: str = "pt",
    api_key: str | None = None,
    voice_id: str | None = None,
    intensity: int | None = None,
    speed: float | None = None,
    cache_dir: Path | None = None,
) -> dict[str, Any]:
    """Synthesize a single page narration with optional disk cache."""
    key = api_key or resolve_api_key()
    if not key:
        raise RuntimeError("No MiniMax API key found (set MINIMAX_API_KEY or login via mmx auth).")

    body = build_t2a_body(text, lang=lang, voice_id=voice_id, intensity=intensity, speed=speed)
    cached_file: Path | None = None
    if cache_dir is not None:
        cache_dir.mkdir(parents=True, exist_ok=True)
        cached_file = cache_dir / cache_key(text, body)
        if cached_file.is_file():
            audio_bytes = cached_file.read_bytes()
            output_path.parent.mkdir(parents=True, exist_ok=True)
            output_path.write_bytes(audio_bytes)
            return {"output": str(output_path), "bytes": len(audio_bytes), "cached": True}

    audio_bytes = call_t2a_api(key, body)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_bytes(audio_bytes)
    if cached_file is not None:
        cached_file.write_bytes(audio_bytes)
    return {"output": str(output_path), "bytes": len(audio_bytes), "cached": False}
