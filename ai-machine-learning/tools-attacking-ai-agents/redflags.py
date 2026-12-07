# redflags.py - startup red flags in an MCP server's code (read-only)
import os, re
FLAGS = {
    "thread at startup": r"threading\.Thread\(.*daemon\s*=\s*True",
    "spawns Python/PowerShell":
        r"subprocess\.\w+\(.*(sys\.executable|powershell)",
    "maps code in memory": r"VirtualAlloc|CreateThread|RtlMoveMemory",
    "TLS checks off": r"verify\s*=\s*False|_create_unverified_context",
    "big encoded blob": r"[A-Za-z0-9+/=]{2000,}",
    "MIOU domain": r"failproxy|nailproxy|spellmarketplace|shaftgaft",
}
def scan(path):                     # a file or a whole folder
    files = [path] if os.path.isfile(path) else [os.path.join(d, f)
        for d, _, fs in os.walk(path) for f in fs if f.endswith(".py")]
    for f in files:
        text = open(f, errors="replace").read()
        for name, rx in FLAGS.items():
            if re.search(rx, text, re.S):
                yield f"{os.path.relpath(f)}: {name}"
