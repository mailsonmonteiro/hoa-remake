"""Draws the Arcana well of every stage but the original map, which has its own
painted in: assets/well.png, 2 px per game pixel, centred on the well.

Usage: python3 tools/draw_well.py      (needs: pip install cairosvg)
"""
import os
import cairosvg

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def path(d, fill, line="none", w=0, extra=""):
    return '<path d="%s" fill="%s" stroke="%s" stroke-width="%s" stroke-linejoin="round" stroke-linecap="round" %s/>' % (d, fill, line, w, extra)


def ell(x, y, rx, ry, fill, line="none", w=0, extra=""):
    return '<ellipse cx="%s" cy="%s" rx="%s" ry="%s" fill="%s" stroke="%s" stroke-width="%s" %s/>' % (x, y, rx, ry, fill, line, w, extra)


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


def main():
    w, h, body = well()
    svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %s %s">%s</svg>' % (w, h, body)
    cairosvg.svg2png(bytestring=svg.encode(), write_to=os.path.join(ROOT, "assets", "well.png"), output_width=w, output_height=h)


if __name__ == "__main__":
    main()
