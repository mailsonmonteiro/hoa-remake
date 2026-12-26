// The stage builder page: tools, undo, saving, and the panels round the map.

import * as R from './rules.js';
import * as D from './draw.js';
import { Store } from './store.js';

const { GW, GH, CELL, VIEW_W, VIEW_H, FIELD_H, idx } = R;
const $ = id => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids.filter(k => k !== null && k !== undefined));
  return e;
};
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

const LANDS = { slime: 'Slime land', skull: 'Skull land', beholder: 'Beholder land' };
const LETTERS = [
  ['g', 'Ground', 'open'], ['d', 'Dark ground', 'open'], ['p', 'Path', 'open'], ['f', 'Ford', 'open'],
  ['b', 'Bridge', 'open'], ['w', 'Water', 'blocks'], ['o', 'Pool', 'blocks'], ['c', 'Rock', 'blocks'],
];
const POOL = { slime: 'Slime pool', skull: 'Tar pool', beholder: 'Void pool' };
const TOOLS = [
  ['select', 'Select', 'V', 'M5 3l12 9-6 1-3 6z', 'Click a thing to pick it, drag to move it. Drag over empty ground to pick several.'],
  ['brush', 'Ground', 'B', 'M14 4l6 6-8 8c-2 2-6 2-8 2 1-2 0-5 2-8z M12 6l6 6', 'Drag to paint. Hold Shift and click for a straight line. Hold Alt and click to pick up the ground under the mouse.'],
  ['fill', 'Fill', 'G', 'M5 12l7-7 7 7-7 7z M12 5V2 M20 15c1 2 2 3 2 4a2 2 0 01-4 0c0-1 1-2 2-4z', 'Click to fill an area up to its edges.'],
  ['erase', 'Eraser', 'E', 'M4 15l9-10 7 6-8 9H8z M9 10l7 6', 'Drag to wipe the map back to plain ground.'],
  ['prop', 'Props', 'T', 'M12 21v-6 M12 3a5 5 0 014 8 4 4 0 01-3 4h-2a4 4 0 01-3-4 5 5 0 014-8z', 'Pick a prop below, then click on the map to place it, or drag to plant a row. Esc goes back to Select.'],
  ['well', 'Wells', 'W', 'M3 13c0-3 4-5 9-5s9 2 9 5-4 5-9 5-9-2-9-5z M12 3v3 M6 5l1 2 M18 5l-1 2', 'Click to place the three Arcana wells. The Summoner starts on the first.'],
  ['spawn', 'Entrances', 'M', 'M3 12h12 M11 7l5 5-5 5 M20 4v16', 'Click where monsters walk in: 3 to 6 places, usually on the edge. Click one again to remove it.'],
  ['block', 'Blocked', 'X', 'M4 4h16v16H4z M4 4l16 16 M20 4L4 20', 'Drag over cells nobody may enter, for example under a wood. Hold Shift to clear them. Orange cells are yours; red ones are blocked by the ground or a prop.'],
];
const MAC = /Mac|iP/.test(navigator.platform || navigator.userAgent), MOD = MAC ? 'Cmd' : 'Ctrl';
const KEYS = [
  [`${MOD} Z, Shift ${MOD} Z`, 'Undo, redo'], [`${MOD} S`, 'Save'], ['V B G E T W M X', 'Pick a tool, in the order shown'],
  ['[ and ]', 'Smaller or larger brush'], ['F', 'Flip the picked props, or the next one'],
  [`${MOD} C, V, D`, 'Copy, paste, duplicate'], ['Delete', 'Delete what is picked'], ['Arrows', 'Nudge by 1 pixel, with Shift by 16'],
  [`${MOD} A`, 'Pick every prop'], ['Esc', 'Let go, back to Select'], ['Space and drag', 'Move the view'],
  ['Mouse wheel', `Move the view; with ${MOD} held, zoom`], ['1 to 8', 'Pick the ground to paint'],
];

let kinds = {}, games = [];
let S = R.emptyStage(), savedKey = null, savedText = '';
let tool = 'brush', letter = 'p', brush = 3, nextWell = 0, erase = { ground: true, area: true, props: true };
let next = { kind: null, flip: false, scale: 1, blocks: true, vary: true };
let sel = [], copied = [], uid = 1, goal = 0;
let view = { z: 1, x: 0, y: 0, fit: true };
let mouse = null, drag = null, space = false, clock = 0;
let grid = new Uint8Array(GW * GH), routes = [], issues = [];
let past = [], future = [], last = '';
const store = new Store(() => { if ($('d-open').open) listStages(); });

// ------------------------------------------------------------ the open stage

/** The whole stage as one string, for undo and for the draft. */
const pack = () => JSON.stringify({ ...S, terrain: S.terrain.join(''), area: S.area.join('') });
function unpack(text) {
  const o = JSON.parse(text);
  return { ...R.emptyStage(), ...o, terrain: [...o.terrain], area: [...o.area].map(Number) };
}
const setStage = s => { S = s; for (const p of S.props) p.uid = uid++; };

function commit() {
  const now = pack();
  if (now === last) return;
  past.push(last); if (past.length > 300) past.shift();
  future = []; last = now;
  after();
}
function step(from, to) {
  if (!from.length) return;
  to.push(last); last = from.pop();
  S = unpack(last);
  for (const p of S.props) uid = Math.max(uid, (p.uid || 0) + 1);
  sel = sel.filter(s => thing(s));
  after();
}
const undo = () => step(past, future), redo = () => step(future, past);

/** Runs after every change: checks, routes, draft, panels. */
function after() {
  grid = R.blockedGrid(S, kinds);
  issues = R.check(S, kinds);
  repaint(); makeRoutes(); keepDraft(); showFields(); showChecks(); showPicked(); showOptionsState(); draw();
}
let quiet = false;
function keepDraft() {
  if (quiet) return;
  if (!store.keep({ stage: last, key: savedKey, savedText, at: Date.now() })) $('saved').title = 'This browser keeps no data for this page';
}
const unsaved = () => fileText() !== savedText;
const fileText = () => R.fileText(S);
const isBlank = () => !S.props.length && !S.spawns.length && !S.wells.some(Boolean) && S.terrain.every(t => t === 'g') && S.area.every(a => !a);

