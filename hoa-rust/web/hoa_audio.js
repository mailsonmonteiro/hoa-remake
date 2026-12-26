// Sound for Heroes of Arcana (change 21). The game (src/audio.rs) says what
// to play; this plays it with Web Audio. Load it after mq_js_bundle.js and
// before the game starts. The sounds themselves come inside the .wasm.
"use strict";
(function () {
  const KEY = 'hoa-sound';
  const FADE = 1.2;   // seconds to change from one track to the next
  const SEAM = 2.5;   // seconds a track overlaps itself where it loops
  const MAX_SOUNDS = 24;
  const MASTER = 1.8;  // both sliders at the top

  let ctx = null, sfxBus, musicBus, quietBus, unlocked = false;
  const files = [];           // id -> {bytes, buffer, wait}
  const live = [];            // sounds playing now: {id, src, gain}
  let volume = { music: 0.5, effects: 0.8, muted: false };
  let track = -1, player = null;

  function start() {
    if (ctx) return ctx;
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return null;
    try { ctx = new AC({ latencyHint: 'interactive' }); } catch (e) { return null; }
    // Everything goes through a gentle limiter, so a big fight never crackles.
    const limit = ctx.createDynamicsCompressor();
    limit.threshold.value = -10; limit.knee.value = 8; limit.ratio.value = 8;
    limit.attack.value = 0.003; limit.release.value = 0.2;
    limit.connect(ctx.destination);
    sfxBus = ctx.createGain(); sfxBus.connect(limit);
    musicBus = ctx.createGain(); quietBus = ctx.createGain();
    musicBus.connect(quietBus); quietBus.connect(limit);
    levels(0);
    return ctx;
  }

  function slide(param, to, secs) {
    const t = ctx.currentTime;
    param.cancelScheduledValues(t);
    param.setValueAtTime(param.value, t);
    param.linearRampToValueAtTime(to, t + Math.max(secs, 0.01));
  }

  // Sliders feel even when the loudness goes with the square of them.
  function levels(secs) {
    if (!ctx) return;
    const on = volume.muted ? 0 : MASTER;
    slide(sfxBus.gain, on * volume.effects ** 2, secs);
    slide(musicBus.gain, on * volume.music ** 2, secs);
  }

  function decode(id) {
    const f = files[id];
    if (!f || !start()) return Promise.reject(new Error('no sound'));
    if (f.buffer) return Promise.resolve(f.buffer);
    if (!f.wait) {
      f.wait = new Promise((ok, no) => {
        // Decoding empties the array it is given, so it gets a copy.
        ctx.decodeAudioData(f.bytes.slice().buffer, ok, no);
      }).then(b => { f.buffer = b; f.wait = null; return b; },
              e => { f.wait = null; console.warn('Sound ' + id + ' could not be read', e); throw e; });
    }
    return f.wait;
  }

  // ---------------------------------------------------------------- music

  // One track, playing round and round. Each round starts while the last one
  // is still fading out, so a file that doesn't loop by itself still does.
  function loop(id, buffer) {
    const out = ctx.createGain();
    out.connect(musicBus);
    out.gain.value = 0;
    const seam = Math.min(SEAM, buffer.duration / 4);
    const rounds = [];
    let next = ctx.currentTime + 0.05, first = true;
    function round() {
      const src = ctx.createBufferSource(), g = ctx.createGain();
      src.buffer = buffer;
      src.connect(g); g.connect(out);
      const end = next + buffer.duration;
      if (first) g.gain.setValueAtTime(1, next);
      else curve(g.gain, next, seam, true);
      curve(g.gain, end - seam, seam, false);
      src.start(next);
      src.onended = () => { g.disconnect(); rounds.splice(rounds.indexOf(src), 1); };
      rounds.push(src);
      next = end - seam;
      first = false;
    }
    round();
    // A stopped context stops its clock, so this waits by itself.
    const timer = setInterval(() => { if (ctx.currentTime > next - 3) round(); }, 500);
    slide(out.gain, 1, FADE);
    return {
      id,
      stop() {
        slide(out.gain, 0, FADE);
        clearInterval(timer);
        rounds.forEach(s => { try { s.stop(ctx.currentTime + FADE + 0.1); } catch (e) {} });
        setTimeout(() => out.disconnect(), 15000);
      },
    };
  }

  // Equal power: the sum stays as loud all through the seam.
  function curve(param, at, secs, up) {
    const v = new Float32Array(33);
    for (let i = 0; i < 33; i++) v[i] = (up ? Math.sin : Math.cos)(i / 32 * Math.PI / 2);
    param.setValueCurveAtTime(v, at, secs);
  }

  function music(id) {
    track = id;
    if (player && player.id !== id) { player.stop(); player = null; }
    // A decoded track takes about 30 MB, so only the one in use is kept.
    files.forEach((f, i) => { if (i !== id && f.buffer && f.buffer.duration > 20) f.buffer = null; });
    if (id < 0 || player) return;
    decode(id).then(b => { if (track === id && !player) player = loop(id, b); }, () => {});
  }

  // --------------------------------------------------------------- sounds

  function sfx(id, vol, rate, pan, voices) {
    if (!ctx || ctx.state !== 'running' || volume.muted) return;
    const f = files[id];
    if (!f) return;
    // Not decoded yet: skip it rather than play it late.
    if (!f.buffer) { decode(id).catch(() => {}); return; }
    const same = live.filter(l => l.id === id);
    if (same.length >= voices) drop(same[0]);
    if (live.length >= MAX_SOUNDS) drop(live[0]);
    const src = ctx.createBufferSource(), gain = ctx.createGain();
    src.buffer = f.buffer;
    src.playbackRate.value = rate;
    gain.gain.value = vol;
    src.connect(gain);
    let last = gain;
    if (ctx.createStereoPanner) {
      last = ctx.createStereoPanner();
      last.pan.value = pan;
      gain.connect(last);
    }
    last.connect(sfxBus);
    const l = { id, src, gain };
    live.push(l);
    src.onended = () => { forget(l); last.disconnect(); };
    src.start();
  }

  function forget(l) {
    const i = live.indexOf(l);
    if (i >= 0) live.splice(i, 1);
  }

  // Cut the oldest off in 30 ms, which doesn't click.
  function drop(l) {
    forget(l);
    slide(l.gain.gain, 0, 0.03);
    try { l.src.stop(ctx.currentTime + 0.04); } catch (e) {}
  }

  // --------------------------------------------------- the page around it

  // Browsers keep a page silent until the first click, tap or key.
  function wake() {
    if (!start()) return;
    unlocked = true;
    if (!document.hidden && ctx.state !== 'running') ctx.resume().catch(() => {});
  }
  for (const e of ['pointerdown', 'pointerup', 'touchend', 'mousedown', 'keydown']) {
    window.addEventListener(e, wake, { capture: true, passive: true });
  }
  document.addEventListener('visibilitychange', () => {
    if (!ctx) return;
    if (document.hidden) ctx.suspend().catch(() => {});
    else if (unlocked) ctx.resume().catch(() => {});
  });

  function remember() {
    try { localStorage.setItem(KEY, JSON.stringify(volume)); } catch (e) {}
  }
  function recall() {
    try {
      const v = JSON.parse(localStorage.getItem(KEY));
      if (v && typeof v === 'object') return v;
    } catch (e) {}
    return {};
  }

  miniquad_add_plugin({
    name: 'hoa_audio',
    version: 1,
    register_plugin(importObject) {
      Object.assign(importObject.env, {
        hoa_audio_add(id, ptr, len) {
          files[id] = { bytes: new Uint8Array(wasm_memory.buffer, ptr, len).slice(), buffer: null, wait: null };
          // Short sounds are made ready now, music when it's wanted.
          if (len < 200000) decode(id).catch(() => {});
        },
        hoa_audio_sfx: sfx,
        hoa_audio_music: music,
        hoa_audio_quiet(on) { if (start()) slide(quietBus.gain, on ? 0 : 1, on ? 0.25 : 0.5); },
        hoa_audio_set(m, e, muted) {
          volume = { music: m, effects: e, muted: !!muted };
          if (start()) levels(0.05);
          remember();
        },
        hoa_audio_get(which) {
          const v = recall();
          const x = [v.music, v.effects, v.muted === undefined ? undefined : +v.muted][which];
          return typeof x === 'number' && isFinite(x) ? x : -1;
        },
      });
    },
  });
})();
