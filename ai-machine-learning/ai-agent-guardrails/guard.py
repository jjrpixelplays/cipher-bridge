# guard.py - deterministic policy check at the tool-call boundary
from decimal import Decimal
class Denied(Exception): pass
class Guard:
    def __init__(self, rules, approve=lambda tool, args: False):
        self.rules, self.approve, self.taints = rules, approve, set()
    def check(self, tool, args):
        r = self.rules.get(tool)
        if r is None: raise Denied(f"{tool}: not on the allowlist")
        amt = Decimal(str(args.get("amount", "0")))     # exact, not float
        dom = args.get("to", "@").rsplit("@", 1)[-1]
        for bad, why in [
            (self.taints & set(r.get("forbid_after", [])), "tainted"),
            ("to_domains" in r and dom not in r["to_domains"], "domain"),
            (amt > Decimal(r.get("max_amount", "inf")), "over the cap")]:
            if bad: raise Denied(f"{tool}: blocked ({why})")
        if amt > Decimal(r.get("approval_over", "inf")) and not \
               self.approve(tool, args): raise Denied(f"{tool}: no human")
        self.taints |= set(r.get("taints", []))  # remember what it read
