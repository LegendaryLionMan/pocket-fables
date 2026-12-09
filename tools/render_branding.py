"""tools/render_branding.py — Generate signature Casio/Sonic-style docs/header-banner.png (1120x360).

Renders a crisp, deterministic midnight-storybook hero banner with Estrela's
artwork framed in a glowing tablet/mobile storybook preview using headless Chromium.
"""
from __future__ import annotations

import base64
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
OUT_PATH = ROOT / "docs" / "header-banner.png"
LOGO_PATH = ROOT / "stories" / "2026-06-30_estrela-voou" / "images" / "logo.jpg"
PAGE10_PATH = ROOT / "stories" / "2026-06-30_estrela-voou" / "images" / "p10.jpg"


def _b64_jpg(path: Path) -> str:
    return "data:image/jpeg;base64," + base64.b64encode(path.read_bytes()).decode("ascii")


def _build_html() -> str:
    logo_uri = _b64_jpg(LOGO_PATH)
    scene_uri = _b64_jpg(PAGE10_PATH)

    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1120px;
    height: 360px;
    overflow: hidden;
    background: #070b16;
    font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
    color: #f8fafc;
  }}
  .banner {{
    position: relative;
    width: 1120px;
    height: 360px;
    border-radius: 18px;
    overflow: hidden;
    background:
      radial-gradient(circle at 82% 48%, rgba(255, 217, 61, 0.16) 0%, rgba(157, 107, 255, 0.14) 36%, transparent 64%),
      radial-gradient(circle at 14% 85%, rgba(77, 150, 255, 0.14) 0%, transparent 50%),
      linear-gradient(135deg, #090e1c 0%, #101733 55%, #151438 100%);
    border: 1.5px solid rgba(148, 163, 184, 0.22);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 54px;
  }}
  .stars {{
    position: absolute;
    inset: 0;
    pointer-events: none;
    background-image:
      radial-gradient(circle at 8% 18%, rgba(255,255,255,0.75) 1px, transparent 1.5px),
      radial-gradient(circle at 22% 12%, rgba(255,217,61,0.85) 1.5px, transparent 2px),
      radial-gradient(circle at 46% 16%, rgba(255,255,255,0.6) 1px, transparent 1.5px),
      radial-gradient(circle at 58% 78%, rgba(255,217,61,0.75) 1.5px, transparent 2px),
      radial-gradient(circle at 64% 24%, rgba(255,255,255,0.8) 1.5px, transparent 2px),
      radial-gradient(circle at 93% 16%, rgba(255,217,61,0.9) 2px, transparent 2.8px),
      radial-gradient(circle at 95% 84%, rgba(255,255,255,0.65) 1.5px, transparent 2px),
      radial-gradient(circle at 49% 88%, rgba(157,107,255,0.8) 1.5px, transparent 2px);
  }}
  .left {{
    position: relative;
    z-index: 2;
    max-width: 600px;
  }}
  .eyebrow {{
    font-size: 12.5px;
    font-weight: 700;
    letter-spacing: 2.2px;
    text-transform: uppercase;
    color: #7cc4ff;
    margin-bottom: 12px;
  }}
  .title {{
    font-size: 62px;
    font-weight: 900;
    line-height: 1.02;
    letter-spacing: -1.2px;
    margin-bottom: 12px;
  }}
  .title .white {{ color: #ffffff; }}
  .title .gold {{
    color: #ffd93d;
    font-style: italic;
    text-shadow: 0 0 28px rgba(255, 217, 61, 0.35);
  }}
  .subtitle {{
    font-size: 20px;
    font-weight: 700;
    color: #f1f5f9;
    margin-bottom: 10px;
  }}
  .desc {{
    font-size: 14.5px;
    line-height: 1.55;
    color: #94a3b8;
    margin-bottom: 22px;
    max-width: 555px;
  }}
  .pills {{
    display: flex;
    flex-wrap: nowrap;
    gap: 8px;
  }}
  .pill {{
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.15px;
    border: 1.4px solid;
    white-space: nowrap;
  }}
  .pill.sky    {{ color: #7dd3fc; border-color: rgba(56, 189, 248, 0.55); background: rgba(14, 116, 144, 0.22); }}
  .pill.pink   {{ color: #f9a8d4; border-color: rgba(244, 114, 182, 0.55); background: rgba(157, 23, 77, 0.22); }}
  .pill.mint   {{ color: #86efac; border-color: rgba(74, 222, 128, 0.55); background: rgba(20, 83, 45, 0.24); }}
  .pill.gold   {{ color: #fde047; border-color: rgba(250, 204, 21, 0.6);  background: rgba(113, 63, 18, 0.26); }}

  /* Right visual: glowing tablet frame + Estrela floating medallion */
  .right {{
    position: relative;
    z-index: 2;
    width: 396px;
    height: 292px;
    display: flex;
    align-items: center;
    justify-content: center;
  }}
  .tablet {{
    width: 372px;
    height: 274px;
    border-radius: 24px;
    background: linear-gradient(160deg, #1b223d 0%, #0d1226 100%);
    border: 2px solid rgba(125, 211, 252, 0.45);
    box-shadow: 0 22px 48px rgba(0, 0, 0, 0.55), 0 0 36px rgba(77, 150, 255, 0.18);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    position: relative;
  }}
  .tablet-top {{
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 1px;
    color: #94a3b8;
  }}
  .tablet-top .live {{ color: #ffd93d; }}
  .tablet-spread {{
    flex: 1;
    border-radius: 14px;
    overflow: hidden;
    border: 2px solid #ffd93d;
    position: relative;
    background: #0b0e38;
  }}
  .tablet-spread img.scene {{
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }}
  .scene-chip {{
    position: absolute;
    top: 10px;
    left: 10px;
    background: #ffd93d;
    color: #1a0a1a;
    border: 2px solid #1a0a1a;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 900;
    padding: 3px 10px;
  }}
  .tablet-bar {{
    height: 36px;
    background: rgba(255, 255, 255, 0.96);
    border-radius: 10px;
    padding: 0 96px 0 10px;
    display: flex;
    align-items: center;
    gap: 8px;
    color: #1a0a1a;
  }}
  .play-dot {{
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: #ffd93d;
    border: 2px solid #1a0a1a;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 10px;
    font-weight: 900;
  }}
  .prog {{
    flex: 1;
    height: 8px;
    border-radius: 999px;
    background: #e2e8f0;
    border: 1.5px solid #1a0a1a;
    overflow: hidden;
  }}
  .prog-fill {{
    width: 68%;
    height: 100%;
    background: linear-gradient(90deg, #ff6b9d, #ffd93d);
  }}
  .lang-tag {{
    font-size: 10.5px;
    font-weight: 900;
    background: #1a0a1a;
    color: #ffd93d;
    padding: 3px 8px;
    border-radius: 999px;
  }}
  .medallion {{
    position: absolute;
    bottom: -10px;
    right: -12px;
    width: 104px;
    height: 104px;
    border-radius: 50%;
    border: 4px solid #ffd93d;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6), 0 0 22px rgba(255, 217, 61, 0.45);
    overflow: hidden;
    background: #fff7ed;
  }}
  .medallion img {{
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }}
</style>
</head>
<body>
  <div class="banner">
    <div class="stars"></div>
    <div class="left">
      <div class="eyebrow">MOBILE &amp; TABLET STORYBOOK STUDIO · MINIMAX M4 + H3</div>
      <div class="title"><span class="white">POCKET</span> <span class="gold">FABLES</span></div>
      <div class="subtitle">Offline-First Illustrated &amp; Narrated Kids' Stories</div>
      <div class="desc">
        Generate PT-PT, EN &amp; DE children's storybooks with consistent H3 illustrations,
        Speech 2.8 HD read-along sync, animated video &amp; single-file autonomous HTML.
      </div>
      <div class="pills">
        <span class="pill sky">Autonomous Offline HTML</span>
        <span class="pill pink">MiniMax M4 + H3-Image + H3</span>
        <span class="pill mint">PT-PT · EN · DE</span>
        <span class="pill gold">v1.0.0 · MIT</span>
      </div>
    </div>
    <div class="right">
      <div class="tablet">
        <div class="tablet-top">
          <span class="live">★ ESTRELA · 10 PAGES</span>
          <span>100% OFFLINE · 0 CDNS</span>
        </div>
        <div class="tablet-spread">
          <img class="scene" src="{scene_uri}" alt="Estrela flying under starry night">
          <div class="scene-chip">★ FIM ★</div>
        </div>
        <div class="tablet-bar">
          <div class="play-dot">▶</div>
          <div class="prog"><div class="prog-fill"></div></div>
          <div class="lang-tag">PT · EN · DE</div>
        </div>
      </div>
      <div class="medallion">
        <img src="{logo_uri}" alt="Estrela Dragon">
      </div>
    </div>
  </div>
</body>
</html>
"""


def main() -> int:
    OUT_PATH.parent.mkdir(parents=True, exist_ok=True)
    html_content = _build_html()
    with sync_playwright() as p:
        browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 1120, "height": 360}, device_scale_factor=2)
        page.set_content(html_content, wait_until="load")
        page.wait_for_timeout(150)
        page.screenshot(path=str(OUT_PATH))
        browser.close()
    print(f"Rendered {OUT_PATH} ({OUT_PATH.stat().st_size:,} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
