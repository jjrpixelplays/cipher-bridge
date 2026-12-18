"""Generate a fake access log for benchmarking (seeded, repeatable).

Usage: python3 gen_log.py 1000000 > access.log      (Linux, macOS)
       py gen_log.py 1000000 access.log              (Windows: pass a path)
"""
import random
import sys

N = int(sys.argv[1]) if len(sys.argv) > 1 else 1_000_000
rng = random.Random(42)
normal = ["/", "/index.html", "/about", "/api/items?page=2", "/static/app.js",
          "/blog/rust-lab", "/login", "/static/style.css"]
attacks = ["/static/..%2F..%2Fetc/passwd", "/.env", "/.git/config",
           "/item?id=1%27%20OR%201=1", "/wp-config.php.bak",
           "/search?q=1+UNION+SELECT+password"]
ips = [f"198.51.100.{i}" for i in range(1, 200)]
bad_ips = ["203.0.113.66", "203.0.113.77", "192.0.2.13"]
if len(sys.argv) > 2:
    # Writing to a file avoids PowerShell's '>' re-encoding the output
    out = open(sys.argv[2], "w", encoding="utf-8", newline="\n")
else:
    out = sys.stdout
for i in range(N):
    if rng.random() < 0.02:
        ip, path = rng.choice(bad_ips), rng.choice(attacks)
        status = rng.choice([404, 403, 500])
    else:
        ip, path = rng.choice(ips), rng.choice(normal)
        status = rng.choice([200, 200, 200, 304, 404, 502])
    if i % 50_000 == 0:
        out.write("garbage line without a request\n")
        continue
    out.write(f'{ip} - - [14/Dec/2026:10:{i // 60 % 60:02d}:{i % 60:02d} '
              f'+0000] "GET {path} HTTP/1.1" {status} {rng.randint(100, 9000)}'
              f' "-" "Mozilla/5.0"\n')
if out is not sys.stdout:
    out.close()
