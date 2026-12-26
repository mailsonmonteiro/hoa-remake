#!/usr/bin/env python3
"""Puts the stage builder page together in one folder, ready to publish.

    python3 -I hoa-rust/tools/stage-builder/build.py OUT --painter WASM [--game WEB]

Copies the page, the prop pictures and stage files that the game uses today
(assets/stages/kinds.json and *.json), and cuts the small pictures for the
marks out of the game's own sheets. --painter WASM is hoa_painter.wasm, built
in painter/ with
    cargo build --release --target wasm32-unknown-unknown
--game WEB is a folder with a built game
(hoa-rust/web after build-web.sh); with it, "Play this
stage" works. Needs Pillow.
"""
import json
import pathlib
import re
import shutil
import sys

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
RUST = HERE.parent.parent
STAGES = RUST / "assets" / "stages"
ASSETS = RUST / "assets"
PAGE = ["index.html", "style.css", "app.js", "rules.js", "draw.js", "ground.js", "ground-worker.js", "painter.js", "store.js"]

# Lets the builder hand a stage to the game in its frame.
BRIDGE = """<script>
{
  const say = m => parent.postMessage(m, '*');
  addEventListener('message', async e => {
    if (e.source !== parent || e.data?.hoa !== 'play') return;
    say({ hoa: 'started', error: await window.hoaPlayStage(String(e.data.stage)) });
  });
  say({ hoa: 'ready' });
}
</script>
</body>"""


class Sheet:
    """All the small pictures on one sheet, in rows, so the page loads few files."""

    WIDTH = 1400

    def __init__(self):
        self.items = []

    def add(self, img, spot):
        self.items.append((img.convert("RGBA"), spot))

    def save(self, path):
        x = y = row = 0
        self.items.sort(key=lambda i: -i[0].height)
        for img, spot in self.items:
            if x + img.width > self.WIDTH:
                x, y, row = 0, y + row + 2, 0
            spot["cut"] = [x, y, img.width, img.height]
            x, row = x + img.width + 2, max(row, img.height)
        sheet = Image.new("RGBA", (self.WIDTH, y + row))
        for img, spot in self.items:
            sheet.paste(img, spot["cut"][:2])
        sheet.save(path, optimize=True)


def spots(sheet):
    """The Summoner, a walking slime and the well, cut from the game's art."""
    d = {}
    # Sheet cell 256, drawn 68 game px high, feet at (109.7, 209.6).
    img = Image.open(ASSETS / "heroes" / "summoner.png").convert("RGBA").crop((0, 0, 256, 256))
    k = 68 / 256
    d["summoner"] = {"dw": 68, "dh": 68, "ax": 109.7 * k, "ay": 209.6 * k}
    sheet.add(img.resize((192, 192), Image.LANCZOS), d["summoner"])
    # Walk frames of the Fighter slime: cell 128, 14 frames, 8 in a row.
    walk = Image.open(ASSETS / "monsters" / "slime_fighter.png").convert("RGBA")
    n, cell = 14, 96
    strip = Image.new("RGBA", (n * cell, cell))
    for i in range(n):
        x, y = i % 8 * 128, i // 8 * 128
        strip.paste(walk.crop((x, y, x + 128, y + 128)).resize((cell, cell), Image.LANCZOS), (i * cell, 0))
    d["well"] = {}
    sheet.add(Image.open(ASSETS / "well.png"), d["well"])
    k = 44 / 128
    d["slime"] = {"frames": n, "cell": cell, "dw": 44, "ax": 64 * k, "ay": 107.9 * k}
    sheet.add(strip, d["slime"])
    return d


def main():
    args = sys.argv[1:]
    given = {}
    for flag in ("--game", "--painter"):
        if flag in args:
            i = args.index(flag)
            given[flag] = pathlib.Path(args[i + 1])
            del args[i:i + 2]
    game = given.get("--game")
    if len(args) != 1 or "--painter" not in given:
        sys.exit(__doc__)
    out = pathlib.Path(args[0])
    (out / "data").mkdir(parents=True, exist_ok=True)
    for f in PAGE:
        shutil.copyfile(HERE / f, out / f)

    kinds = json.loads((STAGES / "kinds.json").read_text())["kinds"]
    sheet = Sheet()
    for k in kinds.values():
        sheet.add(Image.open((STAGES / k.pop("png")).resolve()), k)
    marks = spots(sheet)
    sheet.save(out / "data" / "pictures.png")
    stages = [json.loads(p.read_text()) for p in sorted(STAGES.glob("*.json")) if p.name != "kinds.json"]
    stages = [s for s in stages if "terrain" in s]
    order = ["slime", "skull", "beholder"]
    stages.sort(key=lambda s: (order.index(s["theme"]), s["name"]))
    shutil.copyfile(ASSETS / "fase1_ground.png", out / "data" / "fase1.png")
    shutil.copyfile(given["--painter"], out / "data" / "hoa_painter.wasm")
    catalog = {
        "kinds": kinds,
        "stages": stages,
        "spots": marks,
        "pictures": "data/pictures.png",
        "painted": {"fase1": "data/fase1.png"},
        "painter": "data/hoa_painter.wasm",
    }
    (out / "data" / "catalog.json").write_text(json.dumps(catalog))

    if game:
        (out / "play").mkdir(exist_ok=True)
        html = (game / "index.html").read_text()
        html = re.sub(r"</body>", lambda _: BRIDGE, html, count=1)
        (out / "play" / "index.html").write_text(html)
        for f in game.rglob("*"):
            if f.is_file() and f.name != "index.html":
                to = out / "play" / f.relative_to(game)
                to.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(f, to)
    print(f"{len(kinds)} props, {len(stages)} stages, game {'in' if game else 'left out'}: {out}")


main()
