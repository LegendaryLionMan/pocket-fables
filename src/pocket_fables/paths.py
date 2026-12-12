"""Portable path resolution for Pocket Fables (zero hardcoded user paths)."""
from __future__ import annotations

import os
from pathlib import Path

PACKAGE_DIR = Path(__file__).resolve().parent
SRC_DIR = PACKAGE_DIR.parent
REPO_ROOT = SRC_DIR.parent

STORIES_DIR = Path(os.environ.get("POCKET_FABLES_STORIES_DIR") or (REPO_ROOT / "stories"))
DIST_DIR = Path(os.environ.get("POCKET_FABLES_DIST_DIR") or (REPO_ROOT / "dist"))
STYLES_DIR = PACKAGE_DIR / "styles"
QA_SCREENSHOTS_DIR = REPO_ROOT / "qa_screenshots"
DOCS_DIR = REPO_ROOT / "04. Documentation"
PROJECT_STATUS_PATH = REPO_ROOT / "project-status.json"


def list_story_dirs(stories_root: Path | None = None) -> list[Path]:
    """Return sorted story directories containing a narrative.json."""
    root = Path(stories_root) if stories_root is not None else STORIES_DIR
    if not root.is_dir():
        return []
    return sorted(
        p for p in root.iterdir()
        if p.is_dir() and (p / "narrative.json").is_file()
    )
