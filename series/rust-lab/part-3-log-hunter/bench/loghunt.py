"""Python version of loghunt, same rules and output, for comparison.

Usage: python3 loghunt.py access.log
"""
import sys
from collections import Counter

RULES = [
    ("path-traversal", ("../", "..%2f", "%2e%2e")),
    ("secret-files", ("/.env", "/.git/", "wp-config", "id_rsa")),
    ("sql-injection", ("'%20or", "%27%20or", "union%20select", "union+select")),
]


def parse(line):
    ip = line.split(" ", 1)[0]
    try:
        _, rest = line.split('"', 1)
        req, rest = rest.split('"', 1)
        path = req.split(" ")[1]
        status = int(rest.split()[0])
    except (ValueError, IndexError):
        return None
    return ip, path, status


hits, by_ip, total, bad = Counter(), Counter(), 0, 0
with open(sys.argv[1], encoding="utf-8") as f:
    for line in f:
        total += 1
        e = parse(line.rstrip("\n"))
        if e is None:
            bad += 1
            continue
        ip, path, status = e
        p, flagged = path.lower(), False
        for name, markers in RULES:
            if any(m in p for m in markers):
                hits[name] += 1
                flagged = True
        if 500 <= status < 600:
            hits["server-error"] += 1
            flagged = True
        if flagged:
            by_ip[ip] += 1

print(f"lines: {total}  unparsed: {bad}")
for name in sorted(hits):
    print(f"{name:>15}: {hits[name]}")
print("top suspicious IPs:")
for ip, n in sorted(by_ip.items(), key=lambda kv: (-kv[1], kv[0]))[:5]:
    print(f"  {ip:<15} {n}")
