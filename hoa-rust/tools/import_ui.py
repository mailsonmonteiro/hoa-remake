#!/usr/bin/env python3
"""Cuts the designer's 2023 card, menu and button art (hoa-art/cards-menus) into
the pieces the game draws, in hoa-rust/assets/ui. Run it again whenever that
art changes:  python3 -I tools/import_ui.py

Everything is saved at twice its size on the 800 x 640 screen (the game renders
at 2x) unless the art itself is smaller. Lettering and numbers that don't match
the remake are taken off here; the game writes the current ones.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "hoa-art" / "cards-menus"
EVOLVED = ROOT / "hoa-art" / "sheets-evolved"
ALCHEMY = ROOT / "hoa-art" / "sheets-alchemist"
JESTER = ROOT / "hoa-art" / "sheets-jester"
OUTLAW = ROOT / "hoa-art" / "sheets-outlaw"
OUT = ROOT / "hoa-rust" / "assets" / "ui"
LANCZOS = Image.LANCZOS


def art(name):
    return Image.open(SRC / f"{name}.png").convert("RGBA")


def arr(im):
    return np.asarray(im).astype(float)


def img(a):
    return Image.fromarray(np.clip(a, 0, 255).astype("uint8"))


def save(im, name, colors=None):
    """colors: store with a palette, for big textures without soft edges."""
    if colors:
        im = im.convert("RGB").quantize(colors, method=Image.MEDIANCUT, dither=Image.FLOYDSTEINBERG)
    im.save(OUT / f"{name}.png", optimize=True)


def rounded(size, r, ss=4):
    m = Image.new("L", (size[0] * ss, size[1] * ss), 0)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, size[0] * ss - 1, size[1] * ss - 1), r * ss, fill=255)
    return m.resize(size, LANCZOS)


def ellipse_mask(size, box, blur):
    m = Image.new("L", size, 0)
    ImageDraw.Draw(m).ellipse(box, fill=255)
    return m.filter(ImageFilter.GaussianBlur(blur))


def circle_cut(im, c, r):
    """A round piece with a clean edge."""
    ss = 4
    box = im.crop((round(c[0] - r), round(c[1] - r), round(c[0] + r), round(c[1] + r)))
    m = Image.new("L", (box.width * ss, box.height * ss), 0)
    ImageDraw.Draw(m).ellipse((ss, ss, box.width * ss - ss, box.height * ss - ss), fill=255)
    box.putalpha(ImageChops.multiply(box.getchannel("A"), m.resize(box.size, LANCZOS)))
    return box


# ------------------------------------------------------------------ cards

HEROES = ["archer", "mage", "priest", "warrior"]
PARCHMENT = np.array([226, 212, 184.0])


def empty_card():
    """The card without its hero: at each pixel, the card of the four that is
    closest to bare parchment. Where all four heroes overlap, clean parchment."""
    stack = np.stack([arr(art(f"card_{n}")) for n in HEROES])
    rgb = stack[..., :3]
    pick = np.abs(rgb - PARCHMENT).sum(-1).argmin(0)
    bg = np.take_along_axis(rgb, pick[None, ..., None], 0)[0]
    im = img(bg)
    paper = art("menu_start_bg").convert("RGB").crop((300, 150, 540, 510))
    p = arr(paper)
    p = img(p - p.mean((0, 1)) + np.array([228, 214, 187.0]))
    m = ellipse_mask(im.size, (50, 108, 190, 252), 3)
    m = ImageChops.lighter(m, ellipse_mask(im.size, (58, 112, 100, 160), 3))
    keep = im.copy()
    im.paste(p, (0, 0), m)
    # The soft shadow the heroes stand in.
    im.paste(keep, (0, 0), Image.eval(ellipse_mask(im.size, (30, 236, 210, 262), 4), lambda v: v if v > 0 else 0))
    out = im.convert("RGBA")
    out.putalpha(img(stack[0][..., 3]))
    return out


def cut_hero(name, bg):
    """The hero alone. Dark pixels reachable from outside become see-through
    black (outline and shadow edges); everything inside the outline is kept."""
    a = arr(art(f"card_{name}"))[..., :3]
    b = arr(bg)[..., :3]
    dark = 1 - (a / np.maximum(b, 1)).min(-1)
    diff = np.abs(a - b).max(-1)
    solid = np.where((dark > 0.45) | (diff > 60), 255, 0).astype("uint8")
    # Only the picture area: not the frame, the orbs or the rune stripe.
    area = np.zeros_like(solid)
    area[46:252, 6:216] = 255
    orb = arr(ellipse_mask((240, 360), (40, 40, 82, 82), 0)) > 0
    area[orb] = 0
    solid = np.where(area > 0, solid, 0)
    outside = Image.fromarray(solid).copy()
    ImageDraw.floodfill(outside, (0, 0), 128)
    inside = np.asarray(outside) != 128
    alpha = np.where(inside, 1.0, np.clip(dark * 1.15 - 0.08, 0, 1))
    alpha = np.where(area > 0, alpha, 0)
    rgb = np.where(inside[..., None], a, 20)
    # Specks away from the hero go.
    near = arr(Image.fromarray((inside * 255).astype("uint8")).filter(ImageFilter.MaxFilter(5))) > 0
    alpha = np.where(near, alpha, 0)
    out = img(np.dstack([rgb, alpha * 255]))
    return biggest(out)


def biggest(im):
    """Drops everything not joined to the largest piece."""
    a = im.getchannel("A").point(lambda v: 255 if v > 40 else 0)
    best, best_n = None, 0
    work = a.copy()
    px = np.asarray(work).copy()
    seed = 1
    while True:
        ys, xs = np.nonzero(px == 255)
        if len(ys) == 0 or seed > 200:
            break
        ImageDraw.floodfill(work, (int(xs[0]), int(ys[0])), seed)
        px = np.asarray(work)
        n = int((px == seed).sum())
        if n > best_n:
            best, best_n = seed, n
        seed += 1
    m = Image.fromarray(np.where(px == best, 255, 0).astype("uint8")).filter(ImageFilter.MaxFilter(3))
    im.putalpha(ImageChops.multiply(im.getchannel("A"), m))
    return im.crop(im.getbbox())


def evolved_hero(sheet, name):
    cell = sheet["heroes"][name] if "heroes" in sheet else sheet[name]
    w, h = cell_size(cell)
    im = Image.open(EVOLVED / f"{name}_body.png").convert("RGBA").crop((0, 0, w, h))
    # The flat shadow under the hero goes; the card has its own.
    a = arr(im)
    grey = (a[..., :3].max(-1) < 100) & (a[..., 3] < 235)
    a[..., 3] = np.where(grey, 0, a[..., 3])
    return biggest(img(a))


def cell_size(cell):
    for key in ("cell", "frame", "size"):
        v = cell.get(key) or cell.get("body", {}).get(key)
        if isinstance(v, list):
            return v[0], v[1]
        if isinstance(v, (int, float)):
            return int(v), int(v)
    return 256, 256


# The card face, in pixels of the finished 2x picture. src/ui.rs has the same
# numbers divided by 2.
CW, CH = 174, 220
STRIP = 158  # where the tan strip with the numbers starts
STAT_BOXES = [(8, 40), (50, 42), (94, 32), (128, 40)]  # x, width
STAT_Y, STAT_H = 178, 32
ORB_Y, ORB_D = 168, 27


def card_base(bg):
    """His card at the shape of a card in the hand: same frame, corner and
    strip, with some of the bare parchment and the small print left out."""
    k = CW / bg.width
    full = bg.convert("RGB").resize((CW, round(bg.height * k)), LANCZOS)
    top_h = STRIP
    face = Image.new("RGB", (CW, CH))
    face.paste(full.crop((0, 0, CW, top_h)), (0, 0))
    # The strip: the tan of his, without the boxes, down to the bottom frame.
    src_y = round(250 * k)
    strip = full.crop((0, src_y, CW, full.height))
    s = arr(strip)
    gap = s[:, round(66 * k): round(71 * k)].mean(1, keepdims=True)
    rng = np.random.default_rng(3)
    grain = rng.normal(0, 2.2, (strip.height, CW, 1))
    clean = gap + grain
    x = np.linspace(-1, 1, CW)[None, :, None]
    clean = clean * (1 - 0.16 * np.abs(x) ** 3)
    edge = round(9 * k) + 1
    s[:, edge:CW - edge] = clean[:, edge:CW - edge]
    strip = img(s)
    want = CH - top_h
    cut = strip.height - want
    # Leave out rows in the middle, keep the curved bottom frame.
    keep_bottom = 16
    a = strip.crop((0, 0, CW, want - keep_bottom))
    b = strip.crop((0, strip.height - keep_bottom, CW, strip.height))
    face.paste(a, (0, top_h))
    face.paste(b, (0, CH - keep_bottom))
    assert cut >= 0
    # The strip's curved upper edge, as in his card.
    d = ImageDraw.Draw(face, "RGBA")
    curve = []
    for i in range(CW - 2 * edge):
        t = i / (CW - 2 * edge - 1) * 2 - 1
        curve.append((edge + i, top_h + 4 - 5 * t * t))
    tan = tuple(int(v) for v in arr(strip)[4, CW // 2])
    d.polygon(curve + [(CW - edge - 1, top_h + 6), (edge, top_h + 6)], fill=tan + (255,))
    d.line(curve, fill=(120, 84, 40, 200), width=2)
    d.line([(x, y + 2) for x, y in curve], fill=(255, 226, 160, 120), width=1)
    face = face.convert("RGBA")
    face.putalpha(rounded((CW, CH), 11))
    return face


def orb_free(face, bg):
    """Takes the cost orb off, because the game's is bigger and has a number."""
    k = CW / bg.width
    patch = face.crop((round(86 * k), round(22 * k), round(126 * k), round(62 * k)))
    m = ellipse_mask(face.size, (round(38 * k), round(38 * k), round(84 * k), round(84 * k)), 2)
    # The corner is two flat tones divided by a curve: rebuild both.
    a = arr(face)
    corner = a[round(20 * k): round(34 * k), round(20 * k): round(40 * k), :3].mean((0, 1))
    paper = arr(patch)[..., :3].mean((0, 1))
    ys, xs = np.mgrid[0: face.height, 0: face.width]
    # The curve runs through these points of his card.
    cx, cy, r = curve_circle([(8, 104), (52, 46), (112, 10)])
    out = np.hypot(xs / k - cx, ys / k - cy) - r
    t = np.clip(out * k + 0.5, 0, 1)[..., None]
    rng = np.random.default_rng(4)
    fill = paper * (1 - t) + corner * t + rng.normal(0, 3, a.shape[:2])[..., None]
    layer = img(np.dstack([fill, a[..., 3]]))
    return Image.composite(layer, face, m)


