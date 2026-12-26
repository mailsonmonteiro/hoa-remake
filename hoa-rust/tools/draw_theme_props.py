"""Draws the props of the skull and beholder lands, a few for the slime land,
and the Arcana well, as stand-ins until drawn art takes their place.

Usage: python3 tools/draw_theme_props.py      (needs: pip install cairosvg pillow)

Each prop is a small vector drawing in the look of the 2021 props: a dark
outline, two or three flat tones, light from the top left. Trees are the green
ones in other colours. A picture that came
from somewhere else (its "source" in props.json isn't this file) is never
overwritten, so imported art stays.
"""
import json, os, random, sys
import cairosvg

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import import_props as ip  # noqa: E402

ME = "draw_theme_props.py"


def path(d, fill, line="none", w=0, extra=""):
    w = w * .72 if w >= 2.6 and fill != "none" else w
    return '<path d="%s" fill="%s" stroke="%s" stroke-width="%s" stroke-linejoin="round" stroke-linecap="round" %s/>' % (d, fill, line, w, extra)


def ell(x, y, rx, ry, fill, line="none", w=0, extra=""):
    return '<ellipse cx="%s" cy="%s" rx="%s" ry="%s" fill="%s" stroke="%s" stroke-width="%s" %s/>' % (x, y, rx, ry, fill, line, w, extra)


def blobs(pts, line, tones, w=3):
    """A crown of overlapping circles, outlined as one shape and lit from the top left."""
    out = [ell(x, y, r + w, r + w, line) for x, y, r in pts]
    out += [ell(x, y, r, r, tones[0]) for x, y, r in pts]
    out += [ell(x - r * .12, y - r * .16, r * .76, r * .74, tones[1]) for x, y, r in pts]
    out += [ell(x - r * .26, y - r * .32, r * .36, r * .32, tones[2]) for x, y, r in pts if y < sum(p[1] for p in pts) / len(pts) + 6]
    return "".join(out)


def branch(pts, w0, w1, col, line):
    """A tapering limb through the points."""
    n = len(pts)
    out = ""
    for pad, c in ((3.2, line), (0, col)):
        for i in range(n - 1):
            a, b = pts[i], pts[i + 1]
            wd = w0 + (w1 - w0) * i / max(1, n - 2)
            out += '<line x1="%s" y1="%s" x2="%s" y2="%s" stroke="%s" stroke-width="%s" stroke-linecap="round"/>' % (*a, *b, c, wd + pad)
    return out


def bare(seed, col="#8a7763", light="#b09b82", line="#2e2620"):
    limbs = {
        1: [([(50, 118), (49, 92), (52, 70), (47, 48)], 13, 7), ([(51, 74), (30, 58), (20, 38), (24, 24)], 7, 3), ([(27, 52), (10, 46)], 4, 3),
            ([(50, 62), (70, 48), (78, 28), (72, 14)], 7, 3), ([(74, 40), (91, 34)], 4, 3), ([(47, 50), (40, 28), (46, 10)], 6, 3), ([(42, 32), (32, 16)], 3, 2)],
        2: [([(48, 118), (52, 96), (45, 76), (54, 52)], 14, 8), ([(47, 78), (26, 72), (14, 54)], 6, 3), ([(22, 66), (12, 72)], 3, 2),
            ([(52, 56), (36, 40), (34, 18)], 6, 3), ([(35, 32), (22, 24)], 3, 2), ([(53, 58), (74, 50), (86, 32)], 7, 3), ([(76, 48), (92, 52)], 3, 2), ([(58, 52), (62, 26), (56, 8)], 5, 2)],
    }[seed]
    back = "".join(branch(p, a, b, col, line) for p, a, b in limbs)
    # Fill again so the joints have no lines across them, then a lit side.
    fill = "".join(branch(p, a, b, col, "none").replace('stroke="none"', 'stroke="%s"' % col) for p, a, b in limbs)
    fill = fill.replace('stroke-width="16.2"', 'stroke-width="13"')
    out = back
    for p, a, b in limbs:
        n = len(p)
        for i in range(n - 1):
            wd = a + (b - a) * i / max(1, n - 2)
            out += '<line x1="%s" y1="%s" x2="%s" y2="%s" stroke="%s" stroke-width="%s" stroke-linecap="round"/>' % (*p[i], *p[i + 1], col, wd)
    for p, a, b in limbs[:4]:
        n = len(p)
        for i in range(n - 1):
            wd = a + (b - a) * i / max(1, n - 2)
            (x0, y0), (x1, y1) = p[i], p[i + 1]
            out += '<line x1="%s" y1="%s" x2="%s" y2="%s" stroke="%s" stroke-width="%s" stroke-linecap="round"/>' % (x0 - wd * .22, y0, x1 - wd * .22, y1, light, wd * .3)
    x = limbs[0][0][0][0]
    out += path("M%s 108 q-12 6 -20 12 q14 2 21 -3 q8 5 22 3 q-10 -5 -15 -12 z" % (x - 4), col, line, 2.4)
    return out


