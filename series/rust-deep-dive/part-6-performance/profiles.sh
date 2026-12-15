#!/usr/bin/env sh
# Build the bench binary with each profile: compare size and speed.
set -eu
cd "$(dirname "$0")"
for p in release fast small; do
    cargo build -q --profile "$p" --bin bench
    size=$(wc -c < "target/$p/bench")
    echo "== profile $p: binary $size bytes"
    "./target/$p/bench"
done
echo "== fast + target-cpu=native (this machine only!)"
RUSTFLAGS="-C target-cpu=native" cargo build -q --profile fast \
    --bin bench --target-dir target/native
./target/native/fast/bench
