# spend_guard.py - check policy BEFORE an agent requests a payment token
from dataclasses import dataclass
from decimal import Decimal
@dataclass
class Purchase:
    merchant: str
    amount: Decimal
    currency: str
    reason: str                 # stated purpose, kept for the audit log
ALLOWED = {"bookshop.example", "groceries.example"}
PER_ORDER, DAILY = Decimal("2000"), Decimal("5000")      # in rupees
def decide(p: Purchase, spent_today: Decimal) -> str:
    if p.merchant not in ALLOWED or p.currency != "INR":
        return "DENY"                       # unknown shop or currency
    if p.amount > PER_ORDER or spent_today + p.amount > DAILY:
        return "ASK_HUMAN"                  # over a limit: person decides
    return "ALLOW"                          # still logged and reversible
