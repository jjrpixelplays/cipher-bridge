#!/usr/bin/env sh
# Run the two deliberately buggy examples under Valgrind (Linux/macOS).
# Miri (nightly) catches both too: cargo +nightly miri run --example uninit
cd "$(dirname "$0")" || exit 1
cargo build -q --examples
echo "== leak.rs: into_raw() without from_raw()"
valgrind --leak-check=full ./target/debug/examples/leak 2>&1 \
    | grep -E "definitely lost|leak.rs|ERROR SUMMARY" | head -4
echo "== uninit.rs: assume_init() on memory nobody wrote"
valgrind ./target/debug/examples/uninit 2>&1 \
    | grep -E "uninitialised|uninit.rs|ERROR SUMMARY" | head -4
