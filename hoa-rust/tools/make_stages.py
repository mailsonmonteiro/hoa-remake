"""The stage layouts, written as a few strokes and blobs, turned into stage
files (assets/stages/FORMAT.md).

Usage: python3 -I tools/make_stages.py            list the stages
       python3 -I tools/make_stages.py lake_meadow ...    write these
       python3 -I tools/make_stages.py --all       write every one of them

It overwrites the file, so don't run it on a stage that was edited by hand or
in the stage builder. meadow_ford (the original map) isn't made here.
Standard library only.
"""
import json, math, os, random, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "stages")
GW, GH, C = 50, 40, 16
KINDS = json.load(open(os.path.join(OUT, "kinds.json"), encoding="utf-8"))["kinds"]

# What a wood is made of: (kind, weight), and what lies around in the open.
WOODS = {
    "slime": [("tree_round_1", 4), ("tree_round_2", 4), ("tree_round_3", 4), ("apple_tree_1", 2), ("apple_tree_2", 2), ("tree_young", 2)],
    "swamp": [("tree_mangrove", 4), ("tree_willow", 4), ("tree_slime_drip", 5), ("tree_round_1", 2), ("tree_round_3", 2)],
    "skull": [("tree_dead_tall", 4), ("tree_dead_moss", 4), ("tree_dead_hollow", 3)],
    "beholder": [("tree_violet", 5), ("tree_pink_spiral", 4), ("tree_orbs", 2), ("crystals_violet", 1), ("mushroom_giant", 1)],
}
SMALL = {
    "slime": ["bush", "bush_berry", "bush_wide", "rock", "stump", "boulder_mossy", "log"],
    "swamp": ["bush_lily_leaves", "bush_wide", "stump_slime", "boulder_slime", "log_mossy", "mushrooms_spotted"],
    "skull": ["gravestone_round", "gravestone_cross", "bush_thorn", "bone_pile", "rubble_heap"],
    "beholder": ["crystals_cyan_small", "bush_berries", "plant_eye_buds", "boulder_veined", "plant_eye_flower"],
}
LOOSE = {
    "slime": ["grass_tuft", "flower_patch", "flower_patch", "grass_tuft"],
    "swamp": ["grass_tuft", "slime_puddle", "flower_patch", "slime_puddle"],
    "skull": ["rubble_small"],
    "beholder": [],
}


