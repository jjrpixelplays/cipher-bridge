# Rust Deep Dive, Part 3: Traits and Generics Like a Library Author

▶️ **Video:** _coming soon_ · Part of the [Rust Deep Dive series](../README.md)

Typestate, sealed traits, static vs dynamic dispatch (measured), blanket impls, and a lending iterator built with a GAT.

## Files

| File | What it does |
|---|---|
| `src/conn.rs` | `Conn<Closed>` / `Conn<Open>` typestate with a sealed `State` trait and zero-sized `PhantomData`. |
| `src/shapes.rs` | `total_static<T: Shape>` vs `total_dyn(&[Box<dyn Shape>])`, a default method, and a blanket `impl Shape for Box<T>`. |
| `src/lending.rs` | `LendingIterator` with a generic associated type; `WindowsMut` hands out overlapping `&mut` windows. |
| `src/bin/dispatch_bench.rs` | 10M shapes: static vs dyn. |
| `broken/e1_closed_send.rs` | E0599: `send` doesn't exist on a closed connection. |

## Run it

```bash
cargo test
cargo run
cargo run --release --bin dispatch_bench
sh show_errors.sh
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
cargo run
cargo run --release --bin dispatch_bench
.\show_errors.ps1
```

⚠️ The Windows `.ps1` scripts and the MSVC path in `build.rs` haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 3 tests pass; clippy and fmt are clean; E0599 is real compiler output.
✅ Benchmark (release, 2-vCPU VM): static ~15 ms, dyn ~55–58 ms. **Most of the gap is 10M separate heap allocations (`Box` per shape), not the vtable call itself.**

_Checked 15 Dec 2026. Rust 1.100.1 is the current stable release; this code was tested with Rust 1.97 on x86-64 Linux._

[⬅ Rust Deep Dive series](../README.md) · [⬅ All videos](../../../README.md)
