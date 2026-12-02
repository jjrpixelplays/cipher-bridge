# scrub.py - redact secrets before a prompt leaves your network
import re, sys
PATTERNS = {  # extend with your own token formats
    "aws_key":  r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
    "github":   r"\bgh[pousr]_[A-Za-z0-9]{36,}\b",
    "api_key":  r"\bsk-[A-Za-z0-9_-]{20,}\b",
    "jwt":      r"\beyJ[\w-]+\.[\w-]+\.[\w-]+",
    "pem":      r"-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]+?-----END"
                r" [A-Z ]*PRIVATE KEY-----",
    "password": r"(?i)\b(?:password|passwd|secret|token)\s*[:=]\s*\S+",
}
def scrub(text):
    hits = {}
    for name, rx in PATTERNS.items():
        text, n = re.subn(rx, f"[REDACTED:{name}]", text)
        if n: hits[name] = n
    return text, hits
if __name__ == "__main__":
    clean, hits = scrub(sys.stdin.read()); print(clean); print(hits)
