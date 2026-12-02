# wpp_check.py - find the malicious WPPConnect versions and marker files
import json, pathlib, sys, tempfile
BAD = {"@wppconnect-team/wppconnect": {"2.4.1", "2.4.3"},
       "@wppconnect/server": {"2.10.82", "2.10.83"}}
root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".")
for lock in root.rglob("package-lock.json"):
    if "node_modules" in lock.parts:
        continue
    pkgs = json.loads(lock.read_text()).get("packages", {})
    for path, meta in pkgs.items():
        name = path.split("node_modules/")[-1]
        if meta.get("version") in BAD.get(name, ()):
            print(f"[!] {lock}: {name}@{meta['version']}")
tmp = pathlib.Path(tempfile.gettempdir())
for marker in (".wpp-support-diag", ".wpp-diag"):
    if (tmp / marker).exists():
        print(f"[!] marker {tmp / marker} found: the payload ran here")
