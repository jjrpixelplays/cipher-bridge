# Rust Deep Dive, Part 5: Unsafe Rust and FFI: Calling C, Called by C

▶️ **Video:** _coming soon_ · Part of the [Rust Deep Dive series](../README.md)

FFI in both directions, using edition 2024 syntax. Rust calls a C library (with safe wrappers and a closure callback), a C program calls Rust, and two planted bugs are caught by Valgrind.

## Files

| File | What it does |
|---|---|
| `c/mathlib.c` | C library: FNV-1a checksum, a callback-based `for_each`, a malloc'd greeting + `cb_free`. |
| `build.rs` | Compiles `mathlib.c` with the system C compiler into a static library (std only; real projects often use the `cc` crate). |
| `src/lib.rs` | `unsafe extern "C"` block; safe wrappers `checksum`, `for_each` (trampoline + `catch_unwind`), `greet` (CString/CStr, C frees C memory). |
| `src/export.rs` | `#[unsafe(no_mangle)]` exports for C: `rd_add`, `rd_word_count`, `rd_version`, `rd_string_free`. |
| `include/ffi_lab.h`, `c/main.c`, `run_c.sh` | A C program linked against the Rust static library, run under Valgrind. |
| `examples/leak.rs`, `examples/uninit.rs`, `catch_bugs.sh` | **Bugs on purpose:** `into_raw` without `from_raw`, and `assume_init` on uninitialised memory. |
| `Cargo.toml` `[lints]` | `unsafe_op_in_unsafe_fn = "deny"`, `clippy::undocumented_unsafe_blocks = "warn"`. |

## Run it

```bash
cargo test                 # needs a C compiler (cc / gcc / clang)
sh run_c.sh                # C calls Rust, then Valgrind
sh catch_bugs.sh           # needs valgrind (Linux/macOS)
rustup toolchain install nightly --component miri
cargo +nightly miri run --example uninit     # Miri reports UB too
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

Run everything from **Developer PowerShell for VS 2022** (Start menu), so `cl.exe` and `lib.exe` are on PATH. `build.rs` uses them on Windows instead of `cc` and `ar`.

```powershell
cargo test
.\run_c.ps1          # C calls Rust (no Valgrind on Windows)
.\catch_bugs.ps1     # plain runs, then Miri if nightly is installed
```

For the Valgrind leak checks, run `run_c.sh` and `catch_bugs.sh` inside WSL.

⚠️ The Windows `.ps1` scripts and the MSVC path in `build.rs` haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 4 tests pass (including the published FNV-1a test vector); clippy is clean on the library and tests.
✅ C → Rust demo under Valgrind: "All heap blocks were freed -- no leaks are possible", 0 errors.
✅ Valgrind caught both planted bugs: "13 bytes in 1 blocks are definitely lost" (`leak.rs:6`) and "Conditional jump or move depends on uninitialised value(s)" (`uninit.rs:9`). See `expected_bugs.txt`.
⚠️ **Not run here:** Miri (needs nightly). Tested on Linux with GCC only; Windows needs MSVC-specific link steps.

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Rust Deep Dive series](../README.md) · [⬅ All videos](../../../README.md)
