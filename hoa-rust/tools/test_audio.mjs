// Checks web/hoa_audio.js without a browser: node tools/test_audio.mjs
// A stand-in for Web Audio with a clock moved by hand.
import fs from 'node:fs';
import vm from 'node:vm';
import assert from 'node:assert/strict';

let clock = 0, timers = [], nodes = [], store = {}, listeners = {}, plugin;
const param = v => ({ value: v, log: [],
  cancelScheduledValues() {}, setValueAtTime(v, t) { this.log.push(['set', v, t]); this.value = v; },
  linearRampToValueAtTime(v, t) { this.log.push(['ramp', v, t]); this.value = v; },
  setValueCurveAtTime(c, t, d) {
    for (const [k, , t0, d0] of this.log) if (k === 'curve') assert(t >= t0 + d0 || t + d <= t0, 'curves overlap');
    this.log.push(['curve', [...c], t, d]);
  } });
class Ctx {
  constructor() { this.state = 'suspended'; this.destination = {}; Ctx.last = this; }
  get currentTime() { return clock; }
  node(o) { nodes.push(o); return Object.assign(o, { out: [], connect(n) { this.out.push(n); }, disconnect() { this.gone = true; } }); }
  createGain() { return this.node({ gain: param(1) }); }
  createStereoPanner() { return this.node({ pan: param(0) }); }
  createDynamicsCompressor() { return this.node({ threshold: param(0), knee: param(0), ratio: param(0), attack: param(0), release: param(0) }); }
  createBufferSource() {
    return this.node({ playbackRate: param(1), start(t = clock) { this.at = t; }, stop(t = clock) { this.end = t; } });
  }
  decodeAudioData(b, ok) { ok({ duration: b.byteLength > 1000 ? 84 : 0.5 }); }
  async resume() { this.state = 'running'; }
  async suspend() { this.state = 'suspended'; }
}
const on = (e, f) => (listeners[e] ??= []).push(f);
const doc = { hidden: false, addEventListener: on };
const sandbox = { window: { AudioContext: Ctx, addEventListener: on }, document: doc, console, Float32Array, Uint8Array, Promise, Math, Object, JSON,
  localStorage: { getItem: k => store[k] ?? null, setItem(k, v) { store[k] = v; } },
  setInterval: f => (timers.push(f), f), clearInterval: f => { timers = timers.filter(x => x !== f); }, setTimeout() {},
  wasm_memory: { buffer: new ArrayBuffer(4000) }, miniquad_add_plugin: p => { plugin = p; } };
vm.runInNewContext(fs.readFileSync(new URL('../web/hoa_audio.js', import.meta.url), 'utf8'), sandbox);
const imp = { env: {} };
plugin.register_plugin(imp);
const g = imp.env, tick = () => new Promise(r => setImmediate(r));
const fire = e => listeners[e].forEach(f => f());
const sources = () => nodes.filter(n => n.playbackRate);

assert.equal(g.hoa_audio_get(0), -1, 'nothing remembered yet');
g.hoa_audio_add(0, 0, 100); g.hoa_audio_add(1, 100, 2000); g.hoa_audio_add(2, 2100, 1500);
g.hoa_audio_set(0.5, 1, 0);
await tick();
g.hoa_audio_sfx(0, 1, 1, 0, 3);
assert.equal(sources().length, 0, 'silent before the first click');
g.hoa_audio_music(1); await tick();
fire('pointerdown'); await tick();
assert.equal(Ctx.last.state, 'running', 'the first click wakes it');

// At most 3 of one sound: the oldest is cut.
for (let i = 0; i < 5; i++) g.hoa_audio_sfx(0, 1, 1.1, 0.2, 3);
const shots = sources().filter(s => s.buffer.duration < 1);
assert.equal(shots.length, 5);
assert.equal(shots.filter(s => s.end !== undefined).length, 2);

// Music goes round and round, overlapping, for ten minutes.
for (; clock < 600; clock += 0.5) timers.forEach(f => f());
const rounds = sources().filter(s => s.buffer.duration > 1).sort((a, b) => a.at - b.at);
assert(rounds.length >= 7);
for (let i = 1; i < rounds.length; i++) {
  const over = rounds[i - 1].at + 84 - rounds[i].at;
  assert(Math.abs(over - 2.5) < 1e-6, `overlap ${over}`);
  const down = rounds[i - 1].out[0].gain.log.findLast(l => l[0] === 'curve'), up = rounds[i].out[0].gain.log.find(l => l[0] === 'curve');
  assert(Math.abs(down[2] - up[2]) < 1e-6);
  down[1].forEach((v, k) => assert(Math.abs(v * v + up[1][k] ** 2 - 1) < 1e-4, 'the seam keeps its loudness'));
}

// Another track: the first one fades and stops for good.
g.hoa_audio_music(2); await tick();
assert.equal(timers.length, 1);
assert(rounds.slice(-1)[0].end <= clock + 1.5);
g.hoa_audio_music(-1); await tick();
assert.equal(timers.length, 0, 'silence means nothing keeps running');

// A hidden tab is silent, and comes back.
doc.hidden = true; fire('visibilitychange'); await tick();
assert.equal(Ctx.last.state, 'suspended');
doc.hidden = false; fire('visibilitychange'); await tick();
assert.equal(Ctx.last.state, 'running');

// Mute stops new sounds, and the settings are remembered.
const n = sources().length;
g.hoa_audio_set(0.25, 0.75, 1);
g.hoa_audio_sfx(0, 1, 1, 0, 3);
assert.equal(sources().length, n);
assert.deepEqual([0, 1, 2].map(g.hoa_audio_get), [0.25, 0.75, 1]);
store['hoa-sound'] = '{broken';
assert.equal(g.hoa_audio_get(1), -1);
console.log('hoa_audio.js: all good');
