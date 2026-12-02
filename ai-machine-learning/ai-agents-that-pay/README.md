# AI Agents That Pay: How Tokenised Payments Work

> And where they break: prompt injection, fake shops, runaway agents and unsettled disputes

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** AI & Machine Learning  
**Status note:** Status as of 16 November 2026. General information, not legal or financial advice. Features and rules are changing quickly.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`spend_guard.py`](./spend_guard.py) | A Spending-Policy Guard for Your Agent | runs before any payment request |

## What each file does

### `spend_guard.py` – A Spending-Policy Guard for Your Agent

- **Merchant allowlist:** Unknown shop: deny
- **Limits:** Per order and per day
- **Escalate:** Over a limit: a human decides

Run / use: `python3 spend_guard.py`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on OpenAI's announcement and reporting by TechTimes, iClarified and others (13–16 Nov 2026), plus Mastercard, Visa, Stripe and Coinbase documentation.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
