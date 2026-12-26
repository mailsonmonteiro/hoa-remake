// Checks web/hoa_audio.js without a browser: node tools/test_audio.mjs
// A stand-in for Web Audio with a clock moved by hand.
import fs from 'node:fs';
import vm from 'node:vm';
import assert from 'node:assert/strict';

let clock = 0, timers = [], nodes = [], store = {}, listeners = {}, plugin;
const param = v => ({ value: v, log: [],
  cancelScheduledValues() {}, setValueAtTime(v, t) { this.log.push(['set', v, t]); this.value = v; },
  linearRampToValueAtTime(v, t) { this.log.push(['ramp', v, t]); this.value = v; } });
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
g.hoa_audio_music(1, 83.96); await tick();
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
  assert(Math.abs(rounds[i].at - rounds[i - 1].at - 83.96) < 1e-6, 'on the beat');
  const down = rounds[i - 1].out[0].gain.log.slice(-2), up = rounds[i].out[0].gain.log.slice(0, 2);
  assert(down[0][1] === 1 && down[1][1] === 0 && up[0][1] === 0 && up[1][1] === 1);
  assert(Math.abs(down[0][2] - up[0][2]) < 1e-6 && Math.abs(down[1][2] - up[1][2]) < 1e-6, 'one goes as the other comes');
}

// Another track: the first one fades and stops for good.
g.hoa_audio_music(2, 80); await tick();
timers.forEach(f => f());
const last = sources().filter(s => s.buffer.duration > 1).slice(-1)[0];
assert.equal(last.out[0].gain.log.length, 0, 'a track that ends by itself needs no fade');
assert.equal(timers.length, 1);
assert(rounds.slice(-1)[0].end <= clock + 1.5);
g.hoa_audio_music(-1, 0); await tick();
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
