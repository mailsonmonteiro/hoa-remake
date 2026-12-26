// Calls the game's own ground painter (painter/, built to wasm).
const HEAD = 78, CELLS = 2000;

export async function loadPainter(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url}: ${r.status}`);
  const mod = await WebAssembly.compile(await r.arrayBuffer());
  // The graphics calls it was built with are never made, so empty ones do.
  const env = {};
  for (const i of WebAssembly.Module.imports(mod)) (env[i.module] ??= {})[i.name] = () => 0;
  const wasm = (await WebAssembly.instantiate(mod, env)).exports;

  /** job: theme 0 to 2, id, wells, terrain as 2000 letters, woods as 2000 flags. */
  return job => {
    const at = wasm.input(), mem = new Uint8Array(wasm.memory.buffer, at, HEAD + CELLS * 2), view = new DataView(wasm.memory.buffer, at);
    const text = new TextEncoder(), id = text.encode(job.id).slice(0, 64);
    mem[0] = job.theme; mem[13] = id.length; mem.set(id, 14);
    for (let i = 0; i < 3; i++) for (let k = 0; k < 2; k++) view.setInt16(1 + i * 4 + k * 2, job.wells[i] ? job.wells[i][k] : -999, true);
    mem.set(text.encode(job.terrain), HEAD); mem.set(job.woods, HEAD + CELLS);
    const p = wasm.paint(), w = wasm.width(), h = wasm.height();
    return { w, h, px: new Uint8ClampedArray(wasm.memory.buffer, p, w * h * 4).slice() };
  };
}
