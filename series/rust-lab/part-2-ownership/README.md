# Rust Lab, Part 2: Ownership and Borrowing for Java and Python Developers

▶️ **Video:** _coming soon_ · Part of the [Rust Lab series](../README.md)

Four programs in `broken/` that **don't compile**, each showing a real ownership or borrowing error, and `src/main.rs` with every one fixed.

## Files

| File | Error | What it shows |
|---|---|---|
| `broken/e1_move.rs` | E0382 | Using a `String` after ownership moved. |
| `broken/e2_borrow.rs` | E0502 | Pushing to a `Vec` while holding a reference into it. |
| `broken/e3_iter.rs` | E0502 | Mutating while iterating (Java's `ConcurrentModificationException`, caught at compile time). |
| `broken/e4_dangling.rs` | E0597 | A reference that would outlive its data (lifetimes). |
| `src/main.rs` | ✅ | All four, fixed: borrow, copy, collect-then-apply, longer-lived data. |
| `show_errors.sh` | | Compiles each broken file and prints the key error lines. |
| `expected_errors.txt` | | The output we got, so you can compare. |

## Run it

```bash
cargo run              # the fixed versions
sh show_errors.sh      # watch the compiler reject the broken ones
rustc --explain E0502  # full explanation of any error code
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo run
.\show_errors.ps1
rustc --explain E0502
```

⚠️ The Windows `.ps1` scripts haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ `src/main.rs` runs and is clippy-clean. Every error in `expected_errors.txt` is real `rustc` 1.97 output (edition 2024). Newer compilers may word the messages slightly differently.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Rust Lab series](../README.md) · [⬅ All videos](../../../README.md)
