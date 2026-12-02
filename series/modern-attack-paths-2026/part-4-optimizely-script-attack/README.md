# One Script, 178 Websites: The Optimizely Attack

> How a trusted vendor script turned malicious, and the CSP and monitoring that limit the damage

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Modern Attack Paths 2026 series  
**Status note:** Status as of 20 November 2026. Optimizely's investigation with Mandiant is ongoing; figures may change.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`csp.py`](./csp.py) | A Nonce-Based CSP That Limits Damage | Flask example |
| [`script_watch.py`](./script_watch.py) | Alert When a Vendor Script Changes | run on a schedule |

## What each file does

### `csp.py` – A Nonce-Based CSP That Limits Damage

- **Nonces:** Only your tagged scripts run
- **Tight exits:** connect-src, img-src, form-action
- **No unsafe-eval:** Not in the policy at all

Run / use: `python3 csp.py`

### `script_watch.py` – Alert When a Vendor Script Changes

- **Hash each script:** SHA-256 of the exact bytes served
- **Alert on change:** Old and new hash side by side
- **Then review:** Legit update, or something else?

Run / use: `python3 script_watch.py`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Report URI research and reporting by Help Net Security, Newsweek, Hackaday and Shattered, 16–20 November 2026.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
