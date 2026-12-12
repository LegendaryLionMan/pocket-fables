"""tools/render_icons.py — Render the Pocket Fables app icons from Estrela's round logo.

Writes PNGs to ``src/pocket_fables/pwa/`` (shipped as package data and copied into
the GitHub Pages site by ``pocket-fables build-site``):

- ``icon-192.png`` / ``icon-512.png``: the round medallion, transparent outside the
  circle ("any" purpose, so launchers show the circle as is).
- ``icon-maskable-512.png``: full-bleed cream square with the medallion inside the
  80% safe zone, so Android's circle / squircle masks never cut the artwork.
- ``apple-touch-icon.png`` (180x180): full-bleed, iOS adds its own rounded corners.
- ``favicon-64.png``: small round medallion, inlined as a data URI in every page.

Requires Pillow (dev dependency). Deterministic: same input, same bytes.
"""
from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
LOGO = ROOT / "stories" / "2026-06-30_estrela-voou" / "images" / "logo.jpg"
OUT_DIR = ROOT / "src" / "pocket_fables" / "pwa"

# Outer edge of the black ring in logo.jpg (1024x1024), measured from the artwork.
CENTER = (514, 505)
RADIUS = 489
CREAM = (253, 240, 190)
SUPERSAMPLE = 4


def _medallion(size: int) -> Image.Image:
    """Round medallion of ``size`` px with an anti-aliased transparent outside."""
    logo = Image.open(LOGO).convert("RGB")
    cx, cy = CENTER
    box = (cx - RADIUS, cy - RADIUS, cx + RADIUS, cy + RADIUS)
    big = size * SUPERSAMPLE
    art = logo.crop(box).resize((big, big), Image.LANCZOS).convert("RGBA")
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, big - 1, big - 1), fill=255)
    art.putalpha(mask)
    return art.resize((size, size), Image.LANCZOS)


def _full_bleed(size: int, fraction: float) -> Image.Image:
    """Cream square with the medallion scaled to ``fraction`` of the side, centred."""
    canvas = Image.new("RGBA", (size, size), CREAM + (255,))
    inner = round(size * fraction)
    med = _medallion(inner)
    off = (size - inner) // 2
    canvas.alpha_composite(med, (off, off))
    return canvas.convert("RGB")


def render_icons(out_dir: Path = OUT_DIR) -> list[Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    targets = {
        "icon-192.png": _medallion(192),
        "icon-512.png": _medallion(512),
        # Maskable safe zone is a circle of 40% radius: keep the medallion at 80%.
        "icon-maskable-512.png": _full_bleed(512, 0.80),
        "apple-touch-icon.png": _full_bleed(180, 0.90),
        "favicon-64.png": _medallion(64),
    }
    written = []
    for name, img in targets.items():
        path = out_dir / name
        img.save(path, format="PNG", optimize=True)
        written.append(path)
    return written


def main() -> int:
    for path in render_icons():
        print(f"Rendered {path.relative_to(ROOT).as_posix()} ({path.stat().st_size:,} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
