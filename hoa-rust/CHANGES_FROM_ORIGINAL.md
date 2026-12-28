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
- 8-direction effects (Dec 25): the sheets from hoa-art/sheets-8dir (repo
  commit 4016b51) are in; the Cleric keeps its old sheet.
- Placement (Dec 25, his ask: heroes landed away from the shaded spot),
  now as in the original (read from its .c3p): a hero's position is its
  feet. The preview is the hero itself with its feet on the pointer, tinted
  blue-grey on a free spot and black where it can't stand, over a dark
  25 x 18.75 px shade; the hero is created at that same point. The Cleric's
  preview snaps to the well and the Cleric is created there. Before this the
  hero was drawn about 10 px below the click. Health bars sit just under the
  feet. Where a unit stands for play (range, contact, collision) is unchanged.
- Looks only: no numbers, rules or timings changed.
- Code: src/sprites.rs (player), src/hero_sheets.rs (written by
  tools/import_sheets.py), draw calls in src/draw.rs and src/main.rs.
  Tests: sprites::tests.

### 5. Nine stages with bosses at 3, 6 and 9 (2026-12-24)
- Original: 7 stages and no bosses.
- Remake: 9 stages. Stages 3, 6 and 9 end with a boss, which walks in after
  the last group of the last wave. The bosses are the original's unused
  monsters, made bigger and stronger:
  - Slime King (stage 3): the original Slime Boss, 650 HP. Spits out 3 Slime
    Babies for each quarter of its health it loses.
  - Skull Lord (stage 6): the Skull Warrior, 2200 HP. Heals itself and every
    monster near it by 5 HP every 2 s, like the original Skull Archer.
  - Elder Beholder (stage 9): the Beholder, 5000 HP. Hits from further away,
    and monsters near it take 25% less damage, like the original Blue Beholder.
- On a boss, Curse adds at most +100% damage and stuns last half as long.
- Stage 9's wave tiers (24, 30, 36, 41, 48) are new.

### 6. A prize after each stage, artifacts and boss artifacts (2026-12-24)
- Original: only the shop.
- Remake: after each stage, pick 1 of 3 prizes: a card, a rune or an artifact.
  Taking nothing is allowed and pays nothing.
- Artifacts are new. They last the whole run and change its rules (11 common
  ones, and 3 for each of the first two bosses).
- After a boss, also pick 1 of the 3 artifacts it leaves, or take 150
  crystals. Those artifacts are never sold.

### 7. Interest cap (2026-12-24)
- Original: 20% interest on the crystals you hold, with no limit.
- Remake: still 20%, at most 50 crystals per stage. The Money Pouch artifact
  raises the limit to 75.

### 8. Boxes on the map and characters replace the shop (2026-12-24)
- Original: a shop with 5 random offers, Lock and Reroll. It's gone.
- Remake: after a stage, 2 or 3 boxes on the map point to where the monsters
  came from. Each shows its characters and the monsters of the next stage,
  with 1 to 3 skulls for how heavy they are. You pick one box.
