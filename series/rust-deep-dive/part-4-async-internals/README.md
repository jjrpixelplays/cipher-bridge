# Rust Deep Dive, Part 4: Async Rust Internals: Build an Executor From Scratch

▶️ **Video:** _coming soon_ · Part of the [Rust Deep Dive series](../README.md)

A working async executor, `block_on`, `yield_now` and a timer future, using **only the standard library**, to show what runtimes like Tokio do under the hood.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `Executor` (tasks + `Wake` + mpsc run queue), `block_on` (stack-pinned with `pin!`), `yield_now`, `Sleep` timer future. 3 tests. |
| `src/main.rs` | Demos: interleaving, async vs blocking sleep, future size. |
| `broken/e1_rc_across_await.rs` | "future cannot be sent between threads safely": an `Rc` held across `.await`. |
| `expected_output.txt`, `expected_errors.txt` | Our real output. |

## Run it

```bash
cargo test
cargo run
sh show_errors.sh
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
cargo run
.\show_errors.ps1
```

⚠️ The Windows `.ps1` scripts and the MSVC path in `build.rs` haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 3 tests pass (run several times); clippy and fmt are clean.
✅ Real output: async sleeps 3 × 200 ms overlapped in **201 ms**; blocking `std::thread::sleep` took **601 ms**; a future holding `[u8; 1024]` across `.await` is **1,026 bytes**.
⚠️ For learning only. It uses one thread per timer and has no I/O reactor. Use Tokio (or another production runtime) for real services.

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Rust Deep Dive series](../README.md) · [⬅ All videos](../../../README.md)
