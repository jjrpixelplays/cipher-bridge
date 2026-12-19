# Rust Deep Dive, Part 1: The Mental Model Shift: Memory, Layout and Ownership Costs

▶️ **Video:** _coming soon_ · Part of the [Rust Deep Dive series](../README.md)

See what Rust types really cost in bytes, and watch deterministic destruction (`Drop`) happen in order.

## Files

| File | What it does |
|---|---|
| `src/main.rs` | Layout explorer: size and alignment of primitives, fat pointers, containers, niche-optimised `Option`s and `repr(C)` structs. 3 tests check the *guaranteed* cases. |
| `src/bin/drops.rs` | Drop order: reverse declaration order, moved values, `Rc` / `Weak`. |
| `expected_layout.txt`, `expected_drops.txt` | Our real output (x86-64). |

## Run it

```bash
cargo run --bin layout
cargo run --bin drops
cargo test
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo run --bin layout
cargo run --bin drops
cargo test
```

Sizes on 64-bit Windows match the Linux output in `expected_layout.txt`.

⚠️ The Windows `.ps1` scripts and the MSVC path in `build.rs` haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 3 tests pass; clippy and fmt are clean.
ℹ️ Only the `Option<&T>`, `Option<Box<T>>`, `Option<NonZeroU32>` and `repr(C)` sizes are guaranteed by Rust. Other sizes (like the reordered `Mixed` struct) can differ by target or compiler version.

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Rust Deep Dive series](../README.md) · [⬅ All videos](../../../README.md)
