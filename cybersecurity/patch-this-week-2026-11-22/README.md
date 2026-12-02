# Patch This Week: Puppet, Apache Roller, SAP and More

> Four newly exploited bugs, a cloud flaw with no CVE, and the fixes to apply first

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking  
**Status note:** Status as of 22 November 2026. Check vendor advisories and the CISA KEV catalogue before recording.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`puppet_check.sh`](./puppet_check.sh) | After Patching: Check Your Puppet CA | run on the Puppet Server, as root |
| [`roller_fix.txt`](./roller_fix.txt) | Can't Upgrade Roller Today? Do This | nginx |

## What each file does

### `puppet_check.sh` – After Patching: Check Your Puppet CA

- **Version:** Core 8.22.2 / 9.1.3 or later
- **Certificates:** Any you don't recognise?
- **Connections:** Outbound from Puppet processes

Run / use: `bash puppet_check.sh`

### `roller_fix.txt` – Can't Upgrade Roller Today? Do This

- **Turn extensions off:** enabledForExtensions false
- **Block the endpoint:** 403 at the reverse proxy
- **Check the logs:** Earlier POSTs to xmlrpc

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Perforce, Apache, SAP and Microsoft advisories and reporting by Help Net Security, Corgea, Rescana and Cyber Defence, 17–22 November 2026.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
