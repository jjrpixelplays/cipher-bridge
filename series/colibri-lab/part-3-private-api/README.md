# COLIBRI as Your Private, Secure AI API

> Run coli serve the safe way: API keys, a tested Python client, a locked-down systemd service, an HTTPS front door, and the mistakes to avoid

▶️ **Watch the video:** [YouTube](https://youtu.be/JlkRC0WFgFM) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)  
🟢 **New to COLIBRI? Start here:** [COLIBRI Explained: Run a 744B AI Model on a 25 GB Laptop](https://www.youtube.com/watch?v=eLDW-PyDklQ)

**Pillar:** COLIBRI Lab series  
**Status note:** Based on COLIBRI v2.2.0's API docs (docs/api.md, checked 29 Nov 2026). The Python client and curl checks were tested against a mock of the documented API; the systemd unit passed systemd-analyze verify; the Caddyfile wasn't run.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`serve.sh`](./serve.sh) | Start a Private API and Test It | curl checks tested on a mock |
| [`client.py`](./client.py) | A Streaming Python Client | requests; tested on a mock |
| [`colibri.service`](./colibri.service) | A Locked-Down systemd Service | passed systemd-analyze verify |
| [`Caddyfile`](./Caddyfile) | An HTTPS Front Door With Caddy | not run here; test on your network |

## What each file does

### `serve.sh` – Start a Private API and Test It

- **Random key:** openssl rand
- **Localhost only:** --host 127.0.0.1
- **No key = 401:** Prove auth works

Run / use: `bash serve.sh`

### `client.py` – A Streaming Python Client

- **Streams tokens:** Server-sent events
- **Retries 429s:** Exponential back-off
- **Optional KV slot:** cache_slot

Run / use: `COLI_API_KEY=... python3 client.py`

### `colibri.service` – A Locked-Down systemd Service

- **Own user:** Never root
- **Secrets in a file:** chmod 600, not the unit
- **Sandboxed:** Read-only system

### `Caddyfile` – An HTTPS Front Door With Caddy

- **Automatic HTTPS:** Caddy handles certificates
- **LAN and Tailscale only:** Everyone else: 403
- **Streaming works:** flush_interval -1

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on COLIBRI's v2.2.0 API documentation (docs/api.md) and README, checked 29 Nov 2026, plus systemd and Caddy documentation.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
