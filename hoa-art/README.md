# Heroes of Arcana: reimagining the hero cast

For the map art (stage maps, ground textures, map props), see [TILES.md](TILES.md) and `generate_tiles.py`.

Prompts and a script that send each hero's original art to Google's Nano Banana on WaveSpeed and bring back a redrawn version in one shared style. Nothing here has been run yet; running it spends your WaveSpeed credit.

## What's in this folder

| File | What it is |
|---|---|
| `heroes.json` | The cast: one entry per hero with its prompt, what the original looks like, and `source_image` (empty, to fill with the path to the original art). The shared style text sits at the top, so changing the look of the whole cast is one edit. |
| `generate_heroes.py` | The script. Python 3.8+, nothing to install. |
| `.env.example` | Template for your key file. |
| `.gitignore` | Keeps `.env` and `output/` out of git. |

## The cast

| Hero | Object in the .c3p | In play | Original look (from the itch.io screenshots) |
|---|---|---|---|
| Summoner | `Hero` | yes | Probably the white-haired swordsman with the ice blade |
| Archer | `Arqueiro` | yes | Green-hooded bowman |
| Warrior | `Guerreiro` | yes | Sword-and-shield knight |
| Mage | `Mago` | yes | Wizard with a brown pointed hat |
| Cleric | `Cleric` | yes | White-hooded figure with a crystal staff |
| Hunter | `Hunter` | no | Never seen; prompt built from stats |
| Barbarian | `Barbaro` | no | Never seen; prompt built from stats |
| Fire Mage | `MagoDeFogo` | no | Never seen; prompt built from stats |

**Not confirmed:** which drawing is which hero comes from reading the screenshots, not from the files. The Summoner is the least sure, since its object also has animations called `Priest` and `old`. I haven't seen the file names inside `Graficos Finais`, so `source_image` is empty for every hero.

**Where the originals should be:** in OneDrive, under `Graficos Finais` (characters folder). Inside the .c3p, Construct 3 normally stores sprite frames as `images/<object>-<animation>-<frame>.png`, for example `images/arqueiro-default-000.png`, so an unzipped copy of the .c3p is a second place to look. That naming is the usual Construct 3 pattern, not something I checked in this file.

## Run it

1. **Go to the folder on your Mac:** `cd ~/Developing/hoa`, where these files and an empty `.env` are saved.

2. **Put your key in `.env`**, in the same folder as the script:
   Open `.env` (it's already there, empty) and fill in the one line:
   ```
   WAVESPEED_API_KEY=your-key-here
   ```
   The script reads it from there when it runs, never prints it, and only sends it to `api.wavespeed.ai`. (Setting `WAVESPEED_API_KEY` in your terminal also works and wins over the file.)

3. **Find the original art (free).** Make sure the OneDrive folder is downloaded ("Always keep on this device"), then:
   ```
   python3 generate_heroes.py --scan "~/Library/CloudStorage/OneDrive-Personal/<path>/Graficos Finais"
   ```
   It lists likely files for each hero. Pick the clearest full-body idle frame for each and paste its path into `source_image` in `heroes.json`.

4. **Check before spending (free):**
   ```
   python3 generate_heroes.py --dry-run --variants 2
   ```
   Shows every source file, one full prompt and the cost estimate, and sends nothing.

5. **Generate:**
   ```
   python3 generate_heroes.py --variants 2
   ```
   It asks before spending. Results land in `output/<date-time>/` with `index.html` showing old and new side by side, plus `manifest.json` with the prompts and WaveSpeed job ids.

## Options worth knowing

- `--heroes archer,mage` does only those heroes. `--include-unused` adds Hunter, Barbarian and Fire Mage.
- `--model` picks the Nano Banana version: `nano-banana-3` (default, newest, transparent backgrounds), `nano-banana-pro`, `nano-banana-2` or `nano-banana`. The others give a plain white background instead.
- `--resolution 2k` for bigger art (cards, portraits). 1k is plenty for 80 px sprites.
- `--chain-style` sends the first hero's new image as a style reference for the rest, so the cast looks like one set. A good order is to run the Warrior alone first, pick the version you like, then run the rest with `--style-ref output/<run>/warrior_v1.png`.

## Cost

With the defaults (Nano Banana 3, 1k), WaveSpeed lists about US$0.04 per image, so the five heroes in play at 2 versions each come to about US$0.38. Nano Banana Pro is about US$0.13 per image. Prices are from WaveSpeed's model pages on Dec 16, 2026, and the script prints its estimate before every run.
