# Under the Hood: How COLIBRI Runs Giant Models

> Experts, cache tiers, prefetch and speculation, a tested cache simulator, real-world benchmarks, and how to tune your machine

▶️ **Watch the video:** [YouTube](https://youtu.be/TeeBUED3qYg) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)  
🟢 **New to COLIBRI? Start here:** [COLIBRI Explained: Run a 744B AI Model on a 25 GB Laptop](https://www.youtube.com/watch?v=eLDW-PyDklQ)

**Pillar:** COLIBRI Lab series  
**Status note:** Figures from COLIBRI's docs and tuning guide (v2.2.0), andrew.ooo's review (checked 28 Nov 2026), noze.it and Better Stack. Sources differ slightly on expert counts. The simulator is a simplified model, tested here; tuning commands weren't run.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`cache_sim.py`](./cache_sim.py) | A Python Expert-Cache Simulator | simplified model, tested |
| [`tune.sh`](./tune.sh) | Tune COLIBRI for Your Machine | from the tuning guide; not run here |

## What each file does

### `cache_sim.py` – A Python Expert-Cache Simulator

- **GLM-5.2-like shape:** 76 × 256 experts, top 8
- **Some experts are hot:** Skewed popularity
- **LRU cache:** Sized from your RAM

Run / use: `python3 cache_sim.py 25 3   (RAM GB, disk GB/s)`

### `tune.sh` – Tune COLIBRI for Your Machine

- **plan, then tune:** Saves only real wins
- **One knob at a time:** Measure each one
- **--topp is lossy:** Speed for quality

Run / use: `bash tune.sh`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on COLIBRI's v2.2.0 docs and tuning guide, andrew.ooo's review (checked 28 Nov 2026), Better Stack's guide, noze.it's technical summary and the AI Hype Audit.

---
[⬅ Back to all videos](../../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
