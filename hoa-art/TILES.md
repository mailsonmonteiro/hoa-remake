# Heroes of Arcana: reimagining the map art

Prompts and a script that send the old game's map art to Google's Nano Banana on WaveSpeed and bring back redrawn versions that match the new hero art. Running it spends your WaveSpeed credit, one probe at a time. Two meadow probes ran on Dec 17; the second matched the 2021 colours.

## What the original "tilesets" are

The old game has no grid of small tiles. Each stage's ground is **one hand-painted 800 x 640 picture** (layer `TileSet` in the layout `Mapa Base` of the 2021 Construct 2 version), with a second picture of tall props drawn over the units so heroes can walk behind lamps and the bridge railing.

Read for this write-up (all 170 images of the 2021 version, private repo `mailsonmonteiro/Heroes-of-Arcana`):

| File | What it holds |
|---|---|
| `images/mapas-sheet0.png` | The three stage maps: meadow roads, lake meadow, river crossing with the cursed wood |
| `images/sprite6-sheet0.png` | Overlay for the river map: street lamps, bridge railing, obelisk |
| `images/pentagrama-sheet0.png` | Red summoning circle (2021 placement marker) |
| `images/checkpoint`, `spawner`, `colhedordearcana` | Editor markers (CP1, Spawner), not art |

**Not read yet:** the 2023 Construct 3 art in OneDrive `Graficos Finais` and inside `latest HoA - 20231109.c3p`. The remake's map, `Fase 1`, comes from that version, so its painted look is still unknown. `--scan` lists candidate files there for free.

## Style of the original maps

- **View:** straight top-down ground with a slight three-quarter tilt. Trees, rocks, lamps and the obelisk stand up and are seen from the front, each with a soft dark shadow at the base.
- **Scale:** trees about 50 to 60 px across, roads about 25 px wide, on an 800 x 640 map. Units are about 65 px tall, so props are small and the ground is mostly open.
- **Palette:** grass greens `#59b129`, `#6ab43b`, `#79be45` with lighter patches `#a0cc61`; a darker green band `#466f3c` along the map borders and beside every road; roads pale cream `#fcf9b0`; water mid blue with a white foam rim and cream beach; the cursed side grey-green `#6f7057`, `#728066`, `#859072` with an ochre road `#d8da87`.
- **Texture:** soft painted gradients with light mottling, not pixel art. Road edges are ragged like grass growing over sand. Water has a few light curved ripple strokes.
- **Outlines:** thin dark outlines on props (dark green on trees, dark grey on stone); the ground itself has none.
- **Props:** round puffy trees (some with red apples), grey cloud-shaped boulders, fallen logs, blank wooden signposts, tiny flower clusters and grass tufts; on the cursed side, bare twisted trees, iron street lamps with yellow light, a vine-covered obelisk, a cobblestone bridge with iron spikes and a stone skull shrine with glowing green eyes.
- **Mood:** bright, friendly and casual, like a mobile tower defense game. The river map contrasts the sunny meadow with a gloomy cursed wood, but stays light enough to play on.

The new prompts keep all of this and raise the finish to match the redrawn heroes (Kingdom Rush feel, cleaner shapes, richer light).

## What's in this folder

| File | What it is |
|---|---|
| `tiles.json` | 19 items: 4 maps, 4 ground textures, 11 props. Shared style text at the top, then each item's prompt, its source file and the crop inside it. |
| `generate_tiles.py` | The script. Python 3.8+, nothing to install. Reuses `generate_heroes.py` for the key, upload and polling, so the key works the same way. |
| `tiles/fase1_layout.png` | Flat colour layout of the remake's map, drawn from `hoa-rust/src/map.rs` (river, blocked areas, the 3 rings, the 6 entry points). Sent as the reference for `map_fase1` until the 2023 art is found. |

## The items

| Kind | Items | Used by the remake now |
|---|---|---|
| Maps (5:4) | `map_meadow_paths`, `map_lake_meadow`, `map_river_crossing`, `map_fase1` | only `map_fase1` |
| Ground only (5:4) | `map_fase1_ground`: the Fase 1 ground with no props, the base layer for the layered map | yes |
| Textures (1:1, seamless) | `tex_grass`, `tex_sand_road`, `tex_water`, `tex_cursed_ground` | grass, sand, water |
| Props (cut out) | apple tree, round tree, boulder, fallen log, signpost, bare tree, street lamp, obelisk, stone bridge, skull shrine, summoning circle | trees, boulder, log |

## Run it on your Mac

