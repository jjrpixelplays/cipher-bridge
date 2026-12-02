# script_watch.py - alert when a third-party script's content changes
import hashlib, json, pathlib, urllib.request

SCRIPTS = ["https://cdn.vendor.example/js/12345.js",
           "https://widgets.example.com/chat/v2/loader.js"]
STATE = pathlib.Path("script_hashes.json")
seen = json.loads(STATE.read_text()) if STATE.exists() else {}

for url in SCRIPTS:
    body = urllib.request.urlopen(url, timeout=10).read()
    digest = hashlib.sha256(body).hexdigest()
    if url in seen and seen[url] != digest:
        print(f"[CHANGED] {url}  {seen[url][:12]} -> {digest[:12]}")
    seen[url] = digest
STATE.write_text(json.dumps(seen, indent=2))
# Run every few minutes; review each change before you trust it again.
