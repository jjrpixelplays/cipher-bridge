# honeypaths.py - decoy URLs that no real user should ever request
import logging
from flask import Flask, abort, request

app = Flask(__name__)
alerts = logging.getLogger("security")
DECOYS = ["/.env", "/backup.zip", "/admin-old/", "/api/v1/debug/config"]

def tripwire():
    alerts.warning("HONEYPATH %s from %s UA=%r", request.path,
                   request.remote_addr, request.user_agent.string)
    # Production: also push the IP to your WAF or rate limiter blocklist
    abort(404)                       # look boring: never reveal the trap

for i, path in enumerate(DECOYS):
    app.add_url_rule(path, f"decoy_{i}", tripwire)
# Behind a proxy? Use werkzeug's ProxyFix so remote_addr is the real IP.
