# csp.py - strict, nonce-based CSP for a Flask app
import secrets
from flask import Flask, g
app = Flask(__name__)
POLICY = ("script-src 'self' 'nonce-{n}' https://cdn.vendor.example; "
          "connect-src 'self' https://api.example.com; "   # the exit door
          "img-src 'self' data:; form-action 'self'; "
          "object-src 'none'; base-uri 'none'; report-uri /csp-report")
@app.before_request
def make_nonce():
    g.nonce = secrets.token_urlsafe(16)        # fresh for every response
@app.after_request
def add_csp(resp):
    # Step 1: Report-Only. Switch the header name to enforce when clean.
    resp.headers["Content-Security-Policy-Report-Only"] = POLICY.format(
        n=g.nonce)
    return resp
