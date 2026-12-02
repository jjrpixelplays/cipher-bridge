# probe_watch.py - flag machine-speed probing in web access logs
import re, sys
from collections import defaultdict
from datetime import datetime
LINE = re.compile(r'(\S+) \S+ \S+ \[([^\]]+)\] "\S+ (\S+)[^"]*" (\d{3})')
hits = defaultdict(list)                 # ip -> [(time, path, status)]
for line in open(sys.argv[1]):           # nginx/apache "combined" format
    if m := LINE.match(line):
        t = datetime.strptime(m[2].split()[0], "%d/%b/%Y:%H:%M:%S")
        hits[m[1]].append((t, m[3], int(m[4])))
for ip, reqs in hits.items():
    span = (reqs[-1][0] - reqs[0][0]).total_seconds()
    n, secs = len(reqs), max(span, 1)
    paths = len({p for _, p, _ in reqs})
    errors = sum(s >= 400 for _, _, s in reqs)
    if n / secs > 5 and paths > 50 and errors > 0.6 * n:
        print(f"{ip}: {n} reqs/{secs:.0f}s {paths} paths {errors} errors")
