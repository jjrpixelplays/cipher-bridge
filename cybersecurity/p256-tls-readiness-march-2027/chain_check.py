# chain_check.py - will these sites break in Chrome on 15 March 2027?
import socket, ssl, sys
from cryptography import x509
from cryptography.hazmat.primitives.asymmetric import ec, rsa
def key(c):                        # "secp256r1", "secp384r1", "RSA-2048"
    k = c.public_key()
    if isinstance(k, ec.EllipticCurvePublicKey): return k.curve.name
    return f"RSA-{k.key_size}" if isinstance(k, rsa.RSAPublicKey) else "?"
ctx = ssl._create_unverified_context()     # we only inspect the chain
for target in sys.argv[1:]:                 # host or host:port
    host, _, port = target.partition(":")
    with socket.create_connection((host, int(port or 443)), 10) as s, \
            ctx.wrap_socket(s, server_hostname=host) as t:
        chain = [x509.load_der_x509_certificate(d)
                 for d in t.get_unverified_chain()]     # Python 3.13+
    bad = any(key(c) == "secp256r1" for c in chain[1:])  # CA keys only
    print("BREAKS" if bad else "OK    ", target, "leaf=" + key(chain[0]),
          "CAs=" + ",".join(key(c) for c in chain[1:]),
          "| root (not sent):", chain[-1].issuer.rfc4514_string())
