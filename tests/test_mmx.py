"""Unit tests for MiniMax mmx 1.0.31+ multimodal client (M4 / H3)."""
from __future__ import annotations

from pathlib import Path
import pytest

from pocket_fables import mmx


def _fake_runner(captured: list[list[str]], stdout: str = "", rc: int = 0):
    def _run(args):
        captured.append(list(args))
        return mmx.InvokeResult(action="test", args=list(args), exit_code=rc, stdout=stdout)
    return _run


def test_latest_models_pinned_to_m4_and_h3():
    assert mmx.LATEST_MODELS["text"] == "MiniMax-M4"
    assert mmx.LATEST_MODELS["image"] == "MiniMax-H3-Image"
    assert mmx.LATEST_MODELS["video"] == "MiniMax-H3"
    assert mmx.LATEST_MODELS["speech"] == "speech-2.8-hd"
    assert mmx.LATEST_MODELS["asr"] == "asr-1.0"
    assert mmx.LATEST_MODELS["music"] == "music-3.0"


def test_text_chat_uses_minimax_m4_and_never_combines_quiet_with_json():
    captured: list[list[str]] = []
    res = mmx.text_chat(
        "Escreve uma história em PT-PT",
        system="Autor português",
        output_json=True,
        runner=_fake_runner(captured, stdout='{"ok":true}'),
    )
    assert res.ok
    cmd = captured[0]
    assert "--model" in cmd and cmd[cmd.index("--model") + 1] == "MiniMax-M4"
    assert "--output" in cmd and cmd[cmd.index("--output") + 1] == "json"
    assert "--quiet" not in cmd


def test_image_generate_uses_h3_image_with_refs(tmp_path: Path):
    captured: list[list[str]] = []
    out_img = tmp_path / "p01.jpg"
    ref_img = tmp_path / "logo.jpg"
    res = mmx.image_generate(
        prompt="Baby blue dragon Estrela",
        out_file=out_img,
        ref_images=[ref_img],
        runner=_fake_runner(captured),
    )
    assert res.ok
    cmd = captured[0]
    assert cmd[cmd.index("--model") + 1] == "MiniMax-H3-Image"
    assert "--aspect-ratio" in cmd and "--aspect" not in cmd
    assert "--out" in cmd and "--output" not in cmd
    assert "--area" in cmd and cmd[cmd.index("--area") + 1] == "2K"
    assert "--image" in cmd and str(ref_img) in cmd


def test_video_generate_uses_minimax_h3(tmp_path: Path):
    captured: list[list[str]] = []
    out_vid = tmp_path / "scene.mp4"
    res = mmx.video_generate(
        prompt="Estrela flying over trains",
        output_path=out_vid,
        duration=5,
        ratio="16:9",
        runner=_fake_runner(captured),
    )
    assert res.ok
    cmd = captured[0]
    assert cmd[cmd.index("--model") + 1] == "MiniMax-H3"
    assert "--duration" in cmd and cmd[cmd.index("--duration") + 1] == "5"
    assert "--ratio" in cmd and cmd[cmd.index("--ratio") + 1] == "16:9"


def test_music_policy_blocks_legacy_models():
    assert mmx.validate_music_model("music-3.0") == "music-3.0"
    with pytest.raises(ValueError, match="Blocked music model"):
        mmx.validate_music_model("music-2.6")
    with pytest.raises(ValueError, match="Blocked music model"):
        mmx.validate_music_model("music-2.5+")


def test_parse_quota_payload_handles_top_level_and_nested():
    raw = {
        "model_remains": [
            {"model_name": "general", "current_interval_remaining_percent": 85, "remains_time": 1200000},
            {"model_name": "video", "current_interval_remaining_percent": 100, "remains_time": 5000000},
        ]
    }
    parsed = mmx.parse_quota_payload(raw)
    assert parsed["general_pct"] == 85
    assert parsed["video_pct"] == 100
    assert parsed["interval_remains_ms"] == 1200000

    nested = mmx.parse_quota_payload({"data": raw})
    assert nested["general_pct"] == 85
