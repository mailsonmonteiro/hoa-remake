"""Check that the Rust build's numbers match hoa-source/hoa_balance.yaml.
Usage: python3 -I tools/check_balance.py ../hoa-source/hoa_balance.yaml src/data.rs
Exits 1 and lists every mismatch."""
import re, sys, yaml

bal, data_rs = sys.argv[1], sys.argv[2]
d = yaml.safe_load(open(bal))
rs = open(data_rs).read()
bad = []

def const(name):
    m = re.search(rf"pub const {name}: \w+ = ([0-9.]+);", rs)
    return float(m.group(1)) if m else None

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
check("reroll cost", d["shop_and_runes"]["reroll"]["cost"], const("REROLL_COST"))
check("challenge step", d["run_structure"]["challenge_level"]["remake_buttons"]["challenge"], const("CHALLENGE_STEP"))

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
