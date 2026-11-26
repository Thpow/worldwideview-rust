#!/usr/bin/env python3
"""Build the small platform semantic icon set used by declarative sources."""
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
MAKI = ROOT / "web/vendor/cesium/Assets/Textures/maki"
OUT = ROOT / "web/icons/semantic"

# key -> (maki glyph, badge color)
ICONS = {
    "aviation": ("airport", "#38bdf8"),
    "civic": ("town-hall", "#a78bfa"),
    "communications": ("mobilephone", "#34d399"),
    "conflict": ("police", "#f87171"),
    "economic": ("bank", "#facc15"),
    "education": ("school", "#fbbf24"),
    "energy": ("industrial", "#fb923c"),
    "environment": ("park", "#4ade80"),
    "generic": ("marker", "#22d3ee"),
    "hazard": ("danger", "#f97316"),
    "health": ("hospital", "#fb7185"),
    "infrastructure": ("building", "#eab308"),
    "marine": ("harbor", "#0ea5e9"),
    "recreation": ("campsite", "#84cc16"),
    "space": ("rocket", "#c084fc"),
    "transport": ("bus", "#fbbf24"),
    "water": ("water", "#06b6d4"),
}


def build():
    OUT.mkdir(parents=True, exist_ok=True)
    for key, (glyph, color) in ICONS.items():
        source = Image.open(MAKI / f"{glyph}.png").convert("RGBA")
        # Maki glyphs are dark with a translucent light halo. Recolor every
        # non-transparent pixel white while preserving antialiasing/halo alpha.
        white = Image.new("RGBA", source.size, (255, 255, 255, 0))
        white.putalpha(source.getchannel("A"))
        glyph_img = Image.new("RGBA", source.size, (255, 255, 255, 0))
        glyph_img.paste((255, 255, 255, 255), (0, 0), white)
        glyph_img = glyph_img.resize((58, 58), Image.Resampling.LANCZOS)

        badge = Image.new("RGBA", (96, 96), (0, 0, 0, 0))
        draw = ImageDraw.Draw(badge)
        draw.ellipse((7, 7, 89, 89), fill=color, outline="#0f172a", width=3)
        badge.alpha_composite(glyph_img, (19, 19))
        badge.save(OUT / f"{key}.png", optimize=True)
    print(f"built {len(ICONS)} semantic icons")


if __name__ == "__main__":
    build()
