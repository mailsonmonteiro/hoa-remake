# Changes from the original Heroes of Arcana

This log lists what the Rust remake does differently from the original
Construct 3 game (HoA - 20231109.c3p). The original's own rules and numbers
are in hoa-source/hoa_original_taxonomy.yaml (kept unchanged). The balancing
source of truth is hoa-source/hoa_balance.yaml: the same file with every change
below applied in place and marked REMAKE. Each balancing change goes in both.
This file only covers the remake's changes.

## Design changes

### 1. Opening hand draws only character cards (2026-12-15)
- Original: the first 5 cards come off the top of the shuffled deck, so the
  hand can open with only spells.
- Remake: the opening hand holds only character cards (Archer, Warrior, Mage,
  Cleric), like Monster Train. It takes the first character cards of the
  shuffled deck, up to 5. Spells stay in the deck in their shuffled order and
  come in with the normal draw (1 card every 10 s, hand max 7).
- If the deck has fewer than 5 character cards, the opening hand is just
  those cards and is not topped up with spells. With the starting deck
  (4 characters) the opening hand is Archer, Warrior, Mage and Cleric.
- Code: `opening_hand` in src/battle.rs. Test: `opening_hand_is_heroes_only`.

### 2. Curse hits an area (2026-12-16)
- Original: a hero with Curse lowers the resistance of only the monster it
  hits (-0.5 per Curse card, so that monster takes +50% damage per card).
- Remake: each hit from a cursed hero curses every monster within 60 px of
  the monster it hits, that monster included. The area is an ellipse, like
  attack ranges (60 px across, 45 px up and down). Archer arrows curse the
  area where they land. Everything else about Curse is unchanged: -1 damage
  on the hero, -0.5 resistance per Curse card, no cap and no expiry.
- A purple ring shows the cursed area on each hit.
- Code: `curse_area` and `CURSE_RADIUS` (src/data.rs). Test: `curse_hits_an_area`.

### 3. Painted Fase 1 map with moving layers (2026-12-18)
- Original: the Fase 1 map is a flat painted picture with trees and rocks
  drawn into it. Trees turn see-through when a hero or monster walks behind
  them, so the scene reads as 3D.
- Remake: a new painted ground picture (redrawn with Nano Banana) with the
  trees, rocks and cabin drawn as separate sprites on the same 29 blocked
  spots, so paths and collision are unchanged.
- Depth: heroes, monsters, trees and rocks are drawn by where their feet
  are. A tree or rock turns see-through while a hero or monster stands
  behind it, as in the original.
- Motion (looks only, no effect on play): trees sway, river glints flow,
  chimney smoke, cloud shadows, butterflies, a bird flock now and then,
  pollen, and trees shake when a monster brushes past. Key M turns it off.
- Arcana wells are pale glowing ground ringed by crystals that heroes stand
  on, not pools. Their glow fades as their Arcana runs down, they flash when
  Arcana is drawn, and they sparkle when a Cleric arrives. The free wells
  pulse when a Cleric card is selected.
- No numbers, rules or collision changed. Code: src/scenery.rs,
  src/ambient.rs, draw calls in src/draw.rs and src/main.rs.

### 4. Animated heroes (2026-12-24)
- Original: heroes are animated sprites; each attack's damage lands on a
  set frame of its animation.
- Remake: the five heroes in play (Summoner, Archer, Warrior, Mage, Cleric)
  get new animations drawn from the original art. The drawn blow lands on
  the same frame as the damage: the wind-up is fitted to each hero's hit
  frame, the follow-through is sped up when the next attack comes sooner
  (the Warrior swings every 0.45 s), and heroes idle between attacks. They
  face left or right toward their target. The Cleric loops its animation
  while drawing Arcana, timed to each draw.
- Sheets: 256 px cells at 20 fps, cut from the new animations (repo
  hoa-art/sheets, commit 1e5fae8), imported with tools/import_sheets.py.
  Each frame carries its own shadow.
- Size (Dec 24, his ask: heroes were out of proportion with the map): a
  resting hero is drawn about 19 to 25 px tall and the Summoner about 28 px,
  smaller than the trees and cabin and a little bigger than a slime. Card
  and menu icons keep their size.
- Depth sorting and see-through trees work as before (feet position is
  unchanged). A hero with no sheet is still drawn from shapes.
- Facing (Dec 24, his ask, "just like the original game"): heroes always
  mirror toward their target's side, while winding up, swinging and idling.
  When the target is nearly straight above or below, a hero keeps the side
  it already faces instead of turning back to the right.
- Effects (Dec 24, his ask): when a sheet comes with a separate effect
  layer, the effect points to the closest of 8 directions toward the
  target. Parts that can turn (streaks, stars) turn with it, mirrored on the
  left so they are never upside down; upright parts (a light pillar, ice)
  move to that side and stay upright. The Archer's effect stops at the
  release, since its real arrow flies to the target. The body animation is
  unchanged. Until those sheets arrive, the effects drawn into today's
  sheets mirror with the hero.
- Looks only: no numbers, rules or timings changed.
- Code: src/sprites.rs (player), src/hero_sheets.rs (written by
  tools/import_sheets.py), draw calls in src/draw.rs and src/main.rs.
  Tests: sprites::tests.

## Choices made where the original was unclear or incomplete

These came before this log started and are listed so nothing is hidden.
- Stage 8 added (tiers 22, 28, 34, 40, 46); the original has 7 stages.
- Demon resistance: the file says 10, which would make damage negative, so
  the remake reads it as 10%.
- Shop: two buttons after a stage, "Next stage" (challenge +0) and
  "Challenge +3". The original shows one button that adds 3.
- Shop: a bought offer leaves its slot empty until the next shop (the
  original's rule on buying twice is unclear).
- Curse: the -0.5 resistance is applied after the hit lands.
- The in-stage upgrade button is left out (unclear whether the original
  build shows it).
- Placeholder art drawn from shapes; no audio yet.
