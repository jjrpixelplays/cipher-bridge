# Rust Lab, Part 4: Fearless Concurrency: A Parallel Duplicate Finder

▶️ **Video:** _coming soon_ · Part of the [Rust Lab series](../README.md)

**dupfind** walks a folder, hashes every file with SHA-256 on several threads, and lists files with identical contents. It shows `Arc`, `Mutex`, `mpsc` channels, scoped threads and atomics, plus two thread bugs the compiler refuses to build.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `walk()`, `hash_file()`, `hash_all()` (work queue `Arc<Mutex<Vec>>` + channel), `duplicates()`, 1 test. |
| `src/sha256.rs` | SHA-256 written out so there are no dependencies (2 tests with known vectors). **Use the audited `sha2` crate in production.** |
| `src/main.rs` | CLI: `dupfind [folder] [threads]` (default: one thread per core). |
| `src/bin/race_fixed.rs` | 8 threads × 100,000 increments with `AtomicUsize`: always 800000. |
| `broken/c1_rc.rs`, `broken/c2_race.rs` | `Rc` across threads (E0277) and a data race (E0499): neither compiles. |
| `show_errors.sh`, `expected_errors.txt` | Show the compiler errors; our captured output. |
| `bench.sh` | Times 1 thread vs one per core on a folder you choose. |

## Run it

```bash
cargo test
cargo run --release -- ~/Downloads        # find duplicates
cargo run --release --bin race_fixed
sh bench.sh ~/Downloads
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
.\make_demo.ps1                              # creates $HOME\dupdemo
cargo run --release -- $HOME\dupdemo
cargo run --release --bin race_fixed
.\show_errors.ps1
.\bench.ps1 $HOME\dupdemo
```

⚠️ The Windows `.ps1` scripts haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 3 tests pass, and clippy and fmt are clean. All 120 test files' SHA-256 digests matched `sha256sum` exactly.
✅ Benchmark on a 2-core VM (132 files, 69 MB): 1 thread ~281–285 ms, 2 threads ~126–133 ms (about 2.1×). The debug build took ~1.68 s, so always benchmark with `--release`.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Rust Lab series](../README.md) · [⬅ All videos](../../../README.md)