class Stage:
    def __init__(self, id, name, theme, note, wells, spawns, seed=1, wild=None):
        self.id, self.name, self.theme, self.note = id, name, theme, note
        self.wells, self.spawns = wells, spawns
        self.t = [["g"] * GW for _ in range(GH)]
        self.woods = set()
        self.props = []
        self.rng = random.Random(seed)
        self.wild = wild or theme

    # ---- which cells
    def cells(self, inside):
        return [(x, y) for y in range(GH) for x in range(GW) if inside(x * C + 8, y * C + 8)]

    def on_line(self, pts, width):
        def inside(px, py):
            for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
                dx, dy = x1 - x0, y1 - y0
                t = max(0, min(1, ((px - x0) * dx + (py - y0) * dy) / (dx * dx + dy * dy or 1)))
                if math.hypot(px - x0 - dx * t, py - y0 - dy * t) <= width / 2:
                    return True
            return False
        return self.cells(inside)

    def in_blob(self, x, y, rx, ry):
        return self.cells(lambda px, py: ((px - x) / rx) ** 2 + ((py - y) / ry) ** 2 <= 1)

    def in_box(self, x, y, w, h):
        return self.cells(lambda px, py: x <= px < x + w and y <= py < y + h)

    # ---- drawing
    def put(self, letter, cells, only=None):
        for x, y in cells:
            if only is None or self.t[y][x] in only:
                self.t[y][x] = letter
                self.woods.discard((x, y))
        return self

    def line(self, letter, width, *pts, **k):
        return self.put(letter, self.on_line(pts, width), **k)

    def blob(self, letter, x, y, rx, ry, **k):
        return self.put(letter, self.in_blob(x, y, rx, ry), **k)

    def box(self, letter, x, y, w, h, **k):
        return self.put(letter, self.in_box(x, y, w, h), **k)

    def wood(self, cells):
        self.woods |= {(x, y) for x, y in cells if self.t[y][x] in "gd"}
        return self

    def wood_blob(self, x, y, rx, ry):
        return self.wood(self.in_blob(x, y, rx, ry))

    def edge_woods(self, depth=34, gap=62):
        """Woods along the edges of the field, open at the entrances."""
        n = [self.rng.uniform(.25, 1.25) for _ in range(64)]

        def inside(px, py):
            d, s = min((px, py / 640 * 16), (800 - px, 16 + py / 640 * 16), (py, 32 + px / 800 * 16), (532 - py, 48 + px / 800 * 15.9))
            i = int(s)
            k = n[i] + (n[(i + 1) % 64] - n[i]) * (s - i)
            return d < depth * k and all(math.hypot(px - x, py - y) > gap for x, y in self.spawns)
        return self.wood(self.cells(inside))

    def prop(self, kind, x, y, blocks=True, scale=1, flip=False):
        assert kind in KINDS, kind
        self.props.append(dict(kind=kind, x=round(x, 1), y=round(y, 1), **({"flip": True} if flip else {}), **({"scale": scale} if scale != 1 else {}), **({"blocks": True} if blocks else {})))
        return self

    # ---- finishing
    def clear_around(self):
        for x, y in self.wells:
            self.woods -= set(self.in_blob(x, y, 58, 46))
        for x, y in self.spawns:
            self.woods -= set(self.in_blob(x, y, 40, 40))

    def fill_woods(self):
        """Trees where there is depth for them, stones and bushes on thin spots."""
        rng, feet = self.rng, []
        kinds, weights = zip(*WOODS[self.wild])
        order = sorted(self.woods, key=lambda c: (c[1], c[0]))
        for x, y in order:
            if y > 36:
                continue
            fx, fy = x * C + rng.uniform(3, 13), y * C + rng.uniform(10, 15)
            wide = 1.35 if self.theme == "skull" else 1
            if any(abs(fx - a) / 34 + abs(fy - b) / 25 < wide for a, b in feet):
                continue
            deep = sum((x + dx, y + dy) in self.woods for dx in (-1, 0, 1) for dy in (-1, 0, 1))
            if deep < 5 and rng.random() < .55:
                # Thin edges look better with gaps than as a fence.
                self.woods.discard((x, y))
                continue
            if deep >= 5 and rng.random() < .86:
                kind = rng.choices(kinds, weights)[0]
            else:
                kind = rng.choice(SMALL[self.wild])
            feet.append((fx, fy))
            self.prop(kind, fx, fy, blocks=False, scale=round(rng.uniform(.88, 1.12), 2), flip=rng.random() < .5)

    def loose(self, n=16):
        busy = [(p["x"], p["y"]) for p in self.props] + list(self.wells)
        for _ in range(n * 6):
            if n == 0 or not LOOSE[self.wild]:
                return
            x, y = self.rng.uniform(20, 780), self.rng.uniform(60, 510)
            cx, cy = int(x // C), int(y // C)
            if any(self.t[max(0, min(GH - 1, cy + j))][max(0, min(GW - 1, cx + i))] not in "gd" for i in (-1, 0, 1) for j in (-1, 0, 1)):
                continue
            if any(math.hypot(x - a, y - b) < 48 for a, b in busy):
                continue
            busy.append((x, y))
            self.prop(self.rng.choice(LOOSE[self.wild]), x, y, blocks=False, flip=self.rng.random() < .5)
            n -= 1

    def rects(self):
        """The wood cells as few rectangles."""
        left, out = set(self.woods), []
        while left:
            x, y = min(left, key=lambda c: (c[1], c[0]))
            w = 1
            while (x + w, y) in left:
                w += 1
            h = 1
            while all((x + i, y + h) in left for i in range(w)):
                h += 1
            left -= {(x + i, y + j) for i in range(w) for j in range(h)}
            out.append([x, y, w, h])
        return out

    def write(self):
        self.clear_around()
        self.fill_woods()
        self.loose()
        self.props.sort(key=lambda p: p["y"])
        doc = dict(format=1, id=self.id, name=self.name, theme=self.theme, note=self.note, wells=self.wells, spawns=self.spawns,
                   terrain=["".join(r) for r in self.t], blocked=self.rects(), props=self.props)
        save(doc)


def save(doc):
    parts = []
    for k, v in doc.items():
        if k in ("terrain", "blocked", "props") and v:
            parts.append("%s: [\n%s\n  ]" % (json.dumps(k), ",\n".join("    " + json.dumps(i) for i in v)))
        else:
            parts.append("%s: %s" % (json.dumps(k), json.dumps(v)))
    with open(os.path.join(OUT, doc["id"] + ".json"), "w", encoding="utf-8") as f:
        f.write("{\n  " + ",\n  ".join(parts) + "\n}\n")


STAGES = {}


def stage(f):
    STAGES[f.__name__] = f
    return f


# ------------------------------------------------------------- Slime King

@stage
def orchard_roads():
    s = Stage("orchard_roads", "Orchard Roads", "slime", "Two western roads join and bend around the Summoner's orchard. The wood in the middle splits every attack.",
              [[505, 265], [120, 205], [255, 440]], [[2, 95], [2, 305], [430, 530], [798, 130]], 4)
    s.wood_blob(330, 285, 72, 46).wood_blob(660, 440, 90, 60).wood_blob(60, 440, 60, 60).wood_blob(330, 60, 110, 46)
    s.edge_woods()
    s.line("p", 38, (0, 95), (110, 100), (230, 165), (420, 150), (570, 135), (655, 190), (650, 300), (540, 370), (450, 420), (430, 540))
    s.line("p", 38, (0, 305), (110, 300), (230, 165)).line("p", 38, (800, 130), (655, 190))
    s.prop("sign", 268, 208).prop("log", 590, 330).prop("boulder_1", 60, 200)
    return s


@stage
def lake_meadow():
    s = Stage("lake_meadow", "Lake Meadow", "slime", "The lake guards the Summoner's back. Both sides funnel between the water and a wood.",
              [[400, 385], [85, 300], [725, 270]], [[2, 160], [700, 2], [180, 530], [640, 530]], 7)
    s.wood_blob(200, 275, 40, 62).wood_blob(610, 285, 42, 58).wood_blob(400, 520, 80, 34)
    s.edge_woods(40)
    s.blob("w", 400, 70, 125, 150).blob("w", 400, 200, 70, 60)
    s.line("p", 36, (0, 160), (100, 170), (135, 330), (190, 430), (290, 440), (330, 330), (470, 330), (520, 440), (640, 425), (680, 300), (700, 0))
    for x, y in ((262, 150), (285, 205), (322, 252), (530, 170), (505, 226), (470, 262)):
        s.prop("reeds_cattail", x, y, blocks=False)
    s.prop("boulder_large", 300, 505).prop("sign", 60, 215)
    return s


@stage
def slime_delta():
    s = Stage("slime_delta", "Slime Delta", "slime", "A slime stream splits in two. Two bridges lead to the Summoner, and the south lies open.",
              [[400, 385], [130, 190], [670, 190]], [[2, 120], [798, 120], [2, 330], [798, 330], [400, 530]], 3, "swamp")
    s.wood_blob(270, 90, 60, 50).wood_blob(530, 90, 60, 50).wood_blob(70, 500, 80, 40).wood_blob(730, 500, 80, 40)
    s.edge_woods(36)
    s.line("o", 50, (400, -20), (400, 150)).line("o", 46, (400, 150), (290, 225), (285, 330), (160, 410), (-20, 430)).line("o", 46, (400, 150), (510, 225), (515, 330), (640, 410), (820, 430))
    s.blob("o", 400, 150, 62, 44)
    s.box("b", 256, 256, 64, 48).box("b", 480, 256, 64, 48)
    s.blob("d", 130, 300, 90, 40, only="g").blob("d", 670, 300, 90, 40, only="g").blob("d", 400, 470, 120, 40, only="g")
    for x, y, k in ((340, 235, "mushrooms_spotted"), (462, 238, "stump_slime"), (215, 440, "boulder_slime"), (590, 446, "boulder_slime"), (60, 260, "landmark_slime_well"), (735, 262, "mushrooms_spotted")):
        s.prop(k, x, y)
    return s


@stage
def sinking_bog():
    s = Stage("sinking_bog", "Sinking Bog", "slime", "A broken ring of slime around the Summoner, with four gaps to hold and enemies on every side.",
              [[400, 265], [120, 130], [680, 410]], [[2, 260], [250, 2], [600, 2], [798, 230], [560, 530], [200, 530]], 5, "swamp")
    s.wood_blob(60, 440, 60, 60).wood_blob(745, 80, 60, 60).wood_blob(420, 30, 60, 26)
    s.edge_woods(26)
    ring = [(400 + 190 * math.cos(math.radians(a)), 265 + 138 * math.sin(math.radians(a))) for a in range(0, 361, 6)]
    s.blob("d", 400, 265, 235, 180, only="g")
    for a in range(0, 360, 90):
        s.line("o", 46, *[ring[(a + k) // 6 % 60] for k in range(24, 90 - 11, 6)])
    s.blob("o", 92, 332, 54, 38).blob("o", 715, 300, 44, 34).blob("o", 160, 440, 40, 26).blob("o", 640, 95, 44, 26)
    for x, y, k in ((230, 90, "mushrooms_spotted"), (560, 440, "stump_slime"), (330, 470, "boulder_slime"), (480, 80, "boulder_slime"), (650, 230, "mushrooms_spotted"), (170, 230, "stump_slime")):
        s.prop(k, x, y)
    for x, y in ((130, 352), (60, 300), (690, 330), (200, 462), (610, 118)):
        s.prop("reeds_cattail", x, y, blocks=False)
    return s


# ------------------------------------------------------------- Skull Lord

@stage
def graveyard_gate():
    s = Stage("graveyard_gate", "Graveyard Gate", "skull", "The Summoner stands inside the old cemetery walls. Three gates, and each one can be held.",
              [[425, 255], [330, 365], [700, 450]], [[2, 290], [798, 215], [430, 530], [120, 2]], 11)
    s.wood_blob(110, 440, 80, 60).wood_blob(690, 90, 80, 50).wood_blob(400, 40, 110, 34)
    s.edge_woods(30)
    s.line("p", 38, (0, 290), (425, 265), (800, 215)).line("p", 38, (430, 540), (425, 265))
    s.line("p", 34, (120, 0), (140, 140), (180, 275))
    for b in ((224, 112, 416, 32), (224, 112, 32, 128), (224, 320, 32, 128), (608, 112, 32, 64), (608, 256, 32, 192), (224, 416, 176, 32), (464, 416, 176, 32)):
        s.box("c", *b)
    for i, (x, y) in enumerate(((285, 190), (325, 190), (365, 190), (505, 190), (545, 190), (585, 190), (505, 355), (545, 355), (585, 355), (585, 400), (505, 400))):
        s.prop(("gravestone_round", "gravestone_cross", "gravestone_round")[i % 3], x, y)
    s.prop("landmark_crypt", 560, 312).prop("coffin_stone", 290, 215)
    for x, y in ((290, 480), (530, 480), (690, 240), (190, 160)):
        s.prop("fence_iron_broken", x, y)
    for x, y in ((205, 250), (205, 330), (655, 185), (655, 268), (390, 470), (478, 470)):
        s.prop("lamp_green_flame", x, y)
    return s


@stage
def old_bridge():
    s = Stage("old_bridge", "Old Bridge", "skull", "One stone bridge and one ford cross the dark river to the Summoner. Something also comes up the eastern road.",
              [[560, 300], [170, 215], [690, 455]], [[2, 90], [200, 2], [2, 330], [798, 160], [330, 530]], 12)
    s.wood_blob(700, 60, 90, 44).wood_blob(520, 500, 110, 40).wood_blob(80, 210, 34, 40).wood_blob(330, 60, 70, 40).wood_blob(745, 330, 50, 60)
    s.edge_woods(28)
    s.line("w", 62, (520, -20), (490, 70), (380, 160), (355, 220), (355, 320), (300, 390), (150, 430), (-20, 470))
    s.line("p", 36, (0, 90), (120, 110), (240, 200), (300, 264)).line("p", 36, (0, 330), (120, 325), (240, 270), (300, 264)).line("p", 36, (200, 0), (210, 90), (240, 200))
    s.line("p", 36, (400, 264), (520, 240), (650, 235), (700, 180), (800, 160))
    s.box("b", 304, 240, 112, 48).box("f", 208, 352, 64, 112, only="w")
    for x, y in ((300, 226), (300, 310), (424, 226), (424, 310), (640, 205)):
        s.prop("lamp_green_flame", x, y)
    s.prop("boulder_skull", 480, 200).prop("bone_pile", 610, 200).prop("gravestone_round", 660, 370).prop("gravestone_cross", 700, 370).prop("boulder_1", 170, 350)
    return s


@stage
def crypt_rows():
    s = Stage("crypt_rows", "Crypt Rows", "skull", "Long crypt walls turn the way in into a slow walk back and forth. A side door in the south keeps you honest.",
              [[610, 425], [400, 225], [90, 440]], [[2, 60], [330, 2], [2, 225], [470, 530]], 13)
    s.wood_blob(740, 60, 60, 40).wood_blob(250, 515, 90, 26)
    s.edge_woods(24)
    s.box("d", 0, 160, 800, 130, only="g")
    s.line("p", 36, (0, 60), (600, 62), (700, 120), (700, 220), (620, 230), (110, 232), (85, 330), (180, 400), (610, 425))
    s.box("c", 96, 112, 528, 40).box("c", 176, 288, 624, 40)
    for i, x in enumerate((130, 210, 290, 480, 560)):
        s.prop(("gravestone_round", "gravestone_cross")[i % 2], x, 184)
    s.prop("landmark_crypt", 300, 402).prop("landmark_crypt", 745, 490).prop("ribcage", 440, 480).prop("fence_iron_broken", 40, 180)
    for x, y in ((650, 105), (650, 170), (150, 285), (150, 345), (440, 385), (760, 385)):
        s.prop("lamp_green_flame", x, y)
    s.prop("bone_pile", 520, 355).prop("coffin_stone", 200, 460)
    return s


@stage
def tar_fields():
    s = Stage("tar_fields", "Tar Fields", "skull", "Open bone land dotted with tar. No walls to hide behind, but the pools break up the crowd.",
              [[410, 260], [200, 235], [600, 440]], [[2, 140], [2, 420], [300, 2], [798, 90], [798, 370], [420, 530]], 14)
    s.wood_blob(560, 40, 60, 34).wood_blob(100, 30, 60, 26).wood_blob(180, 510, 70, 30)
    s.edge_woods(24)
    s.blob("d", 420, 260, 210, 130, only="g").blob("d", 120, 330, 110, 60, only="g").blob("d", 660, 230, 90, 60, only="g")
    for x, y, rx, ry in ((130, 130, 60, 34), (330, 120, 56, 30), (560, 150, 64, 36), (680, 270, 50, 44), (180, 345, 60, 36), (320, 410, 66, 34), (500, 390, 40, 26), (700, 450, 50, 30)):
        s.blob("o", x, y, rx, ry)
    for x, y, k in ((245, 170, "bone_pile"), (470, 120, "tree_dead_tall"), (610, 340, "boulder_skull"), (90, 230, "tree_dead_hollow"), (420, 470, "bone_pile"), (725, 190, "tree_dead_hollow"), (250, 300, "ribcage"), (520, 300, "coffin_stone")):
        s.prop(k, x, y)
    return s


@stage
def bone_cross():
    s = Stage("bone_cross", "Bone Crossroads", "skull", "Four roads meet at the Summoner between four dead woods. A cross to hold from the middle.",
              [[405, 265], [135, 265], [625, 110]], [[2, 265], [798, 265], [405, 2], [405, 530]], 15)
    s.wood(s.in_box(32, 32, 272, 144)).wood(s.in_box(512, 32, 256, 144)).wood(s.in_box(32, 352, 272, 200)).wood(s.in_box(512, 352, 256, 200))
    s.woods -= set(s.in_blob(625, 118, 70, 52)) | set(s.in_box(592, 110, 64, 80))
    s.line("p", 44, (0, 265), (800, 265)).line("p", 44, (405, 0), (405, 540)).line("p", 32, (625, 120), (625, 265))
    s.blob("p", 405, 265, 70, 52)
    for x, y in ((335, 200), (475, 200), (335, 345), (475, 345)):
        s.prop("lamp_green_flame", x, y)
    s.prop("boulder_skull", 545, 345).prop("bone_pile", 270, 200).prop("landmark_crypt", 230, 345)
    return s


# --------------------------------------------------------- Elder Beholder

@stage
def crystal_canyon():
    s = Stage("crystal_canyon", "Crystal Canyon", "beholder", "Everything pours down one canyon at you, around two crystal pillars. A back path keeps the west awake.",
              [[130, 265], [340, 350], [640, 335]], [[798, 190], [798, 265], [798, 345], [110, 2], [90, 530]], 21)
    s.line("p", 40, (800, 265), (660, 285), (560, 330), (430, 290), (300, 250), (130, 265))
    top = [(230, 60), (330, 95), (470, 80), (600, 105), (720, 80), (820, 95)]
    low = [(250, 480), (360, 455), (500, 475), (620, 445), (740, 470), (820, 450)]
    s.line("c", 90, *top).line("c", 90, *low)
    s.box("c", 220, 0, 580, 64).box("c", 240, 480, 560, 160)
    s.blob("c", 470, 215, 44, 34).blob("c", 610, 215, 30, 26)
    s.edge_woods(26)
    for x, y, k in ((520, 395, "crystals_violet"), (400, 170, "crystals_cyan_small"), (700, 170, "crystals_cyan"), (250, 170, "plant_eye_buds"), (240, 400, "crystals_cyan"), (60, 170, "landmark_eye_orb"), (300, 215, "arch_pillar"), (60, 380, "plant_eye_flower")):
        s.prop(k, x, y)
    return s


@stage
def void_isles():
    s = Stage("void_isles", "Void Isles", "beholder", "Islands over the void, tied by five bridges. Hold the bridges and nothing gets through.",
              [[400, 265], [120, 165], [680, 200]], [[2, 150], [2, 440], [798, 170], [798, 440]], 22)
    s.box("o", 0, 0, 800, 640)
    for x, y, rx, ry in ((400, 262, 140, 110), (95, 150, 125, 100), (110, 440, 160, 82), (710, 175, 130, 115), (670, 450, 180, 80)):
        s.blob("g", x, y, rx, ry)
    s.box("g", 180, 408, 144, 80).box("g", 480, 400, 96, 80)
    s.box("b", 192, 208, 96, 48, only="o").box("b", 512, 240, 96, 48, only="o").box("b", 80, 224, 48, 160, only="o").box("b", 336, 336, 48, 96, only="o").box("b", 700, 270, 48, 120, only="o")
    s.box("g", 310, 416, 90, 64)
    s.blob("d", 400, 262, 90, 66, only="g")
    for x, y, k in ((60, 90, "tree_violet"), (150, 95, "crystals_cyan_small"), (60, 480, "tree_pink_spiral"), (190, 470, "plant_eye_flower"), (740, 100, "tree_orbs"), (640, 110, "plant_eye_buds"),
                    (600, 440, "crystals_cyan"), (740, 480, "tree_violet"), (330, 200, "crystals_cyan_small"), (490, 330, "obelisk_rune"), (490, 200, "crystals_violet")):
        s.prop(k, x, y)
    s.prop("arch_broken", 400, 205).prop("arch_pillar", 640, 480)
    s.prop("rock_floating", 300, 90, blocks=False).prop("rock_floating", 520, 90, blocks=False, flip=True, scale=.8)
    return s


@stage
def the_spiral():
    s = Stage("the_spiral", "The Spiral", "beholder", "The only way in winds once around the Summoner. The other wells lie outside its walls.",
              [[405, 225], [75, 330], [735, 330]], [[60, 2], [798, 120], [2, 200], [230, 530], [620, 530]], 23)
    s.line("p", 36, (60, 0), (150, 60), (215, 130), (215, 395), (595, 395), (595, 145), (420, 145), (405, 225))
    for b in ((144, 176, 32, 288), (144, 432, 512, 32), (640, 64, 32, 400), (256, 64, 416, 32), (256, 64, 32, 288), (256, 320, 304, 32), (528, 192, 32, 160)):
        s.box("c", *b)
    s.wood_blob(400, 510, 90, 26).wood_blob(735, 480, 60, 40)
    s.edge_woods(24)
    for x, y, k in ((315, 150, "crystals_cyan"), (315, 300, "crystals_cyan_small"), (500, 300, "plant_eye_buds"), (110, 190, "landmark_eye_orb"), (700, 210, "crystals_violet"), (110, 440, "plant_eye_flower"), (500, 240, "obelisk_rune")):
        s.prop(k, x, y)
    return s


@stage
def twin_rivers():
    s = Stage("twin_rivers", "Twin Rivers", "beholder", "The Summoner holds the strip between two glowing rivers. Three fords, one on the right side only.",
              [[400, 265], [110, 270], [690, 420]], [[2, 130], [2, 430], [798, 120], [798, 330], [400, 530]], 24)
    s.wood_blob(400, 40, 70, 34).wood_blob(60, 270, 24, 34).wood_blob(700, 230, 50, 40)
    s.edge_woods(30)
    s.line("w", 52, (250, -20), (230, 100), (270, 220), (235, 340), (240, 440), (220, 560)).line("w", 52, (560, -20), (580, 110), (540, 230), (575, 330), (560, 440), (590, 560))
    s.box("f", 176, 112, 128, 64, only="w").box("f", 176, 400, 128, 64, only="w").box("f", 480, 240, 144, 64, only="w")
    s.blob("d", 400, 270, 70, 90, only="g")
    for x, y, k in ((330, 180, "crystals_cyan_small"), (470, 170, "crystals_cyan"), (470, 380, "plant_eye_flower"), (330, 340, "obelisk_rune"), (150, 210, "crystals_violet"), (660, 130, "plant_eye_buds"), (650, 340, "crystals_cyan_small")):
        s.prop(k, x, y)
    return s


@stage
def the_gaze():
    s = Stage("the_gaze", "The Gaze", "beholder", "The land is an eye and you are its pupil. Both corners are open, and two bridges cross the lids.",
              [[400, 265], [205, 265], [595, 265]], [[2, 265], [798, 265], [160, 2], [640, 2], [160, 530], [640, 530]], 25)
    lid = [(400 + 330 * math.cos(math.radians(a)), 265 + 175 * math.sin(math.radians(a)) * abs(math.sin(math.radians(a))) ** .35) for a in range(0, 361, 5)]
    s.edge_woods(26)
    s.line("o", 50, *lid)
    s.box("g", 40, 216, 96, 100).box("g", 664, 216, 96, 100)
    s.box("b", 376, 48, 48, 96, only="o").box("b", 376, 384, 48, 96, only="o")
    s.blob("d", 400, 265, 118, 90, only="g").blob("p", 400, 265, 62, 48)
    s.prop("landmark_eye_orb", 90, 190).prop("landmark_eye_orb", 710, 190, flip=True)
    for a in range(20, 360, 40):
        k = ("crystals_cyan_small", "crystals_violet", "plant_eye_buds")[a // 40 % 3]
        x, y = 400 + 122 * math.cos(math.radians(a)), 268 + 96 * math.sin(math.radians(a))
        if a not in (260, 100):
            s.prop(k, x, y)
    return s


def main():
    want = sys.argv[1:]
    if want == ["--all"]:
        want = list(STAGES)
    if not want:
        for f in STAGES.values():
            s = f()
            print("%-15s %-9s %-16s %s" % (s.id, s.theme, s.name, s.note))
        return
    for w in want:
        STAGES[w]().write()
        print("wrote", w)


if __name__ == "__main__":
    main()