- A box can hold more than one character (the designer's ask, 2026-12-24): 1, 2
  or 3, never the same one twice. You visit everyone in the box you pick, in
  any order and as often as you like, and the stage starts after that. The
  box with more characters has the heavier monsters.
- With more shops per stage the test bot won too often, so evolutions went
  from 150 to 200 crystals, the Skull Lord from 1800 to 2200 HP and the
  Elder Beholder from 4000 to 5000.
  - Trainer: Archer, Warrior and Mage (120), Cleric (80).
  - Chiron the centaur (changed again in change 14): evolves an Archer into a Hunter, a Warrior into a
    Barbarian, a Mage into a Fire Mage (200). These are the original's three
    unused heroes with their original damage, speed and range. The card
    keeps its cost and runes. He is never missing from more than 2 stops in
    a row.
  - Mage: 3 of the 5 spell cards (30 to 120).
  - Dealer (working name): 3 artifacts (80 to 150).
  - Witch: see change 10.
  - Old lady: removes a spell from the deck (30, and 20 more each time).
- Runes are no longer sold. They come from prizes and from the witch.
- Buying needs at least the price; the original wanted more than the price
  for a card.

### 9. The maiden upgrades the Summoner (2026-12-24)
- Original: the Summoner never changes.
- Remake: before stage 1 and after the bosses of stages 3 and 6 she offers 2
  of 3 upgrades and you take one, free: +100 health, or +3 Arcana each draw
  and +30 in its well, or +5 damage and +20 range. They add up.

### 10. The witch's pacts replace Challenge +3 (2026-12-24)
- Original: the button to the next stage adds 3 to every wave tier for good.
- Remake: that button is gone. The witch offers 3 pacts. A pact makes only
  the next stage harder and pays if you clear it: 150 crystals, 1 of 3
  artifacts or 1 of 3 Runes II.

### 11. Battle fervor (2026-12-25)
- Original: each unspent Arcana becomes 1 crystal when the stage is cleared.
- Remake (the designer's ask and number): each unspent Arcana becomes 1.2
  crystals, rounded. The heat of battle makes it worth more, a reason to use
  Clerics and take risks.
- Arcana still in the wells pays 1 crystal, as before. Interest, its cap and
  the witch's rewards don't change.

### 12. Clerics draw 5 Arcana (2026-12-25)
- Original: a Cleric draws 2 Arcana from its well every 5 seconds.
- Remake (the designer's choice): 5 every 5 seconds, as much as the Summoner. At 2
  a Cleric barely earned back its 50 Arcana in a stage, so it wasn't worth
  playing even with battle fervor.
- Nothing else changes the Cleric's draw: it has no evolution, and the
  maiden's Wellspring only helps the Summoner. Deep Wells and King's Crown
  still give it more to draw.

### 13. Battle levels are back (2026-12-25)
- Original: click a hero and pay 30, then 60, then 90 Arcana for up to 3
  levels. It's all written in the 2023 file, but its button is switched off.
- Remake (the designer's ask): the button works again, with the original's
  numbers. Each level gives +20% max health, a full heal and the class's own
  gains (per level): Archer +1 damage, range x1.25, wait x0.9325. Warrior +2
  damage, wait x0.865. Mage +2 damage, range x1.0675, wait x0.9325. Hunter
  damage x1.0675, range x1.135, wait x0.9325, critical x1.1. Barbarian damage
  x1.135, wait x0.865, stun +0.5 s. Fire Mage damage x1.135, range x1.0675,
  wait x0.9325.
- Clicking a hero shows Upgrade and Sacrifice side by side; key U upgrades.
  Pointing at Upgrade tells what the level gives. Blue stars under the health
  bar show the level (a gold star over the head still means evolved).
- Chosen by the remake: the Cleric and the Summoner gain health only, as in
  the original, but stop at 3 levels like the rest (START; the original had
  no limit). A sacrifice pays the same at any level.
- Levels last until the hero falls or the stage ends.
- Code: `level_gain` in src/data.rs, `upgrade` in src/battle.rs. Test:
  `battle_levels_use_the_originals_prices_and_gains`.

### 14. Evolution is a card you play on a hero (2026-12-25)
- Before (change 8): Chiron evolved a card in the deck for good, for 200.
- Remake (the designer's choice): Chiron sells Hunter, Barbarian and Fire Mage
  cards, one of each per visit, for 120 crystals (START). The card is drawn in
  battle and played on an Archer, Warrior or Mage in the field for 10 Arcana
  (START), which turns into the new class until the stage ends. The card is
  back in the deck for the next stage.
- The hero keeps its runes, artifacts, weapon spells and battle levels,
  counted with the new class's gains. Its health, damage, range and damage
  per second never end up lower than they were. It heals fully and strikes at
  once.
- While the card is picked, every hero it fits glows gold. With none in the
  field the card stays in the hand. It's never in the opening hand (change 1).
- The Arcana cost decides the difficulty: with levels and discards in use,
  the test bot wins 41% of runs at 10, about 23% at 20 and 6% at 50. It won
  45% before this change.
- Code: `evolve` in src/battle.rs. Tests: `an_evolution_card_turns_a_matching_hero`,
  `evolving_never_makes_a_hero_weaker`.

### 15. Discard a card to draw another (2026-12-25)
- Original: no discarding.
- Remake (the designer's ask): pick a card and press the Discard button above
  it (or key D). It goes under the deck and the top card takes its place at
  once. Free, with 5 seconds of game time between uses (START); the button
  counts them down. The draw every 10 seconds doesn't change.
- Not with an empty deck, where the same card would come straight back.
- A Thunder comes back with the uses it had left.
- Code: `discard` in src/battle.rs. Test:
  `a_discard_goes_under_the_deck_and_draws_the_top_card`.

### 16. Slimes animated from the original drawings (2026-12-26)
- Original: the three small slimes have one 30-frame hop, and every other
  monster is a still picture.
- Remake: the same drawings, not redrawn, now move. The Slime Baby, Slime
  Fighter, Slime Demon and Slime King each have a walk, an attack and a
  resting clip, and the King has one more for when his Babies pop out.
- Looks only: health, damage, speed, reach and attack timing are unchanged.
  The drawn blow lands at the moment the damage does.
- Art: hoa-art/monster-sheets. Code: src/monsters.rs, src/monster_sheets.rs
  (written by tools/import_monsters.py). Tests: in src/monsters.rs.

### 17. Trees, rocks and props redrawn in the 2021 style (2026-12-26)
- Original: the Fase 1 map paints round dark-green trees, apple trees, grey
  boulders, bushes, a fallen log and a signpost into the map picture.
- Remake (change 3) drew trees, pines, bushes, rocks and the cabin in code.
  Now they are 21 cut-out pictures from one Nano Banana sheet made after the
  2021 props, so they share one style: round and apple trees, boulders and
  rocks, bushes, a log, a stump and the cabin. Pines are gone, as in the
  original. Signpost, flowers and grass tuft are cut but not placed yet.
- Sizes follow the 2021 map, not the sheet: trees about 56 game px tall,
  cabin 66, boulders 24 to 30, bushes 16, rocks 10 to 16.
- Trees stand a little further apart inside the same blocked areas (as in
  the original woods), and logs and stumps take some rock spots. Paths,
  blocked areas, sway, shadows and see-through trees are unchanged.
- Art: assets/props (cut by tools/import_props.py, sizes in
  assets/props/props.json). Code: src/scenery.rs, src/prop_art.rs.

### 18. The last two bosses animated from the original drawings (2026-12-26)
- Remake: the Skull Lord of stage 6 is the hooded black and gold skull with the
  bone staff, a boss drawn for the original that never got into it. The
  Elder Beholder of stage 9 is the purple Beholder. Both walk, attack and
  rest, and the Skull Lord raises its staff when it heals.
- Looks only: names, health, damage, speed, reach and skills are unchanged.
- Art: hoa-art/monster-sheets. Code: src/monster_sheets.rs.

### 19. Hunter, Barbarian and Fire Mage drawn as themselves (2026-12-26)
- Original: the three evolved heroes were drawn for the game but never got
  into a finished one.
- Remake (change 14) showed them as a tinted Archer, Warrior and Mage. Now
  each has its own animated drawing on the map, on its card and in the
  placement preview, a little bigger than the hero it evolves from.
- Same rules as the other heroes: they face their target's side, effects go
  to the closest of eight directions, and the drawn blow lands with the
  damage. The Hunter's two drawn shots come as close together as its arrows.
- Looks only: damage, range, speed, health and prices are unchanged.
- Art: hoa-art/sheets-evolved. Code: src/sprites.rs, src/hero_sheets.rs
  (written by tools/import_sheets.py --add). Tests: in src/sprites.rs.

### 20. The Cleric jumps when the Arcana comes in (2026-12-26)
- Remake (change 4) played one looping hop the whole time a Cleric was on a
  well. Now it works in a calm loop and does one small jump per draw, at the
  top of the jump, gem flashing, on the very moment the Arcana is added.
- On a dry well it rests and never jumps. The jump follows the battle's own
  clock, so it stays in step when paused and at 20x speed.
- Looks only: 5 Arcana every 5 seconds, as before.
- `Unit::since_collect` (src/battle.rs) is set at that moment, for the sound too.
- Art: hoa-art/sheets-cleric. Code and tests: src/sprites.rs.

### 21. Sound and music (2026-12-26)
- Original: sounds and a few tracks in the 2021 version.
- Remake: 31 moments have a sound, each on the frame it belongs to: a blow on
  the drawn hit, Arcana as the Cleric's jump peaks, a shot as it leaves the
  bow and again as it lands. Repeats vary a little in pitch and share a limit,
  so a crowded fight stays clear.
- Music: one track for the menus and the map, one for battle, and one for each
  boss from the moment it walks in. Tracks fade into each other.
- Speaker button (or Q) mutes, the button beside it has one slider for music
  and one for effects, and the browser remembers them. Pausing silences the
  battle, and a hidden tab makes no sound.
- Looks and sound only: no rule or number changes.
- The sounds are bought, so they aren't in this repo. A build without them is
  silent and otherwise the same (see hoa-rust/build.rs).
- Code: src/audio.rs, src/sound_ui.rs, web/hoa_audio.js, build.rs,
  tools/import_sounds.py. Tests: src/audio.rs, src/sim_tests.rs,
  tools/test_audio.mjs.

### 22. The designer's own cards, boards and buttons (2026-12-26)
- Original: the 2023 hero cards, the wooden boards, the round buttons and the
  card bar were drawn for the game; many never got into it.
- Remake drew all of that in code. Now every screen is made of those pieces:
  - Cards: the 2023 frame, hero pictures and the four signs under them, with
    this game's numbers in the boxes (health, range, damage, seconds between
    hits). Evolutions share the frame and carry a star. Spells have the blue
    strip of the old spell cards. Point at a card to read it in full.
  - Battle: the card bar with its seven slots, the round pause and speed
    buttons, the first wave button, and signs on Upgrade and Sacrifice.
  - Pause is a board with map motion, resume, restart (asks once) and the
    deck. Click past it to place cards while time stands still, as before.
  - Between battles: parchment pages with framed choices; decks of up to 20
    show whole cards. The title has the logo and all seven heroes, and the
    rules moved to a "How to play" page.
- Lettering: Amaranth (SIL Open Font License, assets/fonts), close to the
  "Stage Clear" board.
- The spell pictures and rune stones were made for the remake. Stand-in: the
  rune that lowers a card's cost (an Arcana orb on the range rune's stone).
- Looks only: no rule or number changed.
- Art: hoa-art/cards-menus, cut by tools/import_ui.py into assets/ui. Code:
  src/ui.rs, src/ui_art.rs (written by the tool), src/between.rs, src/main.rs.

### 23. The characters on the map as drawings (2026-12-26)
- Not in the original (changes 6 to 10 added them, drawn from shapes).
- Remake: Chiron, the Witch, the Old lady and the Maiden have drawings in the
  heroes' style, made with Nano Banana. The Maiden wears a blindfold of
  flowers whose small thorns hurt her, the designer's idea. The Trainer (a gladiator), the Mage (a
  hooded wizard) and the Dealer (a bandit in a sombrero) are the designer's
  own drawings, which no game had used yet.
- Everyone has the same body size and ground line in the map boxes, on the
  tabs and on their own screen, and breathes slowly.
- Looks only: prices, wares and pacts are unchanged.
- Art: hoa-art/map-characters, cut to size by tools/import_npcs.py into
  assets/npcs. Code and tests: src/npc_pics.rs, src/npc_table.rs.

### 24. Fifteen stages on three lands (2026-12-26)
- Original: one collision layout, Fase 1, for every stage. The other maps
  drawn for the game (lake, bridge, crossroads, crypts) never got one.
- Remake: five stages for each boss, and the land always matches the boss you
  meet next. Stages 1 to 3 are the Slime King's meadow and swamp, 4 to 6 the
  Skull Lord's dead land, 7 to 9 the Elder Beholder's violet land. Each run
  deals three of the five at random, none twice.
- The original map is Meadow Ford, one of the Slime King's, with the same
  blocked cells, wells and entrances. Four others start from maps the designer
  drew: Orchard Roads, Lake Meadow, Old Bridge and Bone Crossroads.
- They play differently, not just look it: 3 to 6 entrances, bridges, fords,
  walls, islands, long ways round, wells inside or outside the defences.
- A stage is a file, assets/stages/<id>.json, described in
  assets/stages/FORMAT.md. Drop one on the game and every stage of a new run
  uses it.
- Balance: no number changed. Each stage was compared with the original map by
  the test bot (hoa_balance.yaml, change 24). The bot now places its heroes by
  looking at the ways in, on any map, so it wins more than it did before:
  about 65% of runs on the original map against 41% with its old fixed spots.
  Compare new figures only with that 65%.
- Art: hoa-art/themes, brought in by tools/import_themes.py. The ground is
  painted from the terrain letters by src/ground.rs. Code: src/stages.rs,
  src/scenery.rs, src/ambient.rs, src/stage_file.rs; layouts in
  tools/make_stages.py. Tests: src/sim_tests.rs, tools/test_stage_file.mjs.

### 25. A stage builder (2026-12-26)
- Original: maps were laid out in Construct, inside the game's own project.
- Remake: a page for drawing stages with the mouse: a ground brush, fill and
  eraser, every prop at its game size, the three wells, the entrances and
  blocked cells, with undo, a grid and the monsters' routes. It reads and
  writes the stage files of change 24, says in plain words what the game would
  refuse, and plays the stage in the game.
- The ground is painted by the game's own code, so both look the same.
- No rule or number changed. Code: tools/stage-builder (see its README.md).

### 26. The Alchemist, the Druid and the Necromancer (2026-12-26)
- Original: all three were drawn and never coded.
- Remake: the Alchemist is a fifth base card (50 Arcana, 120 crystals, also a
  prize). It throws a flask that splashes and leaves a puddle for 4 seconds.
  Puddles add up.
- Every spell card you play also goes into the next 3 flasks of each Alchemist
  in the field: Thunder stuns, Cure heals your units in the puddle, Endurance
  shields them, Curse curses, Eagle Eyes doubles the puddle's area. The dot
  beside the Alchemist shows the spell.
- A hero can now have more than one evolution, and the card you play decides:
  - Druid: its hits root a monster to the spot, it grows up to two thorn trees
    that monsters go for, and beside a well it puts a little Arcana back.
  - Necromancer: monsters that die near it rise as skeletons that fight for
    you, three at most, for 15 seconds. Not bosses.
- Trees and skeletons hold no card and can't be levelled, sacrificed or given
  a spell.
- The Trainer now shows 4 of his 5 cards, and Chiron 3 of his 5, first those
  that fit the heroes in your deck.
- Every number is a starting guess (START in hoa_balance.yaml, under
  progression.alchemist_line). The test bot wins
  64.5% of runs without the line, 60.8% taking it like any other hero, 68.2%
  favoring it, 67.0% with Druids only and 58.9% with Necromancers only (2,000
  runs each on the 15 stages).
- The three heroes move with their own drawings, on the map and on their
  cards. The Alchemist's splash plays where the flask lands, the Druid's
  branches hold the rooted monster and stand as thorn trees, and the
  Necromancer's ghosts rise with each skeleton. Puddles and skeletons are
  drawn in code. The sounds were already in the game.
- Art: hoa-art/sheets-alchemist, brought in by tools/import_sheets.py --add,
  tools/import_alchemy_art.py and tools/import_ui.py.
- Code: src/alchemy.rs, src/alchemy_art.rs, src/data.rs, src/battle.rs,
  src/run.rs. Tests: src/alchemy_tests.rs, src/sim_tests.rs.

### 27. The Jester, the Pirate and the Outlaw (2026-12-26)
- Original: all three were drawn and never coded.
- Remake: the Jester is a sixth base card (40 Arcana, 120 crystals, also a
  prize). Each blow does 2 to 16 damage at random, always the same for the
  same run.
- With a Jester in the field, a card you discard is thrown at the nearest
  monster for half its Arcana cost, at least 5: 25 for most heroes, 10 for
  most spells. One card per discard, however many Jesters there are. The card still
  goes under the deck and the wait between discards is the same.
- Its evolutions keep the throw:
  - Pirate: the shot hits everything in a cone of 50 degrees. Each monster it
    kills pays 1 crystal, at most 25 a stage for all Pirates together, paid
    when the stage is cleared.
  - Outlaw: a cowboy who shoots from far away with two pistols. The first
    shot to hit each monster steals 1 Arcana. Since 2026-12-27 each attack
    is two shots, the right pistol and 0.3 s later the left one, each with
    half the damage. Before, it was one shot. Damage per attack, wait, range
    and Arcana stolen are the same. Curse still counts once an attack, and the
    second shot is lost if its monster is already dead.
- The Trainer still shows 4 cards, now out of 6, and Chiron 3, now out of 7
  (nine each since change 28).
- Every number is a starting guess (START in hoa_balance.yaml, under
  progression.jester_line). The test bot wins 63.2% of runs without the line,
  62.2% taking it like any other hero, 64.3% favoring it, 59.9% with Pirates
  only and 60.8% with Outlaws only (2,000 runs each on the 15 stages). With
  the Outlaw's one shot these were 63.2%, 64.9% and 61.9%.
- The three heroes move with their own drawings, on the map and on their
  cards. The Outlaw is a new drawing, a cowboy the designer asked for (until
  2026-12-27 it borrowed his Gunslinger). The thrown card is the back of his
  cards. The Pirate's cone and the crystals it earns are drawn in code. The sounds were already in the game.
- Art: hoa-art/sheets-jester and hoa-art/sheets-outlaw, brought in by
  tools/import_sheets.py --add and tools/import_ui.py.
- Code: src/jester.rs, src/jester_art.rs, src/data.rs, src/battle.rs,
  src/run.rs. Tests: src/jester_tests.rs, src/sim_tests.rs.

### 28. Nine things in every shop (2026-12-28)
- Original: one shop with 5 random offers, Lock and Reroll.
- Remake: the Trainer, the Mage, Chiron and the Dealer each have nine places,
  three rows of three (the designer's number). They showed 4, 3, 3 and 3.
- Every different thing comes once, then second copies by chance (START).
  Chiron puts those that fit your heroes first. An artifact is never sold
  twice, so when the Dealer has fewer than nine left, hero and spell cards
  take the empty places.
- Prices are unchanged.
- A longer list fills the places by itself, dealt by chance: a new card,
  spell or artifact only has to join its list in src/progression.rs.
- The deck no longer takes up half of these screens. A button (or D) opens it
  on a page of its own. Each card says how many of it you have, an evolution
  how many heroes it fits, and the card under the pointer shows its numbers.
  The Old lady and the Witch look as before.
- The test bot, 2,000 runs each: buying the most useful thing first it wins
  75.4%, against 71.1% with the smaller shops. Buying whatever comes it wins
  59.8%, against 64.8%. So more choice pays for those who choose well.
- Code: `stock` and `SHOP_SHOWS` in src/progression.rs, `meet` in src/run.rs,
  `shop` in src/between.rs. Tests: `every_shop_has_nine_things`,
  `shops_compared`, `shop_worth`.

Changes 5 to 15: the numbers the designer didn't set are starting values, marked
START in hoa-source/hoa_balance.yaml under `progression`. Characters
and artifacts are drawn in code (characters: see change 23), and evolved heroes carry a gold star. Code: src/progression.rs, src/run.rs,
src/between.rs, src/npc_art.rs, src/battle.rs. Tests: src/sim_tests.rs.

## Choices made where the original was unclear or incomplete

These came before this log started and are listed so nothing is hidden.
- Stage 8 added (tiers 22, 28, 34, 40, 46); the original has 7 stages.
  (Change 5 later made it 9.)
- Demon resistance: the file says 10, which would make damage negative, so
  the remake reads it as 10%.
- Curse: the -0.5 resistance is applied after the hit lands.
- The in-stage upgrade button was left out at first; change 13 brought it
  back. In the 2023 file both it and the sacrifice button are switched off.
- Placeholder art drawn from shapes; no audio yet (change 21 added it).
