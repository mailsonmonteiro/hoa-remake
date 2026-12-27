"""Check that the Rust build's numbers match hoa-source/hoa_balance.yaml.
Usage: python3 -I tools/check_balance.py ../hoa-source/hoa_balance.yaml src/data.rs
(it also reads progression.rs beside data.rs)
Exits 1 and lists every mismatch."""
import os, re, sys, yaml

bal, data_rs = sys.argv[1], sys.argv[2]
d = yaml.safe_load(open(bal))
rs = open(data_rs).read()
pg = open(os.path.join(os.path.dirname(data_rs) or ".", "progression.rs")).read()
bad = []

def const(name):
    m = re.search(rf"pub const {name}: \w+ = ([0-9.]+);", rs + pg)
    return float(m.group(1)) if m else None

def tup(name):
    m = re.search(rf"pub const {name}: \([^)]*\) = \(([^)]*)\);", rs + pg)
    return [float(x) for x in m.group(1).split(",")] if m else [None] * 3

def has(label, text, src=None):
    """The exact code text a balance value should show up as."""
    if text not in (src or pg):
        bad.append(f"{label}: code lacks {text!r}")

def check(label, yaml_v, rust_v):
    if rust_v is None or float(yaml_v) != float(rust_v):
        bad.append(f"{label}: yaml {yaml_v} vs build {rust_v}")

rules = d["cards_and_deck"]["deck_rules"]
check("initial hand", rules["initial_hand"], const("HAND_START"))
check("max hand", rules["max_hand"], const("HAND_MAX"))
check("draw interval", rules["draw_interval_s"], const("DRAW_EVERY"))
check("curse radius", d["cards_and_deck"]["spell_effects"]["Curse_remake"]["area_radius_px"], const("CURSE_RADIUS"))
check("curse radius (change log)", d["remake_changes"]["design"][1]["curse_radius_px"], const("CURSE_RADIUS"))
check("starting arcana", d["economy"]["arcana"]["start_per_stage"], const("STARTING_ARCANA"))
check("ring arcana", d["economy"]["arcana"]["rings"]["arcana_per_ring_at_stage_start"], const("RING_ARCANA"))
check("interest cap", d["economy"]["crystals"]["payout_on_stage_clear"]["interest_cap"], const("INTEREST_CAP"))

pay = d["economy"]["crystals"]["payout_on_stage_clear"]
check("battle fervor", pay["battle_fervor"], const("BATTLE_FERVOR"))
check("battle fervor (change log)", next(c for c in d["remake_changes"]["design"] if c["id"] == 11)["battle_fervor"], const("BATTLE_FERVOR"))

check("cleric draw", d["timings"]["ring_draw"]["cleric_amount"], const("CLERIC_DRAW"))
check("cleric draw (change log)", next(c for c in d["remake_changes"]["design"] if c["id"] == 12)["cleric_draw"], const("CLERIC_DRAW"))

up = d["combat"]["in_stage_upgrade_button"]["remake"]
check("level price", up["first_price"], const("UPGRADE_PRICE"))
check("level price step", up["price_step"], const("UPGRADE_PRICE"))
check("top level", up["max_level"], const("UPGRADE_MAX"))
check("level health", up["hp_x"], const("UPGRADE_HP"))
for c, g in up["gains_per_level"].items():
    m = re.search(rf"CardKind::{c} => g\(([^)]*)\)", rs)
    got = [float(x) for x in m.group(1).split(",")] if m else []
    if got != [float(x) for x in g.values()]:
        bad.append(f"{c} level gains: yaml {list(g.values())} vs build {got}")
check("discard wait", rules["discard_remake"]["wait_s"], const("DISCARD_WAIT"))

# ---- progression (changes 5 to 10, 14)
p = d["progression"]
fl = lambda x: f"{float(x)}"
for b in p["bosses"]:
    c = b["code"]
    m = re.search(rf"EnemyKind::{c} => EnemyStats {{ hp: ([0-9.]+), speed: ([0-9.]+), dmg: ([0-9.]+), reward: (\d+), radius: [0-9.]+, res: ([0-9.]+)", rs)
    for i, f in enumerate(["hp", "speed", "damage", "arcana", "resistance"]):
        check(f"{b['name']} {f}", b[f], m.group(i + 1) if m else None)
    has(f"{b['name']} stage", f"{b['stage'] - 1} => Some(EnemyKind::{c})", rs)
    if not re.search(rf"EnemyKind::{c}[^=]*=> {fl(b['reach_px'])},", rs):
        bad.append(f"{b['name']} reach: yaml {b['reach_px']} not in the build")
