# Rust Lab, Part 3: Errors, Enums and Traits: Build a Log Hunter in Rust

▶️ **Video:** _coming soon_ · Part of the [Rust Lab series](../README.md)

**loghunt** scans Apache/nginx "combined" access logs and flags path traversal, secret-file probes, SQL injection and 5xx errors, plus the top suspicious IPs. It teaches `Result`, `?`, enums and traits, and comes with a Python twin for an honest benchmark.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `parse()` returning `Result<Entry, ParseError>`, the `Rule` trait, default rules, 3 tests. |
| `src/main.rs` | Streams the log with one reused buffer; counts hits per rule and per IP. |
| `bench/gen_log.py` | Generates a repeatable fake log (seeded): `python3 bench/gen_log.py 1000000 > bench/access.log` |
| `bench/loghunt.py` | The same rules and output in Python. |
| `bench/run_bench.sh` | Builds in release mode, times both, and `diff`s the outputs. |

## Run it

```bash
cargo test
cargo run --release -- /var/log/nginx/access.log
sh bench/run_bench.sh       # Rust vs Python on 1M generated lines
```

## Our benchmark

1,000,000 lines (101 MB) on a 2-core Linux VM: **Rust ~0.30 s, Python ~1.8–2.4 s** (three runs each), with identical output. That's roughly 6× faster. Your numbers will differ: run the script yourself.

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
cargo test
py bench\gen_log.py 1000000 bench\access.log   # pass a path: don't use >
cargo run --release -- bench\access.log
.\bench\run_bench.ps1
```

⚠️ The Windows `.ps1` scripts haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ 3 tests pass, clippy and fmt are clean, and the Rust and Python outputs are identical (`diff`).
⚠️ These rules are starting points for hunting, not a web application firewall. Add rules for your own stack.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Rust Lab series](../README.md) · [⬅ All videos](../../../README.md)