def curve_circle(p):
    (x1, y1), (x2, y2), (x3, y3) = p
    a = np.array([[x2 - x1, y2 - y1], [x3 - x1, y3 - y1]], float) * 2
    b = np.array([x2**2 - x1**2 + y2**2 - y1**2, x3**2 - x1**2 + y3**2 - y1**2], float)
    cx, cy = np.linalg.solve(a, b)
    return cx, cy, float(np.hypot(x1 - cx, y1 - cy))


def cards():
    bg = empty_card()
    base = orb_free(card_base(bg), bg)
    boxed = art("card_priest")
    box = boxed.crop((16, 284, 62, 330))
    base_plain = base.copy()
    # The soft shadow every hero of his stands in.
    sh = Image.new("RGBA", base.size, (58, 40, 22, 0))
    sh.putalpha(ellipse_mask(base.size, (40, 134, 134, 160), 6).point(lambda v: v * 150 // 255))
    base.alpha_composite(sh)
    orbs = {n: circle_cut(boxed, (x, 263), 17.5) for n, x in [("hp", 38), ("range", 92), ("dmg", 146), ("speed", 200)]}
    fire = art("card_v2_fireball")
    # His orb with the Arcana flame, for the cost and Thunder's charges.
    cost = circle_cut(fire, (133, 295), 27)
    save(cost, "orb_arcana")
    for n, o in orbs.items():
        save(o, f"orb_{n}")

    def put(face, piece, x, y, w, h):
        face.alpha_composite(piece.resize((w, h), LANCZOS), (x, y))

    hero = base.copy()
    for (x, w), name in zip(STAT_BOXES, ["hp", "range", "dmg", "speed"]):
        put(hero, box, x, STAT_Y, w, STAT_H)
        put(hero, orbs[name], x + (w - ORB_D) // 2, ORB_Y - ORB_D // 2, ORB_D, ORB_D)
    hero.putalpha(base.getchannel("A"))
    save(hero, "card_hero")
    worker = base.copy()
    x, w = STAT_BOXES[0]
    put(worker, box, x, STAT_Y, w, STAT_H)
    put(worker, orbs["hp"], x + (w - ORB_D) // 2, ORB_Y - ORB_D // 2, ORB_D, ORB_D)
    x2 = STAT_BOXES[1][0]
    w2 = STAT_BOXES[3][0] + STAT_BOXES[3][1] - x2
    put(worker, box, x2, STAT_Y, w2, STAT_H)
    put(worker, cost, x2 + (w2 - ORB_D) // 2, ORB_Y - ORB_D // 2, ORB_D, ORB_D)
    worker.putalpha(base.getchannel("A"))
    save(worker, "card_worker")

    # Spells: the same paper and frame, with the blue strip of his spell cards.
    spell = base_plain.convert("RGB")
    a = arr(spell)
    blue_top, blue_low = np.array([138, 140, 166.0]), np.array([104, 108, 140.0])
    f = arr(fire)[..., :3]
    blue_top = f[262:270, 40:52].mean((0, 1))
    blue_low = f[320:328, 40:52].mean((0, 1))
    top = 126
    edge = 7
    rng = np.random.default_rng(5)
    ys, xs = np.mgrid[0:CH, 0:CW]
    t = (xs - CW / 2) / (CW / 2)
    line = top + 7 * (1 - t * t) - 7
    v = np.clip((ys - top) / (CH - top), 0, 1)[..., None]
    fill = (blue_top * (1 - v) + blue_low * v) * (1 - 0.12 * np.abs(t[..., None]) ** 3) + rng.normal(0, 1.2, (CH, CW, 1))
    inner = (xs >= edge) & (xs < CW - edge) & (ys < CH - edge)
    corner = rounded((CW - 2 * edge, CH - 2 * edge), 6)
    m = Image.new("L", (CW, CH), 0)
    m.paste(corner, (edge, edge))
    k = np.clip(ys - line, 0, 1) * inner * (np.asarray(m) / 255.0)
    a = a * (1 - k[..., None]) + fill * k[..., None]
    im = img(a)
    d = ImageDraw.Draw(im, "RGBA")
    pts = [(x, top - 7 * ((x - CW / 2) / (CW / 2)) ** 2) for x in range(edge, CW - edge)]
    d.line(pts, fill=(70, 72, 104, 220), width=2)
    d.line([(x, y + 2) for x, y in pts], fill=(214, 216, 236, 150), width=1)
    im = im.convert("RGBA")
    im.putalpha(base.getchannel("A"))
    save(im, "card_spell")

    # The heroes on their own.
    pics = {n: cut_hero(s, bg) for n, s in [("archer", "archer"), ("warrior", "warrior"), ("mage", "mage"), ("cleric", "priest")]}
    sheet = json.loads((EVOLVED / "sheets.json").read_text())
    for n in ["hunter", "barbarian", "fire_mage"]:
        pics[n] = evolved_hero(sheet, n)
    for d, n in [(ALCHEMY, "alchemist"), (ALCHEMY, "druid"), (ALCHEMY, "necromancer"),
                 (JESTER, "jester"), (JESTER, "pirate"), (OUTLAW, "outlaw")]:
        im = Image.open(d / f"card_{n}.png").convert("RGBA")
        pics[n] = im.crop(im.getbbox())
    for n, p in pics.items():
        p.thumbnail((190, 160), LANCZOS)
        save(p, f"hero_{n}")

    spells_and_runes(cost)

    back = art("cardback_boss").crop((30, 31, 128, 167))
    back.putalpha(ImageChops.multiply(back.getchannel("A"), rounded(back.size, 5)))
    save(back.resize((72, 100), LANCZOS), "card_back")


def spells_and_runes(cost):
    """Pictures made for the remake on his Mac: the original's spells used
    stock symbols and its runes were only words."""
    for n in ["thunder", "cure", "endurance", "curse", "eagle_eyes"]:
        p = art(f"spell_{n}")
        p.thumbnail((132, 132), LANCZOS)
        save(p, f"spell_{n}")
    for n, name in [("damage", "dmg"), ("health", "hp"), ("range", "range"), ("speed", "speed")]:
        p = art(f"rune_icon_{n}")
        p.thumbnail((112, 112), LANCZOS)
        save(p, f"rune_{name}")
    # The rune that makes a card cheaper has no picture of its own yet: the
    # same stone with his Arcana orb set in it (stand-in).
    stone = art("rune_icon_range")
    stone.thumbnail((112, 112), LANCZOS)
    orb = cost.resize((70, 70), LANCZOS)
    stone.alpha_composite(orb, ((stone.width - 70) // 2 - 1, (stone.height - 70) // 2 - 3))
    save(stone, "rune_cost")


# ----------------------------------------------------------- menus, buttons

def panel():
    """His Stage Clear board without the words, for any size of window."""
    src = art("panel_you_won").crop((31, 31, 370, 417))
    w, h = src.size
    paper = art("menu_start_caixa").convert("RGB").crop((10, 10, 202, 162)).resize((w - 36, h - 36), LANCZOS)
    a = arr(src)[..., :3]
    p = np.zeros_like(a)
    p[18:h - 18, 18:w - 18] = arr(paper)
    p = arr(img(p).filter(ImageFilter.GaussianBlur(1)))
    mask = np.zeros((h, w))
    mask[22:h - 22, 22:w - 22] = 1
    m = arr(Image.fromarray((mask * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(3))) / 255
    # Match the paper's tone near the frame.
    tone = np.array([a[40:350, 24:30].mean((0, 1))]) / np.array([p[40:350, 24:30].mean((0, 1))])
    p = np.clip(p * (0.5 + 0.5 * tone), 0, 255)
    out = a * (1 - m[..., None]) + p * m[..., None]
    # The drawn corners stay: lines darker than the paper around them.
    pause = arr(art("panel_pause").crop((30, 30, 303, 340)))[..., :3]
    ph, pw = pause.shape[:2]
    c = 62
    for (sy, sx, ty, tx) in [(0, 0, 0, 0), (0, pw - c, 0, w - c), (ph - c, 0, h - c, 0), (ph - c, pw - c, h - c, w - c)]:
        piece = pause[sy: sy + c, sx: sx + c]
        soft = arr(img(piece).filter(ImageFilter.GaussianBlur(14)))
        line = np.clip((soft - piece).mean(-1) / 45, 0, 1)
        yy, xx = np.mgrid[0:c, 0:c]
        fy = yy if sy == 0 else c - 1 - yy
        fx = xx if sx == 0 else c - 1 - xx
        line = np.where((fy > 15) & (fx > 15), line, 0)[..., None]
        out[ty: ty + c, tx: tx + c] = out[ty: ty + c, tx: tx + c] * (1 - line * 0.55) + np.array([120, 88, 44]) * line * 0.55
    save(img(out), "panel", colors=128)


def buttons():
    # The plaque of his Play button, without the word.
    p = art("menu_stages_play").crop((14, 15, 166, 72))
    a = arr(p)
    h, w = a.shape[:2]
    ends = [a[:, 14:28], a[:, w - 28:w - 14]]
    row = (ends[0].mean(1) + ends[1].mean(1)) / 2
    x = np.linspace(0, 1, w - 56)[None, :, None]
    mid = ends[0][:, -4:].mean(1)[:, None] * (1 - x) + ends[1][:, :4].mean(1)[:, None] * x
    light = np.exp(-((x - 0.5) ** 2) * 6) * 10 * np.exp(-((np.linspace(-1, 1, h)[:, None, None]) ** 2) * 5)
    mid[..., :3] += light[..., :1]
    rng = np.random.default_rng(6)
    mid[..., :3] += rng.normal(0, 1.5, mid.shape[:2])[..., None]
    a[:, 28:w - 28] = mid
    a[..., 3] = 255
    del row
    save(img(a), "button")
    # The round buttons, dark rim included.
    for src, name in [("btn_pause", "pause"), ("btn_resume", "resume"), ("btn_1x", "speed_1"), ("btn_2x", "speed_2"),
                      ("btn_restart", "restart"), ("btn_deck", "deck"), ("btn_config", "map")]:
        save(art(src), f"round_{name}")
    # The signs in his upgrade and sacrifice bubbles.
    for src, c, name in [("btn_upgrade1", (52, 29), "upgrade"), ("hud_sacrifice", (53, 27), "sacrifice")]:
        save(circle_cut(art(src), c, 19), f"sign_{name}")
    save(art("btn_frist_wave").crop((30, 0, 148, 113)), "first_wave")
    save(art("menu_start_caixa"), "frame")
    tip = art("panel_tooltip").crop((1, 0, 260, 148))
    ta = arr(tip)
    # The body only: the pointer at the bottom left goes.
    ta[140:] = ta[:8][::-1]
    save(img(ta), "tooltip")


def bar():
    """The wooden bar along the bottom, 806 px of his to the 800 of the screen."""
    g = art("panel_gui_baixo").crop((36, 36, 842, 150))
    a = arr(g)
    # The Arcana flame and the hourglass move, because the numbers are bigger.
    clean = a[18:84, 90:112].mean(1, keepdims=True)
    a[18:84, 12:42] = clean + np.random.default_rng(7).normal(0, 1.5, (66, 30, 1)) * np.array([1, 1, 1, 0])
    # The dots in the slots show where a card goes; they stay. The slider goes,
    # the game draws it with the wave's progress.
    low = a[86:87, 60:112].mean(1, keepdims=True)
    a[86:104, 6:116] = low + np.random.default_rng(9).normal(0, 2, (18, 110, 1)) * np.array([1, 1, 1, 0])
    # What was see-through behind the bar's shoulder stays see-through.
    full = img(a)
    save(full.resize((800, 113), LANCZOS), "bar")
    # The same bar with one long slot, for the screens between battles.
    b = a.copy()
    left, right = a[:, 132:160], a[:, 776:806]
    x = np.linspace(0, 1, 776 - 160)[None, :, None]
    edge_l, edge_r = a[:, 156:160].mean(1)[:, None], a[:, 772:776].mean(1)[:, None]
    grain = np.random.default_rng(8).normal(0, 2, (a.shape[0], 776 - 160, 1)) * np.array([1, 1, 1, 0])
    b[:, 160:776] = edge_l * (1 - x) + edge_r * x + grain
    b[:, 132:160], b[:, 776:806] = left, right
    save(img(b).resize((800, 113), LANCZOS), "bar_plain")
    flame = art("panel_gui_baixo").crop((46, 50, 80, 88))
    fa = arr(flame)
    blue = np.clip((fa[..., 2] - fa[..., 0] + 10) / 50, 0, 1)
    fa[..., 3] = blue * 255
    save(biggest(img(fa)), "flame")
    glass = art("hud_stage_clear_ampulheta")
    ga = arr(glass)
    ga[..., 3] = np.where(ga[..., 3] > 200, 255, 0)
    save(biggest(img(ga)), "hourglass")
    save(art("hud_stage_clear_barra_desempenho"), "gauge")


def screens():
    save(art("menu_start_bg").crop((81, 36, 881, 676)), "paper", colors=96)
    logo = art("menu_start_logo")
    logo = logo.crop(logo.getbbox())
    save(logo, "logo")
    b = art("menu_start_borda").crop((29, 29, 844, 683)).resize((816, 656), LANCZOS)
    save(b, "title_border")
    s = arr(art("menu_cards_menu_fundo_3").crop((42, 35, 915, 60)))
    lum = s[..., :3].mean(-1)
    soft = arr(img(np.dstack([lum] * 3)).filter(ImageFilter.GaussianBlur(9)))[..., 0]
    line = np.clip((soft - lum - 4) / 34, 0, 1)
    save(img(np.dstack([np.full_like(lum, 92), np.full_like(lum, 62), np.full_like(lum, 30), line * 255])).crop((8, 0, 865, 20)), "runes")
    skull = art("hud_caveira")
    sa = arr(skull)
    sa[..., 3] = np.where(sa[..., :3].max(-1) > 90, sa[..., 3], 0)
    save(biggest(img(sa)), "skull")
    star = art("hud_estrela_ouro")
    save(star, "star")
    save(art("misc_mouse").crop(art("misc_mouse").getbbox()).resize((34, 33), LANCZOS), "pointer")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*.png"):
        old.unlink()
    cards()
    panel()
    buttons()
    bar()
    screens()
    names = sorted(p.stem for p in OUT.glob("*.png") if p.stem != "pointer")
    rows = "\n".join(f'    ("{n}", include_bytes!("../assets/ui/{n}.png")),' for n in names)
    (ROOT / "hoa-rust" / "src" / "ui_art.rs").write_text(
        "//! Written by tools/import_ui.py from the designer's art. Don't edit by hand.\n\n"
        f"pub static ART: &[(&str, &[u8])] = &[\n{rows}\n];\n"
    )
    total = sum(p.stat().st_size for p in OUT.glob("*.png"))
    print(f"{len(list(OUT.glob('*.png')))} pictures, {total / 1024:.0f} KB", file=sys.stderr)
