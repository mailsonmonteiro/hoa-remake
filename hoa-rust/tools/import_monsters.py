"""Import the animated monster sheets into the game (looks only).

Usage: python3 -I tools/import_monsters.py <sheets folder>
       python3 -I tools/import_monsters.py --clear

Reads <sheets folder>/sheets.json and the PNGs it names, checks them, copies
the PNGs to assets/monsters/ and writes src/monster_sheets.rs. Monsters that
aren't in sheets.json stay drawn as shapes, so one can be tried at a time.
--clear writes an empty table.

sheets.json (fields marked * are optional):
{
  "fps": 20, "cell": [256, 256],      defaults for every monster *
  "monsters": {
    "slime_baby": {                   slime_baby, slime_fighter, slime_demon,
                                      slime_king, skull_lord, elder_beholder
      "file": "slime_baby.png",
      "cell": [128, 128],             *
      "columns": 8,                   *
      "feet_anchor": [64, 110],       the ground point under the body at rest
      "body_height": 62,              feet to the top of the ball at rest, in cell
                                      pixels, WITHOUT horns, spikes, eyestalks or
                                      weapons: it sets the size on the map
      "faces": "right",               *
      "eye": [70, 60],                * Elder Beholder: where the gaze starts
      "clips": {
        "walk":   {"start": 0,  "count": 20},
        "attack": {"start": 20, "count": 20, "hits": [9]},
        "idle":   {"start": 40, "count": 12},               *
        "skill":  {"start": 52, "count": 20, "hits": [10]}  * Slime King spits, Skull Lord heals
      },
      "fx": {"file": "skull_lord_fx.png", "pivot": [128, 150], "rotates": true}
                                      * same cells as the attack clip, from cell 0:
                                      the swing's trail alone, drawn facing right
    }
  }
}
"start" and "count" are cell indices in reading order, "hits" frames within
the clip. Every clip stays in place: the game moves the body itself, and jumps
it at the target on the hit. The ground shadow is part of the sheet.
"""
import json, os, shutil, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from import_sheets import clip_rs, effect_entries, effect_rotates, fx_centre, png_size, rs_f  # noqa: E402

ROOT = os.path.dirname(HERE)
OUT_RS = os.path.join(ROOT, "src", "monster_sheets.rs")
ASSETS = os.path.join(ROOT, "assets", "monsters")
KINDS = {"slime_baby": "Baby", "slime_fighter": "Fighter", "slime_demon": "Demon",
         "slime_king": "SlimeKing", "skull_lord": "SkullLord", "elder_beholder": "ElderBeholder"}
HEADER = "//! Written by tools/import_monsters.py. Do not edit by hand.\n"


def write_empty():
    with open(OUT_RS, "w", encoding="utf-8") as f:
        f.write(HEADER + "//! Empty until the monster sheets are imported: monsters are drawn as shapes.\n\n"
                "use crate::monsters::MonsterDef;\n\npub static MONSTERS: &[MonsterDef] = &[];\n")
    print("wrote empty", OUT_RS)


def point(name, field, v, cell):
    if not (isinstance(v, list) and len(v) == 2 and 0 <= v[0] <= cell[0] and 0 <= v[1] <= cell[1]):
        raise SystemExit(f"{name}: {field} must be a point inside the {cell[0]}x{cell[1]} cell")
    return f"[{rs_f(v[0])}, {rs_f(v[1])}]"


