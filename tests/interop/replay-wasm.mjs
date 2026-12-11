import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import assert from "node:assert/strict";
import {dispatch} from "../../bindings/dispatch.mjs";
const require=createRequire(import.meta.url);
const mod=require(resolve(process.argv[2]));
const cases=JSON.parse(readFileSync(process.argv[3]));
const out=[];
for(const {request,effects} of cases){
  const op=new mod.Operation(JSON.stringify(request));
  const steps=[JSON.parse(op.current())];
  try {
    for(const [i,fx] of effects.entries()){
      const reply=fx.error ? {status:"error",code:fx.error} : {status:"ok",value:fx.value};
      steps.push(JSON.parse(op.resume(JSON.stringify({id:i+1,...reply}))));
    }
  }finally{op.free()}
  let i=0;
  const ports=Object.fromEntries(["identity","clock","objects","records","mail"].map(port=>[port,async(method,args)=>{
    const fx=effects[i++]; assert.equal(fx.port,port); assert.equal(fx.method,method);
    if(fx.error)throw Object.assign(new Error(),{code:fx.error});return fx.value;
  }]));
  assert.deepEqual(await dispatch(mod,request,ports),steps.at(-1)); assert.equal(i,effects.length);
  out.push(steps);
}
console.log(JSON.stringify(out));
