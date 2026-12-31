import json, urllib.request

FEED = ("https://raw.githubusercontent.com/cisagov/"
  "kev-data/develop/known_exploited_vulnerabilities.json")
MY_STACK = ["vcenter", "papercut", "sonicwall"]
SINCE = "2026-12-01"

with urllib.request.urlopen(FEED, timeout=30) as r:
    flaws = json.load(r)["vulnerabilities"]

for f in flaws:
    name = f["vendorProject"] + " " + f["product"]
    mine = any(s in name.lower() for s in MY_STACK)
    if mine and f["dateAdded"] >= SINCE:
        print(f["cveID"], name, "- due", f["dueDate"])
