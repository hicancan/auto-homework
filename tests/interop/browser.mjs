// Served from the checkout root over a loopback HTTP server, not file://.
import init, * as wasm from "../../target/interop/web/collect_kit_bindings.js";
import {dispatch} from "../../bindings/dispatch.mjs";
export async function run(){
  await init();
  const cases=await (await fetch(new URL("./lifecycle.json",import.meta.url))).json();
  const transcripts=[];
  for(const {title,request,effects} of cases){
    const op=new wasm.Operation(JSON.stringify(request));
    let steps=[JSON.parse(op.current())];
    try{
      for(const [i,fx] of effects.entries()){
        const reply=fx.error ? {status:"error",code:fx.error}:{status:"ok",value:fx.value};
        steps.push(JSON.parse(op.resume(JSON.stringify({id:i+1,...reply}))));
      }
    }finally{op.free()}
    let i=0;const ports=Object.fromEntries(["identity","clock","records","objects","mail"].map(port=>[port,async method=>{
      const fx=effects[i++]; if(fx.port!==port||fx.method!==method) throw Error("wrong effect: "+title);
      if(fx.error) throw Object.assign(new Error(),{code:fx.error}); return fx.value;
    }]));
    const actual=await dispatch(wasm,request,ports);
    if(JSON.stringify(actual)!==JSON.stringify(steps.at(-1))||i!==effects.length)throw Error(title);
    transcripts.push(steps);
  }return transcripts;
}
