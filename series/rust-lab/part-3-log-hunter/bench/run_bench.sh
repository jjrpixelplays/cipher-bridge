#!/usr/bin/env sh
# Build loghunt in release mode, then time Rust vs Python on the same log.
set -eu
cd "$(dirname "$0")/.."
cargo build --release -q
[ -f bench/access.log ] || python3 bench/gen_log.py 1000000 > bench/access.log
echo "--- Rust";   time ./target/release/loghunt bench/access.log > bench/rust.txt
echo "--- Python"; time python3 bench/loghunt.py bench/access.log > bench/py.txt
diff bench/rust.txt bench/py.txt && echo "Outputs match." && cat bench/rust.txt