STONE = ("#8d9096", "#aeb1b5", "#62656d", "#2b2c33")


def grave(kind):
    a, b, c, line = STONE
    base = path("M6 66 q26 -10 52 0 q2 8 -4 9 h-44 q-6 -1 -4 -9z", "#6d6a58", line, 3)
    if kind == "stone":
        s = path("M13 68 V26 q0 -20 19 -20 q19 0 19 20 V68z", a, line, 3.5)
        s += path("M17 66 V27 q0 -16 15 -17 q-9 6 -9 18 V66z", b)
        s += path("M25 30 h14 M25 38 h14 M28 46 h8", "none", c, 2.6)
    elif kind == "cross":
        s = path("M26 70 V36 H12 V22 H26 V5 H40 V22 H54 V36 H40 V70z", a, line, 3.5)
        s += path("M29 67 V33 H15 V25 H29 V8 h3 V28 V67z", b)
    else:
        s = path("M12 68 V34 l8 -7 l6 6 l9 -14 l5 9 l11 -2 V68z", a, line, 3.5)
        s += path("M16 66 V36 l5 -4 V66z", b)
        s += path("M36 30 l-5 12 l6 7 l-4 12", "none", c, 2.4)
        s += path("M50 70 l8 -9 l9 5 l-1 8z", a, line, 2.6)
    return s + base


def skull(x, y, s, turn=0):
    line = "#33302b"
    g = path("M-15 -4 q0 -17 15 -17 q15 0 15 17 q0 8 -6 11 v7 h-18 v-7 q-6 -3 -6 -11z", "#e9e2cb", line, 2.6)
    g += path("M-12 -5 q1 -12 11 -13 q-6 5 -6 13 q0 8 4 12 l-3 0 q-6 -3 -6 -12z", "#fbf7e8")
    g += ell(-6, -3, 4, 4.6, line) + ell(6, -3, 4, 4.6, line) + path("M0 2 l-2 5 h4z", line)
    g += path("M-4 14 v-5 M0 14 v-5 M4 14 v-5", "none", line, 1.6)
    return '<g transform="translate(%s %s) rotate(%s) scale(%s)">%s</g>' % (x, y, turn, s, g)


def bone(x0, y0, x1, y1, w=5):
    out = ""
    for pad, c in ((4, "#33302b"), (0, "#e9e2cb")):
        out += '<line x1="%s" y1="%s" x2="%s" y2="%s" stroke="%s" stroke-width="%s" stroke-linecap="round"/>' % (x0, y0, x1, y1, c, w + pad)
        dx, dy = (x1 - x0), (y1 - y0)
        n = (dx * dx + dy * dy) ** .5
        px, py = -dy / n * w * .55, dx / n * w * .55
        for ex, ey in ((x0, y0), (x1, y1)):
            for s in (1, -1):
                out += ell(ex + px * s, ey + py * s, w * .62 + pad / 2, w * .62 + pad / 2, c)
    return out


def shard(x, y, w, h, lean, cols, line):
    """A standing crystal: x, y is the middle of its foot."""
    t = x + lean
    l, m, r = x - w / 2, x - w * .08, x + w / 2
    sh = y - h * .74
    k = lean * .74
    d = "M%s %s L%s %s L%s %s L%s %s L%s %s z" % (l, y, l + k, sh, t, y - h, r + k, sh, r, y)
    out = path(d, cols[1], line, 3)
    out += path("M%s %s L%s %s L%s %s L%s %s L%s %s z" % (l, y, l + k, sh, t, y - h, m + k, sh + h * .06, m, y), cols[0])
    out += path("M%s %s L%s %s L%s %s z" % (l + k, sh, t, y - h, m + k, sh + h * .06), cols[2])
    out += path("M%s %s L%s %s" % (l + w * .2, y - h * .12, l + k * .8 + w * .2, sh + h * .14), "none", cols[2], 2, 'opacity="0.8"')
    return out