def open_sheet(name, path, cell, columns):
    if not os.path.isfile(path):
        raise SystemExit(f"{name}: {path} not found")
    w, h, color_type = png_size(path)
    if color_type not in (4, 6):
        raise SystemExit(f"{name}: {os.path.basename(path)} has no transparency")
    columns = int(columns or w // cell[0])
    rows = h // cell[1]
    if columns < 1 or rows < 1 or columns * cell[0] > w:
        raise SystemExit(f"{name}: {w}x{h} doesn't fit {columns} columns of {cell[0]}x{cell[1]}")
    return columns, rows


def main():
    if sys.argv[1:] == ["--clear"]:
        return write_empty()
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    src = os.path.abspath(sys.argv[1])
    with open(os.path.join(src, "sheets.json"), encoding="utf-8") as f:
        spec = json.load(f)
    monsters = spec.get("monsters", {})
    unknown = sorted(set(monsters) - set(KINDS))
    if unknown:
        print("skipping monsters the game doesn't have:", ", ".join(unknown))
    fps = float(spec.get("fps", 20))
    entries, copies = [], []
    for name, kind in KINDS.items():
        m = monsters.get(name)
        if not m:
            print(f"{name}: no sheet, stays a shape")
            continue
        cell = [int(v) for v in m.get("cell", spec.get("cell", [256, 256]))]
        png = os.path.join(src, os.path.basename(m["file"]))
        columns, rows = open_sheet(name, png, cell, m.get("columns"))
        clips = m.get("clips", {})
        mfps = float(m.get("fps", fps))
        if "walk" not in clips or "attack" not in clips:
            raise SystemExit(f"{name}: needs a walk and an attack clip")
        if not (clips["attack"].get("hits") or clips["attack"].get("hits_60")):
            raise SystemExit(f"{name}: the attack clip needs its hit frame")
        body = float(m["body_height"])
        if not 0 < body <= cell[1]:
            raise SystemExit(f"{name}: body_height must be within the cell")
        faces = str(m.get("faces", "right")).lower()
        if faces not in ("left", "right"):
            raise SystemExit(f"{name}: faces must be left or right")
        anchor = m.get("feet_anchor") or m.get("anchor")
        copies.append((png, f"{name}.png"))

        fx_items = []
        for i, e in enumerate(effect_entries(m)):
            fpng = os.path.join(src, os.path.basename(e["file"]))
            fcols, frows = open_sheet(name, fpng, cell, e.get("columns"))
            count = int(clips["attack"]["count"])
            if count > fcols * frows:
                raise SystemExit(f"{name}: the effect sheet has fewer cells than the attack clip")
            rotates = effect_rotates(e)
            pivot = e.get("pivot") or ([anchor[0], anchor[1] - body / 2] if rotates else anchor)
            centre = e.get("centre") or fx_centre(fpng, cell, fcols, 0, count) or pivot
            out = f"{name}_fx{i or ''}.png"
            copies.append((fpng, out))
            rects = ", ".join(f"[{(k % fcols) * cell[0]}, {(k // fcols) * cell[1]}, {cell[0]}, {cell[1]}]" for k in range(count))
            fx_items.append(
                f"FxDef {{ png: include_bytes!(\"../assets/monsters/{out}\"), cell: [{rs_f(cell[0])}, {rs_f(cell[1])}], "
                f"pivot: {point(name, 'pivot', pivot, cell)}, centre: {point(name, 'centre', centre, cell)}, "
                f"rotates: {str(rotates).lower()}, until_hit: false, attack: Some(&[{rects}]), work: None }}")

        clip = lambda c: clip_rs(f"{name} {c}", clips.get(c), columns, cell, mfps, rows)  # noqa: E731
        eye = f"Some({point(name, 'eye', m['eye'], cell)})" if m.get("eye") else "None"
        entries.append(
            "    MonsterDef {\n"
            f"        kind: EnemyKind::{kind},\n"
            "        sheet: SheetDef {\n"
            f"            hero: \"{name}\",\n"
            f"            png: include_bytes!(\"../assets/monsters/{name}.png\"),\n"
            f"            cell: [{rs_f(cell[0])}, {rs_f(cell[1])}],\n"
            f"            anchor: {point(name, 'feet_anchor', anchor, cell)},\n"
            f"            faces_right: {'true' if faces == 'right' else 'false'},\n"
            "            draw_height: 0.0,\n"
            f"            attack: {clip('attack')},\n"
            f"            idle: {clip('idle')},\n"
            f"            work: {clip('walk')},\n"
            "            collect: None,\n"
            f"            fx: &[{', '.join(fx_items)}],\n"
            "        },\n"
            f"        body_height: {rs_f(body)},\n"
            f"        skill: {clip('skill')},\n"
            f"        eye: {eye},\n"
            "    },\n")
        print(f"{name}: {columns} columns of {cell[0]}x{cell[1]}, clips {', '.join(clips)}"
              + (f", {len(fx_items)} effect layer(s)" if fx_items else ""))
    if not entries:
        raise SystemExit("no monsters to import; nothing changed")
    # Everything checked out: only now touch the project.
    os.makedirs(ASSETS, exist_ok=True)
    for a, b in copies:
        shutil.copyfile(a, os.path.join(ASSETS, b))
    fx_use = "ClipDef, FxDef, SheetDef"
    with open(OUT_RS, "w", encoding="utf-8") as f:
        f.write(HEADER + "\nuse crate::data::EnemyKind;\nuse crate::monsters::MonsterDef;\n#[allow(unused_imports)]\n"
                f"use crate::sprites::{{{fx_use}}};\n\n#[rustfmt::skip]\npub static MONSTERS: &[MonsterDef] = &[\n"
                + "".join(entries) + "];\n")
    print("wrote", OUT_RS, "with", len(entries), "monsters")


if __name__ == "__main__":
    main()
