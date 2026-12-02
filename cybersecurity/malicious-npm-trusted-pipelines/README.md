# Malicious npm Releases From Trusted Pipelines

> How WPPConnect shipped a secret stealer with valid provenance, and the controls that stop it

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking  
**Status note:** Status as of 22 November 2026. Based on StepSecurity, SafeDep and OSV reports; the maintainers had not confirmed containment as of 17 November.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`wpp_check.py`](./wpp_check.py) | Scan Lockfiles for the Bad Versions | run from your workspace root |
| [`release_age.txt`](./release_age.txt) | Wait Before You Install New Versions | package.json |
| [`release.yml`](./release.yml) | Make Every Publish Need a Second Person | GitHub Actions |

## What each file does

### `wpp_check.py` – Scan Lockfiles for the Bad Versions

- **Every lockfile:** Including nested projects
- **Exact versions:** 2.4.1, 2.4.3, 2.10.82, 2.10.83
- **Marker files:** Proof the payload ran

Run / use: `python3 wpp_check.py`

### `release_age.txt` – Wait Before You Install New Versions

- **Release-age delay:** 24 hours would have blocked 2.4.1
- **Pins and overrides:** Known-good, even transitively
- **npm ci:** Exactly what the lockfile says

### `release.yml` – Make Every Publish Need a Second Person

- **Environment approval:** Required reviewers before publish
- **Trusted publishing:** OIDC, no long-lived npm token
- **Pinned actions:** Full commit SHAs

Run / use: `config / rule file`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on StepSecurity, SafeDep and OSV reports and coverage by ThreatMon and Ostorlab, 16–20 November 2026.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
