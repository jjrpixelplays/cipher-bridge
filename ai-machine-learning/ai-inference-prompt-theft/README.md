# Your AI Prompts Were Copied: The Inference Breach

> How two million canary prompts exposed prompt theft at AI providers, and how to protect what you send

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** AI & Machine Learning  
**Status note:** Status as of 24 November 2026. Based on Dragos's research (19 Nov), OpenRouter's post and notices from Phala, Together AI and Novita (10–22 Nov), as summarised by Rescana and Notebookcheck. Dragos didn't name providers; the provider notices are matched by date and detail, not by Dragos.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`canary.py`](./canary.py) | Plant Your Own Canary Prompts | tested locally |
| [`scrub.py`](./scrub.py) | Scrub Secrets Before Prompts Leave | tested locally |
| [`router.txt`](./router.txt) | Pin Providers and Disable Fallback | not run here, check docs |

## What each file does

### `canary.py` – Plant Your Own Canary Prompts

- **One token per route:** Router, provider, model
- **Log every fetch:** IP and user agent
- **Tested:** Hit traced to its route

Run / use: `python3 canary.py mint ROUTE   then   python3 canary.py serve`

### `scrub.py` – Scrub Secrets Before Prompts Leave

- **Pattern redaction:** Keys, tokens, PEM, passwords
- **Run at a gateway:** One place, every app
- **Tested:** All five types caught

Run / use: `python3 scrub.py < prompt.txt`

### `router.txt` – Pin Providers and Disable Fallback

- **Named providers:** Only ones you've vetted
- **No silent fallback:** Fail rather than reroute
- **ZDR plus verify:** Promise, then canary-test

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Dragos's research (19 Nov 2026), OpenRouter's post (22 Nov), notices from Phala, Together AI and Novita, and coverage by Rescana, Notebookcheck and the Cloud Security Alliance.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
