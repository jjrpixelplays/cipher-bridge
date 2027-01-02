"""Checks an ISO 20022 pain.001 payment file before it goes to the bank.

usage: python3 check.py payment.xml        (needs: pip install lxml)
"""
import hashlib
import json
import sys
from collections import namedtuple
from decimal import Decimal

from lxml import etree

Payment = namedtuple("Payment", "name iban amount")


def checksum_ok(iban):
    """IBAN checksum (mod 97). It catches typing mistakes, not thieves."""
    digits = "".join(str(int(c, 36)) for c in iban[4:] + iban[:4])
    return bool(iban) and int(digits) % 97 == 1


raw = open(sys.argv[1], "rb").read()
# Safe reader: never open other files because a payment file asks for it
doc = etree.fromstring(raw, etree.XMLParser(resolve_entities=False, no_network=True))
if doc.getroottree().docinfo.doctype:
    sys.exit("STOP: a payment file never needs a DOCTYPE")

schema = etree.XMLSchema(file="pain.001.001.09.xsd")
total = Decimal(doc.findtext(".//{*}GrpHdr/{*}CtrlSum") or -1)
pays = [Payment(p.findtext("{*}Cdtr/{*}Nm"),
                p.findtext("{*}CdtrAcct/{*}Id/{*}IBAN") or "",
                Decimal(p.findtext("{*}Amt/{*}InstdAmt") or 0))
        for p in doc.iter("{*}CdtTrfTxInf")]

# Keep this file outside the finance system: if an attacker can edit it, it proves nothing
approved = json.load(open("approved.json"))
known = approved["payees"]
fingerprint = hashlib.sha256(raw).hexdigest()

checks = {
    # The standard can answer these
    "1 Format": schema.validate(doc),
    "2 Account number": all(checksum_ok(p.iban) for p in pays),
    "3 Total": total == sum(p.amount for p in pays),
    # Only you can answer these
    "4 Known account": all(known.get(p.name) == p.iban for p in pays),
    "5 Approved file": approved["sha256"] == fingerprint,
}
for name, ok in checks.items():
    print(f"{name:18}{'PASS' if ok else 'STOP'}")
sys.exit(0 if all(checks.values()) else 1)
