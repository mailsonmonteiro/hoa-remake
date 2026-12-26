// What the game knows about a stage: the grid, what is blocked, how monsters
// walk, and the checks. Follows assets/stages/FORMAT.md and src/map.rs.
// No page code in here, so test.mjs can run it with node.

export const GW = 50, GH = 40, CELL = 16;
export const VIEW_W = 800, VIEW_H = 640, FIELD_H = 530;
/** Rows from here down are always behind the card bar. */
export const HIDDEN_ROW = 34;
export const LETTERS = 'gdpfbwoc';
export const SOLID = new Set(['w', 'o', 'c']);
export const THEMES = ['slime', 'skull', 'beholder'];
export const WELL_BOX = { x0: 30, x1: 770, y0: 30, y1: 495 };
export const SPAWN_BOX = { x0: 0, x1: 799, y0: 0, y1: 531 };
export const MAX_SPAWNS = 6, MIN_SPAWNS = 3;
export const WELL_GAP = 80;
/** Room for heroes around the first well: an ellipse, and the free cells it needs. */
export const ROOM = { rx: 130, ry: 97.5, cells: 60 };

const FREE = 0;
/** Why a cell is blocked. */
export const WHY = { terrain: 1, area: 2, prop: 3 };

export const idx = (cx, cy) => cy * GW + cx;
const inMap = (cx, cy) => cx >= 0 && cy >= 0 && cx < GW && cy < GH;
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

export function cellOf(x, y) {
  return [clamp(Math.floor(x / CELL), 0, GW - 1), clamp(Math.floor(y / CELL), 0, GH - 1)];
}

/** An empty stage in the shape the page works with. */
export function emptyStage(theme = 'slime', name = '') {
  return {
    id: '', name, theme, note: '', ground: null,
    wells: [null, null, null], spawns: [],
    terrain: new Array(GW * GH).fill('g'),
    area: new Array(GW * GH).fill(0),
    props: [], extra: {},
  };
}

export function idFromName(name) {
  const s = name.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase()
    .replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '').slice(0, 40);
  return s || 'my_stage';
}

/** The id a stage has, or gets from its name. It also seeds the ground's details. */
export const stageId = s => s.id || idFromName(s.name);

/** The cells under a prop that blocks: [left, top, w, h], or null. */
export function footprint(p, kinds) {
  const k = kinds[p.kind];
  if (!p.blocks || !k || !k.foot || !k.foot[0] || !k.foot[1]) return null;
  const [w, h] = k.foot;
  const left = Math.round(p.x / CELL - w / 2);
  const bottom = Math.floor((p.y - 1) / CELL);
  return [left, bottom - h + 1, w, h];
}

/** Cells under woods and blocking props: the ground is shaded there. */
export function woodsGrid(stage, kinds) {
  const g = Uint8Array.from(stage.area);
  for (const p of stage.props) {
    const f = footprint(p, kinds);
    if (f) for (let y = f[1]; y < f[1] + f[3]; y++) for (let x = f[0]; x < f[0] + f[2]; x++) if (inMap(x, y)) g[idx(x, y)] = 1;
  }
  return g;
}

/** For every cell, 0 when free or the WHY number. */
export function blockedGrid(stage, kinds) {
  const g = new Uint8Array(GW * GH);
  for (let i = 0; i < g.length; i++) {
    g[i] = SOLID.has(stage.terrain[i]) ? WHY.terrain : stage.area[i] ? WHY.area : FREE;
  }
  for (const p of stage.props) {
    const f = footprint(p, kinds);
    if (!f) continue;
    for (let y = f[1]; y < f[1] + f[3]; y++) {
      for (let x = f[0]; x < f[0] + f[2]; x++) {
        if (inMap(x, y) && !g[idx(x, y)]) g[idx(x, y)] = WHY.prop;
      }
    }
  }
  return g;
}

const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];

function canStep(g, cx, cy, dx, dy) {
  if (!inMap(cx + dx, cy + dy) || g[idx(cx + dx, cy + dy)]) return false;
  return !(dx && dy) || (!g[idx(cx + dx, cy)] && !g[idx(cx, cy + dy)]);
}