BLUE = ("#5fd3ea", "#2f8fc4", "#d8fbff")
PINK = ("#e58af0", "#a24cc6", "#ffe2ff")
CLINE = "#2a1b55"


def crystals(parts, base="#5a4788"):
    s = "".join(shard(*p, CLINE) for p in parts)
    xs = [p[0] for p in parts]
    y = max(p[1] for p in parts)
    return s + path("M%s %s q%s -12 %s 0 q3 7 -5 7 h-%s q-8 0 -5 -7z" % (min(xs) - 14, y + 1, (max(xs) - min(xs) + 28) / 2, max(xs) - min(xs) + 28, max(xs) - min(xs) + 18), base, CLINE, 2.6)


def eye(x, y, r, iris="#e8479a", look=(0, 0)):
    s = ell(x, y, r + 3, r + 3, CLINE) + ell(x, y, r, r, "#f7f0ff") + ell(x + r * .15, y + r * .2, r * .84, r * .8, "#e3d5f5")
    s = s + ell(x - r * .06, y - r * .08, r * .82, r * .8, "#fdfaff")
    ix, iy = x + look[0], y + look[1]
    s += ell(ix, iy, r * .56, r * .56, CLINE) + ell(ix, iy, r * .47, r * .47, iris) + ell(ix, iy, r * .22, r * .36, "#1a0f33")
    return s + ell(ix - r * .2, iy - r * .24, r * .14, r * .14, "#ffffff")


def stalk(d, w=9):
    return path(d, "none", CLINE, w + 5) + path(d, "none", "#6f9b72", w) + path(d, "none", "#93c48c", w * .35, 'transform="translate(-1.6 0)"')


def recolor(src, crown, wood):
    """One of the green trees in other colours: its greens take the crown's
    tones by brightness, its trunk the wood's. So every land's trees share one
    drawing style."""
    from PIL import Image
    im = Image.open(os.path.join(ip.PROPS, src + ".png")).convert("RGBA")

    def tone(stops, v):
        v = max(0.0, min(1.0, v)) * (len(stops) - 1)
        i = min(int(v), len(stops) - 2)
        return [round(a + (b - a) * (v - i)) for a, b in zip(stops[i], stops[i + 1])]

    px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = px[x, y]
            if a:
                v = (r * .35 + g * .55 + b * .10) / 255
                leaf = max(0.0, min(1.0, (g - r + 4) / 14)) if y < im.height * .78 else 0.0
                c, w = tone(crown, v * 1.45), tone(wood, v * 1.3)
                px[x, y] = tuple(round(w[k] + (c[k] - w[k]) * leaf) for k in range(3)) + (a,)
    return im


DUSK = ((30, 20, 48), (94, 78, 122), (168, 150, 190), (214, 200, 230))
TREES = {
    "tree_arcane_1": ("tree_round_1", 58, "beholder", ((30, 16, 66), (92, 62, 164), (150, 116, 220), (222, 196, 255)), DUSK),
    "tree_arcane_2": ("tree_round_2", 58, "beholder", ((52, 14, 66), (142, 58, 158), (206, 112, 206), (255, 206, 246)), DUSK),
    "tree_arcane_3": ("tree_round_3", 56, "beholder", ((12, 34, 66), (40, 108, 146), (88, 178, 196), (208, 252, 246)), DUSK),
    "tree_slime": ("tree_round_1", 58, "slime", ((18, 40, 20), (58, 104, 42), (112, 158, 58), (190, 224, 110)), ((30, 24, 18), (92, 74, 50), (150, 124, 88), (196, 172, 130))),
}
DRIP = (path("M22 40 q4 -26 28 -28 q26 0 30 28 q0 12 -5 12 q-5 0 -4 -10 q-3 -5 -6 0 q1 22 -5 22 q-6 0 -5 -20 q-4 -6 -8 0 q0 14 -5 14 q-5 0 -4 -14 q-4 -5 -7 0 q-1 10 -5 10 q-5 0 -4 -14z", "#7ddc3c", "#2f6b1d", 2)
        + path("M30 34 q5 -15 19 -17", "none", "#dcff9d", 4) + ell(60, 21, 3.4, 2.6, "#dcff9d"))


