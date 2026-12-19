# Rust Deep Dive, Part 2: Lifetimes Without Fear: Zero-Copy Parsing in Rust

▶️ **Video:** _coming soon_ · Part of the [Rust Deep Dive series](../README.md)

A zero-copy HTTP/1.1 request-head parser that shows when lifetime annotations matter, plus `Cow`, the `'static` myth, and three real lifetime errors.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `parse_head()` returning `Head<'a>` (all `&str` slices into the input), `header()` returning `Option<&'a str>`, `OwnedHead` for comparison, `percent_decode()` returning `Cow`. 4 tests. |
| `src/main.rs` | The `'static` myth: owned values are `'static`; a reference to a local isn't. |
| `src/bin/bench.rs` | Borrowed vs owned parsing of 1,000,000 request heads. |
| `broken/e1_return_local.rs` | E0515: returning a reference to a local. |
| `broken/e2_elided.rs` | E0597: an elided lifetime ties the result to `&self`. |
| `broken/e3_static.rs` | E0597: a non-`'static` reference passed to a thread. |
| `show_errors.sh`, `expected_errors.txt` | Show the compiler errors; our captured output. |

## Run it

```bash
cargo test
cargo run
cargo run --release --bin bench
sh show_errors.sh
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
cargo run
cargo run --release --bin bench
.\show_errors.ps1
```

⚠️ The Windows `.ps1` scripts and the MSVC path in `build.rs` haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 4 tests pass; clippy and fmt are clean. A test proves that header values point *into* the input buffer (no copy).
✅ Benchmark (release, 2-vCPU VM, 3 rounds): borrowed ~245–285 ms, owned ~390–460 ms, about 1.6× faster. See `expected_bench.txt`. Your numbers will differ.
⚠️ This parser is for teaching: it isn't a complete or hardened HTTP parser. Use `httparse` or `hyper` in production.

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Rust Deep Dive series](../README.md) · [⬅ All videos](../../../README.md)
