# Your Image Upload Is a Shell: Ghostscript Upload2Shell

> How a font bug in Ghostscript turns WordPress, webmail and print servers into remote shells, and how to lock down your upload pipeline

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking  
**Status note:** Status as of 24 November 2026. Based on pwn.ai's research, the Cloud Security Alliance research note (23 Nov) and vendor trackers. No in-the-wild exploitation reported; CVSS differs by source (3.1: 7.8, Amazon; 4.0: 8.5, pwn.ai/VulnCheck).

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`gs_scan.sh`](./gs_scan.sh) | Scan Hosts and Images for Old gs | host plus any Docker images you pass |
| [`policy.xml`](./policy.xml) | Stop ImageMagick Calling Ghostscript | tested on ImageMagick 6.9.12 |
| [`safe_thumb.py`](./safe_thumb.py) | Pillow Uploads That Can't Reach gs | tested on Pillow 12.3 |
| [`sandbox.txt`](./sandbox.txt) | Render Untrusted Files in a Locked Box | same idea as a Kubernetes pod |

## What each file does

### `gs_scan.sh` – Scan Hosts and Images for Old gs

- **Every gs on PATH:** Not just the first one
- **Container images:** Run offline, network none
- **Backports:** Confirm with your vendor

Run / use: `bash gs_scan.sh [docker-image ...]`

### `policy.xml` – Stop ImageMagick Calling Ghostscript

- **Block the delegate:** gs is never launched
- **PS family and PDF:** Unless you truly need it
- **Tested:** Fake .png refused, real .png fine

### `safe_thumb.py` – Pillow Uploads That Can't Reach gs

- **Sniff the bytes:** PS, DOS-EPS and PDF headers
- **formats= allowlist:** EPS plugin never tried
- **Tested:** Real PNG ok, fakes rejected

Run / use: `python3 safe_thumb.py upload.png thumb.png`

### `sandbox.txt` – Render Untrusted Files in a Locked Box

- **No network:** No reverse shell, no exfil
- **No privileges:** Nobody user, no capabilities
- **Pinned digest:** Rebuild when the base updates

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on pwn.ai's Upload2Shell research, the Cloud Security Alliance research note (23 Nov 2026), Debian, Ubuntu and Amazon Linux trackers, and coverage by Sophos and BleepingComputer.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
