# Redis Breach: Stolen Tokens and the Signing Key

> Secret-dumping GitHub Actions workflows, an unprotected environment, and how to lock down your own CI

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking (bridging to Cloud & DevOps)  
**Status note:** Status as of 26 December 2026. Based on Redis's incident advisory (updated 22 Dec), Aikido Security, StepSecurity, Phoenix Security and Corgea.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`audit_actions.py`](./audit_actions.py) | Audit Your Own Workflows | tested against sample workflows and a mock of the GitHub API; read-only |
| [`hunt_github_org.sh`](./hunt_github_org.sh) | Hunt Across Your Organisation | syntax-checked; _not run_ against a real org; read-only |
| [`protect_environment.sh`](./protect_environment.sh) | Protect the Release Environment | syntax-checked; _not run_; **changes settings** |
| [`hardened-release.yml`](./hardened-release.yml) | A Release Job With Nothing to Steal | YAML validated; adapt the role ARN, region and KMS key |

## What each file does

### `audit_actions.py`
Scans `.github/workflows` in a local clone for `toJSON(secrets)` (the Redis payload), `pull_request_target` jobs that check out untrusted code, missing or `write-all` permissions, actions not pinned to a full commit SHA, and stored cloud keys. With `--repo owner/name` and a `GITHUB_TOKEN`, it also lists environments with no reviewers and no branch rule, and a write-by-default `GITHUB_TOKEN`.

```bash
pip install pyyaml
python3 audit_actions.py path/to/clone --repo owner/name   # exit code 1 if anything HIGH
```

### `hunt_github_org.sh`
Uses the GitHub CLI to search an organisation for `toJSON(secrets)` and the campaign string `i27620`, query the audit log for deleted workflow runs (Enterprise Cloud), and list every environment with no protection rules. Export your audit log soon: Git events are kept about 7 days.

### `protect_environment.sh`
Requires a team to approve deployments, blocks self-review, and allows only `v*` tags to deploy to the environment. Try it on a test repository first.

### `hardened-release.yml`
A tag-only release workflow with empty default permissions, a protected environment, OIDC instead of stored AWS keys, and signing in AWS KMS so the private key never sits in GitHub. Pin every action to a full commit SHA before you use it (`audit_actions.py` will remind you).

## If you install Redis from packages.redis.io

Redis replaced its signing key on 16 December 2026. Remove the old key and configure the new one before your next install or update, using Redis's official APT (Debian/Ubuntu) or RPM (Rocky/Alma) instructions on redis.io/docs. Keep signature verification on.

## Before you run anything

- Read the code first, and run it on a test repository first.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment.
- These scripts are **defensive**: only run them against organisations and repositories you own or are authorised to test.

## Sources

Redis, "Security Incident: Redis development systems" (16–22 Dec 2026); Aikido Security; StepSecurity; Phoenix Security; Corgea; Cloud Security Alliance research note; GitHub's security hardening guide for Actions.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
