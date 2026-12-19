# Rust Deep Dive, Part 6: Rust Performance Engineering: Profiles, SIMD and Assembly

▶️ **Video:** _coming soon_ · Part of the [Rust Deep Dive series](../README.md)

One loop written three ways, the assembly the compiler made, and build profiles for speed and size, with honest numbers.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `sum_sq_even_index` (C-style), `sum_sq_even_iter` (iterators), `sum_sq_even_lanes` (hand-tuned 8 accumulators), `moving_avg4` (`array_windows`). 2 tests. |
| `src/bin/bench.rs` | 20M integers, best of 7 runs per version. |
| `Cargo.toml` | Custom `fast` (fat LTO) and `small` (`opt-level = "z"`, `panic = "abort"`, `strip`) profiles; `rust-version = "1.94"`. |
| `profiles.sh` | Builds each profile, prints binary size and timings, plus a `target-cpu=native` build. |
| `show_asm.sh` | Emits assembly and counts SIMD instructions per function. |

## Run it

```bash
cargo test
sh show_asm.sh
sh profiles.sh
```

## What we measured (2-vCPU VM with AVX-512, Rust 1.97)

- **Assembly:** the indexed loop and the iterator compiled to the **same** 78-line SIMD loop (bounds check removed). The hand-tuned 8-lane version had **zero** SIMD instructions.
- **Profiles:** release / fast / small all ran in ~30–39 ms (memory-bound loop, run-to-run noise larger than the differences). Binary size: 483 KB / 414 KB / **315 KB**.
- **`target-cpu=native`:** ~12 ms, about **3× faster**. That binary may crash ("illegal instruction") on CPUs without the same features. Prefer `x86-64-v3` for a known fleet, or runtime feature detection.

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
.\show_asm.ps1
.\profiles.ps1
```

Windows binary sizes differ from the Linux numbers (debug info goes into a separate `.pdb` file).

⚠️ The Windows `.ps1` scripts and the MSVC path in `build.rs` haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 2 tests pass; clippy and fmt are clean. Numbers are in `expected_asm.txt` and `expected_profiles.txt`.
⚠️ **Not run here:** `cargo +1.94 check` (MSRV check). Your timings will differ by machine.

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Rust Deep Dive series](../README.md) · [⬅ All videos](../../../README.md)
