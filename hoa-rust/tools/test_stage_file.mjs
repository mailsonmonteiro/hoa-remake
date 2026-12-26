// Checks window.hoaPlayStage (web/index.html) against a built game, without a
// browser: node tools/test_stage_file.mjs <heroes_of_arcana.wasm>
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const mod = await WebAssembly.compile(fs.readFileSync(process.argv[2]));
const env = {};
for (const i of WebAssembly.Module.imports(mod)) (env[i.module] ??= {})[i.name] = () => 0;
const { exports } = await WebAssembly.instantiate(mod, env);

// The page's own function, cut out of its script.
const page = fs.readFileSync(path.join(root, 'web/index.html'), 'utf8');
const src = page.slice(page.indexOf('const waiting = [];'), page.indexOf('// Load the game ourselves'));
const window = {};
new Function('window', 'wasm_exports', 'wasm_memory', src)(window, exports, exports.memory);

let bad = 0;
const check = (what, got, want) => {
  const ok = want instanceof RegExp ? want.test(got) : got === want;
  if (!ok) bad++;
  console.log(ok ? 'ok  ' : 'FAIL', what, ok ? '' : JSON.stringify(got));
};
const dir = path.join(root, 'assets/stages');
for (const f of fs.readdirSync(dir).filter(f => f.endsWith('.json') && f !== 'kinds.json')) {
  check(f, window.hoaPlayStage(fs.readFileSync(path.join(dir, f), 'utf8')), '');
}
check('not JSON', window.hoaPlayStage('hello'), /^Not valid JSON/);
check('empty text', window.hoaPlayStage(''), /^Not valid JSON/);
check('no wells', window.hoaPlayStage('{"format":1,"theme":"slime","wells":[]}'), /3 wells/);
process.exit(bad ? 1 : 0);
