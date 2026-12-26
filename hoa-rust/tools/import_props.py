"""Cut a generated prop set into single cut-out pictures for the game.

Usage:
  python3 -I tools/import_props.py <set.png> --set prop_set_trees
  python3 -I tools/import_props.py <set.png> --names tree_round,tree_round,apple_tree
  python3 -I tools/import_props.py --rebuild     rewrite src/prop_art.rs from assets/props/props.json
  python3 -I tools/import_props.py --clear       remove every prop picture

A set picture holds several objects on a transparent background (or a flat
plain background, which is keyed out from the corner colour). Each object is
found as one connected shape, cropped, scaled to its size on the map and saved
to assets/props/<name>.png, and listed in assets/stages/kinds.json. Names come from the set's "cut_names" in
../hoa-art/tiles.json, in reading order (top row left to right, then the next
row), or from --names. The part of a name before the first "_" picks how the
game uses it: how it sways, how tall it stands and what it blocks (a prop's
"theme", "cells" and "chimney" can be set in props.json).

The foot (where the object meets the ground) is the bottom centre of its
lowest solid part. Check it with --report, and fix a name's size with
--height name=56. The cabin's smoke needs --chimney cabin=x,y (PNG pixels of
the saved cabin picture).

Standard library only, so it runs on the Mac as is. Local and free: it reads
and writes files and sends nothing anywhere.
"""
import argparse, json, os, re, struct, sys, zlib
from collections import deque

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
PROPS = os.path.join(ROOT, "assets", "props")
MANIFEST = os.path.join(PROPS, "props.json")
RUST = os.path.join(ROOT, "src", "prop_art.rs")
KINDS = os.path.join(ROOT, "assets", "stages", "kinds.json")
TILES = os.path.join(os.path.dirname(ROOT), "hoa-art", "tiles.json")

# Height on the map in game pixels, by the start of the name. The 2021 Fase 1
# map paints its round trees about 57 px tall, bushes 15, the boulder 27.
CELLS = {"tree": [2, 1], "apple": [2, 1], "boulder": [2, 1], "cabin": [5, 2], "flower": [0, 0], "grass": [0, 0]}
HEIGHTS = {"tree": 56, "apple": 56, "oak": 56, "pine": 60, "bush": 16, "shrub": 16,
           "rock": 18, "boulder": 26, "stone": 18, "log": 16, "stump": 16, "sign": 30,
           "flower": 9, "grass": 8, "bare": 56, "lamp": 40, "cabin": 66}
RENDER_SCALE = 2  # the game draws at 2x, so pictures keep 2 px per game pixel


# ------------------------------------------------------------------ PNG I/O

def _paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def read_png(path):
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        sys.exit("%s is not a PNG" % path)
    pos, idat, plte, trns = 8, [], None, None
    while pos < len(data):
        length, ctype = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            w, h, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
        elif ctype == b"PLTE":
            plte = chunk
        elif ctype == b"tRNS":
            trns = chunk
        elif ctype == b"IDAT":
            idat.append(chunk)
    if depth != 8 or interlace:
        sys.exit("%s: only 8-bit non-interlaced PNGs are read; re-save it" % path)
    bpp = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[color]
    raw = zlib.decompress(b"".join(idat))
    stride = w * bpp
    px, prev, i = [], bytearray(stride), 0
    for _ in range(h):
        ft = raw[i]
        line = bytearray(raw[i + 1:i + 1 + stride])
        i += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if ft == 1:
                line[x] = (line[x] + a) & 255
            elif ft == 2:
                line[x] = (line[x] + b) & 255
            elif ft == 3:
                line[x] = (line[x] + ((a + b) >> 1)) & 255
            elif ft == 4:
                line[x] = (line[x] + _paeth(a, b, c)) & 255
        prev = line
        row = []
        for x in range(w):
            if color == 6:
                row.append(tuple(line[x * 4:x * 4 + 4]))
            elif color == 2:
                row.append(tuple(line[x * 3:x * 3 + 3]) + (255,))
            elif color == 0:
                row.append((line[x],) * 3 + (255,))
            elif color == 4:
                row.append((line[x * 2],) * 3 + (line[x * 2 + 1],))
            else:
                k = line[x]
                row.append(tuple(plte[k * 3:k * 3 + 3]) + ((trns[k] if trns and k < len(trns) else 255),))
        px.append(row)
    return w, h, px