function makeRoutes() {
  routes = [];
  const w = S.wells[goal];
  if (!w || !$('v-routes').checked) return;
  const f = R.flowField(grid, w[0], w[1]);
  routes = S.spawns.map(s => (grid[idx(...R.cellOf(...s))] ? [] : R.route(grid, f, s[0], s[1], w)));
}
function repaint() { if (!S.ground) D.ground.paint(S, kinds); }

/** Editing the ground replaces a painted background with the drawn one. */
function dropPainting() {
  if (!S.ground) return;
  S.ground = null; repaint();
  toast('This stage had one painted picture as its ground. It now uses the ground you can paint.');
}

function openStage(stage, key, saved) {
  setStage(stage); sel = []; savedKey = key; nextWell = Math.max(0, S.wells.findIndex(w => !w));
  repaint();
  const now = pack();
  if (last && now !== last) { past.push(last); future = []; }
  last = now; savedText = saved ? fileText() : '';
  if (!kindsOf(S.theme).some(([k]) => k === next.kind)) pickKind(kindsOf(S.theme)[0]?.[0]);
  after(); buildOptions();
}

// -------------------------------------------------------------- the selection

function thing(s) {
  if (s.t === 'prop') return S.props.find(p => p.uid === s.id);
  return s.t === 'well' ? S.wells[s.id] : S.spawns[s.id];
}
const at = s => { const o = thing(s); return s.t === 'prop' ? [o.x, o.y] : o; };
function put(s, x, y) {
  const o = thing(s), r = v => Math.round(v * 10) / 10;
  if (s.t === 'prop') { o.x = r(clamp(x, -30, VIEW_W + 30)); o.y = r(clamp(y, 0, VIEW_H + 40)); return; }
  const b = s.t === 'well' ? R.WELL_BOX : R.SPAWN_BOX;
  o[0] = r(clamp(x, b.x0, b.x1)); o[1] = r(clamp(y, b.y0, b.y1));
}
const same = (a, b) => a.t === b.t && a.id === b.id;
const isPicked = s => sel.some(q => same(q, s));
const props = () => sel.filter(s => s.t === 'prop').map(thing);

function hit(x, y) {
  for (let i = S.spawns.length - 1; i >= 0; i--) if (((x - S.spawns[i][0]) / 16) ** 2 + ((y - S.spawns[i][1]) / 12) ** 2 <= 1) return { t: 'spawn', id: i };
  const order = [...S.props].sort((a, b) => b.y - a.y);
  for (const p of order) if (D.onProp(p, x, y, kinds)) return { t: 'prop', id: p.uid };
  for (let i = 0; i < 3; i++) { const w = S.wells[i]; if (w && ((x - w[0]) / 30) ** 2 + ((y - w[1] + 4) / 24) ** 2 <= 1) return { t: 'well', id: i }; }
  return null;
}
function removePicked() {
  if (!sel.length) return;
  const ids = new Set(sel.filter(s => s.t === 'prop').map(s => s.id));
  S.props = S.props.filter(p => !ids.has(p.uid));
  for (const s of sel) if (s.t === 'well') S.wells[s.id] = null;
  const gone = new Set(sel.filter(s => s.t === 'spawn').map(s => s.id));
  S.spawns = S.spawns.filter((_, i) => !gone.has(i));
  if (sel.some(s => s.t === 'well')) { dropPainting(); nextWell = Math.max(0, S.wells.findIndex(w => !w)); }
  sel = []; commit();
}
function paste(list, dx, dy) {
  if (!list.length) return;
  const fresh = list.map(p => ({ ...p, uid: uid++, x: p.x + dx, y: p.y + dy }));
  S.props.push(...fresh); sel = fresh.map(p => ({ t: 'prop', id: p.uid })); setTool('select'); commit();
}
function flipPicked() {
  const list = props();
  if (tool === 'prop' || !list.length) { next.flip = !next.flip; showOptionsState(); draw(); return; }
  for (const p of list) p.flip = !p.flip;
  commit();
}

// ------------------------------------------------------------------ painting

/** Cells under a round brush of n cells centred on the point. */
function brushCells(x, y, n) {
  const out = [], r = n / 2, cx = x / CELL, cy = y / CELL;
  const x0 = Math.round(cx - r), y0 = Math.round(cy - r);
  for (let b = 0; b < n; b++) for (let a = 0; a < n; a++) {
    if (n > 2 && Math.hypot(a + .5 - r, b + .5 - r) > r + .15) continue;
    if (x0 + a >= 0 && x0 + a < GW && y0 + b >= 0 && y0 + b < GH) out.push([x0 + a, y0 + b]);
  }
  return out;
}
/** The rows behind the card bar repeat the last row that shows. */
function tidyHidden() {
  for (let y = R.HIDDEN_ROW; y < GH; y++) for (let x = 0; x < GW; x++) S.terrain[idx(x, y)] = S.terrain[idx(x, R.HIDDEN_ROW - 1)];
}
function stroke(a, b) {
  const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 6));
  let ground = false;
  for (let i = 0; i <= n; i++) {
    const x = a[0] + (b[0] - a[0]) * i / n, y = a[1] + (b[1] - a[1]) * i / n;
    for (const [cx, cy] of brushCells(x, y, brush)) {
      const k = idx(cx, cy);
      if (tool === 'block') { S.area[k] = drag.clear ? 0 : 1; continue; }
      const to = tool === 'erase' ? (erase.ground ? 'g' : S.terrain[k]) : letter;
      if (S.terrain[k] !== to) { S.terrain[k] = to; ground = true; }
      if (tool === 'erase' && erase.area) S.area[k] = 0;
      if (tool === 'erase' && erase.props) {
        const had = S.props.length;
        S.props = S.props.filter(p => !(Math.floor(p.x / CELL) === cx && Math.floor((p.y - 1) / CELL) === cy));
        if (had !== S.props.length) sel = sel.filter(s => thing(s));
      }
    }
  }
  if (ground) {
    if (S.ground) dropPainting();
    tidyHidden(); repaint();
  }
  grid = R.blockedGrid(S, kinds);
}
function fill(x, y) {
  const [cx, cy] = R.cellOf(x, y), from = S.terrain[idx(cx, cy)];
  if (from === letter) return;
  if (S.ground) dropPainting();
  const todo = [[cx, cy]];
  while (todo.length) {
    const [a, b] = todo.pop();
    if (a < 0 || b < 0 || a >= GW || b >= GH || S.terrain[idx(a, b)] !== from) continue;
    S.terrain[idx(a, b)] = letter;
    todo.push([a + 1, b], [a - 1, b], [a, b + 1], [a, b - 1]);
  }
  tidyHidden(); commit();
}

