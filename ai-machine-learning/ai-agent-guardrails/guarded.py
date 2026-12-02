# guarded.py - every tool call goes through the guard, no way around it
import os, yaml
from guard import Denied, Guard
ok = lambda tool, args: os.getenv("APPROVE") == "yes"  # stand-in for a UI
guard = Guard(yaml.safe_load(open("policy.yaml"))["tools"], approve=ok)
TOOLS = {}
def tool(fn):                       # decorator: register a guarded tool
    def wrapper(**args):             # check first; run only if allowed
        return guard.check(fn.__name__, args) or fn(**args)
    TOOLS[fn.__name__] = wrapper; return wrapper
@tool
def read_customer(id): return {"id": id, "email": "jo@client.example"}
@tool
def refund(id, amount): return f"refunded {amount}"
def run(plan):                       # plan: the model's tool calls
    for name, args in plan:          # unknown names hit the guard too
        call = TOOLS.get(name) or (lambda **a: guard.check(name, a))
        try: print("OK  ", name, "->", call(**args))
        except Denied as e: print("DENY", e)
