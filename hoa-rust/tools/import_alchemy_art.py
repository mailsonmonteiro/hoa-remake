"""Cut the effects that happen away from the hero (change 26, looks only).

Usage: python3 -I tools/import_alchemy_art.py [../hoa-art/sheets-alchemist]
Needs Pillow. Reads sheets.json there. The Alchemist's splash, the Druid's
branches and the Necromancer's ghosts are drawn beside the hero in the sheets;
in the game they belong where the flask lands, on the rooted monster and where
a skeleton rises. Each becomes one row of equal cells in assets/alchemy/, cut
around the point where it stands on the ground, listed in src/alchemy_table.rs.
"""
import json, os, sys
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SRC = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "..", "hoa-art", "sheets-alchemist")
OUT = os.path.join(ROOT, "assets", "alchemy")
STRIPS = [("SPLASH", "alchemist"), ("BRANCHES", "druid"), ("GHOSTS", "necromancer")]

spec = json.load(open(os.path.join(SRC, "sheets.json"), encoding="utf-8"))
os.makedirs(OUT, exist_ok=True)
rs = ["//! Written by tools/import_alchemy_art.py. Don't edit by hand.\n", "use crate::alchemy_art::Strip;\n"]
for name, hero in STRIPS:
    h = spec["heroes"][hero]
    e = next(e for e in h["effects"] if e["file"] == f"{hero}_fx_upright.png")
    im = Image.open(os.path.join(SRC, e["file"])).convert("RGBA")
    (w, hgt), cols = h["cell"], h["columns"]
    cells = [im.crop((i % cols * w, i // cols * hgt, i % cols * w + w, i // cols * hgt + hgt))
             for i in range(e["first_frame"], e["last_frame"] + 1)]
    boxes = [c.getbbox() for c in cells if c.getbbox()]
    x0, y0 = min(b[0] for b in boxes) - 1, min(b[1] for b in boxes) - 1
    x1, y1 = max(b[2] for b in boxes) + 1, max(b[3] for b in boxes) + 1
    cw, ch = x1 - x0, y1 - y0
    strip = Image.new("RGBA", (cw * len(cells), ch))
    for i, c in enumerate(cells):
        strip.paste(c.crop((x0, y0, x1, y1)), (i * cw, 0))
    file = f"{name.lower()}.png"
    strip.save(os.path.join(OUT, file), optimize=True)
    fx, fy = e["start"][0]
    rs.append(f"pub static {name}: Strip = Strip {{\n    png: include_bytes!(\"../assets/alchemy/{file}\"),\n"
              f"    frames: {len(cells)},\n    cell: [{float(cw)}, {float(ch)}],\n    foot: [{fx - x0:.1f}, {fy - y0:.1f}],\n}};")
    print(f"{name}: {len(cells)} frames of {cw}x{ch}, foot {fx - x0:.1f},{fy - y0:.1f}")
f = Image.open(os.path.join(SRC, "flask.png")).convert("RGBA")
f.save(os.path.join(OUT, "flask.png"), optimize=True)
rs.append(f"pub static FLASK: Strip = Strip {{\n    png: include_bytes!(\"../assets/alchemy/flask.png\"),\n    frames: 1,\n"
          f"    cell: [{float(f.width)}, {float(f.height)}],\n    foot: [{f.width / 2}, {f.height / 2}],\n}};")
open(os.path.join(ROOT, "src", "alchemy_table.rs"), "w", encoding="utf-8").write("\n".join(rs) + "\n")
