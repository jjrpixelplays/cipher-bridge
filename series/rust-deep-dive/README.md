# Rust Deep Dive: For Engineers Who Already Ship

An advanced [Cipher Bridge](https://www.youtube.com/@CipherBridge) series for experienced Java, C++, Go and Python engineers moving to Rust. Each folder is a standalone Cargo project with tests and real measured output.

🟢 **New to Rust?** Start with [Rust Lab](../rust-lab).
▶️ **Playlist:** _coming soon_

| Part | Video | Code |
|---|---|---|
| 1 | The Mental Model Shift: Memory, Layout and Ownership Costs | [part-1-mental-model](./part-1-mental-model) |
| 2 | Lifetimes Without Fear: Zero-Copy Parsing in Rust | [part-2-lifetimes](./part-2-lifetimes) |
| 3 | Traits and Generics Like a Library Author | [part-3-traits-generics](./part-3-traits-generics) |
| 4 | Async Rust Internals: Build an Executor From Scratch | [part-4-async-internals](./part-4-async-internals) |
| 5 | Unsafe Rust and FFI: Calling C, Called by C | [part-5-unsafe-ffi](./part-5-unsafe-ffi) |
| 6 | Rust Performance Engineering: Profiles, SIMD and Assembly | [part-6-performance](./part-6-performance) |

Every folder README says exactly what was tested and what wasn't. Benchmarks are from a 2-vCPU cloud VM, so run them on your own machine.

## Windows

Every `.sh` script has a PowerShell twin (`.ps1`) beside it; see each part's README. Part 5 needs Developer PowerShell for VS 2022 (for `cl.exe`).

## Requirements

- Rust 1.85+ (edition 2024); Part 6 needs 1.94+ (`array_windows`).
- Part 5: a C compiler, and Valgrind for the bug demos (Linux/macOS).

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Back to all videos](../../README.md)