def mushroom(cap, cap2, spots, dx=0):
    line = "#3a241c"
    s = path("M26 56 q3 -14 1 -24 h16 q-2 12 2 24 q-9 5 -19 0z", "#efe2c4", line, 3) + path("M29 54 q3 -12 1 -20 h4 q0 12 -1 21z", "#fffaf0")
    s += path("M5 34 q1 -27 30 -28 q29 1 30 28 q-14 8 -30 8 q-16 0 -30 -8z", cap, line, 3) + path("M10 31 q3 -20 23 -22 q-13 7 -14 25 q-6 -1 -9 -3z", cap2)
    for x, y, r in ((26, 19, 4.6), (44, 14, 3.6), (52, 28, 4.4), (36, 31, 3.6), (15, 29, 2.8)):
        s += ell(x, y, r, r * .85, spots)
    return s


SVG = {}


def add(name, w, h, height, theme, cells, body, tail=""):
    SVG[name] = (w, h, height, theme, cells, body, tail)


add("mushroom_red", 70, 62, 26, "slime", [1, 1], mushroom("#d8483a", "#ef7a5e", "#fff3dc"))
add("mushroom_slime", 70, 62, 22, "slime", [1, 1], mushroom("#6cc13a", "#a4e35c", "#ecffc4"))
add("slime_mound", 80, 50, 18, "slime", [1, 1],
    path("M4 42 q0 -9 9 -11 q3 -22 27 -24 q24 1 27 24 q9 2 9 11 q-2 5 -36 5 q-34 0 -36 -5z", "#66c234", "#2a5f1a", 3)
    + path("M19 32 q3 -16 17 -18", "none", "#d9ff9a", 5) + ell(47, 16, 4, 3, "#d9ff9a") + ell(54, 33, 5, 4, "#8fe04f", "#3c8a22", 1.6) + ell(30, 38, 3.4, 2.8, "#8fe04f", "#3c8a22", 1.4))
add("reeds", 56, 70, 28, "slime", [0, 0],
    "".join(path(d, "none", "#27501f", 5.4) + path(d, "none", "#6fae3e", 3) for d in ("M26 66 q-2 -26 -14 -42", "M28 66 q0 -30 -2 -52", "M30 66 q3 -24 14 -40", "M31 66 q6 -14 18 -20", "M24 66 q-6 -14 -16 -16"))
    + "".join(ell(x, y, 3.8, 8, "#7a4a24", "#38200f", 2) for x, y in ((26, 13), (12, 22), (44, 25))))

add("bare_tree_1", 100, 122, 58, "skull", [2, 1], bare(1))
add("bare_tree_2", 100, 122, 54, "skull", [2, 1], bare(2, "#7d7068", "#a3958b"))
add("grave_stone", 64, 78, 25, "skull", [1, 1], grave("stone"))
add("grave_cross", 66, 78, 27, "skull", [1, 1], grave("cross"))
add("grave_broken", 70, 78, 23, "skull", [1, 1], grave("broken"))
add("bones", 70, 40, 12, "skull", [0, 0], bone(12, 12, 54, 30) + bone(14, 31, 50, 9, 4.4) + bone(40, 33, 60, 22, 3.6))
add("skull_pile", 78, 62, 22, "skull", [1, 1], skull(18, 42, .95, -12) + skull(60, 43, .92, 10) + skull(39, 24, 1.0, 4) + skull(39, 47, .82, -3))
add("lamp", 50, 120, 50, "skull", [1, 1],
    ell(25, 26, 24, 24, "#ffe98a", extra='opacity="0.22"') + path("M22 112 V44 h6 V112z", "#4b4d57", "#1f2027", 3) + path("M12 116 q0 -9 13 -9 q13 0 13 9z", "#5d606b", "#1f2027", 3)
    + path("M13 40 l4 -22 h16 l4 22z", "#ffdf6e", "#1f2027", 3) + path("M18 37 l3 -16 h4 V37z", "#fff6c9") + path("M11 18 q14 -16 28 0z", "#4b4d57", "#1f2027", 3) + path("M25 9 v-5 M16 40 h18 M25 19 v20", "none", "#1f2027", 3))
