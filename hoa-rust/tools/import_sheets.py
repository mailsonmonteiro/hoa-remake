"""Import the animated hero sheets into the game (change 4, looks only).

Usage: python3 -I tools/import_sheets.py <sheets folder> [<fallback folder>]
       python3 -I tools/import_sheets.py <sheets folder> --add
       python3 -I tools/import_sheets.py --clear

--add keeps the heroes already in src/hero_sheets.rs and adds or replaces the
ones in the folder (for the evolved heroes in hoa-art/sheets-evolved).

A hero missing from the first folder's sheets.json is taken from the
fallback folder (the 8-direction sheets leave the Cleric in hoa-art/sheets).

Reads <sheets folder>/sheets.json and the PNGs it names, checks them, copies
the PNGs to assets/heroes/<hero>.png and writes src/hero_sheets.rs. --clear
writes an empty table (heroes drawn as shapes again).

sheets.json (fields marked * are optional; the Mac session's layout, with
"frames", "fps", "hit_frames" and "feet_anchor" per hero, is read too):
{
  "fps": 20,                      default frames per second for every clip
  "cell": [256, 256],             default cell size in pixels
  "heroes": {
    "warrior": {                  summoner, archer, warrior, mage, cleric,
                                  hunter, barbarian, fire_mage
      "file": "warrior.png",
      "columns": 8,               cells per row in the PNG*  (default: PNG width / cell width)
      "cell": [256, 256],         *
      "anchor": [128, 240],       the point between the feet, in cell pixels*  (default: bottom centre of the drawn pixels)
      "faces": "right",           which way the hero looks in the sheet*  (default right)
      "draw_height": 68,          drawn cell height on the map, game pixels*  (default 68:
                                  a 256 px cell with a ~85 px body shows ~23 px tall,
                                  smaller than the map's trees, a bit bigger than a slime)
      "clips": {
        "attack": {"start": 0, "count": 24, "hits": [8.3, 13.3], "fps": 20},
        "idle":   {"start": 24, "count": 12},          *
        "work":   {"start": 0, "count": 24},  * (the Cleric at its well, a calm loop)
        "collect": {"start": 24, "count": 12, "hits": [5]}  * (played once per draw, the hit
                                  on the moment the Arcana comes in; starts and ends on
                                  work's first frame. Without it, work needs the hit.)
      }
    }
  }
}
"start" and "count" are cell indices in reading order. "hits" are frames
within the clip at its fps; "hits_60" may be given instead, as frames of the
original 60 fps animation, and is converted. A hero that attacks needs an
attack clip with a hit; the Cleric needs a hit in its collect, work or attack clip.
A sheets.json for one hero may leave out "heroes" and give its fields directly
(hoa-art/sheets-cleric): the hero is then the name of its "file".

Effects drawn apart from the body (sent toward the target in 8 directions)
go in an optional "fx" (or "effect"/"effects", a list for several, or keys
like "fx_rotate"/"fx_upright") entry per hero; each one looks like this:
  "fx": {
    "file": "warrior_fx.png",     same cell size and frame order as the body clip
    "columns": 8,                 *  (default: PNG width / cell width)
    "pivot": [150, 150],          where the effect starts (hand, staff tip), cell px
                                  *  (default: the body's feet anchor)
    "rotates": true,              true: turns with the direction (streak, star);
                                  false: moves to that side but stays upright
    "centre": [190, 140],         *  middle of the drawn effect (default: from its pixels)
    "projectile": true            *  the flying arrow or fireball alone: left out, since
                                  the game flies its own (also when "what" starts with PROJECTILE)
    "until_hit": false            *  show only up to the hit (default true for the archer,
                                  whose real arrow flies in the game)
  }
"""
import json, os, re, shutil, struct, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT_RS = os.path.join(ROOT, "src", "hero_sheets.rs")
ASSETS = os.path.join(ROOT, "assets", "heroes")
HEROES = ["summoner", "archer", "warrior", "mage", "cleric", "hunter", "barbarian", "fire_mage",
          "alchemist", "druid", "necromancer", "jester", "pirate", "outlaw"]
# Evolved heroes, optional: without a sheet the game tints the base hero's.
# Cell heights that make each a little bigger than the hero it evolves from
# (68 px); the Barbarian's drawing is already bigger than the Warrior's.
EVOLVED = {"hunter": 76, "barbarian": 68, "fire_mage": 73, "druid": 70, "necromancer": 73,
           "pirate": 74, "outlaw": 82}
# Drawn where they happen, away from the hero (tools/import_alchemy_art.py).
AWAY = ["alchemist_fx_upright.png", "druid_fx_upright.png", "necromancer_fx_upright.png"]

HEADER = """//! Written by tools/import_sheets.py. Do not edit by hand.
"""


