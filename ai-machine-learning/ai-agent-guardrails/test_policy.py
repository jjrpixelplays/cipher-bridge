# test_policy.py - policy is code, so it gets tests (run: pytest -q)
import pytest, yaml
from guard import Denied, Guard
RULES = yaml.safe_load(open("policy.yaml"))["tools"]
g = pytest.fixture(lambda: Guard(RULES))       # approve: always no
def test_unknown_tool_denied(g): pytest.raises(Denied, g.check, "x", {})
def test_big_refund_needs_human(g):
    with pytest.raises(Denied): g.check("refund", {"amount": "250"})
def test_cap_is_exact(g):          # a float would round this to 500.0
    with pytest.raises(Denied): g.check("refund", {"amount": "500" +
                                        ".00000000000001"})
def test_no_email_after_pii(g):
    g.check("send_email", {"to": "a@example.com"})     # fine before
    g.check("read_customer", {"id": "C1"})
    with pytest.raises(Denied, match="tainted"):
        g.check("send_email", {"to": "a@example.com"})
def test_foreign_domain_denied(g):
    with pytest.raises(Denied, match="domain"):
        g.check("send_email", {"to": "x@evil.test"})