function placeProp(x, y) {
  if (!next.kind) return;
  const p = { uid: uid++, kind: next.kind, x: Math.round(x), y: Math.round(y), flip: next.flip, scale: next.scale, blocks: next.blocks && canBlock(next.kind) };
  S.props.push(p); grid = R.blockedGrid(S, kinds);
  if (next.vary) { next.flip = Math.random() < .5; next.scale = Math.round((.9 + Math.random() * .2) * 100) / 100; showOptionsState(); }
}
function placeWell(x, y) {
  const b = R.WELL_BOX;
  if (S.ground) dropPainting();
  S.wells[nextWell] = [Math.round(clamp(x, b.x0, b.x1)), Math.round(clamp(y, b.y0, b.y1))];
  const free = S.wells.findIndex(w => !w);
  if (free >= 0) nextWell = free;
  commit(); buildOptions();
}
function placeSpawn(x, y) {
  const h = hit(x, y);
  if (h?.t === 'spawn') { S.spawns.splice(h.id, 1); commit(); return; }
  if (S.spawns.length >= R.MAX_SPAWNS) { toast('The game takes 6 entrances at most. Click one to remove it first.'); return; }
  const b = R.SPAWN_BOX;
  // Close to an edge means on the edge, where monsters walk in from.
  if (x < 14) x = 1; else if (x > VIEW_W - 14) x = VIEW_W - 1;
  if (y < 14) y = 2; else if (y > FIELD_H - 14) y = FIELD_H;
  S.spawns.push([Math.round(clamp(x, b.x0, b.x1)), Math.round(clamp(y, b.y0, b.y1))]); commit();
}

// --------------------------------------------------------------------- mouse

const map = $('map');
const toMap = e => { const r = map.getBoundingClientRect(); return [(e.clientX - r.left - view.x) / view.z, (e.clientY - r.top - view.y) / view.z]; };

map.addEventListener('pointerdown', e => {
  map.focus({ preventScroll: true });
  const p = toMap(e); mouse = p;
  if (e.button === 1 || space) { drag = { pan: true, x: e.clientX - view.x, y: e.clientY - view.y }; map.setPointerCapture(e.pointerId); e.preventDefault(); return; }
  if (e.button !== 0) return;
  map.setPointerCapture(e.pointerId);
  const add = e.shiftKey;
  if ((tool === 'brush' || tool === 'fill') && e.altKey) { letter = S.terrain[idx(...R.cellOf(...p))]; showOptionsState(); return; }
  if (tool === 'brush' || tool === 'erase' || tool === 'block') {
    const line = tool !== 'block' && add && stroke.end;
    drag = { paint: true, clear: tool === 'block' && add };
    stroke(line || p, p); stroke.end = p; draw(); return;
  }
  if (tool === 'fill') return fill(...p);
  if (tool === 'prop') { placeProp(...p); drag = { plant: p }; draw(); return; }
  if (tool === 'well') return placeWell(...p);
  if (tool === 'spawn') return placeSpawn(...p);
  const h = hit(...p);
  if (!h) { drag = { box: [p, p], keep: add ? sel : [] }; if (!add) sel = []; showPicked(); draw(); return; }
  if (add) sel = isPicked(h) ? sel.filter(s => !same(s, h)) : [...sel, h];
  else if (!isPicked(h)) sel = [h];
  if (e.altKey && props().length) {
    const fresh = props().map(q => ({ ...q, uid: uid++ }));
    S.props.push(...fresh); sel = fresh.map(q => ({ t: 'prop', id: q.uid }));
  }
  drag = { move: true, from: p, start: sel.map(s => [...at(s)]) };
  showPicked(); draw();
});
map.addEventListener('pointermove', e => {
  mouse = toMap(e);
  if (!drag) { map.style.cursor = space ? 'grab' : tool === 'select' ? (hit(...mouse) ? 'move' : 'default') : 'crosshair'; if (tool !== 'select') draw(); return; }
  if (drag.pan) { view.x = e.clientX - drag.x; view.y = e.clientY - drag.y; view.fit = false; }
  else if (drag.paint) { stroke(stroke.end, mouse); stroke.end = mouse; }
  else if (drag.plant) {
    const r = next.kind && R.propRect({ ...next, x: 0, y: 0 }, kinds), gap = Math.max(12, r ? r[2] * .8 : 20);
    if (Math.hypot(mouse[0] - drag.plant[0], (mouse[1] - drag.plant[1]) / .75) >= gap) { placeProp(...mouse); drag.plant = mouse; }
  } else if (drag.box) {
    drag.box[1] = mouse;
    const [a, b] = drag.box, x0 = Math.min(a[0], b[0]), x1 = Math.max(a[0], b[0]), y0 = Math.min(a[1], b[1]), y1 = Math.max(a[1], b[1]);
    const inside = ([x, y]) => x >= x0 && x <= x1 && y >= y0 && y <= y1;
    const all = [...S.props.map(p => ({ t: 'prop', id: p.uid })), ...S.spawns.map((_, i) => ({ t: 'spawn', id: i })), ...S.wells.map((w, i) => (w ? { t: 'well', id: i } : null)).filter(Boolean)];
    sel = [...drag.keep, ...all.filter(s => inside(at(s)) && !drag.keep.some(k => same(k, s)))];
  } else if (drag.move) {
    const dx = mouse[0] - drag.from[0], dy = mouse[1] - drag.from[1];
    if (!drag.on && Math.hypot(dx, dy) * view.z < 3) return;
    if (!drag.on && S.ground && sel.some(s => s.t === 'well')) dropPainting();
    drag.on = true;
    sel.forEach((s, i) => put(s, drag.start[i][0] + dx, drag.start[i][1] + dy));
    grid = R.blockedGrid(S, kinds); makeRoutes();
  }
  draw();
});
const drop = () => { if (!drag) return; const d = drag; drag = null; if (d.paint || d.move || d.plant) commit(); showPicked(); draw(); };
map.addEventListener('pointerup', drop);
map.addEventListener('pointercancel', drop);
map.addEventListener('pointerleave', () => { if (!drag) { mouse = null; draw(); } });
map.addEventListener('contextmenu', e => e.preventDefault());
map.addEventListener('wheel', e => {
  e.preventDefault();
  if (e.ctrlKey || e.metaKey) { const r = map.getBoundingClientRect(); zoom(Math.exp(-e.deltaY * (e.deltaMode ? .05 : .006)), e.clientX - r.left, e.clientY - r.top); return; }
  const k = e.deltaMode ? 24 : 1;
  view.x -= (e.shiftKey && !e.deltaX ? e.deltaY : e.deltaX) * k; view.y -= (e.shiftKey && !e.deltaX ? 0 : e.deltaY) * k; view.fit = false; draw();
}, { passive: false });