1. **Get the latest files:** `cd ~/Developing/hoa && git pull`
2. **Put the 2021 game next to them (free, once):** `git clone --depth 1 https://github.com/mailsonmonteiro/Heroes-of-Arcana originals-2021`. It's your private repo; the folder is in `.gitignore`, so it never goes into `hoa-remake`.
3. **Check before spending (free):** `cd hoa-art && python3 generate_tiles.py --items map_meadow_paths --dry-run`
4. **One probe (paid, about US$0.04):** `python3 generate_tiles.py --items map_meadow_paths --variants 1`
   It asks before spending. Results land in `output/tiles/<date-time>/`, with `index.html` showing the reference beside the new image.

Your key stays where it is, in `~/Developing/hoa/.env`. Never paste it anywhere else.

## Next probe: Fase 1 ground only

Part of the layered map plan: the ground is one painting, and trees, rocks and the cabin come later as separate cut-out images that the game places and animates. Paid, about US$0.04 (1 image, 2 references):

```
cd ~/Developing/hoa && git checkout hoa-art/tiles.json && git pull
cd hoa-art && python3 generate_tiles.py --items map_fase1_ground --variants 1 \
  --style-ref output/tiles/20261217-222317/map_meadow_paths_v1.png
```

The first line drops the uncommitted colour change from the Dec 17 probe, which this version already contains word for word. The second meadow probe goes in as the style reference, with a note to take only its colours and ignore its props and left-edge strip. The three summoning spots are painted as glowing Arcana wells (blue pool, carved rim with golden runes, small crystals), kept flat so a hero can stand on them; the game adds the moving light on top. After each map or ground image, the script now prints `check: possible strip: ...` if it finds a straight band along an edge.

## Prop sets: trees, boulders and rocks, other props

The game's trees, rocks, bushes and cabin are drawn by code today. These three items replace them with cut-out art in the style of the 2021 props, one sheet per set, so a set costs one image:

| Item | Sheet | Objects, in reading order |
|---|---|---|
| `prop_set_trees` | 3:2, two rows of three | three round trees, two apple trees, one young tree |
| `prop_set_rocks` | 3:2, two rows of three | large boulder, boulder, mossy boulder, small rock, flat stone, smaller rock |
| `prop_set_misc` | 1:1, three rows of three | log, stump, signpost, bush, wide bush, berry bush, flower clump, grass tuft, cabin |

The reference is built at run time from crops of the 2021 map (`source.crops`, placed side by side and scaled up 4x), so no original art is stored in this repo. These crops are a first choice: they may be swapped for pieces from the bought asset packs (only where the licence allows it) or from projeto2.ai.

`prop_set_all` puts all 21 objects of the three sets in one sheet, so they share one style (his ask, Dec 26). One probe (paid, about US$0.04 with 2 references):

```
cd ~/Developing/hoa && git pull
cd hoa-art && python3 generate_tiles.py --items prop_set_all --dry-run
python3 generate_tiles.py --items prop_set_all --variants 1 \
  --style-ref ../hoa-rust/assets/fase1_ground.png
```

The style reference is the approved Fase 1 ground, so the props match the map they stand on.

Into the game (free, local): `cd ../hoa-rust && python3 -I tools/import_props.py ../hoa-art/output/tiles/<stamp>/prop_set_all_v1.png --set prop_set_all`. It finds each object, names it from `cut_names`, scales it to its size on the map (round trees about 57 game px tall, as in the 2021 map), saves `assets/props/*.png` and writes `src/prop_art.rs`. If it finds a different number of objects than names, it saves nothing and lists what it found. Any kind with no picture keeps the painted sprite.

### Sizes in the game

A sheet's sizes don't matter: `import_props.py` scales every object to its own height on the map, taken from the 2021 Fase 1 map, so the props keep the original proportions to each other, to the ground and to the heroes. Heights in game pixels (the field is 800 x 640): trees and apple trees 56, cabin 66, signpost 30, boulders 26, rocks 18, bushes 16, logs and stumps 16, flowers 9, grass tufts 8. A single prop can be changed with `--height name=px`. After importing, check a battle screenshot with heroes on the map before the page is updated.

## Options worth knowing

- `--items a,b` picks items; `--kind map|ground|texture|prop|prop_set` and `--remake-only` filter.
- `--style-ref path.png` adds an approved image (for example the new Warrior or the first approved map) as a style reference, so everything looks like one set. Each reference adds about US$0.002.
- `--resolution 2k` (about US$0.055 per image) for the final maps; 1k is enough to judge a probe.
- `--scan "<Graficos Finais folder>"` lists likely map, ground and prop files from the 2023 version (free). Download the OneDrive folder first.
- Props come back with transparent backgrounds; maps and textures come back opaque.

## Cost

Nano Banana 3 at 1k is US$0.036 per image plus US$0.0018 per reference image (WaveSpeed's model page, Dec 16, 2026). All 20 items once would be about US$0.76, but the plan is one probe at a time, each on your yes.
