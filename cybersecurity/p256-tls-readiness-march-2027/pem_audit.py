# pem_audit.py - find P-256 CA certs in bundles on disk (pins, firmware)
import os, sys
from cryptography import x509
from cryptography.hazmat.primitives.asymmetric import ec
def is_p256_ca(c):
    try: bc = c.extensions.get_extension_for_class(x509.BasicConstraints)
    except x509.ExtensionNotFound: return False
    ca, k = bc.value.ca, c.public_key()
    return ca and isinstance(k, ec.EllipticCurvePublicKey) \
        and k.curve.name == "secp256r1"
for root in sys.argv[1:]:                     # folders to scan
    for d, _, files in os.walk(root):
        for f in files:
            if not f.lower().endswith((".pem", ".crt", ".cer")): continue
            p = os.path.join(d, f); data = open(p, "rb").read()
            try: certs = x509.load_pem_x509_certificates(data)
            except ValueError: continue          # not a PEM certificate
            for c in filter(is_p256_ca, certs):
                print(f"[!] {p}: P-256 CA", c.subject.rfc4514_string())