def png_size(path):
    with open(path, "rb") as f:
        head = f.read(33)
    if head[:8] != b"\x89PNG\r\n\x1a\n" or head[12:16] != b"IHDR":
        raise SystemExit(f"{path}: not a PNG")
    w, h = struct.unpack(">II", head[16:24])
    color_type = head[25]
    return w, h, color_type


def bottom_centre(path, cell, columns, start, count):
    """Feet point from the drawn pixels of a clip's cells (needs Pillow)."""
    try:
        from PIL import Image
    except ImportError:
        return [cell[0] / 2, cell[1] * 0.94]
    img = Image.open(path).convert("RGBA")
    xs, ys = [], []
    for i in range(start, start + count):
        cx, cy = (i % columns) * cell[0], (i // columns) * cell[1]
        box = img.crop((cx, cy, cx + cell[0], cy + cell[1])).getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox()
        if box:
            xs.append((box[0] + box[2]) / 2)
            ys.append(box[3])
    if not ys:
        return [cell[0] / 2, cell[1] * 0.94]
    xs.sort()
    return [round(xs[len(xs) // 2], 1), round(max(ys) - 2, 1)]


def effect_entries(h):
    """Effect sheets for a hero, in whatever shape sheets.json gives them:
    a list under "effects"/"fx", one dict under "fx"/"effect", or keys like
    "fx_rotate" / "fx_upright"."""
    out = []
    for key in ("effects", "fx", "effect"):
        v = h.get(key)
        if isinstance(v, list):
            out += [x for x in v if isinstance(x, dict)]
        elif isinstance(v, dict):
            if "file" in v:
                out.append(v)
            else:
                for k2, x in v.items():
                    if isinstance(x, dict) and "file" in x:
                        out.append(dict(x, _kind=k2))
    for k, v in h.items():
        if k.startswith("fx_") and isinstance(v, dict) and "file" in v:
            out.append(dict(v, _kind=k))
    return out


def effect_rotates(e):
    if "rotates" in e:
        return bool(e["rotates"])
    if "rotate" in e:
        return bool(e["rotate"])
    kind = str(e.get("kind") or e.get("type") or e.get("_kind") or e.get("file")).lower()
    if "upright" in kind:
        return False
    return True


def fx_centre(path, cell, columns, start, count):
    """Middle of everything an effect clip draws (needs Pillow)."""
    try:
        from PIL import Image
    except ImportError:
        return None
    img = Image.open(path).convert("RGBA")
    boxes = []
    for i in range(start, start + count):
        cx, cy = (i % columns) * cell[0], (i // columns) * cell[1]
        b = img.crop((cx, cy, cx + cell[0], cy + cell[1])).getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox()
        if b:
            boxes.append(b)
    if not boxes:
        return None
    x0 = min(b[0] for b in boxes); y0 = min(b[1] for b in boxes)
    x1 = max(b[2] for b in boxes); y1 = max(b[3] for b in boxes)
    return [round((x0 + x1) / 2, 1), round((y0 + y1) / 2, 1)]


def write_empty():
    with open(OUT_RS, "w", encoding="utf-8") as f:
        f.write(HEADER + "//! Empty until the hero sheets are imported: heroes are drawn as shapes.\n\n"
                "use crate::sprites::SheetDef;\n\npub static SHEETS: &[SheetDef] = &[];\n")
    print("wrote empty", OUT_RS)


def rs_f(x):
    s = repr(float(x))
    return s


def clip_rs(name, c, columns, cell, fps_default, rows):
    if c is None:
        return "None"
    start, count = int(c["start"]), int(c["count"])
    fps = float(c.get("fps", fps_default))
    if count <= 0:
        raise SystemExit(f"clip {name}: count must be > 0")
    if start + count > columns * rows:
        raise SystemExit(f"clip {name}: cells {start}..{start + count - 1} are past the end of the sheet")
    if "hits" in c:
        hits = [float(h) for h in c["hits"]]
    elif "hits_60" in c:
        hits = [float(h) * fps / 60.0 for h in c["hits_60"]]
    else:
        hits = []
    for h in hits:
        if not 0 <= h < count:
            raise SystemExit(f"clip {name}: hit {h} is outside its {count} frames")
    frames = []
    for i in range(start, start + count):
        frames.append(f"[{(i % columns) * cell[0]}, {(i // columns) * cell[1]}, {cell[0]}, {cell[1]}]")
    return (f"Some(ClipDef {{ frames: &[{', '.join(frames)}], fps: {rs_f(fps)}, "
            f"hits: &[{', '.join(rs_f(h) for h in hits)}] }})")


def read_entries():
    """The SheetDef blocks already in src/hero_sheets.rs, by hero."""
    out = {}
    if not os.path.isfile(OUT_RS):
        return out
    for block in re.findall(r"^    SheetDef \{\n.*?^    \},\n", open(OUT_RS, encoding="utf-8").read(), re.S | re.M):
        if "\n        collect: " not in block:  # written before the collect clip existed
            block = block.replace("\n        fx: ", "\n        collect: None,\n        fx: ", 1)
        out[re.search(r'hero: "(\w+)"', block).group(1)] = block
    return out


def main():
    if len(sys.argv) == 2 and sys.argv[1] == "--clear":
        write_empty()
        return
    add = "--add" in sys.argv
    if add:
        sys.argv.remove("--add")
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    src = os.path.abspath(sys.argv[1])
    spec = json.load(open(os.path.join(src, "sheets.json"), encoding="utf-8"))
    if "heroes" not in spec and "clips" in spec:
        spec = {"heroes": {os.path.splitext(spec["file"])[0]: dict(spec, anchor=spec.get("anchor") or spec["feet_anchor"])}}
    srcs = {}
    if len(sys.argv) == 3:
        fb = os.path.abspath(sys.argv[2])
        fspec = json.load(open(os.path.join(fb, "sheets.json"), encoding="utf-8"))
        for k, v in fspec.get("heroes", {}).items():
            if k not in spec.get("heroes", {}):
                spec.setdefault("heroes", {})[k] = v
                srcs[k] = fb
    fps = float(spec.get("fps", 20))
    cell_default = spec.get("cell", [256, 256])
    heroes = spec.get("heroes", {})
    unknown = sorted(set(heroes) - set(HEROES))
    if unknown:
        print("skipping heroes the game doesn't have yet:", ", ".join(unknown))
    os.makedirs(ASSETS, exist_ok=True)
    entries = []
    kept = read_entries() if add else {}
    for hero in HEROES:
        h = heroes.get(hero)
        if not h:
            if hero in kept:
                entries.append(kept[hero])
                print(f"{hero}: kept as it was")
                continue
            print(f"{hero}: no sheet, " + ("tinted base hero" if hero in EVOLVED else "stays a shape"))
            continue
        hsrc = srcs.get(hero, src)
        if "file" not in h and isinstance(h.get("body"), dict):
            h["file"] = h["body"]["file"]
        png = os.path.join(hsrc, h["file"])
        if not os.path.isfile(png):
            raise SystemExit(f"{hero}: {png} not found")
        w, hgt, ct = png_size(png)
        if ct not in (4, 6):
            print(f"warning: {hero}: PNG has no alpha channel, the background will show")
        cell = [int(v) for v in h.get("cell", cell_default)]
        columns = int(h.get("columns", w // cell[0]))
        rows = hgt // cell[1]
        if columns < 1 or rows < 1 or columns * cell[0] > w:
            raise SystemExit(f"{hero}: {w}x{hgt} PNG doesn't fit {columns} columns of {cell[0]}x{cell[1]}")
        clips = h.get("clips")
        if clips is None and "frames" in h:
            # The Mac session's layout: one looping clip per hero from cell 0,
            # with "hit_frames" and "feet_anchor". The Cleric's is its
            # Arcana-drawing loop.
            one = {"start": 0, "count": int(h["frames"]), "fps": h.get("fps", fps),
                   "hits": h.get("hit_frames", [])}
            clips = {"work": one} if hero == "cleric" else {"attack": one}
            if "feet_anchor" in h and "anchor" not in h:
                h["anchor"] = h["feet_anchor"]
        clips = clips or {}
        attack, idle, work = clips.get("attack"), clips.get("idle"), clips.get("work")
        collect = clips.get("collect")
        if hero == "cleric":
            if not (work or attack):
                raise SystemExit("cleric: needs a work or attack clip")
            drawn = collect or work or attack
            if not drawn.get("hits") and not drawn.get("hits_60"):
                raise SystemExit("cleric: its collect or work clip needs the frame where Arcana is drawn (hits)")
        else:
            if not attack or not (attack.get("hits") or attack.get("hits_60")):
                raise SystemExit(f"{hero}: needs an attack clip with its hit frame")
        base = attack or work or idle
        anchor = h.get("anchor") or bottom_centre(png, cell, columns, int(base["start"]), int(base["count"]))
        faces = str(h.get("faces", "right")).strip().lower()
        faces = "left" if faces.startswith("left") else ("right" if faces.startswith("right") else faces)
        if faces not in ("right", "left"):
            raise SystemExit(f"{hero}: faces must be right or left")
        dest = os.path.join(ASSETS, f"{hero}.png")
        shutil.copyfile(png, dest)
        fx_items = []
        for e in effect_entries(h):
            if e["file"] in AWAY:
                print(f"{hero}: effect {e['file']} left out, the game draws it where it happens")
                continue
            if e.get("projectile", str(e.get("what", "")).startswith("PROJECTILE")):
                print(f"{hero}: effect {e['file']} left out, the game flies its own")
                continue
            fpng = os.path.join(hsrc, e["file"])
            if not os.path.isfile(fpng):
                raise SystemExit(f"{hero}: effect sheet {fpng} not found")
            fw, fh, fct = png_size(fpng)
            if fct not in (4, 6):
                raise SystemExit(f"{hero}: effect sheet needs transparency")
            fcols = int(e.get("columns", fw // cell[0]))
            frows = fh // cell[1]
            rotates = effect_rotates(e)
            body_clip = (work if hero == "cleric" and work else attack) or work
            start, count = int(body_clip["start"]), int(body_clip["count"])
            if start + count > fcols * frows:
                raise SystemExit(f"{hero}: effect sheet {e['file']} has fewer cells than the body clip")
            # Turning effects spin about the hero's middle; upright ones move
            # out from it.
            body_h = float(h.get("body_height", cell[1] * 0.35))
            middle = [anchor[0], anchor[1] - body_h / 2]
            starts = e.get("start") or []
            first_start = starts[0] if starts and isinstance(starts[0], list) else (starts if starts else None)
            if rotates:
                pivot = e.get("pivot") or e.get("rotate_pivot") or e.get("rotation_pivot") or middle
            else:
                # An upright effect sits on the ground: move it out from the
                # feet so its ground point lands on the aimed side.
                pivot = e.get("pivot") or anchor
            pivot = [round(float(v), 1) for v in pivot]
            centre = (e.get("centre") or e.get("center")
                      or (first_start if (first_start and not rotates) else None)
                      or fx_centre(fpng, cell, fcols, start, count) or pivot)
            rects = ", ".join(f"[{(i % fcols) * cell[0]}, {(i // fcols) * cell[1]}, {cell[0]}, {cell[1]}]"
                              for i in range(start, start + count))
            until_hit = bool(e.get("until_hit", hero == "archer"))
            slot = "work" if (hero == "cleric" and work) else "attack"
            other = "attack" if slot == "work" else "work"
            name = os.path.splitext(os.path.basename(e["file"]))[0]
            shutil.copyfile(fpng, os.path.join(ASSETS, f"{name}.png"))
            fx_items.append("FxDef {\n"
                     f"            png: include_bytes!(\"../assets/heroes/{name}.png\"),\n"
                     f"            cell: [{rs_f(cell[0])}, {rs_f(cell[1])}],\n"
                     f"            pivot: [{rs_f(pivot[0])}, {rs_f(pivot[1])}],\n"
                     f"            centre: [{rs_f(centre[0])}, {rs_f(centre[1])}],\n"
                     f"            rotates: {'true' if rotates else 'false'},\n"
                     f"            until_hit: {'true' if until_hit else 'false'},\n"
                     f"            {slot}: Some(&[{rects}]),\n"
                     f"            {other}: None,\n"
                     "        }")
            print(f"{hero}: effect {e['file']}, {'turns' if rotates else 'upright'}, pivot {pivot}"
                  + (", shown until the hit" if until_hit else ""))
        fx_rs = "&[" + ", ".join(fx_items) + "]"
        entries.append(
            "    SheetDef {\n"
            f"        hero: \"{hero}\",\n"
            f"        png: include_bytes!(\"../assets/heroes/{hero}.png\"),\n"
            f"        cell: [{rs_f(cell[0])}, {rs_f(cell[1])}],\n"
            f"        anchor: [{rs_f(anchor[0])}, {rs_f(anchor[1])}],\n"
            f"        faces_right: {'true' if faces == 'right' else 'false'},\n"
            f"        draw_height: {rs_f(h.get('draw_height', EVOLVED.get(hero, 68)))},\n"
            f"        attack: {clip_rs('attack', attack, columns, cell, fps, rows)},\n"
            f"        idle: {clip_rs('idle', idle, columns, cell, fps, rows)},\n"
            f"        work: {clip_rs('work', work, columns, cell, fps, rows)},\n"
            f"        collect: {clip_rs('collect', collect, columns, cell, fps, rows)},\n"
            f"        fx: {fx_rs},\n"
            "    },\n")
        print(f"{hero}: {w}x{hgt}, {columns} columns of {cell[0]}x{cell[1]}, anchor {anchor}, "
              f"clips {', '.join(k for k in ('attack', 'idle', 'work', 'collect') if clips.get(k))}")
    with open(OUT_RS, "w", encoding="utf-8") as f:
        f.write(HEADER + "\n#[allow(unused_imports)]\nuse crate::sprites::{ClipDef, FxDef, SheetDef};\n\n"
                "#[rustfmt::skip]\npub static SHEETS: &[SheetDef] = &[\n" + "".join(entries) + "];\n")
    print("wrote", OUT_RS, "with", len(entries), "heroes")


if __name__ == "__main__":
    main()
