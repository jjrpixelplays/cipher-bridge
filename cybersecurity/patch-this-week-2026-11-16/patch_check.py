# patch_check.py - flag hosts below this week's fixed versions
import csv, sys

FIXED = {                                   # minimum safe versions
    "chrome": "157.0.8103.50",
    "postgresql": {"18": "18.7", "17": "17.12", "16": "16.16",
                   "15": "15.20", "14": "14.25"},
    "unrealircd": "6.2.7.1",
}
def ver(v): return tuple(int(x) for x in v.split("."))

for row in csv.DictReader(open(sys.argv[1])):   # host,product,version
    want = FIXED.get(row["product"].lower())
    if isinstance(want, dict):                   # pick the major branch
        want = want.get(row["version"].split(".")[0])
    if want and ver(row["version"]) < ver(want):
        print(f"PATCH {row['host']}: {row['product']} {row['version']}")
