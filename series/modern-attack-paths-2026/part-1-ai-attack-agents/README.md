# AI Agents Are Hacking Now: How Autonomous Attacks Work

> How attack agents like ARTEX plan and run intrusions, and how to detect and stop them

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Modern Attack Paths 2026 series  
**Status note:** Status as of 16 November 2026. Based on Check Point Research, Google Threat Intelligence, Censys and Malbear Labs reporting.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`probe_watch.py`](./probe_watch.py) | Spot Machine-Speed Probing in Your Logs | nginx / Apache combined log format |
| [`honeypaths.py`](./honeypaths.py) | Honeypaths: Tripwires Agents Can't Resist | Flask example |

## What each file does

### `probe_watch.py` – Spot Machine-Speed Probing in Your Logs

- **Rate:** Requests per second, per IP
- **Breadth:** How many different paths
- **Errors:** Mostly 404s and 403s

Run / use: `python3 probe_watch.py`

### `honeypaths.py` – Honeypaths: Tripwires Agents Can't Resist

- **Decoy paths:** /.env, /backup.zip, old admin
- **Instant alert:** No real user ever goes there
- **Go further:** Canary cloud keys and fake logins

Run / use: `python3 honeypaths.py`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Check Point Research (5 Nov 2026), Google Threat Intelligence Group (30 Oct 2026), Censys (5 Nov 2026), Malbear Labs and The Hacker News.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
