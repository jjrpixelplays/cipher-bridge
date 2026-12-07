# When Your Tools Attack Your AI Agent

> A cloud CLI that prompted agents, MCP servers that run malware before any approval, and a sandbox that leaked keys: what happened and how to defend

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** AI & Machine Learning  
**Status note:** Status as of 7 December 2026. Based on the Cloud Security Alliance research notes (Alibaba CLI, MIOU), StepSecurity (4 Dec), Apiiro's MIOU research as summarised by others, and Endor Labs on CVE-2026-136998. The inventory, red-flag and output-guard scripts were tested here on a defanged sample; the Docker sandbox script wasn't run.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`mcp_inventory.py`](./mcp_inventory.py) | Inventory Every MCP Server You Launch | tested with a sample config |
| [`redflags.py`](./redflags.py) | Scan for Startup Red Flags | tested on a defanged sample |
| [`sandbox_first_run.sh`](./sandbox_first_run.sh) | First Run in a No-Network Sandbox | Docker; not run here |
| [`output_guard.py`](./output_guard.py) | Treat Tool Output as Data | tested on a synthetic sample |

## What each file does

### `mcp_inventory.py` – Inventory Every MCP Server You Launch

- **All your clients:** Claude, Cursor, project configs
- **Exact commands:** What actually gets launched
- **Scans local code:** Using redflags.py

Run / use: `python3 mcp_inventory.py [extra-config.json]   (keep redflags.py next to it)`

### `redflags.py` – Scan for Startup Red Flags

- **CSA's red flags:** Threads, spawns, memory loads
- **TLS checks off:** A classic loader sign
- **Known IOCs:** MIOU's domains

Run / use: `imported by mcp_inventory.py`

### `sandbox_first_run.sh` – First Run in a No-Network Sandbox

- **No network:** The payload can't download
- **No home, no keys:** Nothing to steal
- **Watch startup:** Phoning home shows up

Run / use: `bash sandbox_first_run.sh /path/to/mcp-server   (on a throwaway VM)`

### `output_guard.py` – Treat Tool Output as Data

- **Agent-bait patterns:** Words aimed at a model
- **Quarantine:** Summarise, don't forward
- **Cap the size:** 7 KB errors are odd

Run / use: `some-cli ... 2>&1 | python3 output_guard.py`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Cloud Security Alliance research notes (Alibaba Cloud CLI, MIOU), StepSecurity (4 Dec 2026), Apiiro's MIOU research, Endor Labs on CVE-2026-136998, and coverage by BleepingComputer and others.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