function zoom(f, px = map.clientWidth / 2, py = map.clientHeight / 2) {
  const z = clamp(view.z * f, .3, 6);
  view.x = px - (px - view.x) * z / view.z; view.y = py - (py - view.y) * z / view.z; view.z = z; view.fit = false; draw();
}
function fitView() {
  const w = map.clientWidth, h = map.clientHeight, foot = 56;
  view.z = Math.max(.2, Math.min((w - 24) / VIEW_W, (h - foot - 12) / VIEW_H));
  view.x = (w - VIEW_W * view.z) / 2; view.y = Math.max(8, (h - foot - VIEW_H * view.z) / 2); view.fit = true; draw();
}

// ------------------------------------------------------------------- drawing

let waiting = false;
function draw() { if (!waiting) { waiting = true; requestAnimationFrame(paint); } }
const still = matchMedia('(prefers-reduced-motion: reduce)');
function paint(t) {
  waiting = false; clock = t / 1000;
  const dpr = Math.min(3, devicePixelRatio || 1), w = map.clientWidth, h = map.clientHeight;
  if (map.width !== Math.round(w * dpr) || map.height !== Math.round(h * dpr)) { map.width = Math.round(w * dpr); map.height = Math.round(h * dpr); }
  const g = map.getContext('2d'), { z } = view;
  g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, map.width, map.height);
  g.setTransform(dpr * z, 0, 0, dpr * z, dpr * view.x, dpr * view.y);
  g.imageSmoothingQuality = 'high';
  g.save(); g.beginPath(); g.rect(0, 0, VIEW_W, VIEW_H); g.clip();
  D.drawGround(g, S); D.drawThings(g, S, kinds);
  if ($('v-bar').checked) D.drawCardBar(g, z);
  if ($('v-block').checked || tool === 'block') D.drawBlocked(g, grid);
  if ($('v-grid').checked) D.drawGrid(g, z);
  D.drawRoutes(g, routes, still.matches ? 1 : clock);
  S.wells.forEach((q, i) => q && D.label(g, i ? `Well ${i + 1}` : 'Summoner', q[0], q[1] + 31, z, '#cfeaff'));
  S.spawns.forEach((q, i) => D.drawSpawn(g, q, i, z));
  for (const s of sel) outline(g, s, z);
  if (drag?.box) { const [a, b] = drag.box; g.setLineDash([5 / z, 4 / z]); g.lineWidth = 1.5 / z; g.strokeStyle = '#fff'; g.strokeRect(a[0], a[1], b[0] - a[0], b[1] - a[1]); g.setLineDash([]); }
  if (ping) pingMark(g, z);
  g.restore();
  if (mouse && !space && !drag?.pan) cursor(g, z);
  if ((routes.length && !still.matches) || ping) draw();
}
function outline(g, s, z) {
  const o = thing(s); if (!o) return;
  let r = s.t === 'prop' ? R.propRect(o, kinds) : s.t === 'well' ? [o[0] - 31, o[1] - 27, 62, 49] : [o[0] - 18, o[1] - 13, 36, 26];
  r ||= [o.x - 8, o.y - 14, 16, 16];
  g.lineWidth = 3.5 / z; g.strokeStyle = 'rgb(0 0 0 / .55)'; g.strokeRect(...r); g.lineWidth = 1.8 / z; g.strokeStyle = '#ffd257'; g.strokeRect(...r);
  if (s.t !== 'prop') return;
  const f = R.footprint(o, kinds);
  if (f) { g.fillStyle = 'rgb(255 210 87 / .35)'; g.fillRect(f[0] * CELL, f[1] * CELL, f[2] * CELL, f[3] * CELL); }
}
function cursor(g, z) {
  const [x, y] = mouse;
  if (tool === 'brush' || tool === 'erase' || tool === 'block') {
    g.beginPath(); for (const [cx, cy] of brushCells(x, y, brush)) g.rect(cx * CELL, cy * CELL, CELL, CELL);
    g.fillStyle = tool === 'brush' ? 'rgb(255 255 255 / .3)' : 'rgb(255 90 70 / .3)'; g.fill();
    g.lineWidth = 1 / z; g.strokeStyle = 'rgb(255 255 255 / .8)'; g.stroke();
  } else if (tool === 'prop' && next.kind) {
    const p = { ...next, x, y, blocks: next.blocks && canBlock(next.kind) }, f = R.footprint(p, kinds);
    if (f) { g.fillStyle = 'rgb(255 140 0 / .35)'; g.fillRect(f[0] * CELL, f[1] * CELL, f[2] * CELL, f[3] * CELL); }
    D.drawProp(g, p, kinds, .7);
  } else if (tool === 'well') { g.globalAlpha = .7; D.drawWell(g, [x, y]); g.globalAlpha = 1; }
  else if (tool === 'spawn' && hit(x, y)?.t !== 'spawn') { g.globalAlpha = .6; D.drawSpawn(g, [x, y], S.spawns.length, z); g.globalAlpha = 1; }
}
let ping = null;
function look(p) {
  if (!p) return;
  if (!view.fit) { view.x = map.clientWidth / 2 - p[0] * view.z; view.y = map.clientHeight / 2 - p[1] * view.z; }
  ping = { p, t: performance.now() }; draw();
}
function pingMark(g, z) {
  const k = (performance.now() - ping.t) / 1600;
  if (k >= 1) { ping = null; return; }
  const r = 60 - 34 * Math.min(1, k * 3);
  g.lineWidth = 5 / z; g.strokeStyle = `rgb(255 60 50 / ${1 - k * k})`; g.beginPath(); g.arc(ping.p[0], ping.p[1], r, 0, 7); g.stroke();
}

