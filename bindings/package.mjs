// Embed the compiled bytes so the same ES module runs in Node and in a
// browser with no WASM URL, network request or filesystem capability.
import { execFileSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';

const run = (program, ...args) => execFileSync(program, args, { stdio: 'inherit' });
const target = 'wasm32-unknown-unknown';
const out = 'target/package';
mkdirSync(out, {recursive: true});
cpSync('bindings/web', out, {recursive: true});
copyFileSync('LICENSE', out + '/LICENSE');
copyFileSync('bindings/dispatch.mjs', out + '/dispatch.mjs');

for (const name of ['rules', 'machine']) {
  const options = name === 'rules' ? ['--no-default-features'] : [];
  run('cargo', 'build', '--locked', '--release', '--target', target, '-p', 'collect-kit-bindings', ...options);
  run('wasm-bindgen', '--target', 'web', '--omit-default-module-path', '--out-dir', 'target/web',
    '--out-name', name, 'target/' + target + '/release/collect_kit_bindings.wasm');
  const source = 'target/web/' + name;
  run('wasm-opt', '-Oz', '--strip-debug', source + '_bg.wasm', '-o', source + '.wasm');
  const bytes = readFileSync(source + '.wasm').toString('base64');
  const glue = readFileSync(source + '.js', 'utf8');
  writeFileSync(out + '/' + name + '.js', glue + `
let loaded = false;
export function ready() {
  if (loaded) return;
  const data = atob('${bytes}');
  const module = new Uint8Array(data.length);
  for (let i = 0; i < data.length; i++) module[i] = data.charCodeAt(i);
  initSync({module});
  loaded = true;
}
`);
}
