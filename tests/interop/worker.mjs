import {run} from "./browser.mjs";
run().then(traces=>self.postMessage({traces})).catch(e=>self.postMessage({error:e.message}));
