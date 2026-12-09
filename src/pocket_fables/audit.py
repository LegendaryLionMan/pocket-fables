"""PT-PT (European Portuguese) vocabulary lockdown and text integrity audit.

Flags Brazilian Portuguese (PT-BR) drift as well as stray CJK / mojibake characters
that sometimes leak out of multilingual LLMs.
"""
from __future__ import annotations

import re
from typing import Any

# Curated PT-BR -> PT-PT blocklist using Unicode-safe manual word boundaries
# (avoids Python \b edge cases with accented characters).
BLOCKLIST: list[tuple[str, str, str]] = [
    ("trem", "comboio", "train"),
    ("ônibus", "autocarro", "bus"),
    ("onibus", "autocarro", "bus"),
    ("celular", "telemóvel", "mobile phone"),
    ("a gente", "nós", "we (colloquial PT-BR)"),
    ("legal", "fixe / giro", "cool"),
    ("sorvete", "gelado", "ice cream"),
    ("suco", "sumo", "juice"),
    ("cafezinho", "café / bica", "coffee"),
    ("festa junina", "santos populares", "June festivals"),
    ("cachorro", "cão", "dog (in neutral kid prose)"),
    ("geladeira", "frigorífico", "fridge"),
    ("banheiro", "casa de banho", "bathroom"),
    ("xícara", "chávena", "cup"),
    ("xicara", "chávena", "cup"),
    ("abacaxi", "ananás", "pineapple"),
    ("bater papo", "conversar", "chat"),
    ("vocês estão", "vocês estão / estais (check PT-PT tone)", "2nd person plural"),
]

_WORD_CHAR = r"[0-9A-Za-zÀ-ÖØ-öø-ÿ]"
COMPILED_BLOCKLIST: list[tuple[re.Pattern[str], str, str, str]] = [
    (
        re.compile(rf"(?<!{_WORD_CHAR}){re.escape(term)}(?!{_WORD_CHAR})", re.IGNORECASE),
        term,
        repl,
        ctx,
    )
    for term, repl, ctx in BLOCKLIST
]

# Detect accidental CJK characters (e.g., the 2026-06-30 page_02 "运送" leak).
CJK_RE = re.compile(r"[\u4e00-\u9fff\u3400-\u4dbf\u3040-\u30ff\uac00-\ud7af]+")


def audit_text(text: str) -> list[dict[str, str]]:
    """Return list of PT-BR drift or CJK integrity findings for a single string."""
    hits: list[dict[str, str]] = []
    for pat, term, repl, ctx in COMPILED_BLOCKLIST:
        for m in pat.finditer(text):
            hits.append({
                "type": "pt_br_drift",
                "term": term,
                "matched_text": m.group(0),
                "replacement": repl,
                "context": ctx,
            })
    for m in CJK_RE.finditer(text):
        hits.append({
            "type": "unexpected_cjk",
            "term": "cjk",
            "matched_text": m.group(0),
            "replacement": "<translate to PT-PT>",
            "context": "stray CJK character in Portuguese prose",
        })
    return hits


def audit_narrative(pages: dict[str, str]) -> dict[str, Any]:
    """Audit all ``page_NN`` entries in a narrative dictionary."""
    report: dict[str, Any] = {
        "pages": {},
        "total_flags": 0,
        "word_count": 0,
        "verdict": "PASS",
    }
    for key in sorted(k for k in pages if k.startswith("page_")):
        text = str(pages[key])
        hits = audit_text(text)
        words = len(re.findall(r"\S+", text))
        report["word_count"] += words
        report["pages"][key] = {
            "word_count": words,
            "flags": hits,
            "flag_count": len(hits),
        }
        report["total_flags"] += len(hits)
    report["verdict"] = "PASS" if report["total_flags"] == 0 else "FAIL"
    return report
