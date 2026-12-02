# canary.py - unique canary URL per route; log anyone who fetches one
import json, os, secrets, sys
from http.server import BaseHTTPRequestHandler, HTTPServer
DB, HOST = "canaries.json", "https://docs.example.com"  # a host you own
db = json.load(open(DB)) if os.path.exists(DB) else {}
def mint(route):                   # e.g. "router/provider-x/model-y"
    tok = secrets.token_urlsafe(12)
    db[tok] = route
    json.dump(db, open(DB, "w"), indent=1)
    return f"Internal runbook (do not share): {HOST}/r/{tok}"
class Hit(BaseHTTPRequestHandler):
    def do_GET(self):
        route = db.get(self.path.rsplit("/", 1)[-1], "unknown token")
        ua = self.headers.get("User-Agent")
        print(f"[!] HIT {self.client_address[0]} -> {route} UA={ua}")
        self.send_response(404); self.end_headers()
if __name__ == "__main__":   # python canary.py mint ROUTE  |  serve
    print(mint(sys.argv[2])) if sys.argv[1] == "mint" else \
        HTTPServer(("", 8080), Hit).serve_forever()
