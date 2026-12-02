# spend_spike.py - catch LLMjacking from your AI bill (date,key,usd CSV)
import csv, sys
from collections import defaultdict
from statistics import median
daily = defaultdict(dict)                   # key -> {date: usd}
for row in csv.DictReader(open(sys.argv[1])):
    d = daily[row["key"]]
    d[row["date"]] = d.get(row["date"], 0) + float(row["usd"])
for key, days in daily.items():
    dates = sorted(days)
    if len(dates) < 8:
        continue                            # need a week of history
    base = median(days[d] for d in dates[-8:-1])
    today = days[dates[-1]]
    if today > max(3 * base, 20):           # 3x normal and over $20
        print(f"[!] {key}: ${today:.2f} on {dates[-1]} vs ${base:.2f}")
