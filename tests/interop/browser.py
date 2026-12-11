"""Exercise generated --target web glue in Chromium's page and Worker.

Run from the repository root after generating target/interop/web. Screenshot
is an actual completed harness page, not a simulated app / native mobile UI.
"""
import functools
import http.server
import json
import os
from pathlib import Path
import shutil
import threading
from playwright.sync_api import sync_playwright

class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *a):
        pass

root = Path.cwd()
dest = root / "target/interop"
reference=json.loads((dest/"native.json").read_text())
handler=functools.partial(Handler,directory=root)
with http.server.ThreadingHTTPServer(("127.0.0.1",0),handler) as server, sync_playwright() as pw:
    threading.Thread(target=server.serve_forever,daemon=True).start()
    browser=pw.chromium.launch(executable_path=os.getenv("CHROMIUM") or shutil.which("chromium"))
    page=browser.new_page(viewport={"width":1120,"height":760})
    page.goto(f"http://127.0.0.1:{server.server_port}/tests/interop/harness.html")
    page.wait_for_function("typeof window.runInterop === 'function'")
    for name in ("page","worker"):
        actual=page.evaluate("kind => window.runInterop(kind)",name)
        assert actual==reference,name+" transcript differs from native"
        (dest/(name+".json")).write_text(json.dumps(actual))
    page.evaluate("document.body.dataset.verified='true'")
    page.screenshot(path=str(dest/"lifecycle.png"),full_page=True)
    browser.close();server.shutdown()
print("Chromium page + dedicated Worker: match native; target/interop/lifecycle.png")