k = p["boss_skills"]
check("Slime King babies", k["slime_king"]["babies_per_quarter_of_health_lost"], const("SLIME_KING_BABIES"))
for label, want, got in [
    ("Skull Lord heal", list(k["skull_lord"].values()), tup("SKULL_HEAL")),
    ("Beholder shield", list(k["elder_beholder"].values()), tup("BEHOLDER_SHIELD")),
]:
    if [float(x) for x in want] != got:
        bad.append(f"{label}: yaml {want} vs build {got}")
check("boss curse cap", k["curse_cap_on_boss"], const("BOSS_CURSE_CAP"))
check("boss stun", k["stun_share_on_boss"], const("BOSS_STUN"))
check("prize cards %", p["prizes"]["chance_percent"]["card"], const("PRIZE_CARD_PCT"))
check("prize runes %", p["prizes"]["chance_percent"]["rune"], const("PRIZE_RUNE_PCT"))
for a in p["artifacts"]:
    has(a["name"], f'{a["code"]} => "{a["name"]}"')
    has(a["name"] + " price", f'{a["code"]} => {a["price"]},')
for a in p["boss_artifacts"]["slime_king"] + p["boss_artifacts"]["skull_lord"]:
    has(a["name"], f'{a["code"]} => "{a["name"]}"')
# Effects, as the code applies them.
for name, code in {
    "Full Chalice": "FullChalice => m.start_arcana += 30", "Deep Wells": "DeepWells => m.ring_arcana += 20",
    "War Banner": "WarBanner => m.hero_dmg += 2.0", "Oak Shield": "OakShield => m.hero_hp += 30.0",
    "Hawk Charm": "HawkCharm => m.hero_range += 20.0", "Swift Deck": "SwiftDeck => m.draw_every -= 2.0",
    "Thorn Crown": "ThornCrown => m.thorns += 10.0", "Storm Flask": "StormFlask => m.thunder_charges += 1",
    "Money Pouch": "MoneyPouch) { 25 }", "Warm Hearth": "WarmHearth => m.summoner.regen += 1.0",
    "Grave Coin": "GraveCoin => m.sacrifice += 25", "Royal Jelly": "RoyalJelly => m.hero_hp += 80.0",
    "King's Crown": "KingsCrown => m.ring_arcana += 40", "Captain's Blade": "CaptainsBlade => m.hero_dmg += 5.0",
    "War Horn": "WarHorn => m.hero_delay *= 0.8",
}.items():
    has(name + " effect", code)
    # The number in the code must be the one the balance file words.
    n = re.search(r"[0-9.]+(?!.*[0-9])", code).group(0)
    words = next(a["effect"] for a in p["artifacts"] + p["boss_artifacts"]["slime_king"] + p["boss_artifacts"]["skull_lord"] if a["name"] == name)
    said = {"Swift Deck": "8", "War Horn": "20%"}.get(name, str(int(float(n))))
    if said not in words:
        bad.append(f"{name}: balance file says {words!r}, build uses {n}")
check("boss skip", p["boss_artifacts"]["skip_pays_crystals"], const("BOSS_SKIP_CRYSTALS"))
u = p["maiden"]["upgrades"]
has("Vigor", f"m.summoner.hp += {fl(u['Vigor']['summoner_health'])}")
has("Wellspring draw", f"m.summoner_draw += {u['Wellspring']['arcana_per_draw']}")
has("Wellspring well", f"m.summoner_ring_bonus += {u['Wellspring']['summoner_well']}")
has("Might damage", f"m.summoner.dmg += {fl(u['Might']['summoner_damage'])}")
has("Might range", f"m.summoner.range += {fl(u['Might']['summoner_range'])}")
check("centaur wait", p["stops"]["centaur_wait"], const("CENTAUR_WAIT"))
check("box shift", p["stops"]["tier_shift_per_box"], const("BOX_SHIFT"))
has("characters per box", "BOX_NPC_PCT: [usize; 3] = " + str(list(p["stops"]["characters_per_box_percent"].values())))
ch = p["characters"]
prices = {}
for line in re.findall(r"((?:CardKind::\w+(?: \| )?)+) => (\d+),", pg[pg.index("pub fn card_price"):pg.index("pub const TRAINER_CARDS")]):
    for c in re.findall(r"CardKind::(\w+)", line[0]):
        prices[c] = int(line[1])
