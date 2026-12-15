using System.Text.Json.Nodes;
using uniffi.collect_kit_bindings;

// Replay the very same JSON and inspect the full result using verify.py.
// This goes through the generated C# bindings and a real native library.
var traces = new JsonArray();
foreach (var c in JsonNode.Parse(File.ReadAllText(args[0]))!.AsArray()) {
    using var op = new Operation(c!["request"]!.ToJsonString());
    var steps = new JsonArray(JsonNode.Parse(op.Current()));
    var i = 0;
    foreach (var fx in c["effects"]!.AsArray()) {
        var reply = new JsonObject { ["id"] = ++i };
        if (fx!.AsObject().ContainsKey("error")) {
            reply["status"] = "error";
            reply["code"] = fx["error"]!.DeepClone();
        } else {
            reply["status"] = "ok";
            reply["value"] = fx["value"]?.DeepClone();
        }
        steps.Add(JsonNode.Parse(op.Resume(reply.ToJsonString())));
    }
    traces.Add(steps);
}
File.WriteAllText(args[1], traces.ToJsonString());