def write_png(path, w, h, px):
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    raw = b"".join(b"\x00" + bytes(v for p in row for v in p) for row in px)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(raw, 9)))
        f.write(chunk(b"IEND", b""))


# ------------------------------------------------------------------ cutting

def key_background(w, h, px):
    """Make a flat background clear when the picture has no transparency."""
    clear = sum(1 for row in px[::4] for p in row[::4] if p[3] < 16)
    if clear > 0.05 * (w // 4 + 1) * (h // 4 + 1):
        return px, "transparent background"
    corners = [px[y][x] for y in (0, 1, h - 2, h - 1) for x in (0, 1, w - 2, w - 1)]
    bg = tuple(sorted(c[i] for c in corners)[len(corners) // 2] for i in range(3))
    out = []
    for row in px:
        nr = []
        for p in row:
            d = max(abs(p[0] - bg[0]), abs(p[1] - bg[1]), abs(p[2] - bg[2]))
            a = 0 if d < 28 else 255 if d > 60 else int((d - 28) * 255 / 32)
            nr.append((p[0], p[1], p[2], min(a, p[3])))
        out.append(nr)
    return out, "background %s keyed out" % ("#%02x%02x%02x" % bg)


def components(w, h, px, cell=4):
    """Shapes on a coarse grid (cell x cell px), joined across 1-cell gaps."""
    gw, gh = (w + cell - 1) // cell, (h + cell - 1) // cell
    solid = [[False] * gw for _ in range(gh)]
    for gy in range(gh):
        for gx in range(gw):
            n = 0
            for y in range(gy * cell, min(h, gy * cell + cell)):
                for x in range(gx * cell, min(w, gx * cell + cell)):
                    if px[y][x][3] > 60:
                        n += 1
            solid[gy][gx] = n * 4 >= cell * cell  # a quarter of the cell
    seen = [[False] * gw for _ in range(gh)]
    shapes = []
    for sy in range(gh):
        for sx in range(gw):
            if not solid[sy][sx] or seen[sy][sx]:
                continue
            q = deque([(sx, sy)])
            seen[sy][sx] = True
            x0 = x1 = sx
            y0 = y1 = sy
            area = 0
            while q:
                x, y = q.popleft()
                area += 1
                x0, x1, y0, y1 = min(x0, x), max(x1, x), min(y0, y), max(y1, y)
                for dy in (-2, -1, 0, 1, 2):
                    for dx in (-2, -1, 0, 1, 2):
                        nx, ny = x + dx, y + dy
                        if 0 <= nx < gw and 0 <= ny < gh and solid[ny][nx] and not seen[ny][nx]:
                            seen[ny][nx] = True
                            q.append((nx, ny))
            shapes.append((area, (x0 * cell, y0 * cell, min(w, (x1 + 1) * cell), min(h, (y1 + 1) * cell))))
    total = gw * gh
    return [b for a, b in shapes if a > total * 0.002]


def reading_order(boxes):
    boxes = sorted(boxes, key=lambda b: (b[1] + b[3]) / 2)
    hs = sorted(b[3] - b[1] for b in boxes)
    tol = hs[len(hs) // 2] * 0.5 if hs else 0
    rows, cur, cy = [], [], None
    for b in boxes:
        c = (b[1] + b[3]) / 2
        if cur and c - cy > tol:
            rows.append(cur)
            cur = []
        if not cur:
            cy = c
        cur.append(b)
    if cur:
        rows.append(cur)
    return [b for r in rows for b in sorted(r, key=lambda b: b[0])]


def crop_scale(px, box, out_h):
    x0, y0, x1, y1 = box
    # Tighten to solid pixels, then keep a 2 px margin after scaling.
    ys = [y for y in range(y0, y1) if any(px[y][x][3] > 8 for x in range(x0, x1))]
    xs = [x for x in range(x0, x1) if any(px[y][x][3] > 8 for y in range(y0, y1))]
    x0, x1, y0, y1 = xs[0], xs[-1] + 1, ys[0], ys[-1] + 1
    sw, sh = x1 - x0, y1 - y0
    k = out_h / sh
    ow = max(1, round(sw * k))
    oh = max(1, round(out_h))
    out = []
    for oy in range(oh):
        fy0, fy1 = oy / k, (oy + 1) / k
        row = []
        for ox in range(ow):
            fx0, fx1 = ox / k, (ox + 1) / k
            acc = [0.0, 0.0, 0.0, 0.0]
            wsum = 0.0
            yy = int(fy0)
            while yy < fy1 and yy < sh:
                wy = min(fy1, yy + 1) - max(fy0, yy)
                xx = int(fx0)
                while xx < fx1 and xx < sw:
                    wx = min(fx1, xx + 1) - max(fx0, xx)
                    p = px[y0 + yy][x0 + xx]
                    wt = wx * wy
                    a = p[3] * wt
                    acc[0] += p[0] * a
                    acc[1] += p[1] * a
                    acc[2] += p[2] * a
                    acc[3] += a
                    wsum += wt
                    xx += 1
                yy += 1
            a = acc[3]
            if a <= 0:
                row.append((0, 0, 0, 0))
            else:
                row.append((round(acc[0] / a), round(acc[1] / a), round(acc[2] / a), round(a / wsum)))
        out.append(row)
    m = 2
    pad = [(0, 0, 0, 0)] * (ow + 2 * m)
    out = [list(pad) for _ in range(m)] + [[(0, 0, 0, 0)] * m + r + [(0, 0, 0, 0)] * m for r in out] + [list(pad) for _ in range(m)]
    return ow + 2 * m, oh + 2 * m, out


def find_foot(w, h, px):
    rows = [y for y in range(h) if any(p[3] > 128 for p in px[y])]
    if not rows:
        return [w / 2, h]
    bottom = rows[-1]
    band = max(2, (rows[-1] - rows[0]) // 10)
    xs = [x for y in range(bottom - band, bottom + 1) for x in range(w) if px[y][x][3] > 128]
    return [round(sum(xs) / len(xs) + 0.5, 1), float(bottom + 1)]


# ------------------------------------------------------------------ manifest

def load_manifest():
    if os.path.isfile(MANIFEST):
        with open(MANIFEST, encoding="utf-8") as f:
            return json.load(f)
    return {"props": {}}


def save_manifest(m):
    os.makedirs(PROPS, exist_ok=True)
    with open(MANIFEST, "w", encoding="utf-8") as f:
        json.dump(m, f, indent=2, sort_keys=True)
        f.write("\n")


def rs_f(v):
    s = ("%.1f" % v)
    return s


def cells_of(name, p):
    """Width and height in cells of what a prop blocks, when a stage says so."""
    return p.get("cells") or CELLS.get(name.split("_")[0], [1, 1])


def write_kinds(m):
    """The same list as src/prop_art.rs, for the stage builder."""
    about = ("height: game px on the map. foot: cells blocked when the prop blocks, [0, 0] never blocks. "
             "anchor: the foot in png px. theme: where it belongs, any theme may use any kind.")
    rows = ["    %s: %s" % (json.dumps(n), json.dumps({"theme": p.get("theme", "slime"), "height": p["draw_height"],
            "foot": cells_of(n, p), "png": "../props/%s.png" % n, "anchor": p["foot"]})) for n, p in sorted(m["props"].items())]
    with open(KINDS, "w", encoding="utf-8") as f:
        f.write('{\n  "about": %s,\n  "kinds": {\n%s\n  }\n}\n' % (json.dumps(about), ",\n".join(rows)))


def write_rust(m):
    write_kinds(m)
    lines = []
    for name in sorted(m["props"]):
        p = m["props"][name]
        ch = "Some([%s, %s])" % (rs_f(p["chimney"][0]), rs_f(p["chimney"][1])) if p.get("chimney") else "None"
        lines.append('    PropArtDef { name: "%s", png: include_bytes!("../assets/props/%s.png"), '
                     'foot: [%s, %s], draw_height: %s, chimney: %s, cells: [%d, %d] },'
                     % ((name, name, rs_f(p["foot"][0]), rs_f(p["foot"][1]), rs_f(p["draw_height"]), ch) + tuple(cells_of(name, p))))
    with open(RUST, encoding="utf-8") as f:
        src = f.read()
    head = src[:src.index("pub static PROP_ART")]
    body = "pub static PROP_ART: &[PropArtDef] = &[\n" + "".join(l + "\n" for l in lines) + "];\n"
    with open(RUST, "w", encoding="utf-8") as f:
        f.write(head + body)
    print("Wrote %s with %d picture(s)." % (os.path.relpath(RUST, ROOT), len(lines)))


def height_for(name, overrides):
    if name in overrides:
        return overrides[name]
    base = re.sub(r"_\d+$", "", name)
    if base in overrides:
        return overrides[base]
    return float(HEIGHTS.get(name.split("_")[0], 30))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("image", nargs="?", help="the generated set picture (PNG)")
    ap.add_argument("--set", help="tiles.json item id whose cut_names name the objects")
    ap.add_argument("--names", help="comma-separated names in reading order")
    ap.add_argument("--height", action="append", default=[], metavar="NAME=PX", help="height on the map in game pixels")
    ap.add_argument("--chimney", action="append", default=[], metavar="NAME=X,Y", help="chimney top in PNG pixels")
    ap.add_argument("--report", action="store_true", help="only list what would be cut")
    ap.add_argument("--rebuild", action="store_true")
    ap.add_argument("--clear", action="store_true")
    a = ap.parse_args()
    m = load_manifest()

    if a.clear:
        for name in list(m["props"]):
            p = os.path.join(PROPS, name + ".png")
            if os.path.isfile(p):
                os.remove(p)
        m["props"] = {}
        save_manifest(m)
        write_rust(m)
        return
    for c in a.chimney:
        name, xy = c.split("=")
        if name not in m["props"]:
            sys.exit("no prop named %s" % name)
        m["props"][name]["chimney"] = [float(v) for v in xy.split(",")]
    if a.rebuild or (a.chimney and not a.image):
        save_manifest(m)
        write_rust(m)
        return
    if not a.image:
        ap.error("give a set picture, or --rebuild / --clear")

    names = []
    if a.names:
        names = [n.strip() for n in a.names.split(",") if n.strip()]
    elif a.set:
        with open(TILES, encoding="utf-8") as f:
            spec = json.load(f)
        item = next((i for i in spec["items"] if i["id"] == a.set), None)
        if not item or not item.get("cut_names"):
            sys.exit("%s has no cut_names in %s" % (a.set, TILES))
        names = item["cut_names"]
    else:
        ap.error("give --set or --names")
    overrides = {}
    for hv in a.height:
        k, v = hv.split("=")
        overrides[k] = float(v)

    w, h, px = read_png(a.image)
    px, how = key_background(w, h, px)
    boxes = reading_order(components(w, h, px))
    print("%s: %dx%d, %s, %d object(s) found, %d name(s) given." % (a.image, w, h, how, len(boxes), len(names)))
    if len(boxes) != len(names):
        print("  The counts differ. Shapes found (x0, y0, x1, y1), in reading order:")
        for b in boxes:
            print("   ", b)
        sys.exit("Nothing saved. Give one name per object with --names, or fix the picture.")

    counts = {}
    planned = []
    for b, base in zip(boxes, names):
        counts[base] = counts.get(base, 0) + 1
        planned.append((b, base))
    seen = {}
    os.makedirs(PROPS, exist_ok=True)
    for b, base in planned:
        if counts[base] > 1 or base in m["props"] or any(k.startswith(base + "_") for k in m["props"]):
            n = seen.get(base, 0) + 1
            while "%s_%d" % (base, n) in m["props"] and not a.report:
                n += 1
            seen[base] = n
            name = "%s_%d" % (base, n)
        else:
            name = base
        dh = height_for(name, overrides)
        if a.report:
            print("  %-18s from %s, %s game px tall" % (name, b, dh))
            continue
        ow, oh, out = crop_scale(px, b, dh * RENDER_SCALE)
        foot = find_foot(ow, oh, out)
        write_png(os.path.join(PROPS, name + ".png"), ow, oh, out)
        m["props"][name] = {"foot": foot, "draw_height": round(oh / RENDER_SCALE, 1),
                            "source": os.path.basename(a.image), "box": list(b)}
        print("  %-18s %3dx%-3d px, foot %s, %s game px tall" % (name, ow, oh, foot, m["props"][name]["draw_height"]))
    if a.report:
        return
    save_manifest(m)
    write_rust(m)
    print("Rebuild the game to see them (sh build-web.sh). A kind with no picture is left out of the map.")


if __name__ == "__main__":
    main()
