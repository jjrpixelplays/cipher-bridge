# Install COLIBRI and Run Your First Model

> One-step setup on Linux, Windows, WSL and macOS, picking the right first model, and a tested check of your hardware

▶️ **Watch the video:** [YouTube](https://youtu.be/Ee1mEjymj2E) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)  
🟢 **New to COLIBRI? Start here:** [COLIBRI Explained: Run a 744B AI Model on a 25 GB Laptop](https://www.youtube.com/watch?v=eLDW-PyDklQ)

**Pillar:** COLIBRI Lab series  
**Status note:** Based on COLIBRI v2.2.0's README and quick-start guide (checked 29 Nov 2026). COLIBRI commands are from the official docs and weren't run here; the Python pre-flight scripts were tested on Linux.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`preflight.py`](./preflight.py) | Check RAM, CPU and Disk | Linux, tested |
| [`disk_speed.py`](./disk_speed.py) | Measure Your Real Disk Speed | Linux, tested |
| [`install.sh`](./install.sh) | Install COLIBRI on Linux | from the v2.2.0 README; not run here |
| [`first_run.sh`](./first_run.sh) | Your First Session | from the docs; not run here |

## What each file does

### `preflight.py` – Check RAM, CPU and Disk

- **RAM and CPUs:** From /proc
- **CPU features:** AVX2, FMA, BMI2
- **NVMe or not:** For your model folder

Run / use: `python3 preflight.py ~/colibri-models`

### `disk_speed.py` – Measure Your Real Disk Speed

- **1 GiB test file:** Written, then read back
- **Skips the RAM cache:** posix_fadvise
- **Simple verdict:** Great, OK or slow

Run / use: `python3 disk_speed.py ~/colibri-models`

### `install.sh` – Install COLIBRI on Linux

- **Pin the version:** git checkout v2.2.0
- **Option A:** Fully guided setup
- **Option B:** Pick the model yourself

Run / use: `bash install.sh`

### `first_run.sh` – Your First Session

- **doctor first:** Read-only readiness check
- **plan next:** VRAM, RAM, disk placement
- **Four ways to chat:** chat, web, tui, API

Run / use: `bash first_run.sh`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on the COLIBRI v2.2.0 README and quick-start guide (github.com/JustVugg/colibri, checked 29 Nov 2026), Better Stack's guide and andrew.ooo's review.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
