# When Your IT Tools Get Hacked

> Remote management supply-chain attacks: SCKit, Able2Shell, and how to harden ScreenConnect, N-central and friends

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Modern Attack Paths 2026 series  
**Status note:** Status as of 16 November 2026. Figures from Huntress, N-able and ConnectWise are still being updated.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`rmm_inventory.ps1`](./rmm_inventory.ps1) | Find Every Remote-Access Tool You Run | run fleet-wide |
| [`sigma.yml`](./sigma.yml) | Alert When a New One Appears | Sigma rule |

## What each file does

### `rmm_inventory.ps1` – Find Every Remote-Access Tool You Run

- **Inventory:** Uninstall keys, 32- and 64-bit
- **Allowlist:** Only your approved tool passes
- **Fleet-wide:** Run it via RMM or Intune

Run / use: `pwsh -File rmm_inventory.ps1   (PowerShell)`

### `sigma.yml` – Alert When a New One Appears

- **Event 7045:** A new Windows service
- **Tool names:** ScreenConnect, AnyDesk, TeamViewer
- **Convert it:** To Splunk, Sentinel or Elastic

Run / use: `config / rule file`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Huntress, N-able, ConnectWise, Tenable and BleepingComputer reporting, 9–15 November 2026.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
