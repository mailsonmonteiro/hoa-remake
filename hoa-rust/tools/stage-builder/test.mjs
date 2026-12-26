// node hoa-rust/tools/stage-builder/test.mjs [hoa_painter.wasm]
// Checks the builder's rules against the game's own stage files. With the
// painter's wasm, which holds the game's own reader, it also spoils stages at
// random and makes sure that both agree on every one.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import * as R from './rules.js';

const dir = new URL('../../assets/stages/', import.meta.url);
const kinds = JSON.parse(fs.readFileSync(new URL('kinds.json', dir))).kinds;
for (const k of Object.values(kinds)) {
  const png = fs.readFileSync(new URL(k.png, dir));
  k.w = png.readUInt32BE(16); k.h = png.readUInt32BE(20);
}
const files = fs.readdirSync(dir).filter(f => f.endsWith('.json') && f !== 'kinds.json');
const bad = s => R.check(s, kinds).filter(i => i.level === 'bad').map(i => i.text);
let stage;
for (const f of files) {
  const raw = JSON.parse(fs.readFileSync(new URL(f, dir)));
  const s = R.fromFile(raw);
  stage ||= s;
  assert.deepEqual(bad(s), [], `${f} is in the game, so it should pass`);
  const again = R.fromFile(R.fileText(s));
  assert.deepEqual({ ...again, props: 0 }, { ...s, props: 0, wells: s.wells, spawns: s.spawns }, `${f} survives a save`);
  assert.equal(again.props.length, s.props.length);
  assert.deepEqual(R.blockedGrid(again, kinds), R.blockedGrid(s, kinds), `${f} blocks the same cells`);
  assert.deepEqual(R.toFile(s).terrain, raw.terrain);
}

const copy = () => R.fromFile(R.fileText(stage));
let s = copy(); s.wells[1] = null;
assert.match(bad(s).join(), /well 2 is missing/i);
s = copy(); for (let y = 0; y < R.GH; y++) s.terrain[R.idx(15, y)] = 'w';
assert.match(bad(s).join(), /can't reach/);
s = copy(); const [cx, cy] = R.cellOf(...s.wells[1]);
for (let y = cy - 3; y <= cy + 3; y++) for (let x = cx - 3; x <= cx + 3; x++) if (Math.max(Math.abs(x - cx), Math.abs(y - cy)) === 3 && s.terrain[R.idx(x, y)]) s.area[R.idx(x, y)] = 1;
assert.match(bad(s).join(), /No monster can reach well 2/);
s = copy(); s.spawns.length = 2;
assert.match(bad(s).join(), /1 more monster entrance\./);
s = copy(); s.name = '';
assert.match(bad(s).join(), /no name/);
// Corners: a diagonal wall with no gap in it holds, as in the game.
const g = new Uint8Array(R.GW * R.GH);
for (let i = 0; i < R.GH; i++) g[R.idx(i, i)] = 1;
const f = R.flowField(g, 8, 300);
assert.equal(f[R.idx(20, 3)], Infinity);
assert.deepEqual(R.footprint({ kind: 'cabin', x: 80, y: 48, blocks: true }, kinds), [3, 1, 5, 2]);
assert.throws(() => R.fromFile('nope'), /isn't a stage/);
assert.equal(R.idFromName('Poço da Meia-Noite!'), 'poco_da_meia_noite');

if (process.argv[2]) {
  const mod = await WebAssembly.compile(fs.readFileSync(process.argv[2])), env = {};
  for (const i of WebAssembly.Module.imports(mod)) (env[i.module] ??= {})[i.name] = () => 0;
  const { exports: game } = await WebAssembly.instantiate(mod, env);
  const refuses = text => {
    const b = new TextEncoder().encode(text), at = game.room(b.length);
    new Uint8Array(game.memory.buffer, at, b.length).set(b);
    return !!game.refuses(b.length);
  };
  let seed = 7;
  const rnd = n => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n; };
  let no = 0, n = 0;
  for (; n < 600; n++) {
    const t = R.fromFile(JSON.parse(fs.readFileSync(new URL(files[n % files.length], dir))));
    for (let k = rnd(4); k >= 0; k--) {
      const cx = rnd(R.GW), cy = rnd(R.GH - 6);
      switch (rnd(7)) {
        case 0: for (let y = 0; y < R.GH; y++) if (rnd(12)) t.terrain[R.idx(cx, y)] = 'w'; break;
        case 1: for (let x = 0; x < R.GW; x++) if (rnd(25)) t.area[R.idx(x, cy)] = 1; break;
        case 2: t.wells[rnd(3)] = [rnd(800), rnd(530)]; break;
        case 3: t.spawns[rnd(t.spawns.length)] = [rnd(804), rnd(536)]; break;
        case 4: rnd(2) ? t.spawns.pop() : t.spawns.push([rnd(800), rnd(530)]); break;
        case 5: for (let i = 0; i < 25; i++) t.props.push({ kind: Object.keys(kinds)[rnd(Object.keys(kinds).length)], x: rnd(800), y: rnd(560), flip: false, scale: 1, blocks: true }); break;
        default: { const w = t.wells[0]; for (let i = 0; i < 40; i++) { const [a, b] = R.cellOf(w[0] + rnd(240) - 120, w[1] + rnd(180) - 90); t.area[R.idx(a, b)] = 1; } }
      }
    }
    const text = R.fileText(t), mine = bad(R.fromFile(text)), theirs = refuses(text);
    if (theirs) no++;
    assert.equal(mine.length > 0, theirs, `stage ${n}: the builder says ${JSON.stringify(mine)}, the game ${theirs ? 'refuses it' : 'takes it'}`);
  }
  console.log(`ok: builder and game agree on ${n} spoiled stages (${no} refused)`);
}
console.log(`ok: ${files.length} stage files and the rules`);
