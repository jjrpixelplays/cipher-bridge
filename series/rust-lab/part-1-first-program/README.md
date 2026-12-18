# Rust Lab, Part 1: Rust in 2026: Install It and Write Your First Program

▶️ **Video:** _coming soon_ · Part of the [Rust Lab series](../README.md)

Install Rust with rustup, meet Cargo, and build **wcr**: a tiny version of the Unix `wc` command with unit tests.

## Files

| File | What it does |
|---|---|
| `install.sh` | The official rustup install, plus `rustfmt` and `clippy`. |
| `src/main.rs` | Reads a file argument or stdin; prints lines, words and bytes. |
| `src/lib.rs` | `count()` and 3 unit tests (including the UTF-8 bytes-vs-characters gotcha). |
| `rustfmt.toml` | 74-column formatting, so code fits on a video slide. |

## Run it

```bash
sh install.sh                 # skip if Rust is already installed
cargo test                    # 3 tests
printf 'hello rust\nfrom cipher bridge\n' | cargo run    # 2  5  30
cargo run -- Cargo.toml       # same numbers as: wc Cargo.toml
cargo clippy -- -D warnings
```

## Windows (PowerShell)

If scripts are blocked, run once: `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.

```powershell
.\install.ps1                 # skip if Rust is already installed
cargo test
Set-Content demo.txt "hello rust`nfrom cipher bridge" -NoNewline
cargo run -- demo.txt                       # 2  5  29
cargo run -- Cargo.toml
cargo clippy -- -D warnings
```

If Git checked files out with Windows line endings (CRLF), the byte count for `Cargo.toml` will be higher than on Linux: one extra byte per line.

⚠️ The Windows `.ps1` scripts haven't been run on Windows yet (the test machine was Linux). Tell us if anything differs.

## Tested?

✅ `cargo test` (3 passed), `cargo clippy -- -D warnings` and `cargo fmt --check` are clean, and the output matches `wc`.
⚠️ `install.sh` was syntax-checked only: it downloads from the internet, so it wasn't run here.

_Checked 14 Dec 2026. Rust 1.100.1 is the current stable release; the code here was tested with Rust 1.97 on Linux and needs Rust 1.85+ (edition 2024)._

[⬅ Rust Lab series](../README.md) · [⬅ All videos](../../../README.md)
