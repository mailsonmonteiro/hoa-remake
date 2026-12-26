#!/usr/bin/env python3
"""
Reimagine the Heroes of Arcana map art (stage maps, ground textures and map props)
with Google's Nano Banana, through WaveSpeed. Companion to generate_heroes.py,
whose key handling, upload and polling it reuses unchanged.

Runs on your own computer with Python 3.8+ and nothing else to install.
Your WaveSpeed key is read from WAVESPEED_API_KEY or from a .env file in this
folder or the one above it. The script never prints, logs or saves the key,
and only ever sends it to api.wavespeed.ai.

Typical use (see TILES.md):

  # Free: list the items, the source files and the cost; sends nothing
  python3 generate_tiles.py --dry-run

  # Free: look for the 2023 map art in your folders
  python3 generate_tiles.py --scan "~/Library/CloudStorage/OneDrive-Personal/.../Graficos Finais"

  # Paid: one probe image
  python3 generate_tiles.py --items map_fase1_ground --variants 1
"""

import argparse
import datetime as _dt
import html
import json
import os
import struct
import sys
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import generate_heroes as gh  # noqa: E402  (same folder; key handling, upload, polling)

DEFAULT_SPEC = os.path.join(HERE, "tiles.json")
DEFAULT_ORIGINALS = os.path.join(os.path.dirname(HERE), "originals-2021", "images")
KINDS = ("map", "ground", "texture", "prop", "prop_set")
SCAN_WORDS = ["mapa", "map", "fase", "tile", "tileset", "chao", "chão", "grama", "grass", "rio",
              "river", "lago", "lake", "ponte", "bridge", "arvore", "árvore", "tree", "pedra",
              "rock", "poste", "lamp", "obelisco", "cenario", "cenário", "background", "bg",
              "fundo", "terreno", "cabana", "casa", "props", "mapas"]


# ---------------------------------------------------------------- tiny PNG crop (stdlib only)

