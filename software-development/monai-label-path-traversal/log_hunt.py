# log_hunt.py - traversal attempts against MONAI Label's datastore API
import re, sys
from collections import Counter
from urllib.parse import unquote
API = re.compile(r'"(?:PUT|POST) (/datastore/(?:image|label)\S*)')
BAD = re.compile(r"\.\.[/\\]|[?&=][/\\]|sitecustomize|\.pth\b|\.py\b"
                 r"|\.ssh|authorized_keys|cron", re.I)
hits = Counter()
for path in sys.argv[1:]:                     # access logs to scan
    for line in open(path, errors="replace"):
        m = API.search(line)
        url = unquote(unquote(m.group(1))) if m else ""   # double-decode
        if url and BAD.search(url):
            ip = line.split()[0]
            hits[ip] += 1
            print(f"[!] {ip:<15} {url[:80]}")
for ip, n in hits.most_common():
    print(f"{ip:<15} {n} suspicious datastore requests -> block, review")
