# Patch This Week: Chrome, Outlook and Firewall Zero-Days

> Five actively exploited bugs, a record Patch Tuesday and 52 PostgreSQL fixes: what to patch first

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking  
**Status note:** Status as of 16 November 2026. This story is moving: check vendor advisories and the CISA KEV catalogue before recording.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`patch_check.py`](./patch_check.py) | Find Machines Below the Fixed Version | reads your inventory CSV |
| [`ntlm.ps1`](./ntlm.ps1) | Shrink the Outlook Attack Surface | pilot first, then Group Policy |

## What each file does

### `patch_check.py` – Find Machines Below the Fixed Version

- **Inventory first:** host, product, version
- **Branch aware:** PostgreSQL per major version
- **Run it weekly:** Update the FIXED table each week

Run / use: `python3 patch_check.py`

### `ntlm.ps1` – Shrink the Outlook Attack Surface

- **Block SMB out:** No port 445 to the internet
- **Audit NTLM:** Find what still depends on it
- **Then deny:** In stages, with exceptions

Run / use: `pwsh -File ntlm.ps1   (PowerShell)`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Google, Microsoft, Check Point and PostgreSQL advisories and reporting by The Hacker News, BleepingComputer, Rescana and Corgea, 9–16 November 2026.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
