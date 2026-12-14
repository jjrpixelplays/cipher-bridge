#!/usr/bin/env sh
# Run the two deliberately buggy examples and watch each one get caught.
# Needs: cargo; valgrind (Linux) for step 3; nightly + Miri for step 4.
cd "$(dirname "$0")" || exit 1

echo "== 1. Debug build: Rust's built-in UB checks stop the bad read"
cargo run -q --example out_of_bounds 2>&1 | grep -m1 "precondition"

echo "== 2. Release build: checks are off, it silently reads garbage"
cargo run -q --release --example out_of_bounds

echo "== 3. Valgrind finds the use-after-free"
cargo build -q --example use_after_free
valgrind ./target/debug/examples/use_after_free 2>&1 \
    | grep -E "Invalid read|use_after_free.rs|free'd|ERROR SUMMARY"

echo "== 4. Miri (nightly) checks every unsafe operation"
if rustup toolchain list | grep -q nightly \
    && cargo +nightly miri --version >/dev/null 2>&1; then
    cargo +nightly miri run -q --example use_after_free 2>&1 | head -6
else
    echo "Miri not installed: rustup toolchain install nightly --component miri"
fi
