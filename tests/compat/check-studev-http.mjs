// Local, deterministic reference/candidate transport; never calls a running server.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
const goldenUrl = new URL('studev-http.json',import.meta.url);
const rev = 'abaf5bdc8858a3688b43b29d856641f3c6d18f5e';
const clock = Date.parse('2026-12-11T08:00:00Z'), origin = 'https://studev.test';
const specs = [
  ['catalog','GET','/collections'], ['organizations','GET','/organizations'],
  ['empty-roster','GET','/public/roster'],['invalid-academic-year','GET','/public/roster?year=broken'],
  ['requires-login','GET','/collections/mine'], ['directory-requires-login','GET','/collections/people'],
  ['missing-item','GET','/collections/items/does-not-exist'], ['unavailable-route','GET','/collections/unknown'],
  ['requires-login-to-create','POST','/collections/items'],['method-not-allowed','PUT','/collections'],
];
const headers = ['cache-control','content-security-policy','content-type','referrer-policy','x-content-type-options'];
const [source, mode] = process.argv.slice(2);
if (!source) throw Error('Pass the pinned local StuDev checkout or an ES module with createParityHandler({now,origin}).');
let dispatch;
if (source.endsWith('.mjs')) {
  if(mode === '--capture') throw Error('Only a verified reference can produce a golden.');
  const {createParityHandler} = await import(pathToFileURL(resolve(source)));
  dispatch = await createParityHandler({now:()=>clock,origin}); // empty store; receives Request, returns Response
} else {
  assert.equal(execFileSync('git',['-C',source,'rev-parse','HEAD'],{encoding:'utf8'}).trim(),rev);
  execFileSync('git',['-C',source,'diff','--quiet','HEAD','--','src/platform','src/campus/world','product.json']);
  const load = rel => import(pathToFileURL(resolve(source,rel)));
  const {createPlatformHandler} = await load('src/platform/server/app.mjs');
  const {testEnvironment,memoryBlob,memoryGateway} = await load('src/platform/tests/fixtures.mjs');
  const store = memoryBlob(), {env} = await testEnvironment();
  const handler = createPlatformHandler({getStore:()=>store,getGateway:()=>memoryGateway(),now:()=>clock});
  dispatch = request => handler({request,env,eo:{clientIp:'fixture'}});
}
const out=[];
for(const [name,method,path] of specs){
  const request = new Request(origin+'/api/platform'+path,{method,headers:{Origin:origin, 'Content-Type':'application/json'},...(['POST','PUT'].includes(method)?{body:'{}'}:{})});
  const res=await dispatch(request);
  out.push({name,method,path,status:res.status,headers:Object.fromEntries(headers.map(h=>[h,res.headers.get(h)])),body:await res.json()});
}
if(mode==='--capture') console.log(JSON.stringify({sourceCommit:rev,cases:out},null,2));
else {
  const {cases,sourceCommit}=JSON.parse(await readFile(goldenUrl));
  assert.equal(sourceCommit,rev); assert.equal(out.length,cases.length);
  for(const [i,actual] of out.entries()){assert.deepEqual(actual,cases[i],actual.name); console.log('ok  '+actual.status+' '+actual.method+' '+actual.path)}
  console.log(out.length+' / '+out.length+' HTTP responses matched the pinned reference snapshot (JSON, array order, status, selected headers).');
}
