// Pictures and drawing: the map as the game shows it, plus the builder's
// own marks (grid, blocked cells, entrances, routes).

import { GW, GH, CELL, VIEW_W, VIEW_H, FIELD_H, idx, propRect } from './rules.js';
import { Ground } from './ground.js';

export const art = { props: {}, spots: {}, painted: {} };

/** Loads a picture so that its pixels can be read (used for clicks on props). */
export async function picture(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status}`);
  const img = await createImageBitmap(await r.blob());
  return { img, w: img.width, h: img.height, alpha: null };
}

/** One picture cut out of the sheet that holds them all. */
export function cutOut(sheet, [x, y, w, h]) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  c.getContext('2d').drawImage(sheet.img, x, y, w, h, 0, 0, w, h);
  return { img: c, w, h, alpha: null };
}

function alphaOf(pic) {
  if (!pic.alpha) {
    const c = document.createElement('canvas');
    c.width = pic.w; c.height = pic.h;
    const g = c.getContext('2d', { willReadFrequently: true });
    g.drawImage(pic.img, 0, 0);
    pic.alpha = g.getImageData(0, 0, pic.w, pic.h).data;
  }
  return pic.alpha;
}

/** Is (x, y) on the drawn part of a prop? Small props get a little slack. */
export function onProp(p, x, y, kinds) {
  const r = propRect(p, kinds), pic = art.props[p.kind];
  if (!r) return Math.hypot(x - p.x, y - p.y) < 10;
  if (x < r[0] - 2 || y < r[1] - 2 || x > r[0] + r[2] + 2 || y > r[1] + r[3] + 2) return false;
  if (r[2] < 26 || !pic) return true;
  let u = (x - r[0]) / r[2];
  if (p.flip) u = 1 - u;
  const px = Math.floor(u * pic.w), py = Math.floor((y - r[1]) / r[3] * pic.h);
  return px >= 0 && py >= 0 && px < pic.w && py < pic.h && alphaOf(pic)[(py * pic.w + px) * 4 + 3] > 40;
}

let soft;
/** The game's soft dot: clear at the rim, falling off with the square. */
function softDot() {
  if (soft) return soft;
  soft = document.createElement('canvas');
  soft.width = soft.height = 64;
  const g = soft.getContext('2d'), d = g.createImageData(64, 64);
  for (let y = 0; y < 64; y++) for (let x = 0; x < 64; x++) {
    const r = Math.min(1, Math.hypot((x + .5) / 32 - 1, (y + .5) / 32 - 1)), i = (y * 64 + x) * 4;
    d.data[i] = 5; d.data[i + 1] = 15; d.data[i + 2] = 8; d.data[i + 3] = 255 * (1 - r) * (1 - r);
  }
  g.putImageData(d, 0, 0);
  return soft;
}

export function drawProp(g, p, kinds, alpha = 1) {
  const r = propRect(p, kinds), pic = art.props[p.kind];
  g.save();
  g.globalAlpha = alpha;
  if (!r || !pic) {
    g.fillStyle = '#d33'; g.fillRect(p.x - 6, p.y - 12, 12, 12);
    g.fillStyle = '#fff'; g.font = 'bold 11px sans-serif'; g.textAlign = 'center'; g.fillText('?', p.x, p.y - 2);
  } else if (p.flip) {
    g.translate(r[0] + r[2], r[1]); g.scale(-1, 1); g.drawImage(pic.img, 0, 0, r[2], r[3]);
  } else g.drawImage(pic.img, r[0], r[1], r[2], r[3]);
  g.restore();
}

function propShadow(g, p, kinds) {
  const k = kinds[p.kind];
  if (!k || !k.w) return;
  const w = k.height / k.h * k.w, s = p.scale || 1;
  const sx = w * .4 * s, sy = Math.max(2, w * .12) * s;
  g.globalAlpha = .38;
  g.drawImage(softDot(), p.x + sx * .25 - sx * 1.25, p.y - sy * .15 - sy * 1.25, sx * 2.5, sy * 2.5);
  g.globalAlpha = 1;
}

/** The ground of the stage on screen. */
export const ground = new Ground();
const paintedPic = stage => stage.ground && art.painted[stage.ground];

export function drawGround(g, stage, picture) {
  const pic = paintedPic(stage);
  if (pic) g.drawImage(pic.img, 0, 0, VIEW_W, VIEW_H);
  else if (picture) g.drawImage(picture, 0, 0, VIEW_W, VIEW_H);
  else ground.draw(g, stage);
}

/** An Arcana well, as the game puts it on every map but the painted one. */
export function drawWell(g, w) {
  const pic = art.spots.well;
  if (pic) g.drawImage(pic.img, w[0] - pic.w / 4, w[1] - pic.h / 4, pic.w / 2, pic.h / 2);
}

export function drawThings(g, stage, kinds, hide) {
  if (!paintedPic(stage)) stage.wells.forEach(w => w && drawWell(g, w));
  for (const p of stage.props) propShadow(g, p, kinds);
  const items = stage.props.filter(p => p !== hide).map(p => [p.y, () => drawProp(g, p, kinds)]);
  if (stage.wells[0]) {
    const s = art.spots.summoner, [x, y] = stage.wells[0];
    if (s) items.push([y, () => g.drawImage(s.img, x - s.ax, y + 8 - s.ay, s.dw, s.dh)]);
  }
  items.sort((a, b) => a[0] - b[0]).forEach(i => i[1]());
}

const minis = new Map();
/** Small picture of a stage for the lists; `key` keeps it for the next time. */
export async function miniature(canvas, stage, kinds, key) {
  canvas.width = 320; canvas.height = 212;
  const g = canvas.getContext('2d');
  let done = minis.get(key);
  if (!done) {
    const small = Object.assign(document.createElement('canvas'), { width: 320, height: 212 });
    const h = small.getContext('2d');
    h.scale(.4, .4);
    drawGround(h, stage, paintedPic(stage) ? null : await ground.once(stage, kinds));
    drawThings(h, stage, kinds);
    minis.set(key, done = small);
  }
  g.drawImage(done, 0, 0);
}

// ------------------------------------------------------------ builder marks

/** Red for ground and props that block, orange for cells blocked by hand. */
const HATCH = { 1: 'rgb(235 40 40 / .4)', 2: 'rgb(255 170 0 / .55)', 3: 'rgb(235 40 40 / .4)' };

export function drawBlocked(g, grid) {
  for (let cy = 0; cy < GH; cy++) for (let cx = 0; cx < GW; cx++) {
    const v = grid[idx(cx, cy)];
    if (v) { g.fillStyle = HATCH[v]; g.fillRect(cx * CELL, cy * CELL, CELL, CELL); }
  }
}

export function drawGrid(g, z) {
  g.lineWidth = 1 / z;
  for (const major of [false, true]) {
    g.strokeStyle = major ? 'rgb(0 0 0 / .38)' : 'rgb(0 0 0 / .16)';
    g.beginPath();
    for (let x = 0; x <= GW; x++) if ((x % 5 === 0) === major) { g.moveTo(x * CELL, 0); g.lineTo(x * CELL, VIEW_H); }
    for (let y = 0; y <= GH; y++) if ((y % 5 === 0) === major) { g.moveTo(0, y * CELL); g.lineTo(VIEW_W, y * CELL); }
    g.stroke();
  }
}

export function label(g, text, x, y, z, fill = '#fff') {
  const k = 1 / Math.min(1.4, Math.max(.8, z));
  g.font = `700 ${13 * k}px Nunito, system-ui, sans-serif`;
  g.textAlign = 'center'; g.textBaseline = 'middle';
  g.lineWidth = 3.5 * k; g.lineJoin = 'round'; g.strokeStyle = 'rgb(20 12 6 / .9)';
  g.strokeText(text, x, y); g.fillStyle = fill; g.fillText(text, x, y);
}

export function drawSpawn(g, s, i, z) {
  g.beginPath(); g.ellipse(s[0], s[1], 15, 10.5, 0, 0, 7);
  g.fillStyle = 'rgb(94 20 84 / .72)'; g.fill();
  g.lineWidth = 2.2; g.strokeStyle = '#ff9be2'; g.stroke();
  label(g, String(i + 1), Math.max(8, Math.min(VIEW_W - 8, s[0])), Math.max(9, s[1]), z);
}

export function drawCardBar(g, z) {
  g.fillStyle = 'rgb(76 44 25 / .86)'; g.fillRect(0, FIELD_H, VIEW_W, VIEW_H - FIELD_H);
  g.strokeStyle = 'rgb(255 225 160 / .5)'; g.setLineDash([6, 5]); g.lineWidth = 1.5;
  g.beginPath(); g.moveTo(0, FIELD_H); g.lineTo(VIEW_W, FIELD_H); g.stroke(); g.setLineDash([]);
  label(g, 'The card bar covers this part', VIEW_W / 2, FIELD_H + 54, z, '#fbeecb');
}

/** Routes as dashed lines, with a slime walking each one. */
export function drawRoutes(g, routes, t) {
  g.lineCap = 'round'; g.lineJoin = 'round';
  for (const r of routes) {
    if (r.length < 2) continue;
    g.beginPath(); r.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
    g.strokeStyle = 'rgb(40 6 36 / .55)'; g.lineWidth = 6; g.stroke();
    g.strokeStyle = '#ffb1ea'; g.lineWidth = 2.6; g.setLineDash([9, 8]); g.lineDashOffset = -t * 26; g.stroke(); g.setLineDash([]);
  }
  const s = art.spots.slime;
  for (const r of routes) {
    if (r.length < 2 || !s) continue;
    let total = 0;
    const seg = r.slice(1).map((p, i) => { const d = Math.hypot(p[0] - r[i][0], p[1] - r[i][1]); total += d; return d; });
    let at = (t * 45) % (total + 40), i = 0;
    while (i < seg.length && at > seg[i]) at -= seg[i++];
    if (i >= seg.length) continue;
    const k = seg[i] ? at / seg[i] : 0, a = r[i], b = r[i + 1];
    const x = a[0] + (b[0] - a[0]) * k, y = a[1] + (b[1] - a[1]) * k, f = Math.floor(t * 14) % s.frames;
    g.save(); g.translate(x, y + 6); if (b[0] < a[0]) g.scale(-1, 1);
    g.drawImage(s.img, f * s.cell, 0, s.cell, s.cell, -s.ax, -s.ay, s.dw, s.dw); g.restore();
  }
}