// -------------------------------------------------------------------- panels

const kindsOf = theme => Object.entries(kinds).filter(([, k]) => k.theme === theme).sort((a, b) => GROUPS.findIndex(g => g[0] === groupOf(a[0])) - GROUPS.findIndex(g => g[0] === groupOf(b[0])));
const canBlock = k => !!(kinds[k]?.foot?.[0] && kinds[k].foot[1]);
const GROUPS = [['Trees', /^(apple_)?tree/], ['Rocks', /rock|boulder|crystal|rubble/], ['Bushes and plants', /bush|flower|grass|mushroom|reed|plant/], ['Wood', /^log|stump/], ['Bones and graves', /bone|grave|coffin|ribcage|crypt/], ['Landmarks and signs', /./]];
const groupOf = k => GROUPS.find(([, re]) => re.test(k))[0];
const words = k => { const s = k.replace(/_/g, ' '); return s[0].toUpperCase() + s.slice(1); };

function buildTools() {
  $('tools').replaceChildren(...TOOLS.map(([id, name, key, path]) => {
    const b = el('button', { id: `tool-${id}`, title: `${name} (${key})` });
    b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${path}"/></svg>`;
    b.append(name); b.onclick = () => setTool(id);
    return b;
  }));
}
function setTool(id) {
  tool = id;
  for (const [t] of TOOLS) $(`tool-${t}`).setAttribute('aria-pressed', t === id);
  $('help').textContent = TOOLS.find(t => t[0] === id)[4];
  if (id !== 'select') sel = [];
  buildOptions(); showPicked(); draw();
}
function thumb(k) {
  const p = D.art.props[k], c = el('canvas');
  if (p) { c.width = p.w; c.height = p.h; c.getContext('2d').drawImage(p.img, 0, 0); }
  return c;
}
function pickKind(k) { next.kind = k; if (k) next.blocks = canBlock(k); }

const check = (id, text, on, fn) => { const i = el('input', { type: 'checkbox', id, checked: on }); i.onchange = () => { fn(i.checked); draw(); }; return el('label', { className: 'row' }, i, text); };
function slider(id, text, min, max, step, value, show, input, done) {
  const out = el('output', {}, show(value)), i = el('input', { type: 'range', id, min, max, step, value });
  i.oninput = () => { out.textContent = show(+i.value); input(+i.value); draw(); };
  if (done) i.onchange = done;
  return el('div', {}, el('label', { className: 'row', htmlFor: id }, text, out), i);
}
const seg = (list, on, fn) => el('div', { className: 'seg' }, ...list.map(([v, t]) => { const b = el('button', { type: 'button' }, t); b.setAttribute('aria-pressed', v === on); b.dataset.v = v; b.onclick = () => fn(v); return b; }));

/** The settings of the tool in hand. */
function buildOptions() {
  const o = $('options'), kids = [];
  const size = () => el('div', { id: 'sizes' }, el('p', { className: 'small' }, 'Brush size in cells'), seg([1, 2, 3, 5, 8, 12].map(n => [n, String(n)]), brush, n => { brush = n; buildOptions(); draw(); }));
  if (tool === 'brush') kids.push(size());
  if (tool === 'brush' || tool === 'fill') {
    kids.push(el('div', { className: 'swatches' }, ...LETTERS.map(([l, name, walk]) => {
      const c = el('canvas', { width: 68, height: 68 }); D.ground.swatch(c, S.theme, l);
      const b = el('button', { type: 'button' }, c, el('span', {}, l === 'o' ? POOL[S.theme] : name, el('small', {}, walk)));
      b.dataset.letter = l; b.setAttribute('aria-pressed', l === letter); b.onclick = () => { letter = l; showOptionsState(); };
      return b;
    })));
    const all = el('button', { type: 'button' }, 'Fill the whole map');
    all.onclick = () => { if (S.ground) dropPainting(); S.terrain.fill(letter); commit(); };
    if (tool === 'fill') kids.push(all);
  }
  if (tool === 'erase') kids.push(size(), el('div', {}, check('e-ground', 'Ground', erase.ground, v => { erase.ground = v; }), check('e-area', 'Blocked cells', erase.area, v => { erase.area = v; }), check('e-props', 'Props', erase.props, v => { erase.props = v; })));
  if (tool === 'block') kids.push(size());
  if (tool === 'prop') {
    kids.push(slider('n-scale', 'Size', .7, 1.4, .01, next.scale, v => `${Math.round(v * 100)}%`, v => { next.scale = v; }),
      el('div', {}, check('n-flip', 'Flipped', next.flip, v => { next.flip = v; }), check('n-blocks', 'Blocks the way', next.blocks, v => { next.blocks = v; }),
        check('n-vary', 'Vary size and side a little', next.vary, v => { next.vary = v; })));
    for (const land of [S.theme, ...R.THEMES.filter(t => t !== S.theme)]) {
      const list = kindsOf(land); if (!list.length) continue;
      const box = el('div', { className: 'palette' });
      for (const [name] of GROUPS) {
        const some = list.filter(([k]) => groupOf(k) === name); if (!some.length) continue;
        box.append(el('h3', {}, name), el('div', {}, ...some.map(([k]) => {
          const b = el('button', { type: 'button', title: words(k), ariaLabel: words(k) }, thumb(k));
          b.dataset.kind = k; b.setAttribute('aria-pressed', k === next.kind);
          b.onclick = () => { pickKind(k); showOptionsState(); };
          return b;
        })));
      }
      if (land === S.theme) kids.push(box); else kids.push(el('details', {}, el('summary', {}, `Props from ${LANDS[land]}`), box));
    }
  }
  if (tool === 'well') kids.push(seg([[0, '1 Summoner'], [1, '2'], [2, '3']], nextWell, n => { nextWell = n; buildOptions(); }));
  o.replaceChildren(...kids); showOptionsState();
}
function showOptionsState() {
  for (const b of $('options').querySelectorAll('[data-letter]')) b.setAttribute('aria-pressed', b.dataset.letter === letter);
  for (const b of $('options').querySelectorAll('[data-kind]')) b.setAttribute('aria-pressed', b.dataset.kind === next.kind);
  const f = $('n-flip'), s = $('n-scale'), b = $('n-blocks');
  if (f) f.checked = next.flip;
  if (s) { s.value = next.scale; s.parentNode.querySelector('output').textContent = `${Math.round(next.scale * 100)}%`; }
  if (b) { b.checked = next.blocks && canBlock(next.kind); b.disabled = !canBlock(next.kind); }
}

