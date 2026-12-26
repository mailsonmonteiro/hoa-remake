// The ground of the open stage and of the small pictures. The game's painter
// does the work in a worker, about a tenth of a second a time; until a new
// picture is back, changed cells show in a flat colour.

import { GW, GH, CELL, VIEW_W, VIEW_H, THEMES, LETTERS, idx, emptyStage, stageId, woodsGrid } from './rules.js';
import { loadPainter } from './painter.js';

const FLAT = {
  slime: { g: '#6fb435', d: '#5f7230', p: '#eddc98', f: '#a9d3cf', b: '#a9743f', w: '#4c90dc', o: '#8ccf2f', c: '#7b7a74' },
  skull: { g: '#7b8463', d: '#68634f', p: '#a39e86', f: '#6d8379', b: '#7d6a52', w: '#3a5f62', o: '#1e1b24', c: '#64666d' },
  beholder: { g: '#7a64a6', d: '#58427f', p: '#bab1d0', f: '#8fc9dc', b: '#8d6f9e', w: '#35b5cd', o: '#1d1040', c: '#6a559e' },
};

const canvasOf = (w, h) => Object.assign(document.createElement('canvas'), { width: w, height: h });

export class Ground {
  constructor() {
    this.canvas = canvasOf(VIEW_W, VIEW_H);
    this.shown = null;       // what the picture on `canvas` was painted from
    this.want = null;        // the newest state asked for
    this.queue = [];         // small pictures, after the open stage
    this.busy = null;
    this.onChange = () => {};
    this.samples = {};
  }

  /** Starts the painter: in a worker, or on the page if that can't run. */
  async start(url) {
    const abs = new URL(url, location.href).href;
    try {
      const w = new Worker(new URL('./ground-worker.js', import.meta.url), { type: 'module' });
      await new Promise((ok, no) => {
        const slow = setTimeout(() => no(new Error('no answer')), 12000);
        w.onmessage = e => { clearTimeout(slow); e.data.ready ? ok() : no(new Error(e.data.failed)); };
        w.onerror = e => { clearTimeout(slow); no(new Error(e.message || 'worker')); };
        w.postMessage({ url: abs });
      });
      this.run = job => new Promise((ok, no) => {
        w.onmessage = e => (e.data.failed ? no(new Error(e.data.failed)) : ok(e.data));
        w.postMessage(job);
      });
    } catch {
      const paint = await loadPainter(abs);
      this.run = async job => paint(job);
    }
    this.next();
  }

  job(stage, kinds) {
    return { theme: THEMES.indexOf(stage.theme), id: stageId(stage), wells: stage.wells.map(w => w && w.map(Math.round)), terrain: stage.terrain.join(''), woods: woodsGrid(stage, kinds) };
  }

  /** Asks for the open stage's ground; only the newest ask counts. */
  paint(stage, kinds) {
    const job = this.job(stage, kinds), key = JSON.stringify({ ...job, woods: job.woods.join('') });
    if (key === this.wantKey) return;
    this.wantKey = key; this.want = job; this.next();
  }

  /** A painted canvas for a small picture. */
  once(stage, kinds) { return new Promise(done => { this.queue.push({ job: this.job(stage, kinds), done }); this.next(); }); }

  async next() {
    if (this.busy || !this.run) return;
    const main = this.want, item = main ? null : this.queue.shift();
    if (!main && !item) return;
    this.want = null; this.busy = true;
    try {
      const out = await this.run(main || item.job), c = main ? this.canvas : canvasOf(out.w, out.h);
      if (c.width !== out.w) { c.width = out.w; c.height = out.h; }
      c.getContext('2d').putImageData(new ImageData(out.px, out.w, out.h), 0, 0);
      if (main) { this.shown = main; this.onChange(); } else item.done(c);
    } catch (e) { console.error(e); item?.done(null); }
    this.busy = false; this.next();
  }

  /** The ground as it is now, with cells not painted yet in a flat colour. */
  draw(g, stage) {
    const same = this.shown && this.shown.theme === THEMES.indexOf(stage.theme), was = same ? this.shown.terrain : null;
    if (same) g.drawImage(this.canvas, 0, 0, VIEW_W, VIEW_H);
    const flat = FLAT[stage.theme];
    g.globalAlpha = same ? .82 : 1;
    for (let y = 0; y < GH; y++) for (let x = 0; x < GW; x++) {
      const l = stage.terrain[idx(x, y)];
      if (was && was[idx(x, y)] === l) continue;
      g.fillStyle = flat[l]; g.fillRect(x * CELL, y * CELL, CELL + .3, CELL + .3);
    }
    g.globalAlpha = 1;
  }

  /** A square of each kind of ground, for the brush buttons. */
  async swatch(canvas, theme, letter) {
    const g = canvas.getContext('2d'), n = LETTERS.indexOf(letter);
    g.fillStyle = FLAT[theme][letter]; g.fillRect(0, 0, canvas.width, canvas.height);
    this.samples[theme] ||= this.once(sampleStage(theme), {});
    const pic = await this.samples[theme];
    if (!pic) return;
    const k = pic.width / VIEW_W, [cx, cy] = [n % 4 * 12 + 7, (n >> 2) * 18 + 9], s = letter === 'b' ? 52 : 60;
    g.drawImage(pic, (cx * CELL - s / 2) * k, (cy * CELL - s / 2) * k, s * k, s * k, 0, 0, canvas.width, canvas.height);
  }
}

/** One patch of each letter on a map, in the order of LETTERS. */
function sampleStage(theme) {
  const s = emptyStage(theme);
  [...LETTERS].forEach((l, n) => {
    const cx = n % 4 * 12 + 7, cy = (n >> 2) * 18 + 9, r = l === 'b' || l === 'f' ? 2 : 4;
    for (let y = cy - 5; y < cy + 5; y++) for (let x = cx - 5; x < cx + 5; x++) {
      const dx = Math.abs(x + .5 - cx), dy = Math.abs(y + .5 - cy);
      if ((l === 'b' || l === 'f') && dx < 4) s.terrain[idx(x, y)] = 'w';
      if (dx < (l === 'b' || l === 'f' ? 4 : r) && dy < r) s.terrain[idx(x, y)] = l;
    }
  });
  return s;
}