def _paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def read_png(path):
    """Decode an 8-bit, non-interlaced PNG to (width, height, RGBA rows as bytearrays)."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("%s is not a PNG" % path)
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
        elif ctype == b"IEND":
            break
    if depth != 8 or interlace:
        raise ValueError("%s: only 8-bit non-interlaced PNGs can be cropped here; crop it by hand" % path)
    bpp = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[color]
    raw = zlib.decompress(b"".join(idat))
    stride = w * bpp
    rows, prev, i = [], bytearray(stride), 0
    for _ in range(h):
        ftype = raw[i]
        line = bytearray(raw[i + 1:i + 1 + stride])
        i += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if ftype == 1:
                line[x] = (line[x] + a) & 255
            elif ftype == 2:
                line[x] = (line[x] + b) & 255
            elif ftype == 3:
                line[x] = (line[x] + ((a + b) >> 1)) & 255
            elif ftype == 4:
                line[x] = (line[x] + _paeth(a, b, c)) & 255
        rows.append(line)
        prev = line
    out = []
    for line in rows:
        if color == 6:
            out.append(line)
            continue
        rgba = bytearray()
        for x in range(w):
            if color == 2:
                rgba += line[x * 3:x * 3 + 3] + b"\xff"
            elif color == 0:
                g = line[x]
                rgba += bytes((g, g, g, 255))
            elif color == 4:
                g = line[x * 2]
                rgba += bytes((g, g, g, line[x * 2 + 1]))
            else:  # palette
                k = line[x]
                alpha = trns[k] if trns and k < len(trns) else 255
                rgba += plte[k * 3:k * 3 + 3] + bytes((alpha,))
        out.append(rgba)
    return w, h, out


def write_png(path, w, h, rows):
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    raw = b"".join(b"\x00" + bytes(r) for r in rows)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(raw, 9)))
        f.write(chunk(b"IEND", b""))


def montage_png(src, dest, boxes, scale=4, gap=16):
    """Several crops of one file side by side, each scaled up by `scale` (nearest pixel), on a clear background."""
    w, h, rows = read_png(src)
    tiles = []
    for box in boxes:
        x, y, cw, ch = box
        if x < 0 or y < 0 or x + cw > w or y + ch > h:
            raise ValueError("crop %s is outside %s (%dx%d)" % (box, src, w, h))
        big = []
        for r in rows[y:y + ch]:
            line = bytearray()
            for px in range(x, x + cw):
                line += bytes(r[px * 4:px * 4 + 4]) * scale
            big.extend([line] * scale)
        tiles.append((cw * scale, ch * scale, big))
    out_w = sum(t[0] for t in tiles) + gap * (len(tiles) + 1)
    out_h = max(t[1] for t in tiles) + gap * 2
    canvas = [bytearray(out_w * 4) for _ in range(out_h)]
    cx = gap
    for tw, th, big in tiles:
        top = gap + (out_h - 2 * gap - th)  # bottoms lined up
        for j, line in enumerate(big):
            canvas[top + j][cx * 4:(cx + tw) * 4] = line
        cx += tw + gap
    write_png(dest, out_w, out_h, canvas)


def crop_png(src, dest, box):
    x, y, cw, ch = box
    w, h, rows = read_png(src)
    if x < 0 or y < 0 or x + cw > w or y + ch > h:
        raise ValueError("crop %s is outside %s (%dx%d)" % (box, src, w, h))
    write_png(dest, cw, ch, [r[x * 4:(x + cw) * 4] for r in rows[y:y + ch]])


# ---------------------------------------------------------------- spec helpers

def source_path(item, originals):
    f = item["source"]["file"]
    if f.startswith("tiles/"):
        return os.path.join(HERE, f)
    f = os.path.expanduser(f)
    return f if os.path.isabs(f) else os.path.join(originals, f)


def build_prompt(spec, item, model):
    if item.get("lead"):
        lead = spec[item["lead"]]
    else:
        lead = spec["keep_layout"] if item.get("uses_layout_guide") else spec["keep_original"]
    parts = [lead, item["prompt"], spec["kind_rules"][item["kind"]], spec["style"]]
    if item["kind"] == "prop":
        if gh.MODELS[model]["transparent"]:
            parts.append("Transparent background, the object fully cut out with clean edges.")
        else:
            parts.append("Plain flat pure white background (#ffffff), nothing else behind the object.")
    elif item["kind"] == "prop_set":
        if gh.MODELS[model]["transparent"]:
            parts.append("Transparent background, every object fully cut out with clean edges. No contact shadows under them either, whatever the style notes say: the game adds them.")
        else:
            parts.append("Plain flat pure white background (#ffffff) behind every object, nothing else. No contact shadows under them either, whatever the style notes say: the game adds them.")
    return "\n\n".join(parts)


def build_payload(model, item, prompt, image_urls, resolution):
    payload = {"prompt": prompt, "images": image_urls, "output_format": "png",
               "aspect_ratio": item.get("aspect_ratio", "1:1")}
    if model != "nano-banana" and resolution:
        payload["resolution"] = resolution
    if gh.MODELS[model]["transparent"]:
        payload["background"] = "transparent" if item["kind"] in ("prop", "prop_set") else "opaque"
    return payload


def scan(folders):
    hits = []
    for folder in folders:
        root = os.path.expanduser(folder)
        if not os.path.isdir(root):
            print("not a folder: %s" % root)
            continue
        for dirpath, _, files in os.walk(root):
            for name in files:
                if not name.lower().endswith(gh.IMAGE_EXTS):
                    continue
                low = os.path.join(dirpath, name).lower()
                words = [w for w in SCAN_WORDS if w in low]
                if words:
                    hits.append((len(words), os.path.join(dirpath, name), words))
    hits.sort(key=lambda t: (-t[0], t[1]))
    print("%d likely map, ground or prop image(s):" % len(hits))
    for _, path, words in hits[:200]:
        print("  %s   [%s]" % (path, ", ".join(words)))
    if len(hits) > 200:
        print("  ... and %d more" % (len(hits) - 200))
    print("\nOnline-only OneDrive files may not be listed until they are downloaded.")


def edge_check(path):
    """Flag a straight strip or band along an edge of a map, like the pale strip in the 2021 crops.
    A straight seam shifts every row's colour the same way at one column, so the signed colour
    step between neighbouring columns (or rows) adds up there, while painted texture cancels out.
    Returns a short note, or "" when the edges look even."""
    try:
        w, h, px = read_png(path)
    except Exception as e:  # a format the decoder can't read is not worth failing the run
        return "edge check skipped (%s)" % e

    def col_step(x):
        d = [0, 0, 0]
        for y in range(h):
            r = px[y]
            for c in range(3):
                d[c] += r[(x + 1) * 4 + c] - r[x * 4 + c]
        return sum(abs(v) for v in d) / h

    def row_step(y):
        a, b = px[y], px[y + 1]
        d = [0, 0, 0]
        for x in range(w):
            for c in range(3):
                d[c] += b[x * 4 + c] - a[x * 4 + c]
        return sum(abs(v) for v in d) / w

    bw, bh = max(8, w * 3 // 100), max(8, h * 3 // 100)
    mid = sorted([col_step(x) for x in range(w * 3 // 10, w * 7 // 10, 3)]
                 + [row_step(y) for y in range(h * 3 // 10, h * 7 // 10, 3)])
    limit = max(6.0, 5 * mid[len(mid) // 2])
    sides = {
        "left": [(x, col_step(x)) for x in range(0, bw)],
        "right": [(w - 2 - x, col_step(w - 2 - x)) for x in range(0, bw)],
        "top": [(y, row_step(y)) for y in range(0, bh)],
        "bottom": [(h - 2 - y, row_step(h - 2 - y)) for y in range(0, bh)],
    }
    bad = []
    for side, steps in sides.items():
        at, worst = max(steps, key=lambda t: t[1])
        if worst > limit:
            bad.append("%s edge, %d px in" % (side, min(at + 1, (w if side in ("left", "right") else h) - 1 - at)))
    if abs(w / h - 1.25) > 0.002:
        bad.append("size %dx%d is not exactly 5:4" % (w, h))
    return ("possible strip: " + "; ".join(bad)) if bad else ""


def write_gallery(out_dir, manifest):
    rows = []
    for item in manifest["results"]:
        src = item.get("reference_copy") or ""
        src_tag = ('<img src="%s">' % html.escape(os.path.relpath(src, out_dir))) if src else "(none)"
        imgs = "".join('<img src="%s">' % html.escape(os.path.relpath(p, out_dir)) for p in item.get("files", []))
        err = ('<p class="err">%s</p>' % html.escape(item["error"])) if item.get("error") else ""
        rows.append("<tr><th>%s</th><td>%s</td><td>%s%s</td></tr>" % (html.escape(item["name"]), src_tag, imgs, err))
    page = """<!doctype html><meta charset="utf-8"><title>Heroes of Arcana, new map art</title>
