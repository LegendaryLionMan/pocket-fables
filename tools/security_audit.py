"""Secret and hardcoded-path hygiene audit for Pocket Fables."""
from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent

SKIP_DIRS = {
    ".git", "__pycache__", ".pytest_cache", ".venv", "venv",
    "assets", "dist", "qa_screenshots", "node_modules",
}
SKIP_EXTENSIONS = {
    ".jpg", ".jpeg", ".png", ".gif", ".webp", ".mp3", ".wav", ".mp4", ".mov", ".pyc", ".ico",
}
SKIP_FILES = {"book.html"}

SECRET_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("minimax_api_key", re.compile(r"\bsk-[a-zA-Z0-9_-]{20,}\b")),
    ("github_token", re.compile(r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9_]{20,}\b")),
    ("private_key_block", re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----")),
    ("hardcoded_windows_user_path", re.compile(r"[A-Za-z]:\\Users\\lion_", re.IGNORECASE)),
]


def scan_repo(root: Path = REPO_ROOT) -> list[dict[str, str]]:
    findings: list[dict[str, str]] = []
    for path in root.rglob("*"):
        if not path.is_file():
            continue
        rel = path.relative_to(root)
        if any(part in SKIP_DIRS for part in rel.parts):
            continue
        if path.suffix.lower() in SKIP_EXTENSIONS or path.name in SKIP_FILES:
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for rule, pat in SECRET_PATTERNS:
            for match in pat.finditer(text):
                # Allow self-reference inside this scanner file's regex definition
                if rel.as_posix() == "tools/security_audit.py":
                    continue
                findings.append({
                    "file": rel.as_posix(),
                    "rule": rule,
                    "snippet": match.group(0)[:40],
                })
    return findings


def main() -> int:
    findings = scan_repo()
    if findings:
        print(f"SECURITY AUDIT FAILED ({len(findings)} findings):")
        for f in findings:
            print(f"  [{f['rule']}] {f['file']}: {f['snippet']}")
        return 1
    print("SECURITY AUDIT PASSED: 0 secrets or hardcoded user paths found.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
