# Build With COLIBRI: An Offline AI Worker

> Turn a slow, smart local model into useful tools: an overnight code-review queue, reliable JSON extraction, and connected agents

▶️ **Watch the video:** [YouTube](https://youtu.be/M306Vlc5GAE) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)  
🟢 **New to COLIBRI? Start here:** [COLIBRI Explained: Run a 744B AI Model on a 25 GB Laptop](https://www.youtube.com/watch?v=eLDW-PyDklQ)

**Pillar:** COLIBRI Lab series  
**Status note:** Based on COLIBRI v2.2.0's README and API docs (checked 29 Nov 2026). worker.py and extract.py were tested against a mock of the documented API; COLIBRI itself, cron, MCP and Jev integration weren't run here.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`worker.py`](./worker.py) | The Overnight Worker in Python | tested on a mock API |
| [`extract.py`](./extract.py) | Get Valid JSON From a Local Model | tested on a mock API |

## What each file does

### `worker.py` – The Overnight Worker in Python

- **SQLite queue:** review NULL = to do
- **add main..feature:** Captures the diff
- **run:** Reviews everything pending

Run / use: `python3 worker.py add main..feature   then   python3 worker.py run`

### `extract.py` – Get Valid JSON From a Local Model

- **Keep the {...}:** Ignore chatty text
- **Validate:** jsonschema
- **Feed back the error:** Up to 3 tries

Run / use: `COLI_API_KEY=... python3 extract.py < invoice.txt`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on COLIBRI's v2.2.0 README and API documentation (checked 29 Nov 2026), and the jsonschema and SQLite documentation.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