/** Walking distance in cells from every cell to (x, y); Infinity if there's no way. */
export function flowField(g, x, y) {
  const dist = new Float64Array(GW * GH).fill(Infinity);
  const [sx, sy] = cellOf(x, y);
  dist[idx(sx, sy)] = 0;
  // Steps cost 1 or 1.4142, so buckets of whole numbers keep the order close
  // enough, and a cell is simply visited again when a shorter way turns up.
  const buckets = [[idx(sx, sy)]];
  for (let b = 0; b < buckets.length; b++) {
    const list = buckets[b] || [];
    for (let k = 0; k < list.length; k++) {
      const i = list[k], d = dist[i];
      if (Math.floor(d) < b) continue;
      const cx = i % GW, cy = (i / GW) | 0;
      for (const [dx, dy] of STEPS) {
        if (!canStep(g, cx, cy, dx, dy)) continue;
        const j = idx(cx + dx, cy + dy), nd = d + (dx && dy ? 1.4142 : 1);
        if (nd < dist[j] - 1e-9) {
          dist[j] = nd;
          const t = Math.floor(nd);
          (buckets[t] ||= []).push(j);
        }
      }
    }
  }
  return dist;
}

/** The cells a monster walks through from (x, y), as points; [] with no way. */
export function route(g, field, x, y, goal) {
  let [cx, cy] = cellOf(x, y);
  if (!isFinite(field[idx(cx, cy)])) return [];
  const out = [[x, y]];
  for (let n = 0; n < GW * GH && field[idx(cx, cy)] > 0; n++) {
    let best = null, bd = field[idx(cx, cy)];
    for (const [dx, dy] of STEPS) {
      if (!canStep(g, cx, cy, dx, dy)) continue;
      const step = dx && dy ? 1.4142 : 1;
      const d = field[idx(cx + dx, cy + dy)] + step * 1e-3;
      if (d < bd) { bd = d; best = [dx, dy]; }
    }
    if (!best) break;
    cx += best[0]; cy += best[1];
    out.push([(cx + 0.5) * CELL, (cy + 0.5) * CELL]);
  }
  if (goal) out[out.length - 1] = goal;
  return out;
}

export const wellName = i => (i === 0 ? "the Summoner's well" : `well ${i + 1}`);
const cap = s => s[0].toUpperCase() + s.slice(1);

/**
 * Everything wrong with a stage, in plain words. `bad` items stop the game
 * from taking the file; `tip` items are advice. `at` is where to look.
 */
