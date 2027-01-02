# Cipher Bridge: Code From the Videos

**Bridging the Gap Between Code, Cloud, and Cyber.**

This repository holds the code shown in [Cipher Bridge](https://www.youtube.com/@CipherBridge) YouTube videos: practical scripts, configs and policies across software development, cloud, cybersecurity, AI and systems. Every folder has its own README explaining what each file does, how to run it, and whether it was tested.

## How to use this repo

1. Find your video below and open its folder.
2. Read the folder README: it says what was tested and what wasn't.
3. Clone just what you need, for example:

```bash
git clone --depth 1 https://github.com/jjrpixelplays/cipher-bridge.git
cd cipher-bridge/cybersecurity/wp-rocket-cve-2026-125812
```

## Videos and code

### COLIBRI Lab series

🟢 Start with [COLIBRI Explained: Run a 744B AI Model on a 25 GB Laptop](https://www.youtube.com/watch?v=eLDW-PyDklQ), then follow Parts 1–4 ([playlist](https://www.youtube.com/playlist?list=PLaBb2qzfoRCU)).

| Video | Code | YouTube |
|---|---|---|
| [Install COLIBRI and Run Your First Model](./series/colibri-lab/part-1-install) | `preflight.py`, `disk_speed.py`, `install.sh`, `first_run.sh` | [▶️ Watch](https://youtu.be/Ee1mEjymj2E) |
| [Under the Hood: How COLIBRI Runs Giant Models](./series/colibri-lab/part-2-under-the-hood) | `cache_sim.py`, `tune.sh` | [▶️ Watch](https://youtu.be/TeeBUED3qYg) |
| [COLIBRI as Your Private, Secure AI API](./series/colibri-lab/part-3-private-api) | `serve.sh`, `client.py`, `colibri.service`, `Caddyfile` | [▶️ Watch](https://youtu.be/JlkRC0WFgFM) |
| [Build With COLIBRI: An Offline AI Worker](./series/colibri-lab/part-4-build) | `worker.py`, `extract.py` | [▶️ Watch](https://youtu.be/M306Vlc5GAE) |

### Rust Lab series

Learn Rust by building six real tools, from your first program to secure cloud services ([series README](./series/rust-lab)).

| Video | Code | YouTube |
|---|---|---|
| [Rust in 2026: Install It and Write Your First Program](./series/rust-lab/part-1-first-program) | `wcr` CLI, `install.sh` | _soon_ |
| [Ownership and Borrowing for Java and Python Developers](./series/rust-lab/part-2-ownership) | `broken/*.rs`, `show_errors.sh` | _soon_ |
| [Errors, Enums and Traits: Build a Log Hunter in Rust](./series/rust-lab/part-3-log-hunter) | `loghunt`, `bench/run_bench.sh` | _soon_ |
| [Fearless Concurrency: A Parallel Duplicate Finder](./series/rust-lab/part-4-concurrency) | `dupfind`, `race_fixed.rs` | _soon_ |
| [Rust in the Cloud: A Tiny API in Docker and Kubernetes](./series/rust-lab/part-5-cloud-api) | `notes-api`, `Dockerfile`, `deployment.yaml` | _soon_ |
| [Secure Rust: Unsafe Code, UB and Your Supply Chain](./series/rust-lab/part-6-secure-rust) | `catch_ub.sh`, `deny.toml`, `ci/rust.yml` | _soon_ |

### Rust Deep Dive series

For experienced engineers: memory layout, lifetimes, trait design, async internals, FFI and performance ([series README](./series/rust-deep-dive)).

| Video | Code | YouTube |
|---|---|---|
| [The Mental Model Shift: Memory, Layout and Ownership Costs](./series/rust-deep-dive/part-1-mental-model) | layout explorer, `drops.rs` | _soon_ |
| [Lifetimes Without Fear: Zero-Copy Parsing in Rust](./series/rust-deep-dive/part-2-lifetimes) | zero-copy parser, `bench.rs` | _soon_ |
| [Traits and Generics Like a Library Author](./series/rust-deep-dive/part-3-traits-generics) | typestate, dispatch bench, GAT iterator | _soon_ |
| [Async Rust Internals: Build an Executor From Scratch](./series/rust-deep-dive/part-4-async-internals) | std-only executor + timer | _soon_ |
| [Unsafe Rust and FFI: Calling C, Called by C](./series/rust-deep-dive/part-5-unsafe-ffi) | `mathlib.c`, `build.rs`, `run_c.sh`, `catch_bugs.sh` | _soon_ |
| [Rust Performance Engineering: Profiles, SIMD and Assembly](./series/rust-deep-dive/part-6-performance) | `profiles.sh`, `show_asm.sh` | _soon_ |

### Modern Attack Paths 2026 series

| Video | Code | YouTube |
|---|---|---|
| [AI Agents Are Hacking Now: How Autonomous Attacks Work](./series/modern-attack-paths-2026/part-1-ai-attack-agents) | `probe_watch.py`, `honeypaths.py` | _soon_ |
| [When Your IT Tools Get Hacked](./series/modern-attack-paths-2026/part-2-rmm-supply-chain) | `rmm_inventory.ps1`, `sigma.yml` | _soon_ |
| [Malware in Your Repo: Lock Down GitHub After wfx-loot](./series/modern-attack-paths-2026/part-3-github-repo-malware) | `ci.yml`, `ci_audit.py` | _soon_ |
| [One Script, 178 Websites: The Optimizely Attack](./series/modern-attack-paths-2026/part-4-optimizely-script-attack) | `csp.py`, `script_watch.py` | _soon_ |

### AI & Machine Learning

| Video | Code | YouTube |
|---|---|---|
| [When Your Tools Attack Your AI Agent](./ai-machine-learning/tools-attacking-ai-agents) | `mcp_inventory.py`, `redflags.py`, `sandbox_first_run.sh`, `output_guard.py` | _soon_ |
| [Guardrails for AI Agents: Rules Your Agent Can't Break](./ai-machine-learning/ai-agent-guardrails) | `policy.yaml`, `guard.py`, `guarded.py`, `test_policy.py`, `demo.py` | _soon_ |
| [AI Writes Exploits in 3 Days: Your Patch Window Is Gone](./ai-machine-learning/ai-exploits-patch-window) | `kev_match.py`, `epss_rank.py`, `shield_policy.yaml` | _soon_ |
| [Your AI Prompts Were Copied: The Inference Breach](./ai-machine-learning/ai-inference-prompt-theft) | `canary.py`, `scrub.py`, `router.txt` | _soon_ |
| [LLMjacking: How Stolen AI Keys Become Admin Access](./ai-machine-learning/llmjacking-litellm) | `litellm_audit.py`, `spend_spike.py` | _soon_ |
| [AI Agents That Pay: How Tokenised Payments Work](./ai-machine-learning/ai-agents-that-pay) | `spend_guard.py` | _soon_ |

### Cloud & Infrastructure

| Video | Code | YouTube |
|---|---|---|
| [TeamCity CVE-2026-136858: CI Server Hacked in a Day](./cloud-infrastructure/teamcity-cve-2026-136858) | `tc_check.py`, `tc_log_hunt.py`, `tc_proxy.conf` | _soon_ |
| [Azure APIM Breach: Rotate Every Secret](./cloud-infrastructure/azure-apim-secrets-breach) | `apim_audit.py`, `tenant_access.sh`, `apim_hunt.kql`, `kv_named_value.bicep` | _soon_ |
| [AWS Nitro Sandboxes: Real VM Isolation for Kubernetes Pods](./cloud-infrastructure/aws-nitro-sandboxes) | `nitro_pod.yaml`, `nitro_policy.yaml` | _soon_ |

### Cybersecurity & Networking

| Video | Code | YouTube |
|---|---|---|
| [Valid but Fraudulent: The Blind Spot in Global Payment Standards](./cybersecurity/payment-standards-blind-spot) | `check.py`, `payment.xml`, `approved.json` | [▶️ Watch](https://youtu.be/Uffvc5RHB0c) |
| [Don't Run pip to Check: The AdalFlow PyPI Attack](./cybersecurity/adalflow-pypi-2026-12) | `check.sh`, `check.ps1`, `pip.conf` | [▶️ Watch](https://youtu.be/WC-nVBdT3Cg) |
| [ConfusedTCP: The 14-Year-Old Linux Bug](./cybersecurity/confusedtcp-cve-2026-157840) | `check.py`, `confusedtcp.nft` | [▶️ Watch](https://youtu.be/a4jkKJfkFKc) |
| [8 Exploited Flaws: vCenter, PaperCut and Trellix HX](./cybersecurity/kev-check-2026-12) | `kev_check.py` | [▶️ Watch](https://youtu.be/x7PlnqsBe7U) |
| [NemesIIS: One Request, 3,700 Hacked IIS Servers](./cybersecurity/nemesiis-cve-2026-142748) | `Test-NemesIISExposure.ps1`, `Hunt-NemesIIS.ps1`, `New-MachineKey.ps1`, `interim-web.config.xml` | _soon_ |
| [Redis Breach: Stolen Tokens and the Signing Key](./cybersecurity/redis-ci-secrets-2026-12) | `audit_actions.py`, `hunt_github_org.sh`, `protect_environment.sh`, `hardened-release.yml` | _soon_ |
| [P-256 Under Pressure: Get Your TLS Ready for March 2027](./cybersecurity/p256-tls-readiness-march-2027) | `chain_check.py`, `pem_audit.py`, `certbot_p384.sh`, `nginx_pq.conf` | _soon_ |
| [WP Rocket CVE-2026-125812: Exploited 6 Days After the Patch](./cybersecurity/wp-rocket-cve-2026-125812) | `wp_check.sh`, `find_planted.py`, `log_hunt.py`, `block_php.conf` | _soon_ |
| [When the Support Tool Hacks the Technician](./cybersecurity/screenconnect-cve-2026-84869) | `sc_hunt.py`, `sc_endpoint.ps1`, `sc_sigma.yml` | _soon_ |
| [Your Image Upload Is a Shell: Ghostscript Upload2Shell](./cybersecurity/ghostscript-upload2shell) | `gs_scan.sh`, `policy.xml`, `safe_thumb.py`, `sandbox.txt` | _soon_ |
| [vCenter Zero-Day: How Attackers Owned the Virtualisation Layer](./cybersecurity/vcenter-cve-2026-123890) | `armory_hunt.sh`, `vcsa_audit.py` | _soon_ |
| [Java4Shell: The OpenJDK Base64 Flaw Explained](./cybersecurity/java4shell-cve-2026-114938) | `java4shell_check.sh`, `java4shell_k8s.yaml` | _soon_ |
| [Malicious npm Releases From Trusted Pipelines](./cybersecurity/malicious-npm-trusted-pipelines) | `wpp_check.py`, `release_age.txt`, `release.yml` | _soon_ |
| [Patch This Week: Puppet, Apache Roller, SAP and More](./cybersecurity/patch-this-week-2026-11-22) | `puppet_check.sh`, `roller_fix.txt` | _soon_ |
| [Patch This Week: Chrome, Outlook and Firewall Zero-Days](./cybersecurity/patch-this-week-2026-11-16) | `patch_check.py`, `ntlm.ps1` | _soon_ |

### Software & Development

| Video | Code | YouTube |
|---|---|---|
| [Path Traversal Still Owns AI Servers: MONAI Label](./software-development/monai-label-path-traversal) | `traversal_demo.py`, `safe_upload.py`, `monai_check.sh`, `log_hunt.py` | _soon_ |
| [Deserialization Bugs: Why Puppet and Roller Fell](./software-development/deserialization-bugs) | `SafeRead.java`, `safer_parsers.java`, `find_deser.sh` | _soon_ |
| [.NET 8 Is Out of Support: Upgrading to .NET 11](./software-development/dotnet-8-to-11-upgrade) | `union.cs`, `dotnet_eol_scan.py`, `dotnet_upgrade.txt` | _soon_ |

## Safety and disclaimer

- The security code here is **defensive**: checks, hunts, detections and hardening for systems you own or are authorised to test.
- Code is provided for learning, as is, without warranty. Test it on non-production systems first, and read it before you run it.
- Facts in the videos and READMEs were accurate on the date shown in each folder. Vulnerabilities and products change, so always check the vendor's latest advisory.
- Nothing here is legal, financial or compliance advice.

## Contributing

Found a bug or have an improvement? Open an issue or a pull request, and mention which video it's for.

## Licence

[MIT](./LICENSE) © 2026 Cipher Bridge
