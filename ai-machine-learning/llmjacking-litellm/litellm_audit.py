# litellm_audit.py - CVE-2026-40217 check for a LiteLLM proxy you run
import os, re, requests
BASE = os.environ["LITELLM_URL"]        # the URL users and apps reach
FIXED = (1, 83, 14)                     # first complete fix set
info = requests.get(f"{BASE}/health/readiness", timeout=10).json()
ver = str(info.get("litellm_version", "0"))
nums = tuple(int(x) for x in re.findall(r"\d+", ver)[:3])
if ver.startswith("1.107.0"):
    print("[!] 1.107.0 is the compromised build: rebuild, rotate keys")
elif nums < FIXED:
    print(f"[!] {ver} is vulnerable: upgrade to 1.83.14-stable or later")
# From OUTSIDE the admin network, guardrail endpoints should be blocked
r = requests.post(f"{BASE}/guardrails/test_custom_code", json={},
                  timeout=10)
if r.status_code not in (403, 404):
    print(f"[!] guardrail test endpoint answered {r.status_code}")
