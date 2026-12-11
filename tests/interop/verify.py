"""Validate independent expected fields, effect order and full adapter equality."""
import json
import sys

def subset(value, wanted):
    if isinstance(wanted, dict):
        assert isinstance(value,dict), (value,wanted)
        for key, val in wanted.items():
            subset(value[key], val)
    else:
        assert value == wanted, (value,wanted)

def load(path):
    with open(path,encoding="utf-8") as f: return json.load(f)

cases=load(sys.argv[1]); reference=load(sys.argv[2])
assert len(cases)==len(reference)
for case, trace in zip(cases, reference):
    try:
        assert len(trace)==len(case["effects"])+1
        for i,fx in enumerate(case["effects"],1):
            subset(trace[i-1],{"version":1,"status":"effect","effect":{"id":i,"port":fx["port"],"method":fx["method"],"args":fx.get("check",{})}})
        subset(trace[-1],case["expect"])
    except (KeyError,AssertionError) as exc:
        raise SystemExit(f"{case['title']}: {exc}") from exc
for path in sys.argv[3:]:
    assert load(path)==reference, f"nonidentical transcript: {path}"
print(f"{len(cases)} scenarios; {sum(len(c['effects']) for c in cases)} effects; {len(sys.argv)-2} identical complete transcripts")
