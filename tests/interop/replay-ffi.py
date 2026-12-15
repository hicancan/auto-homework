"""Use generated UniFFI bindings (and an actual shared library), not a Rust mock."""
import json
import sys
from collect_kit_bindings import Operation

out = []
for case in json.load(open(sys.argv[1], encoding="utf-8")):
    op = Operation(json.dumps(case["request"]))
    steps = [json.loads(op.current())]
    for i, fx in enumerate(case["effects"], 1):
        reply = {"status": "error", "code": fx["error"]} if "error" in fx else {"status":"ok", "value":fx["value"]}
        steps.append(json.loads(op.resume(json.dumps(dict(reply, id=i)))))
    out.append(steps)
print(json.dumps(out, ensure_ascii=False))
