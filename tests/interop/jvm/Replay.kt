import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import uniffi.collect_kit_bindings.Operation

// Desktop JVM executes the same generated UniFFI Kotlin used by Android.
// This is not an Android emulator or an application installation.
fun main(args: Array<String>) {
    val cases = JSONArray(File(args[0]).readText())
    val traces = JSONArray()
    for (n in 0 until cases.length()) {
        val c = cases.getJSONObject(n)
        val steps = JSONArray()
        Operation(c.getJSONObject("request").toString()).use { operation ->
            steps.put(JSONObject(operation.current()))
            val effects = c.getJSONArray("effects")
            for (i in 0 until effects.length()) {
                val effect = effects.getJSONObject(i)
                val reply = JSONObject().put("id", i+1)
                if (effect.has("error")) {
                    reply.put("status", "error").put("code", effect.get("error"))
                } else {
                    reply.put("status", "ok").put("value", effect.get("value"))
                }
                steps.put(JSONObject(operation.resume(reply.toString())))
            }
        }
        traces.put(steps)
    }
    File(args[1]).writeText(traces.toString())
}