export function check(stage, kinds) {
  const out = [];
  const bad = (text, at) => out.push({ level: 'bad', text, at });
  const tip = (text, at) => out.push({ level: 'tip', text, at });
  const g = blockedGrid(stage, kinds);
  const isBlocked = ([x, y]) => g[idx(...cellOf(x, y))];
  const why = ([x, y]) => {
    const r = isBlocked([x, y]);
    return r === WHY.terrain ? 'water, a pool or rock' : r === WHY.area ? 'a blocked cell' : 'a tree or another thing that blocks';
  };
  const wells = stage.wells, spawns = stage.spawns;

  const missing = wells.map((w, i) => (w ? null : i)).filter(i => i !== null);
  if (missing.length === 3) bad('There are no Arcana wells yet. Place all three; the Summoner starts on the first.');
  else for (const i of missing) bad(`${cap(wellName(i))} is missing.`);

  wells.forEach((w, i) => {
    if (!w) return;
    if (isBlocked(w)) bad(`${cap(wellName(i))} stands on ${why(w)}. Move it to free ground.`, w);
    if (w[0] < WELL_BOX.x0 || w[0] > WELL_BOX.x1 || w[1] < WELL_BOX.y0 || w[1] > WELL_BOX.y1) {
      bad(`${cap(wellName(i))} is too close to the edge or under the card bar.`, w);
    }
    for (let j = i + 1; j < 3; j++) {
      const v = wells[j];
      if (v && Math.hypot(v[0] - w[0], v[1] - w[1]) < WELL_GAP) {
        bad(`${cap(wellName(i))} and ${wellName(j)} are too close together. Keep them 5 cells apart.`, v);
      }
    }
  });

  if (spawns.length < MIN_SPAWNS) {
    const n = MIN_SPAWNS - spawns.length;
    bad(spawns.length ? `The stage needs ${n} more monster ${n > 1 ? 'entrances' : 'entrance'}.` : 'There are no monster entrances yet. Place 3 to 6.');
  }
  if (spawns.length > MAX_SPAWNS) bad(`There are ${spawns.length} monster entrances. The game takes 6 at most.`);
  spawns.forEach((s, i) => {
    if (isBlocked(s)) bad(`Entrance ${i + 1} is on ${why(s)}. Move it to free ground.`, s);
    if (s[0] < 0 || s[0] >= VIEW_W || s[1] < 0 || s[1] >= 532) bad(`Entrance ${i + 1} is outside the field.`, s);
  });

  const fields = wells.map(w => (w && !isBlocked(w) ? flowField(g, w[0], w[1]) : null));
  fields.forEach((f, i) => {
    if (!f) return;
    const open = spawns.map((s, k) => k).filter(k => !isBlocked(spawns[k]));
    const cut = open.filter(k => !isFinite(f[idx(...cellOf(...spawns[k]))]));
    if (!cut.length) return;
    if (cut.length === open.length) bad(`No monster can reach ${wellName(i)}. Open a way through what surrounds it.`, wells[i]);
    else for (const k of cut) bad(`Monsters from entrance ${k + 1} can't reach ${wellName(i)}.`, spawns[k]);
  });

  if (wells[0]) {
    const free = roomCells(g, wells[0]);
    if (free < ROOM.cells) bad(`There's too little room for heroes around the Summoner: ${free} free cells, and the game asks for ${ROOM.cells}.`, wells[0]);
  }
  if (!stage.name.trim()) bad('The stage has no name.');
  else if (stage.name.trim().length > 24) tip('The name is long. The game shows its first 24 letters.');

  // Advice only.
  const odd = stage.props.find(p => !kinds[p.kind]);
  if (odd) tip(`One of the props, "${odd.kind}", isn't in the game, so it would be left out.`, [odd.x, odd.y]);
  if (fields[0]) {
    spawns.forEach((s, i) => {
      const d = fields[0][idx(...cellOf(...s))];
      if (d < 14) tip(`Entrance ${i + 1} is very close to the Summoner, so there's little time to place heroes.`, s);
    });
  }
  wells.forEach((w, i) => {
    if (!w) return;
    const hides = stage.props.find(p => {
      const r = propRect(p, kinds);
      return r && p.y > w[1] + 4 && w[0] > r[0] + r[2] * 0.15 && w[0] < r[0] + r[2] * 0.85 && w[1] > r[1] + r[3] * 0.1;
    });
    if (hides) tip(`A prop stands in front of ${wellName(i)} and hides it.`, w);
  });
  return out;
}

export function roomCells(g, [wx, wy]) {
  let n = 0;
  for (let cy = 0; cy < GH; cy++) {
    for (let cx = 0; cx < GW; cx++) {
      const x = (cx + 0.5) * CELL, y = (cy + 0.5) * CELL;
      const dx = (x - wx) / ROOM.rx, dy = (y - wy) / ROOM.ry;
      if (dx * dx + dy * dy <= 1 && y < FIELD_H && !g[idx(cx, cy)]) n++;
    }
  }
  return n;
}

/** Where a prop's picture is drawn: [x, y, w, h] in game pixels. */
export function propRect(p, kinds) {
  const k = kinds[p.kind];
  if (!k || !k.w) return null;
  const s = (k.height / k.h) * (p.scale || 1);
  const ax = p.flip ? k.w - k.anchor[0] : k.anchor[0];
  return [p.x - ax * s, p.y - k.anchor[1] * s, k.w * s, k.h * s];
}

// ------------------------------------------------------------------ files

const r1 = v => Math.round(v * 10) / 10;

/** Joins blocked cells into as few rectangles as a simple sweep finds. */
export function cellsToRects(area) {
  const left = area.slice(), out = [];
  for (let y = 0; y < GH; y++) {
    for (let x = 0; x < GW; x++) {
      if (!left[idx(x, y)]) continue;
      let w = 1, h = 1;
      while (x + w < GW && left[idx(x + w, y)]) w++;
      grow: while (y + h < GH) {
        for (let k = 0; k < w; k++) if (!left[idx(x + k, y + h)]) break grow;
        h++;
      }
      for (let b = 0; b < h; b++) for (let a = 0; a < w; a++) left[idx(x + a, y + b)] = 0;
      out.push([x, y, w, h]);
    }
  }
  return out;
}