for who in ("trainer", "mage"):
    for c, v in ch[who].items():
        if c != "shows":
            check(f"{who} {c}", v, prices.get(c.replace(" ", "")))
check("evolve price", ch["centaur"]["price"], const("EVOLVE_PRICE"))
check("evolve Arcana", ch["centaur"]["play_cost_arcana"], const("EVOLVE_ARCANA"))
for e in ch["centaur"]["evolutions"]:
    m = re.search(rf"CardKind::{e['code']} => HeroStats {{ hp: ([0-9.]+), dmg: ([0-9.]+), delay: ([0-9.]+), range: ([0-9.]+), regen: ([0-9.]+)", rs)
    for i, f in enumerate(["hp", "damage", "delay_s", "range", "regen"]):
        check(f"{e['to']} {f}", e[f], m.group(i + 1) if m else None)
h, b, f = ch["centaur"]["evolutions"][:3]
for label, want, got in [
    ("Hunter crit", [h["crit_chance"], h["crit_x"]], tup("HUNTER_CRIT")),
    ("Barbarian stun", [b["stun_chance"], b["stun_reach_px"], b["stun_s"]], tup("BARBARIAN_STUN")),
    ("Fire splash", [f["splash_share"], f["splash_reach_px"]], tup("FIRE_SPLASH")),
]:
    if [float(x) for x in want] != got:
        bad.append(f"{label}: yaml {want} vs build {got}")
check("Trainer shows", ch["trainer"]["shows"], const("TRAINER_SHOWS"))
check("Chiron shows", ch["centaur"]["shows"], const("CENTAUR_SHOWS"))
m = re.search(r"const PRIZE_CARDS: \[CardKind; \d+\] = \[(.*?)\];", pg, re.S)
if sorted(re.findall(r"CardKind::(\w+)", m.group(1))) != sorted(p["prizes"]["cards"]):
    bad.append("prize cards differ")

# ---- the Alchemist line (change 26)
al = open(os.path.join(os.path.dirname(data_rs) or ".", "alchemy.rs")).read()
a = p["alchemist_line"]
def anum(name):
    m = re.search(rf"pub const {name}: \(?[^=]*= \(?([^;)]*)\)?;", al)
    return [float(x) for x in m.group(1).split(",")] if m else None
mix, dr, ne, fk = a["spell_mix"], a["druid"], a["necromancer"], a["flask"]
for name, want in {
    "PUDDLE": list(fk["puddle"].values()), "PUDDLE_BONUS": [fk["puddle_gets_of_extra_damage"]], "FLASK_SPEED": [fk["px_per_s"]],
    "MIX_FLASKS": [mix["flasks"]], "MIX_STUN": [mix["Thunder"]["stun_s"]], "MIX_HEAL": [mix["Cure"]["heals_per_s"]],
    "MIX_GUARD": [mix["Endurance"]["shield_hp"]], "MIX_REACH": [mix["Eagle Eyes"]["reach_x"]],
    "ROOT": [dr["root_s"]], "TREE": list(dr["thorn_tree"].values()), "REFILL": list(dr["refill"].values()),
    "SKELETON": list(ne["skeleton"].values()), "SKELETON_HP_LEVEL": [ne["skeleton_hp_per_level"]],
}.items():
    if [float(x) for x in want] != anum(name):
        bad.append(f"{name}: yaml {want} vs build {anum(name)}")