function showPicked() {
  const box = $('picked'); box.hidden = !sel.length;
  if (!sel.length) return;
  const list = props(), one = sel.length === 1 ? sel[0] : null, bits = [];
  const title = one ? (one.t === 'prop' ? words(list[0].kind) : one.t === 'well' ? (one.id ? `Well ${one.id + 1}` : "The Summoner's well") : `Entrance ${one.id + 1}`) : `${sel.length} things picked`;
  bits.push(el('h2', {}, title));
  if (one) bits.push(el('p', { className: 'small' }, `${Math.round(at(one)[0])} across, ${Math.round(at(one)[1])} down`));
  if (list.length) {
    bits.push(slider('s-scale', 'Size', .5, 2, .01, list[0].scale, v => `${Math.round(v * 100)}%`, v => { for (const p of props()) p.scale = v; }, commit));
    if (list.some(p => canBlock(p.kind))) bits.push(check('s-blocks', 'Blocks the way', list.every(p => p.blocks || !canBlock(p.kind)), v => { for (const p of props()) p.blocks = v && canBlock(p.kind); commit(); }));
  }
  const b = (t, fn) => { const q = el('button', { type: 'button' }, t); q.onclick = fn; return q; };
  bits.push(el('div', { className: 'seg' }, ...(list.length ? [b('Flip', flipPicked), b('Copy', () => paste(props().map(p => ({ ...p })), 24, 10))] : []), b('Delete', removePicked)));
  box.replaceChildren(...bits);
}

function showChecks() {
  const bad = issues.filter(i => i.level === 'bad').length, v = $('verdict');
  v.textContent = bad ? (bad === 1 ? 'One thing to fix before the game takes it.' : `${bad} things to fix before the game takes it.`) : 'Ready to play. The game will take this stage.';
  v.className = bad ? 'no' : 'ok';
  $('checks').replaceChildren(...issues.map(i => {
    const b = el('button', { type: 'button' }, el('b', {}, i.level === 'bad' ? 'To fix' : 'Worth a look'), i.text);
    b.disabled = !i.at; b.style.opacity = 1; b.onclick = () => look(i.at);
    return el('li', { className: i.level }, b);
  }));
}
function showFields() {
  if (document.activeElement !== $('name')) $('name').value = S.name;
  if (document.activeElement !== $('note')) $('note').value = S.note;
  $('theme').value = S.theme;
  $('b-undo').disabled = !past.length; $('b-redo').disabled = !future.length;
  $('saved').textContent = unsaved() ? (isBlank() ? '' : 'Not saved yet, but kept here') : 'Saved';
}
let toastTimer;
function toast(text) { const t = $('toast'); t.textContent = text; t.classList.add('on'); clearTimeout(toastTimer); toastTimer = setTimeout(() => t.classList.remove('on'), 4200); }

// ------------------------------------------------------- new, open, save, play

/** Asks with buttons in the page; resolves to the button's value. */
function ask(title, text, buttons) {
  const d = $('d-ask'); $('t-ask').textContent = title; $('ask-text').textContent = text;
  $('ask-buttons').replaceChildren(...buttons.map(([v, t, main]) => el('button', { value: v, className: main ? 'go' : '' }, t)));
  d.returnValue = ''; d.showModal();
  return new Promise(res => d.addEventListener('close', () => res(d.returnValue), { once: true }));
}
/** True when it's fine to put another stage on the table. */
async function clearTable() {
  if (isBlank() || !unsaved()) return true;
  const a = await ask('Keep this stage?', `"${S.name.trim() || 'Your stage'}" has changes you haven't saved.`, [['no', 'Cancel'], ['drop', "Don't save"], ['save', 'Save it', true]]);
  if (a === 'save') return save();
  return a === 'drop';
}
async function save() {
  if (!S.name.trim()) {
    $('name').focus(); toast('Give the stage a name first, then save.'); return false;
  }
  // The file name follows the stage's name. A second stage with the same name
  // gets a number, so none is overwritten.
  const others = store.list().filter(s => s.key !== savedKey), used = new Set(others.map(s => s.key).concat(games.map(s => s.id)));
  for (const s of others) { try { used.add(JSON.parse(s.json).id); } catch { /* unreadable, so it has no name to keep free */ } }
  const base = R.idFromName(S.name);
  let id = base, n = 2;
  while (used.has(id)) id = `${base}_${n++}`;
  S.id = id; last = pack();
  savedKey ||= id;
  const text = fileText(), where = await store.save(savedKey, S.name.trim(), S.theme, text);
  savedText = text; keepDraft(); showFields();
  toast(where === 'page' ? 'Saved.' : where === 'browser' ? 'Saved in this browser only. Use Save as file for a copy you can keep.' : "This page can't keep data here. Use Save as file.");
  return where !== 'none';
}
async function saveFile() {
  if (!S.name.trim()) { $('name').focus(); toast('Give the stage a name first. The file is named after it.'); return; }
  const id = R.stageId(S), text = R.fileText({ ...S, id });
  let dl = null; try { dl = await window.claude?.use?.('downloads'); } catch { dl = null; }
  if (dl) {
    try { await dl.save({ filename: `${id}.json`, data: text }); toast(`Saved as ${id}.json.`); return; } catch (e) { if (e?.code === 'declined') return; }
  } else if (!window.claude) {
    const a = el('a', { href: URL.createObjectURL(new Blob([text], { type: 'application/json' })), download: `${id}.json` }); a.click(); toast(`Saved as ${id}.json.`); return;
  }
  try { await navigator.clipboard.writeText(text); toast("Files can't be saved here, so the stage was copied. Paste it into a text file."); } catch { toast("The file couldn't be saved here."); }
}

