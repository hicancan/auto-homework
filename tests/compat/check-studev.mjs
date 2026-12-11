// Run: node tests/compat/check-studev.mjs /path/to/studev
// Only reads the pinned checkout. JSON fixture expectations are independent of that checkout.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { execFileSync } from 'node:child_process';
const source = process.argv[2];
if (!source) throw Error('Pass a StuDev checkout path.');
const { sourceCommit, vectors } = JSON.parse(await readFile(new URL('studev-vectors.json',import.meta.url)));
assert.equal(execFileSync('git', ['-C', source, 'rev-parse','HEAD'],{encoding:'utf8'}).trim(),sourceCommit, 'upstream changed; review instead of refreshing expectations');
const modules = ['collections','organizations'];
const api = {};
for(const mod of modules){
  const relative = 'src/platform/' + mod + '.mjs';
  const file = resolve(source,relative);
  assert.deepEqual(await readFile(file),execFileSync('git',['-C',source,'show',sourceCommit+':'+relative]), 'modified upstream source');
  Object.assign(api,await import(pathToFileURL(file)));
}
console.log('StuDev reference '+sourceCommit);
for(const {case:name,operation,args,expected} of vectors){
  assert.deepEqual(api[operation](...args),expected,name);
  console.log('ok  '+name);
}
console.log(vectors.length+' / '+vectors.length+' independent reference vectors passed.');
