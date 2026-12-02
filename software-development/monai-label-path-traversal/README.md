# Path Traversal Still Owns AI Servers: MONAI Label

> How a ../ in an upload API gave AI attack agents a root shell, and how to write file handling that can't be walked out of

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Software & Development  
**Status note:** Status as of 25 November 2026. Based on the MONAI Label advisory (GHSA-qc22-rmgc-vg94) and PR #1915 as summarised by ZeroPath and Rescana, Amazon's findings (20 Nov) and CISA KEV (added 23 Nov). The latest GitHub release is still 0.8.5; some reports mention 0.8.6, which I couldn't confirm.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`traversal_demo.py`](./traversal_demo.py) | The Vulnerable Pattern vs the Fix | tested on Python 3.13 |
| [`safe_upload.py`](./safe_upload.py) | An Upload Endpoint You Can't Walk Out Of | Flask, tested with the test client |
| [`monai_check.sh`](./monai_check.sh) | Find Vulnerable MONAI Label Installs | tested with a fake install |
| [`log_hunt.py`](./log_hunt.py) | Hunt Traversal in Your Access Logs | tested on sample logs |

## What each file does

### `traversal_demo.py` – The Vulnerable Pattern vs the Fix

- **vulnerable():** Escapes to site-packages
- **confine():** realpath + commonpath
- **Tested:** Symlinks and prefix tricks blocked

Run / use: `import it and call vulnerable() / fixed() to compare`

### `safe_upload.py` – An Upload Endpoint You Can't Walk Out Of

- **Server picks the name:** A UUID, never user input
- **Data extensions only:** No .py, .pth or .sh
- **Tested:** Code files get HTTP 415

Run / use: `flask --app safe_upload run`

### `monai_check.sh` – Find Vulnerable MONAI Label Installs

- **Version check:** 0.8.5 and below
- **Auth and user:** Off by default? Root?
- **Startup files:** Review sitecustomize and .pth

Run / use: `bash monai_check.sh`

### `log_hunt.py` – Hunt Traversal in Your Access Logs

- **Datastore API only:** Image and label endpoints
- **Double-decoded:** Catches %252e%252e
- **Ranked by source:** Block the noisiest IPs

Run / use: `python3 log_hunt.py`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on the MONAI Label advisory (GHSA-qc22-rmgc-vg94) and PR #1915, Amazon Threat Intelligence's findings (20 Nov 2026), ZeroPath and Rescana analyses, and CISA's KEV catalogue.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
