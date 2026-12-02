# Azure APIM Breach: Rotate Every Secret

> How a flaw in API Management Classic exposed stored secrets, why Microsoft's fix isn't enough, and how to audit, rotate and hunt

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cloud & Infrastructure  
**Status note:** Status as of 24 November 2026. Based on Microsoft's advisory (tracking ID MZK9-GH0) as reported by BleepingComputer and The Register, Norway's NSM guidance, and Anders Kristiansen's hunting guide. No CVE assigned; Microsoft hasn't published a full root cause.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`apim_audit.py`](./apim_audit.py) | Find Classic Instances and Inline Secrets | Azure CLI, tested against a stub |
| [`tenant_access.sh`](./tenant_access.sh) | Switch Off the Legacy Management API | try on a test instance first |
| [`apim_hunt.kql`](./apim_hunt.kql) | Hunt for Secret Reads and Config Changes | adapted from Anders Kristiansen |
| [`kv_named_value.bicep`](./kv_named_value.bicep) | Keep Secrets in Key Vault, Not APIM | Bicep, validate before deploying |

## What each file does

### `apim_audit.py` – Find Classic Instances and Inline Secrets

- **Every instance:** With its tier
- **Classic flagged:** Rotate and hunt first
- **Inline vs Key Vault:** Know what to rotate where

Run / use: `python3 apim_audit.py   (after az login)`

### `tenant_access.sh` – Switch Off the Legacy Management API

- **Check it first:** enabled: true means it's on
- **Disable it:** Same as the portal toggle
- **Rotate its keys:** Old SAS tokens die

Run / use: `bash tenant_access.sh`

### `apim_hunt.kql` – Hunt for Secret Reads and Config Changes

- **Secret reads:** listValue and listSecrets
- **Config changes:** Policies, users, named values
- **Empty isn't safe:** Legacy path may not log

Run / use: `paste into Log Analytics`

### `kv_named_value.bicep` – Keep Secrets in Key Vault, Not APIM

- **Reference, not copy:** The secret stays in Key Vault
- **Versionless URI:** Rotation flows through
- **Least privilege:** Secrets User role only

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Microsoft's advisory (MZK9-GH0) as reported by BleepingComputer, The Register and SecurityWeek (23 Nov 2026), Norway's NSM guidance, and Anders Kristiansen's APIM hunting guide.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