m = re.search(r"CardKind::Alchemist => HeroStats { hp: ([0-9.]+), dmg: ([0-9.]+), delay: ([0-9.]+), range: ([0-9.]+), regen: ([0-9.]+)", rs)
for i, f in enumerate(["hp", "damage", "delay_s", "range", "regen"]):
    check(f"Alchemist {f}", a["Alchemist"][f], m.group(i + 1) if m else None)
m = re.search(r"([^\n]*CardKind::Alchemist[^\n]*) => (\d+),", rs)
check("Alchemist cost", a["Alchemist"]["arcana"], m.group(2) if m else None)

# ---- the Jester line (change 27)
al = open(os.path.join(os.path.dirname(data_rs) or ".", "jester.rs")).read()
j = p["jester_line"]
for name, want in {
    "JESTER_SPREAD": [j["roll"]["spread"]], "JESTER_SPREAD_LEVEL": [j["roll"]["spread_per_level"]],
    "CARD_THROW": [j["thrown_card"]["share_of_its_arcana_cost"], j["thrown_card"]["least_damage"]],
    "PIRATE_CONE": [j["pirate"]["cone_degrees"]], "PIRATE_PAY": list(j["pirate"]["crystals"].values()),
    "OUTLAW_STEAL": [j["outlaw"]["steals_arcana"]], "OUTLAW_SHOTS": [j["outlaw"]["shots"]["per_attack"], j["outlaw"]["shots"]["apart_s"]],
}.items():
    if [float(x) for x in want] != anum(name):
        bad.append(f"{name}: yaml {want} vs build {anum(name)}")
m = re.search(r"CardKind::Jester => HeroStats { hp: ([0-9.]+), dmg: ([0-9.]+), delay: ([0-9.]+), range: ([0-9.]+), regen: ([0-9.]+)", rs)
for i, f in enumerate(["hp", "damage", "delay_s", "range", "regen"]):
    check(f"Jester {f}", j["Jester"][f], m.group(i + 1) if m else None)
m = re.search(r"CardKind::Jester => (\d+),", rs)
check("Jester cost", j["Jester"]["arcana"], m.group(1) if m else None)
check("removal price", ch["old_lady"]["price"], const("REMOVE_PRICE"))
check("removal step", ch["old_lady"]["rises_by"], const("REMOVE_STEP"))
w = p["witch"]
check("Swarm", w["curses"]["Swarm"]["wave_tier_shift"], const("SWARM_SHIFT"))
has("Frailty", f"m.summoner_start = {w['curses']['Frailty']['summoner_starts_at']}")
has("Dry wells", "m.ring_arcana /= 2")
has("Quick foes", f"m.monster_speed = {w['curses']['Quick foes']['monster_speed']}")
has("Heavy hand", f"m.draw_every += {fl(w['curses']['Heavy hand']['draw_every_s'] - rules['draw_interval_s'])}")
check("pact crystals", w["rewards"]["crystals"], const("PACT_CRYSTALS"))

m = re.search(r"pub const STAGES: \[&\[u32\]; (\d+)\] = \[(.*?)\];", rs, re.S)
rust_stages = [[int(x) for x in re.findall(r"\d+", row)] for row in re.findall(r"&\[([^\]]*)\]", m.group(2))]
yaml_stages = [s["wave_tiers"] for s in d["run_structure"]["stages"]]
if rust_stages != yaml_stages:
    bad.append(f"stages: yaml {yaml_stages} vs build {rust_stages}")
check("stage count", d["run_structure"]["stage_count"], len(rust_stages))

names = {"Slime Baby": "Baby", "Slime Figther": "Fighter", "Slime Demon": "Demon"}
for e in d["enemy_stat_contradictions"]["used_by_events (object instances)"]:
    k = names[e["name"]]
    m = re.search(rf"EnemyKind::{k} => EnemyStats {{ hp: ([0-9.]+), speed: ([0-9.]+), dmg: ([0-9.]+), reward: (\d+)", rs)
    for i, f in enumerate(["hp", "speed", "damage", "arcana"]):
        check(f"{e['name']} {f}", e[f], m.group(i + 1) if m else None)

if bad:
    print("MISMATCH\n  " + "\n  ".join(bad)); sys.exit(1)
print("balance file and build agree")