const stageCard = (stage, title, sub, open, del) => {
  const c = el('canvas'); requestAnimationFrame(() => D.miniature(c, stage, kinds, `${title}|${R.fileText(stage)}`));
  const b = el('button', { type: 'button' }, c, el('span', {}, title, el('small', {}, sub))); b.onclick = open;
  const x = del ? el('button', { type: 'button', className: 'x' }, 'Delete') : null; if (x) x.onclick = del;
  return el('div', { className: 'card' }, b, x);
};
function listStages() {
  const mine = store.list().flatMap(s => {
    let st; try { st = R.fromFile(s.json); } catch { return []; }
    const day = new Date(s.updated);
    return [stageCard(st, s.name || s.key, `${LANDS[st.theme]}, ${isNaN(day) ? '' : day.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })}`,
      async () => { $('d-open').close(); if (await clearTable()) openStage(st, s.key, true); },
      async () => { $('d-open').close(); if (await ask(`Delete "${s.name}"?`, "It's removed from your saved stages for good.", [['no', 'Keep it'], ['yes', 'Delete', true]]) === 'yes') { await store.remove(s.key); if (savedKey === s.key) { savedKey = null; savedText = ''; keepDraft(); showFields(); } } showOpen(); })];
  });
  $('mine').replaceChildren(...(mine.length ? mine : [el('p', { className: 'small' }, 'Nothing saved yet. Save puts the open stage here.')]));
}
function showOpen() {
  listStages();
  const cards = games.map(o => { const st = R.fromFile(o); return stageCard(st, o.name, LANDS[st.theme], async () => {
    $('d-open').close(); if (!await clearTable()) return;
    openStage(R.fromFile(o), null, false); S.id = ''; last = pack(); savedText = fileText(); after();
    toast('This is a copy to build on. The stage in the game stays as it is.');
  }); });
  $('games').replaceChildren(...cards);
  if (!$('d-open').open) $('d-open').showModal();
}
async function openText(text) {
  let st; try { st = R.fromFile(text); } catch (e) { toast(e.message); return; }
  if ($('d-open').open) $('d-open').close();
  if (await clearTable()) { openStage(st, null, false); toast(`Opened ${st.name || 'the stage'}.`); }
}
function showNew() {
  $('themes').replaceChildren(...R.THEMES.map(t => stageCard(R.emptyStage(t), LANDS[t], 'Empty map', async () => {
    $('d-new').close(); if (await clearTable()) { openStage(R.emptyStage(t), null, false); setTool('brush'); }
  })));
  $('d-new').showModal();
}

let game = null;
async function play() {
  const bad = issues.filter(i => i.level === 'bad');
  if (bad.length) { toast(`Not yet: ${bad[0].text}`); look(bad[0].at); return; }
  $('play-note').textContent = 'Loading the game…';
  game = el('iframe', { src: 'play/index.html', title: 'Heroes of Arcana', allow: 'autoplay' });
  $('play-box').replaceChildren(game);
  if (!$('d-play').open) $('d-play').showModal();
}
addEventListener('message', e => {
  if (!game || e.source !== game.contentWindow || !e.data) return;
  if (e.data.hoa === 'ready') game.contentWindow.postMessage({ hoa: 'play', stage: fileText() }, '*');
  if (e.data.hoa === 'started') { $('play-note').textContent = e.data.error ? `The game said: ${String(e.data.error).slice(0, 200)}` : `${S.name.trim()}, on every stage of a run`; game.focus(); }
});
const stopPlay = () => { game = null; $('play-box').replaceChildren(); if ($('d-play').open) $('d-play').close(); };

// --------------------------------------------------------------------- wiring

$('b-new').onclick = showNew; $('b-open').onclick = showOpen; $('b-save').onclick = save; $('b-file').onclick = saveFile;
$('b-undo').onclick = undo; $('b-redo').onclick = redo;
$('b-play').onclick = play; $('b-again').onclick = play; $('b-stop').onclick = stopPlay; $('d-play').addEventListener('close', stopPlay);
$('b-keys').onclick = () => $('d-keys').showModal();
$('keys').replaceChildren(...KEYS.flatMap(([k, t]) => [el('dt', {}, k), el('dd', {}, t)]));
$('b-pick').onclick = () => $('file').click();
$('file').onchange = async () => { const f = $('file').files[0]; $('file').value = ''; if (f) openText(await f.text()); };
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', async e => { e.preventDefault(); const f = e.dataTransfer?.files?.[0]; if (f) openText(await f.text()); });
$('name').oninput = () => { S.name = $('name').value; issues = R.check(S, kinds); showChecks(); showFields(); };
$('note').oninput = () => { S.note = $('note').value; showFields(); };
for (const id of ['name', 'note']) $(id).onchange = commit;
$('name').onkeydown = e => { if (e.key === 'Enter') $('name').blur(); };
$('theme').onchange = () => { S.theme = $('theme').value; if (S.ground) dropPainting(); if (kinds[next.kind]?.theme !== S.theme) pickKind(kindsOf(S.theme)[0]?.[0] || next.kind); commit(); buildOptions(); };
for (const id of ['v-grid', 'v-block', 'v-bar']) $(id).onchange = draw;
$('v-routes').onchange = () => { makeRoutes(); draw(); };
function buildGoal() { $('goal').replaceChildren(...seg([[0, 'Summoner'], [1, 'Well 2'], [2, 'Well 3']], goal, n => { goal = n; $('v-routes').checked = true; buildGoal(); makeRoutes(); draw(); }).childNodes); }
$('z-in').onclick = () => zoom(1.25); $('z-out').onclick = () => zoom(.8); $('z-fit').onclick = fitView;

