"""Brings the stage art of the three lands (../hoa-art/themes) into the game:
the props at their size on the map, and the ground textures as small tiles.

Usage: python3 tools/import_themes.py      (needs: pip install pillow numpy)

Props go to assets/props and into props.json, like tools/import_props.py does.
Ground tiles go to assets/ground/<theme>_<material>.png. A tile holds only the
detail of its picture, around middle grey: ground.rs multiplies its own colours
by it, so edges, depth and light still work and a tile repeats with no seam.
"""
import json, os, sys
import numpy as np
from PIL import Image, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import import_props as ip  # noqa: E402

ART = os.path.join(os.path.dirname(ip.ROOT), "hoa-art", "themes")
GROUND = os.path.join(ip.ROOT, "assets", "ground")

# name: (height on the map in game px, cells it blocks). The sheets drew small
# things as big as trees, so these heights are set by eye against the heroes.
PROPS = {
    "slime": {
        "tree_willow": (58, [2, 1]), "tree_mangrove": (56, [2, 1]), "tree_slime_drip": (58, [2, 1]), "stump_slime": (24, [1, 1]),
        "boulder_slime": (28, [2, 1]), "reeds_cattail": (28, [0, 0]), "mushrooms_spotted": (21, [1, 1]), "log_mossy": (18, [2, 1]),
        "slime_puddle": (12, [0, 0]), "bush_lily_leaves": (17, [1, 1]), "sign_slime": (28, [1, 1]), "landmark_slime_well": (44, [2, 2]),
    },
    "skull": {
        "tree_dead_tall": (60, [2, 1]), "tree_dead_hollow": (52, [2, 1]), "tree_dead_moss": (56, [2, 1]), "gravestone_round": (24, [1, 1]),
        "gravestone_cross": (30, [1, 1]), "boulder_skull": (32, [2, 1]), "bone_pile": (17, [1, 1]), "ribcage": (22, [2, 1]),
        "bush_thorn": (18, [1, 1]), "rubble_heap": (17, [1, 1]), "lamp_green_flame": (50, [1, 1]), "coffin_stone": (24, [2, 1]),
        "fence_iron_broken": (27, [2, 1]), "landmark_crypt": (60, [3, 2]),
    },
    "beholder": {
        "tree_violet": (58, [2, 1]), "tree_orbs": (58, [2, 1]), "tree_pink_spiral": (58, [2, 1]), "crystals_violet": (42, [2, 1]),
        "crystals_cyan": (36, [2, 1]), "plant_eye_flower": (38, [1, 1]), "plant_eye_buds": (26, [1, 1]), "boulder_veined": (27, [2, 1]),
        "rock_floating": (34, [2, 1]), "bush_berries": (17, [1, 1]), "mushroom_giant": (36, [1, 1]), "obelisk_rune": (44, [1, 1]),
        "arch_broken": (60, [3, 1]), "arch_pillar": (46, [2, 1]), "landmark_eye_orb": (54, [2, 1]),
    },
}
# The same picture again, small, to strew about.
SMALL = {"crystals_cyan_small": ("crystals_cyan", "beholder", 17, [1, 1]), "rubble_small": ("rubble_heap", "skull", 9, [0, 0])}

# material: (picture, how it is made to repeat, size it is shrunk to, strength)
TILES = {
    "slime": {"ground": ("ground_meadow", "blend", 256, 1.0), "dark": ("ground_swamp", "blend", 256, 1.0), "path": ("path_mud", "blend", 256, .75), "pool": ("liquid_slime", "blend", 256, .9)},
    "skull": {"ground": ("ground_dead_grass", "blend", 256, 1.0), "dark": ("ground_ash_bones", "blend", 256, 1.0), "path": ("path_flagstones", "mirror", 112, 1.0), "water": ("liquid_dark_water", "blend", 256, 1.0)},
    "beholder": {"ground": ("ground_violet_moss", "blend", 256, 1.0), "dark": ("ground_indigo_soil", "blend", 256, .9), "path": ("path_lilac_stone", "mirror", 128, 1.0), "water": ("liquid_arcane_pool", "blend", 256, 1.0)},
}


