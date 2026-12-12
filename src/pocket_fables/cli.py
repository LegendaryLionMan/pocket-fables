"""Command-line interface for Pocket Fables."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from . import __version__
from .audit import audit_narrative
from .builder import build_shelf_index, build_story_book
from .mmx import LATEST_MODELS, mmx_doctor
from .narrate import synthesize_one
from .paths import DIST_DIR, PROJECT_STATUS_PATH, STORIES_DIR, list_story_dirs
from .site import build_site


STAGE_NAMES = {
    "00": "Requirements",
    "01": "Planning",
    "02": "Implementation",
    "03": "Testing",
    "04": "Documentation",
    "05": "Go-Live",
}


def cmd_status(_args: argparse.Namespace) -> int:
    if not PROJECT_STATUS_PATH.is_file():
        print(f"project-status.json not found at {PROJECT_STATUS_PATH}", file=sys.stderr)
        return 1
    status = json.loads(PROJECT_STATUS_PATH.read_text(encoding="utf-8"))
    stage = str(status.get("stage", "??"))
    payload = {
        "name": status.get("name"),
        "version": __version__,
        "stage": f"{stage}. {STAGE_NAMES.get(stage, 'Unknown')}",
        "focus": status.get("focus"),
        "stories": [p.name for p in list_story_dirs()],
        "boilerplate": status.get("boilerplate"),
    }
    print(json.dumps(payload, indent=2, ensure_ascii=False))
    return 0


def cmd_doctor(_args: argparse.Namespace) -> int:
    info = mmx_doctor()
    payload = {
        "pocket_fables_version": __version__,
        "stories_found": [p.name for p in list_story_dirs()],
        "mmx": info,
    }
    print(json.dumps(payload, indent=2, ensure_ascii=False))
    return 0 if info.get("installed") else 1


def cmd_audit(args: argparse.Namespace) -> int:
    narrative_path = Path(args.narrative)
    pages = json.loads(narrative_path.read_text(encoding="utf-8"))
    report = audit_narrative(pages)
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 0 if report["verdict"] == "PASS" else 1


def cmd_build(args: argparse.Namespace) -> int:
    story_dir = Path(args.story_dir)
    out = Path(args.output) if args.output else (story_dir / "book.html")
    built = build_story_book(story_dir, out, shelf_href=args.shelf_href)
    size_mb = built.stat().st_size / (1024 * 1024)
    print(f"Built autonomous storybook: {built} ({size_mb:.2f} MB)")
    if args.shelf:
        shelf = build_shelf_index(story_dir.parent)
        print(f"Updated story shelf: {shelf}")
    return 0


def cmd_build_all(_args: argparse.Namespace) -> int:
    dirs = list_story_dirs(STORIES_DIR)
    if not dirs:
        print(f"No stories found in {STORIES_DIR}", file=sys.stderr)
        return 1
    for sdir in dirs:
        built = build_story_book(sdir)
        size_mb = built.stat().st_size / (1024 * 1024)
        print(f"Built {sdir.name}/book.html ({size_mb:.2f} MB)")
    shelf = build_shelf_index(STORIES_DIR)
    print(f"Built shelf index: {shelf}")
    return 0


def cmd_build_site(args: argparse.Namespace) -> int:
    if not list_story_dirs(STORIES_DIR):
        print(f"No stories found in {STORIES_DIR}", file=sys.stderr)
        return 1
    out = build_site(Path(args.out), STORIES_DIR, rebuild=not args.no_rebuild)
    files = sorted(p for p in out.rglob("*") if p.is_file())
    total_mb = sum(p.stat().st_size for p in files) / (1024 * 1024)
    for f in files:
        print(f"  {f.relative_to(out).as_posix()}")
    print(f"Built installable site in {out} ({len(files)} files, {total_mb:.2f} MB)")
    return 0


def download_name(story_dir: Path) -> str:
    """File name for a story's shareable HTML (meta.json ``download_name`` or the folder name)."""
    meta_path = story_dir / "meta.json"
    meta = json.loads(meta_path.read_text(encoding="utf-8")) if meta_path.is_file() else {}
    name = str(meta.get("download_name") or f"{story_dir.name}.html")
    if "/" in name or "\\" in name or not name.endswith(".html"):
        raise ValueError(f"Invalid download_name in {meta_path}: {name!r}")
    return name