/** The stage as the game's own file. */
export function toFile(stage) {
  const name = stage.name.trim();
  const rows = [];
  for (let y = 0; y < GH; y++) rows.push(stage.terrain.slice(y * GW, y * GW + GW).join(''));
  const o = { format: 1, id: stageId(stage), name, theme: stage.theme };
  if (stage.note.trim()) o.note = stage.note.trim();
  if (stage.ground) o.ground = stage.ground;
  Object.assign(o, stage.extra);
  o.wells = stage.wells.filter(Boolean).map(w => w.map(r1));
  o.spawns = stage.spawns.map(s => s.map(r1));
  o.terrain = rows;
  const rects = cellsToRects(stage.area);
  if (rects.length) o.blocked = rects;
  o.props = [...stage.props].sort((a, b) => a.y - b.y).map(p => {
    const q = { kind: p.kind, x: r1(p.x), y: r1(p.y) };
    if (p.flip) q.flip = true;
    if ((p.scale || 1) !== 1) q.scale = Math.round(p.scale * 100) / 100;
    if (p.blocks) q.blocks = true;
    return q;
  });
  return o;
}

/** File text laid out like the game's own files: one row or prop per line. */
export function fileText(stage) {
  const o = toFile(stage);
  const flat = v => JSON.stringify(v).replace(/,/g, ', ').replace(/":/g, '": ');
  const lines = Object.entries(o).map(([k, v]) => {
    if (['terrain', 'blocked', 'props'].includes(k) && v.length) {
      return `  "${k}": [\n${v.map(e => '    ' + (typeof e === 'string' ? JSON.stringify(e) : flat(e))).join(',\n')}\n  ]`;
    }
    return `  "${k}": ${typeof v === 'object' ? flat(v) : JSON.stringify(v)}`;
  });
  return `{\n${lines.join(',\n')}\n}\n`;
}

const isPoint = p => Array.isArray(p) && p.length >= 2 && isFinite(p[0]) && isFinite(p[1]);

/** Reads a stage file. Throws an Error whose message can be shown. */
export function fromFile(data) {
  let o = data;
  if (typeof o === 'string') {
    try { o = JSON.parse(o); } catch { throw new Error("That file isn't a stage: it can't be read as JSON."); }
  }
  if (!o || typeof o !== 'object' || !Array.isArray(o.terrain)) throw new Error("That file isn't a stage: it has no terrain.");
  if (o.format !== undefined && o.format !== 1) throw new Error(`That stage uses file format ${String(o.format).slice(0, 10)}, and this page reads format 1.`);
  const s = emptyStage(THEMES.includes(o.theme) ? o.theme : 'slime', String(o.name || '').slice(0, 60));
  s.id = typeof o.id === 'string' && /^[a-z0-9_]+$/.test(o.id) ? o.id : '';
  s.note = String(o.note || '');
  s.ground = typeof o.ground === 'string' ? o.ground : null;
  for (let y = 0; y < GH; y++) {
    const row = String(o.terrain[y] ?? o.terrain[o.terrain.length - 1] ?? '');
    for (let x = 0; x < GW; x++) if (LETTERS.includes(row[x]) && row[x]) s.terrain[idx(x, y)] = row[x];
  }
  (Array.isArray(o.wells) ? o.wells : []).filter(isPoint).slice(0, 3).forEach((w, i) => { s.wells[i] = [+w[0], +w[1]]; });
  s.spawns = (Array.isArray(o.spawns) ? o.spawns : []).filter(isPoint).map(p => [+p[0], +p[1]]);
  for (const r of Array.isArray(o.blocked) ? o.blocked : []) {
    if (!Array.isArray(r) || r.length < 4) continue;
    for (let y = r[1]; y < r[1] + r[3]; y++) for (let x = r[0]; x < r[0] + r[2]; x++) if (inMap(x, y)) s.area[idx(x, y)] = 1;
  }
  s.props = (Array.isArray(o.props) ? o.props : []).filter(p => p && typeof p.kind === 'string' && isFinite(p.x) && isFinite(p.y))
    .map(p => ({ kind: p.kind, x: +p.x, y: +p.y, flip: !!p.flip, scale: isFinite(p.scale) && p.scale > 0 ? +p.scale : 1, blocks: !!p.blocks }));
  const known = ['format', 'id', 'name', 'theme', 'note', 'ground', 'wells', 'spawns', 'terrain', 'blocked', 'props'];
  for (const [k, v] of Object.entries(o)) if (!known.includes(k)) s.extra[k] = v;
  return s;
}
