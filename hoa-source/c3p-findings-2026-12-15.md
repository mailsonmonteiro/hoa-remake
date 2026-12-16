# Findings from HoA - 20231109.c3p (read Dec 15, 2026 by the Mac session)

Copied data from another session; treat as reference.

I read `HoA - 20231109.c3p` from a copy; the OneDrive original is untouched. The short version: a run ends when your Summoner dies, heroes go anywhere on open ground and physically block slimes, summoned heroes stay until killed or sacrificed, and Crystallized Arcana is your unspent Arcana converted into the between-stage currency.

## 1. Losing
- **The run ends when the Summoner dies.** The Summoner (`Hero`, 200 HP) spawns on the first golden circle; when its HP hits 0 the game calls `Defeat` and goes to Run Results.
- **Lives are dead code.** `Vidas = 10` still exists, but the event that subtracts a life when a monster reaches the end checkpoint is disabled.
- **The skull bar is only a progress meter.** Its position is monsters spawned ÷ total monsters; it never triggers anything.
- **Winning a stage** needs all waves called, nothing left to spawn and no monsters alive. Clearing the 7th stage wins the run.

## 2. Placement
- **Heroes are not limited to the golden rings.** Archer, Warrior and Mage can go anywhere on the map that is:
  - at least 25 px from another unit,
  - not on blocked terrain (the collision map),
  - above the card bar (y < 530).
- **Only the Cleric must stand on a golden ring**, and the ring must be empty.
- **Heroes block and get attacked.** Each slime pathfinds to its nearest unit, stops within range 30 and hits it every 2 s. If no path exists it goes for the Summoner.
- **Heroes can die**: at 0 HP they are destroyed. You can also sacrifice one for +50 Arcana.

## 3. Cards
- **A summoned hero is permanent for that stage** (until killed or sacrificed). Nothing carries to the next stage: each stage is a fresh layout.
- **Deck**: 10 starting cards — Archer, Warrior, Mage, Thunder ×2, Cleric, Cure, Endurance, Curse, Eagle Eyes. It is shuffled per stage from the run seed.
- **Hand**: you draw 5 at stage start, then 1 card every 10 s, up to a maximum of 7.
- **No reshuffle or discard pile**: a played card is gone for the stage, and drawing stops when the deck runs out. Thunder has 3 charges before it leaves the hand.
- **Between stages** a shop offers 5 random rewards paid in crystals; reroll costs 10 and you can lock offers:
  - Rune I upgrades (50): damage +5, range +50, health +50, attack speed +0.2, or cost −10. The shop text says "Damage +2" but the code applies +5.
  - Rune II upgrades (100): damage +10, range +75, health +75, attack speed +0.4, or cost −20.
  - New cards: Archer, Warrior, Mage or Thunder for 120; Endurance or Curse for 40.

## 4. Economy
- **Starting Arcana: 100** per stage (`STARTING_GOLD`).
- **Golden rings are Arcana wells**, each set to 100 Arcana at stage start. The Summoner draws 5 every 5 s from its ring; a Cleric draws 2 every 5 s from the ring it stands on.
- **Kills pay Arcana**: Slime Baby 1, Slime Fighter 3, Slime Demon 5, Slime Boss 2.
- **Crystals** are the run currency, starting at 0. On each stage clear you gain:
  - **Interest**: 20% of the crystals you held, rounded.
  - **Crystallized Arcana**: your unspent Arcana, converted 1:1.
  - **Uncollected**: whatever Arcana is still left in the rings.

## Heroes (from card data, which overrides the object defaults at summon)

| Unit | Cost | Damage | Attack delay (s) | Range | HP | Notes |
|---|---|---|---|---|---|---|
| Summoner | — | 5 | 0.4 | 80 | 200 | Its death ends the run |
| Archer | 50 | 7 | 1.15 | 140 | 70 | Piercing |
| Warrior | 50 | 5 | 0.45 | 70 | 100 | Regenerates 1 HP/s |
| Mage | 50 | 14 | 1.75 | 110 | 55 | Magic |
| Cleric | 50 | — | 5 | — | 60 | Worker: 2 Arcana per 5 s |

Spell cards:
- **Thunder** (cost 1, 3 charges): 5 magic damage to all enemies within 100.
- **Cure** (20): restores 50 HP.
- **Endurance** (20): max HP +100 and regen +1 HP/s.
- **Curse** (20): damage −1, attacks cut the target's resistance by 50%.
- **Eagle Eyes** (10): range +30.

Barbarian, Hunter, Fire Mage, Ice and Fireball exist as objects but are not in the card pool.

## Enemies
Only the three slimes appear in the wave tables. Skulls, Taurens, Beholders and the Slime Boss exist as objects but never spawn.

| Enemy | HP | Speed | Damage | Arcana on kill |
|---|---|---|---|---|
| Slime Baby | 24 | 100 | 2 | 1 |
| Slime Fighter | 100 | 100 | 4 | 3 |
| Slime Demon | 250 | 100 | 10 | 5 |
| Slime Boss (unused) | 650 | 20 | 10 | 2 |

All attack every 2 s at range 30 and have zero resistances. These are the values on the object instances in the base map layout, which I believe is what the game uses. The project's own `monsters.csv` lists much lower numbers (8 HP/45 speed, 26/40, 60/35), and nothing in the events applies them, so treat the HP and speed columns as the one figure to confirm in play.

## Waves
- **A run is 7 stages, all on map "Fase 1"** (3 golden rings). Each stage is a list of wave difficulty tiers:

| Stage | Wave tiers |
|---|---|
| 1 | 3, 5, 7 |
| 2 | 5, 7, 9, 11 |
| 3 | 7, 10, 13, 16 |
| 4 | 9, 12, 15, 18 |
| 5 | 11, 15, 19, 23 |
| 6 | 15, 20, 25, 30 |
| 7 | 18, 23, 28, 33, 40 |

- **Each tier picks a random wave** from a table of 212 waves across tiers 1–74 (582 spawner rows). The gap before the next wave is 6–30 s depending on the wave.
- **Examples**: tier 3 is about 6 Slime Babies; tier 9 is 15 Babies; tier 18 is 30 Babies; tier 23 is 5 Fighters; tier 40 is 24 Fighters.
- **Challenge level**: the next-stage choice can add a challenge level, which raises every tier by that amount.

The unzipped text copy (event sheets, layouts, scripts, wave tables) is in `/private/tmp/claude-501/s/728684264273/scratchpad/hoa/x` if you want to look at anything directly; it is a temp folder and may be cleared on reboot.