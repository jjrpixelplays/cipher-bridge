# P-256 Under Pressure: Get Your TLS Ready for March 2027

> What Chrome's P-256 deadline really covers, what the AI cryptography news does and doesn't mean, and tested tools to check and fix your certificates

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking  
**Status note:** Status as of 7 December 2026. Based on the Chrome Security Team's announcement (3 Dec) as reported by Hardware Busters, AI Weekly and others, and the OpenAI/Anthropic joint statement (5 Dec). The affected algorithm in the AI findings has not been named. chain_check.py and pem_audit.py were tested against local TLS servers and bundles; the Certbot and nginx steps weren't run here.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`chain_check.py`](./chain_check.py) | Check Your Sites' Full Chains | tested on local TLS servers |
| [`pem_audit.py`](./pem_audit.py) | Find P-256 CAs Hiding in Bundles | tested on sample bundles |
| [`certbot_p384.sh`](./certbot_p384.sh) | Move Let's Encrypt to a P-384 Key | not run here; try on staging |
| [`nginx_pq.conf`](./nginx_pq.conf) | Turn On Hybrid Post-Quantum TLS | needs OpenSSL 3.5+; not run here |

## What each file does

### `chain_check.py` – Check Your Sites' Full Chains

- **Reads the full chain:** Not just the leaf
- **Flags P-256 CA keys:** Leaf P-256 still OK
- **Tested:** Bad, good and RSA chains

Run / use: `python3 chain_check.py example.com shop.example.com:8443   (Python 3.13+, pip install cryptography)`

### `pem_audit.py` – Find P-256 CAs Hiding in Bundles

- **Scans folders:** .pem, .crt, .cer
- **Pinned certificates:** Apps, firmware, containers
- **Tested:** Found the pinned bundle

Run / use: `python3 pem_audit.py /etc/ssl ./my-app ./firmware`

### `certbot_p384.sh` – Move Let's Encrypt to a P-384 Key

- **See current keys:** certbot certificates
- **Reissue on P-384:** --elliptic-curve secp384r1
- **Make it the default:** cli.ini

Run / use: `run each step by hand on staging first`

### `nginx_pq.conf` – Turn On Hybrid Post-Quantum TLS

- **X25519MLKEM768:** Classic + post-quantum
- **Fallbacks kept:** Old clients still work
- **Verify in Chrome:** DevTools Security tab

Run / use: `merge into your nginx server block (nginx on OpenSSL 3.5+)`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on the Chrome Security Team's announcement (3 Dec 2026) as reported by Hardware Busters, AI Weekly and others, the OpenAI/Anthropic joint statement (5 Dec 2026), and BleepingComputer and TechCrunch coverage.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
