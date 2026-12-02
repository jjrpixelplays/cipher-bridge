# AWS Nitro Sandboxes: Real VM Isolation for Kubernetes Pods

> Every pod in its own microVM with one line of YAML: how it works, when to use it, and its limits

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cloud & Infrastructure  
**Status note:** Status as of 21 November 2026. Based on the AWS Containers blog, InfoQ and the EKS user guide; benchmark before production.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`nitro_pod.yaml`](./nitro_pod.yaml) | Sandbox an AI Agent's Code Runner | EKS, Kubernetes 1.36+ |
| [`nitro_policy.yaml`](./nitro_policy.yaml) | Require the Sandbox With a Policy | ValidatingAdmissionPolicy |

## What each file does

### `nitro_pod.yaml` – Sandbox an AI Agent's Code Runner

- **One field:** runtimeClassName: isolated-sandbox
- **No network:** network-isolated annotation
- **Pin the image:** By digest, not by tag

Run / use: `config / policy file`

### `nitro_policy.yaml` – Require the Sandbox With a Policy

- **Built-in admission:** No extra policy engine needed
- **CEL check:** Pods must use a sandbox class
- **Bind per namespace:** Only where untrusted code runs

Run / use: `config / policy file`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on the AWS Containers blog (9 Nov 2026), InfoQ and the EKS user guide.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
