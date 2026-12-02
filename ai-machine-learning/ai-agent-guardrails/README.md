# Guardrails for AI Agents: Rules Your Agent Can't Break

> Why prompts aren't guardrails, how AWS Greenlight enforces rules outside the agent, and a tested open-source policy guard in Python

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** AI & Machine Learning  
**Status note:** Status as of 2 December 2026. Greenlight details come from AWS's launch coverage (The Register, GeekWire, Fortune, 1 Dec) and a DEV Community analysis of the preview docs; Greenlight is in preview and wasn't used here. The Python guard and its tests were run here.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`policy.yaml`](./policy.yaml) | The Policy File: Deny by Default | tested with the guard |
| [`guard.py`](./guard.py) | The Guard: Deterministic Checks | tested |
| [`guarded.py`](./guarded.py) | Wrap Every Tool: No Way Around It | tested |
| [`test_policy.py`](./test_policy.py) | Policy Is Code, So Test It | pytest, 5 passed |
| [`demo.py`](./demo.py) | (not on a slide) the demo run in the video | tested |

## What each file does

### `policy.yaml` – The Policy File: Deny by Default

- **Allowlist:** Unlisted tools never run
- **Taints:** Reading PII marks the session
- **Caps and approvals:** Exact decimal limits

Run / use: `read by guard.py`

### `guard.py` – The Guard: Deterministic Checks

- **Not listed? Denied:** Before anything else
- **Decimal, not float:** Exact cap checks
- **Session memory:** Taints carry forward

Run / use: `imported by guarded.py (not run directly)`

### `guarded.py` – Wrap Every Tool: No Way Around It

- **A decorator:** @tool registers and guards
- **Works with any agent:** Plug in your framework
- **Approval hook:** Swap in Slack or a UI

Run / use: `imported by demo.py`

### `test_policy.py` – Policy Is Code, So Test It

- **One test per rule:** Run on every change
- **Edge cases:** The float trap
- **In CI:** Block bad policy merges

Run / use: `pytest -q`

### `demo.py` – (not on a slide) the demo run in the video



Run / use: `python3 demo.py   (APPROVE=yes python3 demo.py to approve)`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on AWS Greenlight launch coverage (The Register, GeekWire, Fortune, The Neuron, 1 Dec 2026), the AWS Greenlight product page, and a DEV Community analysis of the preview documentation.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