add("obelisk", 66, 130, 62, "skull", [2, 1],
    path("M17 112 L24 22 L33 6 L42 22 L49 112z", STONE[0], STONE[3], 3.5) + path("M21 110 L27 24 L33 11 V110z", STONE[1])
    + path("M28 40 h10 M33 34 v13 M27 58 l12 8 M27 66 l12 -8 M27 82 h12 M29 90 h8", "none", "#58d08a", 2.8)
    + path("M22 84 q12 10 24 2 q4 12 2 24 h-30z", "#5f7a45", "#2f3f25", 2.2) + path("M6 122 q0 -12 10 -12 h34 q10 0 10 12z", STONE[2], STONE[3], 3.5) + path("M12 116 q2 -4 8 -4 h14", "none", STONE[1], 3))
add("tomb", 118, 84, 40, "skull", [3, 2],
    path("M12 76 V38 h94 V76z", STONE[0], STONE[3], 3.5) + path("M15 73 V41 h34 V73z", STONE[1]) + path("M5 38 q6 -20 22 -22 h64 q16 2 22 22z", "#a9acb1", STONE[3], 3.5)
    + path("M13 34 q6 -13 17 -14 h30", "none", "#d3d5d8", 4) + path("M50 76 V56 q0 -9 9 -9 q9 0 9 9 V76z", "#22222a", STONE[3], 3)
    + path("M24 52 h14 M31 47 v18 M80 52 h14 M87 47 v18", "none", STONE[2], 3.4) + skull(59, 24, .55))

add("crystal_blue", 86, 96, 44, "beholder", [2, 1], crystals([(24, 82, 18, 46, -8, BLUE), (62, 82, 18, 50, 10, BLUE), (43, 84, 24, 78, 1, BLUE)]))
add("crystal_pink", 86, 96, 42, "beholder", [2, 1], crystals([(62, 81, 18, 40, 9, PINK), (24, 81, 20, 58, -7, PINK), (45, 84, 22, 70, 4, PINK)]))
add("crystal_small", 64, 52, 18, "beholder", [1, 1], crystals([(18, 42, 13, 26, -5, PINK), (44, 42, 12, 24, 6, BLUE), (31, 43, 15, 37, 1, BLUE)]))
add("eye_plant_1", 80, 96, 38, "beholder", [1, 1],
    path("M8 88 q8 -20 28 -12 q-6 14 -28 12z M72 88 q-6 -20 -28 -12 q8 14 28 12z", "#5d8a62", CLINE, 3) + stalk("M40 90 q-10 -22 0 -44") + eye(40, 28, 20, look=(-3, 2))
    + path("M22 14 q8 -10 18 -10 M58 14 q-6 -8 -14 -10", "none", CLINE, 3))
add("eye_plant_2", 96, 90, 32, "beholder", [1, 1],
    stalk("M44 84 q-12 -14 -22 -34", 7) + stalk("M50 84 q14 -10 20 -32", 7) + stalk("M47 86 q2 -26 0 -50", 7)
    + eye(20, 40, 12, "#46c9d8", (2, 1)) + eye(74, 44, 13, "#f0a23a", (-3, 1)) + eye(48, 22, 15, "#e8479a", (1, 3)) + path("M28 86 q20 -12 42 0z", "#5d8a62", CLINE, 3))
add("rune_stone", 60, 100, 44, "beholder", [1, 1],
    path("M10 92 L14 26 Q30 2 46 20 L51 92z", "#7566a4", CLINE, 3.5) + path("M14 89 L18 28 Q26 14 32 12 L28 89z", "#9a8ac8")
    + path("M31 28 v14 M24 35 h14", "none", "#8ff5ff", 3.4) + ell(31, 58, 8, 5.5, "none", "#8ff5ff", 3) + ell(31, 58, 2.4, 2.4, "#8ff5ff") + path("M25 72 l6 8 l6 -8", "none", "#8ff5ff", 3.2)
    + path("M4 94 q26 -10 52 0 q0 4 -6 4 h-40 q-6 0 -6 -4z", "#5a4788", CLINE, 3))
