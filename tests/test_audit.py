"""Unit tests for PT-PT vocabulary lockdown & CJK leak audit."""
from __future__ import annotations

import json
from pathlib import Path

from pocket_fables.audit import audit_narrative, audit_text
from pocket_fables.paths import STORIES_DIR


def test_pt_br_drift_is_flagged():
    samples = [
        "O trem chegou atrasado na estação.",
        "Apanhei o ônibus com o meu celular.",
        "A gente foi comer sorvete e beber suco.",
        "Que legal, abri a geladeira!",
    ]
    for s in samples:
        hits = audit_text(s)
        assert len(hits) >= 1, f"Expected PT-BR drift hit in: {s}"


def test_cjk_leak_is_flagged():
    hits = audit_text("Chegou uma carta 运送 pelo vento.")
    assert any(h["type"] == "unexpected_cjk" for h in hits)


def test_clean_pt_pt_passes():
    text = "O comboio partiu da estação enquanto nós comíamos um rebuçado e um gelado."
    assert audit_text(text) == []


def test_estrela_narrative_passes_pt_pt_audit():
    narrative_path = STORIES_DIR / "2026-06-30_estrela-voou" / "narrative.json"
    pages = json.loads(narrative_path.read_text(encoding="utf-8"))
    report = audit_narrative(pages)
    assert report["verdict"] == "PASS"
    assert report["total_flags"] == 0
    assert len(report["pages"]) == 10