addEventListener('keydown', e => {
  if (document.querySelector('dialog[open]')) return;
  const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName) && !/checkbox|range/.test(e.target.type);
  const mod = e.metaKey || e.ctrlKey, k = e.key.toLowerCase();
  if (mod && k === 's') { e.preventDefault(); if (typing) e.target.blur(); save(); return; }
  if (typing) return;
  if (mod) {
    if (k === 'z') { e.preventDefault(); (e.shiftKey ? redo : undo)(); }
    else if (k === 'y') { e.preventDefault(); redo(); }
    else if (k === 'c') copied = props().map(p => ({ ...p }));
    else if (k === 'v') { e.preventDefault(); paste(copied, 24, 10); copied = props().map(p => ({ ...p })); }
    else if (k === 'd') { e.preventDefault(); paste(props().map(p => ({ ...p })), 24, 10); }
    else if (k === 'a') { e.preventDefault(); setTool('select'); sel = S.props.map(p => ({ t: 'prop', id: p.uid })); showPicked(); draw(); }
    return;
  }
  if (e.key === ' ') { if (e.target.tagName !== 'BUTTON') { space = true; map.style.cursor = 'grab'; e.preventDefault(); } return; }
  if (e.key === 'Escape') { sel = []; setTool('select'); return; }
  if (e.key === 'Delete' || e.key === 'Backspace') { e.preventDefault(); removePicked(); return; }
  if (e.key.startsWith('Arrow') && sel.length && e.target.type !== 'range') {
    e.preventDefault();
    const n = e.shiftKey ? 16 : 1, d = { ArrowLeft: [-n, 0], ArrowRight: [n, 0], ArrowUp: [0, -n], ArrowDown: [0, n] }[e.key];
    if (d) { if (S.ground && sel.some(s => s.t === 'well')) dropPainting(); for (const s of sel) { const [x, y] = at(s); put(s, x + d[0], y + d[1]); } commit(); }
    return;
  }
  if (e.key === '[' || e.key === ']') { const list = [1, 2, 3, 5, 8, 12], i = list.indexOf(brush) + (e.key === ']' ? 1 : -1); brush = list[clamp(i, 0, 5)]; buildOptions(); draw(); return; }
  if (k === 'f') { flipPicked(); return; }
  if (k >= '1' && k <= '8') { letter = LETTERS[k - 1][0]; if (tool !== 'fill') setTool('brush'); else showOptionsState(); return; }
  const t = TOOLS.find(q => q[2].toLowerCase() === k); if (t) setTool(t[0]);
});
addEventListener('keyup', e => { if (e.key === ' ') { space = false; map.style.cursor = ''; } });
new ResizeObserver(() => (view.fit ? fitView() : draw())).observe($('stage'));

// --------------------------------------------------------------------- start

const json = async u => { const r = await fetch(u); if (!r.ok) throw new Error(`${u}: ${r.status}`); return r.json(); };
async function start(hot) {
  window.claude?.use?.('downloads').catch(() => null);
  buildTools(); buildGoal();
  try {
    const d = await json('data/catalog.json');
    kinds = d.kinds; games = d.stages;
    await Promise.all([
      D.picture(d.pictures).then(sheet => {
        for (const [k, v] of Object.entries(kinds)) { const p = D.art.props[k] = D.cutOut(sheet, v.cut); v.w = p.w; v.h = p.h; }
        for (const [k, v] of Object.entries(d.spots)) D.art.spots[k] = { ...v, ...D.cutOut(sheet, v.cut) };
      }),
      ...Object.entries(d.painted).map(async ([k, u]) => { D.art.painted[k] = await D.picture(u); }),
    ]);
    D.ground.onChange = draw;
    D.ground.start(d.painter).catch(e => { console.error(e); toast('The ground is shown in plain colours, because its painter could not load.'); });
  } catch (e) { console.error(e); toast('Some of the art could not load. Reload the page to try again.'); }
  document.fonts?.ready.then(draw);
  let d = hot?.stage ? hot : store.draft();
  const begin = (stage, key, saved) => { openStage(stage, key, false); past = []; if (saved) { savedText = saved; } keepDraft(); showFields(); };
  let fresh = true;
  if (d?.stage) { try { begin(unpack(d.stage), d.key, d.savedText); fresh = false; } catch { d = null; } }
  if (fresh) { quiet = true; begin(R.emptyStage(), null, ''); quiet = false; }
  const opened = last;
  setTool(fresh ? 'brush' : 'select'); fitView();
  window.claude?.hot?.snapshot?.(() => ({ stage: last, key: savedKey, savedText }));
  await store.connect();
  // The page's storage may hold a newer open stage, left there from another
  // browser. An untouched empty table takes it; otherwise the person decides.
  const r = await store.remoteDraft();
  if (!r?.stage || !(r.at > (d?.at || 0)) || last !== opened || r.stage === last) return;
  try { unpack(r.stage); } catch { return; }
  if (fresh || await ask('Open the newer version?', 'You worked on a stage in another browser after this one.', [['no', 'Stay here'], ['yes', 'Open the newer one', true]]) === 'yes') {
    begin(unpack(r.stage), r.key, r.savedText); setTool('select');
  }
}
window.claude?.hot?.ready ? window.claude.hot.ready(start) : start(window.claude?.hot?.data);