def whole(im):
    """Only the main object: bits of a neighbour can hang over a cut-out's edge."""
    a = np.array(im.getchannel("A")) > 24
    label, best = np.zeros(a.shape, int), (0, 0)
    n = 0
    for y0, x0 in zip(*np.nonzero(a)):
        if label[y0, x0]:
            continue
        n += 1
        todo, size = [(y0, x0)], 0
        label[y0, x0] = n
        while todo:
            y, x = todo.pop()
            size += 1
            for y1, x1 in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= y1 < a.shape[0] and 0 <= x1 < a.shape[1] and a[y1, x1] and not label[y1, x1]:
                    label[y1, x1] = n
                    todo.append((y1, x1))
        best = max(best, (size, n))
    ys, xs = np.nonzero(label == best[1])
    box = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1)
    # Loose parts inside its own box (orbs, chips, drops) stay with it.
    return im.crop(tuple(int(v) for v in box))


def put_prop(m, name, src, theme, height, cells):
    im = whole(Image.open(os.path.join(ART, theme, src + ".png")).convert("RGBA"))
    h = height * ip.RENDER_SCALE
    # Shrink with the colour weighted by alpha, or the edges go dark.
    im = im.convert("RGBa").resize((max(1, round(im.width * h / im.height)), h), Image.LANCZOS).convert("RGBA")
    out = os.path.join(ip.PROPS, name + ".png")
    im.save(out, optimize=True)
    w, h, px = ip.read_png(out)
    m["props"][name] = {"foot": ip.find_foot(w, h, px), "draw_height": float(height), "source": "themes/%s/%s.png" % (theme, src), "theme": theme, "cells": cells}


def tile(theme, src, how, size, strength):
    im = Image.open(os.path.join(ART, theme, src + ".png")).convert("RGB")
    # The outer rows can carry the sheet's divider.
    im = im.crop((8, 8, im.width - 8, im.height - 8)).resize((size, size), Image.LANCZOS)
    a = np.asarray(im).astype(float)
    mean = a.reshape(-1, 3).mean(0)
    if how == "mirror":
        a = np.concatenate([a, a[:, ::-1]], 1)
        a = np.concatenate([a, a[::-1]], 0)
        flat = a / mean
    else:
        # Take out the slow light and dark, then blend with itself moved by half.
        pad = np.pad(a, ((size, size), (size, size), (0, 0)), "reflect")
        low = np.asarray(Image.fromarray(pad.clip(0, 255).astype("uint8")).filter(ImageFilter.GaussianBlur(size / 7))).astype(float)[size:-size, size:-size]
        flat = a / low.clip(8)
        # One axis at a time: the moved copy's own seam falls in the middle,
        # where the picture itself shows and the copy doesn't.
        d = np.minimum(np.arange(size), np.arange(size)[::-1]) / (size / 2)
        w = np.clip((d - .04) / .3, 0, 1)
        w = w * w * (3 - 2 * w)
        for axis, k in ((0, w[:, None, None]), (1, w[None, :, None])):
            moved = np.roll(flat, size // 2, axis)
            flat = 1 + ((flat - 1) * k + (moved - 1) * (1 - k)) / np.sqrt(k * k + (1 - k) ** 2)
    out = (1 + (flat - 1) * strength) * 128
    img = Image.fromarray(out.clip(0, 255).round().astype("uint8"))
    return img, mean


def main():
    m = ip.load_manifest()
    for theme, props in PROPS.items():
        for name, (height, cells) in props.items():
            put_prop(m, name, name, theme, height, cells)
    for name, (src, theme, height, cells) in SMALL.items():
        put_prop(m, name, src, theme, height, cells)
    ip.save_manifest(m)
    ip.write_rust(m)
    os.makedirs(GROUND, exist_ok=True)
    for theme, mats in TILES.items():
        for mat, spec in mats.items():
            img, mean = tile(theme, *spec)
            img.quantize(96, dither=Image.Dither.FLOYDSTEINBERG).save(os.path.join(GROUND, "%s_%s.png" % (theme, mat)), optimize=True)
            print("%-9s %-7s mean colour #%02x%02x%02x" % ((theme, mat) + tuple(int(v) for v in mean)))


if __name__ == "__main__":
    main()