add("floating_rock", 74, 92, 40, "beholder", [1, 1],
    ell(37, 86, 18, 4, "#160b33", extra='opacity="0.45"') + path("M8 34 l12 -16 l20 -6 l22 10 l6 16 l-14 14 l-12 18 l-10 -12 l-14 -6z", "#6a559e", CLINE, 3.4)
    + path("M14 33 l10 -12 l17 -5 l16 7 l-18 10 l-12 2z", "#a08bd6") + path("M39 33 l18 -9 l6 14 l-13 13 l-9 14z", "#4d3a7e", extra='opacity="0.6"') + shard(38, 22, 9, 18, 2, BLUE, CLINE))


def well():
    """2 px per game pixel, centred on the well: 58 x 39 ring, as in the painted map."""
    w, h = 220, 170
    cx, cy = w / 2, h / 2
    g = ('<defs><radialGradient id="a"><stop offset="0.25" stop-color="#d9f6ff" stop-opacity=".75"/><stop offset=".6" stop-color="#a5e6ff" stop-opacity=".30"/>'
         '<stop offset="1" stop-color="#9fe0ff" stop-opacity="0"/></radialGradient><radialGradient id="p"><stop offset="0" stop-color="#ffffff"/><stop offset=".55" stop-color="#d3f4ff"/>'
         '<stop offset="1" stop-color="#7cc7ee"/></radialGradient></defs>')
    s = g + ell(cx, cy, 106, 80, "url(#a)")
    s += ell(cx, cy + 2, 59, 41, "#557f9c") + ell(cx, cy, 58, 39, "#e9f6fb") + ell(cx, cy, 52, 34, "#8fb9cf") + ell(cx, cy, 49, 31.5, "url(#p)")
    s += ell(cx, cy, 38, 24, "none", "#ffffff", 1.8, 'opacity="0.8"') + ell(cx, cy, 24, 15, "none", "#ffffff", 1.4, 'opacity="0.7"')
    # The crystals stand where ambient.rs makes them sparkle.
    for dx, dy, r in ((-24, -21, 1.0), (3, -26, .72), (24, -21, 1.0), (36, -5, .72), (25, 9, .95), (-16, 12, .95), (-32, 1, .72)):
        x, y = cx + dx * 2, cy + dy * 2 + 8 * r
        s += ell(x + 2, y + 1, 9 * r, 3.4 * r, "#2b4a63", extra='opacity="0.4"') + shard(x, y, 14 * r, 25 * r, 0, ("#e4f8ff", "#8fc4e2", "#ffffff"), "#3f6f94").replace('stroke-width="3"', 'stroke-width="2"')
    return w, h, s


def render(w, h, body, out_h, dest):
    svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %s %s">%s</svg>' % (w, h, body)
    cairosvg.svg2png(bytestring=svg.encode(), write_to=dest, output_width=round(w * out_h / h), output_height=out_h)


def main():
    m = ip.load_manifest()
    for name, (src, height, theme, crown, wood) in TREES.items():
        if m["props"].get(name, {}).get("source", ME) != ME:
            continue
        im = recolor(src, crown, wood)
        dest = os.path.join(ip.PROPS, name + ".png")
        if name == "tree_slime":
            from PIL import Image
            over = dest + ".drip.png"
            render(100, 122, DRIP, im.height, over)
            im.alpha_composite(Image.open(over).convert("RGBA"), (max(0, (im.width - round(im.height * 100 / 122)) // 2), 0))
            os.remove(over)
        im.save(dest)
        m["props"][name] = {"foot": m["props"][src]["foot"], "draw_height": float(height), "source": ME, "theme": theme, "cells": [2, 1]}
    for name, (w, h, height, theme, cells, body, _) in SVG.items():
        have = m["props"].get(name)
        if have and have.get("source") != ME:
            print("%s: keeps the picture from %s" % (name, have.get("source")))
            continue
        dest = os.path.join(ip.PROPS, name + ".png")
        render(w, h, body, round(height * ip.RENDER_SCALE), dest)
        ow, oh, px = ip.read_png(dest)
        foot = ip.find_foot(ow, oh, px)
        m["props"][name] = {"foot": foot, "draw_height": float(height), "source": ME, "theme": theme, "cells": cells}
    ip.save_manifest(m)
    ip.write_rust(m)
    w, h, s = well()
    render(w, h, s, h, os.path.join(ip.ROOT, "assets", "well.png"))


if __name__ == "__main__":
    main()
