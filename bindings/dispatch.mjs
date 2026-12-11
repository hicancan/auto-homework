// jsModule: initialized wasm-bindgen module (--target web or nodejs).
// ports: trusted host implementation; do not expose to arbitrary callers.
export async function dispatch(jsModule, request, ports) {
  const operation = new jsModule.Operation(JSON.stringify(request));
  try {
    let result = JSON.parse(operation.current());
    while (result.status === "effect") {
      const {id, port, method, args} = result.effect;
      let reply;
      try {
        const value = await ports[port](method, args);
        reply = {id, status:"ok", value};
      } catch (err) {
        const code = ["NOT_FOUND","FORBIDDEN","CONFLICT","UNAVAILABLE"].includes(err?.code)
          ? err.code : "UNAVAILABLE";
        reply = {id, status:"error", code};
      }
      result = JSON.parse(operation.resume(JSON.stringify(reply)));
    }
    return result;
  } finally {
    operation.free();
  }
}
