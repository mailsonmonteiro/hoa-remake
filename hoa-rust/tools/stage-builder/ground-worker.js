// Paints away from the page, so the brush stays quick.
import { loadPainter } from './painter.js';
let painter;
onmessage = async e => {
  if (e.data.url) { painter = loadPainter(e.data.url); painter.then(() => postMessage({ ready: true }), err => postMessage({ failed: String(err) })); return; }
  try { const out = (await painter)(e.data); postMessage(out, [out.px.buffer]); } catch (err) { postMessage({ failed: String(err) }); }
};
