# 8 Exploited Flaws: vCenter, PaperCut and Trellix HX

> Check the products you run against the public list of flaws that attackers are already using

▶️ **Watch the video:** [8 Exploited Flaws to Patch Now](https://youtu.be/x7PlnqsBe7U) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking (bridging to Code & Cloud)  
**Status note:** Status as of 31 December 2026 (KEV catalog version 2026.12.30).

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`kev_check.py`](./kev_check.py) | Check Your Stack Every Morning, and the VS Code demo | run on Linux with Python 3 against the live list; _not run_ on Windows; read-only |

## What it does

Downloads CISA's Known Exploited Vulnerabilities (KEV) list from the official [cisagov/kev-data](https://github.com/cisagov/kev-data) repository and prints every entry that matches your products, with its due date. It needs Python 3 and no extra packages.

1. Edit `MY_STACK` with the products you run, in lowercase.
2. Edit `SINCE` with the date to start from.
3. Run it:

```bash
python3 kev_check.py     # Linux and macOS
```

```powershell
python kev_check.py      # Windows
```

With `"trellix"` added to `MY_STACK`, as in the video, it printed 10 matches on 31 December 2026.

## Good to know

- It matches product names, not versions. A match means "check this product", not "you are vulnerable".
- No match does not mean you are safe: the list only holds flaws with confirmed exploitation.
- Due dates are CISA's deadlines for US federal agencies. They are a useful guide for everyone else.

## Fixed versions from the video

| Product | Install this version or later |
|---|---|
| vCenter 8.0 | 8.0 U3n |
| vCenter 9.0 / 9.1 | 9.0.2.0400 / 9.1.2.0100 |
| PaperCut NG/MF | 26.0.8, or 25.0.15 if you must stay on 25.x (Windows) |
| Trellix HX | Security Content 999.110 or 999.210, plus Hotfix 1 on HX-DMZ |

Always confirm the latest fixed version on the vendor's site.

## Sources

CISA KEV catalog; PaperCut NG/MF Security Bulletin (29 Dec 2026); Trellix, "Security Update for Trellix HX Appliances"; published reports on Broadcom VMSA-2026-0012.1.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
