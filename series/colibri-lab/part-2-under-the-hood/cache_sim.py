# cache_sim.py - why RAM and SSD speed decide COLIBRI's tokens/sec
import random, sys
from collections import OrderedDict as LRU
LAYERS, EXPERTS, TOP_K, MB = 76, 256, 8, 19     # GLM-5.2-like shape
ram_gb, disk_gbs = float(sys.argv[1]), float(sys.argv[2])
slots = int(max(ram_gb - 12, 0) * 1024 / MB)   # ~12 GB dense + OS
w = [1 / (i + 1) ** 0.9 for i in range(EXPERTS)]   # some experts hot
cache, hits, total = LRU(), 0, 0
for tok in range(400):
    for layer in range(LAYERS):
        for e in set(random.choices(range(EXPERTS), w, k=TOP_K)):
            key = (layer, e); total += tok >= 100  # skip warm-up
            if key in cache:
                hits += tok >= 100; cache.move_to_end(key); continue
            cache[key] = 1
            if len(cache) > slots: cache.popitem(last=False)  # LRU
hit = hits / total
io = (1 - hit) * LAYERS * TOP_K * MB / 1024 / disk_gbs     # s/token
print(f"hit {hit:.0%} | disk {io:.2f} s/token | ~{1/(io+0.5):.2f} tok/s")
