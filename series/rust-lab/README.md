# Rust Lab: From First Program to Secure Cloud Services

A six-part [Cipher Bridge](https://www.youtube.com/@CipherBridge) series for Java, Python and C++ developers moving to Rust. Every part builds a real tool, and each folder is a standalone Cargo project.

▶️ **Playlist:** _coming soon_

| Part | Video | Code | Tested |
|---|---|---|---|
| 1 | Rust in 2026: Install It and Write Your First Program | [part-1-first-program](./part-1-first-program) | ✅ |
| 2 | Ownership and Borrowing for Java and Python Developers | [part-2-ownership](./part-2-ownership) | ✅ |
| 3 | Errors, Enums and Traits: Build a Log Hunter in Rust | [part-3-log-hunter](./part-3-log-hunter) | ✅ |
| 4 | Fearless Concurrency: A Parallel Duplicate Finder | [part-4-concurrency](./part-4-concurrency) | ✅ |
| 5 | Rust in the Cloud: A Tiny API in Docker and Kubernetes | [part-5-cloud-api](./part-5-cloud-api) | ⚠️ partly |
| 6 | Secure Rust: Unsafe Code, UB and Your Supply Chain | [part-6-secure-rust](./part-6-secure-rust) | ✅ mostly |

Each folder's README says exactly what was tested and what wasn't.

## Quick start

```bash
git clone --depth 1 https://github.com/jjrpixelplays/cipher-bridge.git
cd cipher-bridge/series/rust-lab/part-1-first-program
cargo test && cargo run -- Cargo.toml
```

On Windows, every script has a PowerShell twin (`.ps1`) next to the Linux one (`.sh`); see each part's README.

You need Rust 1.85 or newer (`rustup update stable`). Part 6's Cargo cooldown setting needs 1.100+.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Back to all videos](../../README.md)