def cmd_export(args: argparse.Namespace) -> int:
    dirs = list_story_dirs(STORIES_DIR)
    if not dirs:
        print(f"No stories found in {STORIES_DIR}", file=sys.stderr)
        return 1
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    for sdir in dirs:
        target = out_dir / download_name(sdir)
        build_story_book(sdir, target)
        print(f"Exported {target} ({target.stat().st_size / (1024 * 1024):.2f} MB)")
    return 0


def cmd_narrate(args: argparse.Namespace) -> int:
    res = synthesize_one(
        text=args.text,
        output_path=Path(args.output),
        lang=args.lang,
        voice_id=args.voice,
        intensity=args.intensity,
        speed=args.speed,
    )
    print(json.dumps(res, indent=2, ensure_ascii=False))
    return 0


def cmd_models(_args: argparse.Namespace) -> int:
    print(json.dumps(LATEST_MODELS, indent=2, ensure_ascii=False))
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="pocket-fables",
        description="Pocket Fables — Multimodal kids' storybook generator & autonomous HTML builder",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_sta = sub.add_parser("status", help="Show lifecycle stage (00-05), focus & stories from project-status.json")
    p_sta.set_defaults(func=cmd_status)

    p_doc = sub.add_parser("doctor", help="Check mmx 1.0.31+, auth, quota, and latest models")
    p_doc.set_defaults(func=cmd_doctor)

    p_mod = sub.add_parser("models", help="Show pinned MiniMax M4 / H3 multimodal model IDs")
    p_mod.set_defaults(func=cmd_models)

    p_aud = sub.add_parser("audit", help="Run PT-PT vocabulary & CJK integrity audit on narrative.json")
    p_aud.add_argument("narrative", help="Path to narrative.json")
    p_aud.set_defaults(func=cmd_audit)

    p_bld = sub.add_parser("build", help="Build a single autonomous self-contained HTML storybook")
    p_bld.add_argument("story_dir", help="Path to story directory")
    p_bld.add_argument("--output", "-o", help="Output HTML path (defaults to <story_dir>/book.html)")
    p_bld.add_argument("--shelf-href", default="../index.html", help="Relative link to story shelf")
    p_bld.add_argument("--shelf", action="store_true", help="Also regenerate parent index.html shelf")
    p_bld.set_defaults(func=cmd_build)

    p_all = sub.add_parser("build-all", help="Build book.html for every story and regenerate stories/index.html")
    p_all.set_defaults(func=cmd_build_all)

    p_site = sub.add_parser(
        "build-site",
        help="Build the installable GitHub Pages site (shelf + books + manifest, icons, service worker)",
    )
    p_site.add_argument("--out", default=str(DIST_DIR / "site"), help="Output folder (default: dist/site)")
    p_site.add_argument("--no-rebuild", action="store_true", help="Reuse existing book.html / index.html")
    p_site.set_defaults(func=cmd_build_site)

    p_exp = sub.add_parser("export", help="Build every story as a shareable single HTML file named for download")
    p_exp.add_argument("--out", default=str(DIST_DIR), help="Output folder (default: dist/)")
    p_exp.set_defaults(func=cmd_export)

    p_nar = sub.add_parser("narrate", help="Synthesize narration via MiniMax Speech 2.8 HD (t2a_v2)")
    p_nar.add_argument("--text", required=True)
    p_nar.add_argument("--output", "-o", required=True)
    p_nar.add_argument("--lang", default="pt", choices=["pt", "en", "de"])
    p_nar.add_argument("--voice", default=None)
    p_nar.add_argument("--intensity", type=int, default=None)
    p_nar.add_argument("--speed", type=float, default=None)
    p_nar.set_defaults(func=cmd_narrate)

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    return int(args.func(args))


if __name__ == "__main__":
    raise SystemExit(main())