<style>body{font-family:system-ui;background:#2b2f36;color:#eee;margin:24px}
table{border-collapse:collapse}td,th{padding:10px;border-bottom:1px solid #444;vertical-align:middle}
img{max-width:520px;max-height:420px;margin:4px;image-rendering:auto;background:repeating-conic-gradient(#555 0 25%%,#666 0 50%%) 50%%/20px 20px}
.err{color:#f88}</style>
<h1>Heroes of Arcana, new map art</h1><p>%s · model %s · %s</p>
<table><tr><th>Item</th><th>Reference sent</th><th>New</th></tr>%s</table>""" % (
        html.escape(manifest["created_at"]), html.escape(manifest["model"]),
        html.escape(str(manifest["resolution"])), "".join(rows))
    with open(os.path.join(out_dir, "index.html"), "w", encoding="utf-8") as f:
        f.write(page)


# ---------------------------------------------------------------- main

def main():
    ap = argparse.ArgumentParser(description="Reimagine the Heroes of Arcana map art with Nano Banana on WaveSpeed.")
    ap.add_argument("--spec", default=DEFAULT_SPEC, help="tiles.json with prompts and sources")
    ap.add_argument("--originals", default=DEFAULT_ORIGINALS,
                    help="folder with the old game's images (default: ../originals-2021/images)")
    ap.add_argument("--scan", nargs="+", metavar="FOLDER", help="list likely map art in these folders, then stop (free)")
    ap.add_argument("--items", help="comma-separated ids, e.g. map_meadow_paths,prop_apple_tree")
    ap.add_argument("--kind", choices=KINDS, help="only maps, ground layers, textures or props")
    ap.add_argument("--remake-only", action="store_true", help="only items the remake would use now")
    ap.add_argument("--model", default="nano-banana-3", choices=sorted(gh.MODELS))
    ap.add_argument("--resolution", default="1k", help="1k, 2k, 4k (8k on nano-banana-3; ignored by nano-banana)")
    ap.add_argument("--variants", type=int, default=1, help="versions per item (each one is a paid image)")
    ap.add_argument("--style-ref", action="append", default=[], metavar="IMAGE",
                    help="extra reference image for the look, e.g. an approved hero or map (repeatable)")
    ap.add_argument("--out", default=os.path.join(HERE, "output", "tiles"), help="where to save images")
    ap.add_argument("--dry-run", action="store_true", help="show what would be sent and the cost; no key, no calls")
    ap.add_argument("--yes", action="store_true", help="skip the 'spend this much?' question")
    args = ap.parse_args()

    if args.scan:
        scan(args.scan)
        return

    with open(args.spec, encoding="utf-8") as f:
        spec = json.load(f)
    originals = os.path.expanduser(args.originals)

    model = gh.MODELS[args.model]
    res = None if args.model == "nano-banana" else args.resolution
    if res not in model["resolutions"]:
        sys.exit("%s does not offer resolution %s; choose from %s"
                 % (args.model, res, ", ".join(str(r) for r in model["resolutions"])))

    items = spec["items"]
    if args.items:
        wanted = [i.strip() for i in args.items.split(",") if i.strip()]
        unknown = set(wanted) - {i["id"] for i in items}
        if unknown:
            sys.exit("unknown item id(s): %s" % ", ".join(sorted(unknown)))
        items = [i for i in items if i["id"] in wanted]
    if args.kind:
        items = [i for i in items if i["kind"] == args.kind]
    if args.remake_only:
        items = [i for i in items if i.get("in_remake")]
    if not items:
        sys.exit("No items selected.")

    style_refs = [os.path.expanduser(p) for p in args.style_ref]
    problems = []
    for i in items:
        p = source_path(i, originals)
        if not os.path.isfile(p):
            problems.append("%s: file not found: %s" % (i["name"], p))
    for p in style_refs:
        if not os.path.isfile(p):
            problems.append("style reference not found: %s" % p)

    n_refs = 1 + len(style_refs)
    per_image = model["resolutions"][res] + model["per_reference"] * n_refs
    total = per_image * args.variants * len(items)
    print("Model %s, resolution %s, %d item(s) x %d version(s) = %d image(s)."
          % (args.model, res or "default", len(items), args.variants, len(items) * args.variants))
    print("Estimated cost: about US$%.2f (WaveSpeed's listed prices on Dec 16, 2026)." % total)
    for i in items:
        crop = i["source"].get("crop")
        crops = i["source"].get("crops")
        where = " crop %s" % crop if crop else (" %d crops side by side" % len(crops) if crops else "")
        print("  - %s [%s, %s]: %s%s" % (i["name"], i["kind"], i.get("aspect_ratio", "1:1"),
                                         source_path(i, originals), where))
        if i.get("reference_note"):
            print("    note: %s" % i["reference_note"])

    if args.dry_run:
        print("\nPrompt for %s, as it would be sent:\n" % items[0]["name"])
        print(build_prompt(spec, items[0], args.model))
        if problems:
            print("\nFix these before a real run:\n  " + "\n  ".join(problems))
        print("\nDry run: nothing was sent.")
        return

    if problems:
        sys.exit("Fix these first:\n  " + "\n  ".join(problems))

    key = gh.get_key()
    if not args.yes:
        answer = input("\nSpend about US$%.2f of WaveSpeed credit? [y/N] " % total).strip().lower()
        if answer not in ("y", "yes"):
            print("Stopped. Nothing was sent.")
            return

    stamp = _dt.datetime.now().strftime("%Y%m%d-%H%M%S")
    out_dir = os.path.join(os.path.expanduser(args.out), stamp)
    ref_dir = os.path.join(out_dir, "references")
    os.makedirs(ref_dir, exist_ok=True)
    manifest = {"created_at": stamp, "model": args.model, "resolution": res, "results": []}
    uploaded = {}

    def url_for(path):
        if path not in uploaded:
            print("    uploading %s" % os.path.basename(path))
            uploaded[path] = gh.upload_file(path, key)
        return uploaded[path]

    for i in items:
        print("\n%s" % i["name"])
        item = {"id": i["id"], "name": i["name"], "files": [], "prediction_ids": [],
                "output_urls": [], "prompt": build_prompt(spec, i, args.model)}
        try:
            src = source_path(i, originals)
            ref = os.path.join(ref_dir, "%s_reference.png" % i["id"])
            if i["source"].get("crops"):
                montage_png(src, ref, i["source"]["crops"])
            elif i["source"].get("crop"):
                crop_png(src, ref, i["source"]["crop"])
            else:
                with open(src, "rb") as fin, open(ref, "wb") as fout:
                    fout.write(fin.read())
            item["reference_copy"] = ref
            refs = [url_for(ref)] + [url_for(p) for p in style_refs]
            prompt = item["prompt"]
            if len(refs) > 1:
                note = (" " + i["style_ref_note"]) if i.get("style_ref_note") else ""
                prompt = ("The first image is the reference described below. The other image(s) show the "
                          "new art style of the game: match their rendering, line weight and colour "
                          "treatment." + note + "\n\n" + prompt)
            for v in range(1, args.variants + 1):
                payload = build_payload(args.model, i, prompt, refs, res)
                pid, outputs = gh.submit_and_wait(args.model, payload, key)
                item["prediction_ids"].append(pid)
                for n, out_url in enumerate(outputs):
                    item["output_urls"].append(out_url)
                    suffix = "" if len(outputs) == 1 else "_%d" % (n + 1)
                    dest = os.path.join(out_dir, "%s_v%d%s.png" % (i["id"], v, suffix))
                    gh.download(out_url, dest)
                    item["files"].append(dest)
                    print("    saved %s" % dest)
                    if i["kind"] in ("map", "ground"):
                        note = edge_check(dest)
                        if note:
                            item.setdefault("edge_warnings", []).append(note)
                            print("    check: %s" % note)
        except Exception as e:  # keep going with the other items
            item["error"] = gh.redact(str(e), key)
            print("    failed: %s" % item["error"])
        manifest["results"].append(item)

    with open(os.path.join(out_dir, "manifest.json"), "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2)
    write_gallery(out_dir, manifest)
    print("\nDone. Open %s to compare." % os.path.join(out_dir, "index.html"))


if __name__ == "__main__":
    main()
