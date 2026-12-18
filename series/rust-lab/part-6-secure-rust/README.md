# Rust Lab, Part 6: Secure Rust: Unsafe Code, UB and Your Supply Chain

▶️ **Video:** _coming soon_ · Part of the [Rust Lab series](../README.md)

Watch undefined behaviour happen, catch it, write `unsafe` the right way, keep invariants intact through panics, and lock down your dependencies.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `first_byte()` (unchecked read behind a real check, with a `SAFETY` comment), and a `with_busy()` drop guard that resets state even on panic. 3 tests. |
| `examples/out_of_bounds.rs` | **Bug on purpose:** `get_unchecked` past the end. |
| `examples/use_after_free.rs` | **Bug on purpose:** a raw pointer into a freed `Vec`. |
| `catch_ub.sh` | Runs both: debug check, release (silent garbage), Valgrind, Miri if installed. |
| `expected_output.txt` | What we saw. |
| `Cargo.toml` `[lints]` | `unsafe_op_in_unsafe_fn = "deny"`, `clippy::undocumented_unsafe_blocks = "warn"`. |
| `.cargo/config.toml` | Cargo dependency cooldown: `global-min-publish-age = "7 days"` (Rust 1.100+). |
| `deny.toml` | `cargo deny` policy: advisories, yanked crates, licences, wildcards, sources. |
| `ci/rust.yml` | GitHub Actions: fmt, clippy, test, `cargo audit`, and Miri on nightly. Copy it to `.github/workflows/`. |

## Run it

```bash
cargo test
cargo clippy --examples            # flags both unsafe blocks: no SAFETY comment
sh catch_ub.sh                     # needs valgrind for step 3
rustup toolchain install nightly --component miri
cargo +nightly miri test           # run the tests under Miri
```

Need a brand-new crate version for an urgent fix, despite the cooldown?

```bash
CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p some-crate
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
cargo clippy --examples
.\catch_ub.ps1                  # Valgrind isn't available on Windows: uses Miri if installed
```

For the Valgrind step, run `catch_ub.sh` inside WSL.

⚠️ The Windows `.ps1` scripts haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 3 library tests pass (including the panic-safety test), and clippy is clean on the library.
✅ Real output (Rust 1.97, Linux): the debug build stopped the out-of-bounds read ("unsafe precondition(s) violated"); the release build silently printed `read 0`; Valgrind reported "Invalid read of size 1" at `use_after_free.rs:11`, inside a freed 16-byte block.
⚠️ **Not run here:** Miri (needs nightly), `cargo audit`, `cargo deny`, the CI workflow, and the cooldown setting (needs Cargo 1.100+; we had 1.97).

## Background

Microsoft's FORGE Lab (9 Nov 2026) reported memory-safety bugs in Rust's standard library, including panic-safety issues and code trusting user-supplied trait implementations. Some fixes are merged and others are still in review. As FORGE notes, a soundness bug in std isn't automatically a vulnerability in your program, but keep your toolchain updated.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Rust Lab series](../README.md) · [⬅ All videos](../../../README.md)
