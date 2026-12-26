"""Bring the map characters' drawings into the game (change 23).

Usage:
  python3 -I tools/import_npcs.py ../hoa-art/map-characters

Reads <name>.png for each of the seven characters (transparent background),
crops it, saves a big and a small copy to assets/npcs/ and writes
src/npc_table.rs. A missing picture leaves that character drawn from shapes.
BODY holds where the round body sits in each drawing, measured by eye as
shares of the cropped picture's height: ground point x and y, body radius.
Needs Pillow. Local only: it reads and writes files and sends nothing.
"""
import os, sys
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "npcs")
LARGE, SMALL = 256, 92

NAMES = [("Trainer", "trainer"), ("Centaur", "chiron"), ("Mage", "mage"), ("Dealer", "dealer"),
         ("Witch", "witch"), ("OldLady", "old_lady"), ("Maiden", "maiden")]
BODY = {
    "trainer": (0.575, 0.990, 0.395),
    "mage": (0.590, 0.985, 0.330),
    "dealer": (0.475, 0.985, 0.310),
    "chiron": (0.475, 0.990, 0.405),
    "witch": (0.510, 0.985, 0.315),
    "old_lady": (0.438, 0.990, 0.410),
    "maiden": (0.550, 0.980, 0.395),
}

HEAD = """//! Written by tools/import_npcs.py. Do not edit by hand.
//!
//! While this table is empty the characters are drawn from shapes
//! (src/npc_art.rs).

use crate::npc_pics::NpcPic;
%s
#[rustfmt::skip]
pub static NPC_PICS: &[NpcPic] = &[
"""


def crop(im):
    im = im.convert("RGBA")
    a = im.getchannel("A").point(lambda v: 255 if v > 24 else 0)
    x0, y0, x1, y1 = a.getbbox()
    return im.crop((max(0, x0 - 2), max(0, y0 - 2), min(im.width, x1 + 2), min(im.height, y1 + 2)))


def bleed(im, steps=3):
    """Colour the clear pixels next to the edge like the edge, so smooth
    scaling doesn't pull a dark or white rim out of them."""
    w, h = im.size
    px = im.load()
    known = {(x, y) for y in range(h) for x in range(w) if px[x, y][3] > 0}
    for _ in range(steps):
        new = {}
        for (x, y) in known:
            for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if 0 <= q[0] < w and 0 <= q[1] < h and q not in known and q not in new:
                    new[q] = px[x, y][:3] + (0,)
        for q, c in new.items():
            px[q] = c
        known |= set(new)
    return im


def save(im, height, path):
    w = max(1, round(im.width * height / im.height))
    bleed(im.resize((w, height), Image.LANCZOS)).save(path, optimize=True)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    os.makedirs(OUT, exist_ok=True)
    rows = []
    for npc, name in NAMES:
        src = os.path.join(sys.argv[1], name + ".png")
        if not os.path.exists(src):
            print("no picture for", name)
            continue
        im = crop(Image.open(src))
        save(im, LARGE, os.path.join(OUT, name + ".png"))
        save(im, SMALL, os.path.join(OUT, name + "_small.png"))
        ratio = im.width / im.height
        fx, fy, body = BODY.get(name, (ratio / 2, 0.98, min(ratio, 1.0) * 0.4))
        print("%-9s %4dx%-4d body %s" % (name, im.width, im.height, "measured" if name in BODY else "GUESSED"))
        rows.append('    NpcPic { npc: Npc::%s, large: include_bytes!("../assets/npcs/%s.png"), small: include_bytes!("../assets/npcs/%s_small.png"), width: %.3f, foot: [%.3f, %.3f], body: %.3f },\n'
                    % (npc, name, name, ratio, fx, fy, body))
    with open(os.path.join(ROOT, "src", "npc_table.rs"), "w") as f:
        f.write(HEAD % ("use crate::progression::Npc;\n" if rows else "") + "".join(rows) + "];\n")
    print(len(rows), "characters written")


if __name__ == "__main__":
    main()
