# Stage files

One JSON file per stage, in `hoa-rust/assets/stages/<id>.json`. The game reads
these files, and the stage builder reads and writes them. `kinds.json` beside
this file lists every prop kind (size, footprint, picture), so read the list
from there instead of copying it.

## The map

- 800 x 640 game pixels, x to the right, y down. The grid is 50 columns x 40
  rows of 16 px cells. Cell (cx, cy) covers x from cx*16 to cx*16+16, and the
  same for y.
- The card bar covers everything from y = 530 down, so rows 34 to 39 are never
  seen in a battle. Fill them anyway (repeat row 33).
- Heroes can stand on any free spot above y = 530. Monsters walk on free cells
  in 8 directions, and may not cut the corner of a blocked cell.

## Fields

```json
{
  "format": 1,
  "id": "meadow_ford",
  "name": "Meadow Ford",
  "theme": "slime",
  "note": "One line on how the stage plays.",
  "wells": [[171, 120], [96, 448], [528, 336]],
  "spawns": [[1, 350], [531, 530], [752, 432], [230, 530], [767, 234], [606, 2]],
  "terrain": ["50 letters", "... 40 rows, top row first"],
  "blocked": [[3, 1, 4, 2]],
  "props": [
    {"kind": "tree_round_1", "x": 120, "y": 96, "flip": true, "scale": 1.05, "blocks": true}
  ]
}
```

| Field | Needed | What it is |
|---|---|---|
| `format` | yes | Always 1. |
| `id` | yes | Lower-case letters, digits and `_`, and the same as the file name. |
| `name` | yes | Shown to the player, 24 characters at most. |
| `theme` | yes | `slime`, `skull` or `beholder`: the look, and which boss the stage leads to. |
| `note` | no | For people, not used by the game. |
| `wells` | yes | Exactly 3 centres [x, y] in pixels. The Summoner starts on the first. |
| `spawns` | yes | 3 to 6 entrances [x, y] in pixels, on the edge of the field or anywhere on it. Each monster picks one at random. |
| `terrain` | yes | 40 strings of 50 letters (table below). |
| `blocked` | no | Extra blocked areas in cells: [cx, cy, width, height]. Use it for a wood of many trees. |
| `props` | no | Pictures standing on the map. x and y are the foot, where the prop touches the ground. |
| `ground` | no | The name of a painted picture that replaces the drawn ground. Only `fase1` exists. A builder should drop it once the terrain is edited. |

Prop fields: `kind`, `x` and `y` are needed. `flip` (false) mirrors it.
`scale` (1) is best kept between 0.7 and 1.4, so trees stay in proportion to
the heroes. `blocks` (false) makes its footprint blocked.
Unknown fields are ignored. A prop with an unknown kind is left out.

## Terrain letters

| Letter | Name | Walk and build | Slime land | Skull land | Beholder land |
|---|---|---|---|---|---|
| `g` | ground | yes | bright grass | dry grey-green grass | violet moss |
| `d` | dark ground | yes, looks only | undergrowth, mud | ash and bone dust | deep purple moss |
| `p` | path | yes, looks only | cream sand road | ochre road | pale stone road |
| `f` | ford | yes | shallow water over sand | the same, murky | glowing shallows |
| `b` | bridge | yes | planks | planks | planks |
| `w` | water | no | blue water | dark swamp water | glowing arcane water |
| `o` | pool | no | green slime | black tar | starry void |
| `c` | rock | no | mossy rock wall | crypt wall | purple crystal rock |

The game draws soft, wavy edges between letters by itself, so a map made of
square cells doesn't look square. Shores, foam and road edges are added on
their own. A strip of `w` should be at least 2 cells wide and a `p` road 2
cells wide to look right.

## What is blocked

A cell is blocked when any of these is true:
1. its letter is `w`, `o` or `c`;
2. it is inside a `blocked` rectangle;
3. it is in the footprint of a prop with `"blocks": true`.

A footprint of w x h cells (`foot` in `kinds.json`) is placed like this:
left column = round(x / 16 - w / 2), bottom row = floor((y - 1) / 16), going up
h rows. Cells outside the map don't count.

## Checks (the game refuses a stage that fails one)

1. `terrain` is 40 rows of 50 known letters.
2. 3 wells, 3 to 6 spawns, all inside 0..800 x 0..532; wells between y 30
   and y 495 and x 30 and 770.
3. The cell of each well and each spawn is free.
4. Every spawn has a walkable way to every well.
5. Wells are at least 80 px apart.
6. Room for heroes: at least 60 free cells with their centre inside the
   ellipse of 130 px across and 97 px down (both radii) around the first well.

## Playing a file

The game page takes a stage file without a new build:
- drop the `.json` on the game, or
- from a script on the page: `window.hoaPlayStage(text)`. It returns `""` when
  the run starts, or the reason why the file was refused. Called before the
  game has loaded, it returns a promise of the same.

It starts a normal run of 9 stages where every stage uses that map.
