# LLMjacking: How Stolen AI Keys Become Admin Access

> AI gateways under attack: the LiteLLM CVE-2026-40217 escape, how keys get stolen, and how to defend

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** AI & Machine Learning  
**Status note:** Status as of 21 November 2026. Based on the Cloud Security Alliance research note, GitHub advisory and Google Threat Intelligence reporting.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`litellm_audit.py`](./litellm_audit.py) | Check Your LiteLLM Gateway | run from outside the admin network |
| [`spend_spike.py`](./spend_spike.py) | Catch LLMjacking From Your Spend | daily spend export (date, key, usd) |

## What each file does

### `litellm_audit.py` – Check Your LiteLLM Gateway

- **Version check:** Below 1.83.14, or 1.107.0
- **Endpoint blocked?:** Should be 403 or 404 here
- **Run from outside:** Where users and apps sit

Run / use: `python3 litellm_audit.py`

### `spend_spike.py` – Catch LLMjacking From Your Spend

- **Baseline:** Median of the last seven days
- **Alert:** Today over 3x normal and $20
- **Per key:** Know exactly which key to revoke

Run / use: `python3 spend_spike.py`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on the Cloud Security Alliance research note (20 Nov 2026), the LiteLLM GitHub advisory, X41 D-Sec, Obsidian Security and Google Threat Intelligence reporting.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
