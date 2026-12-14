#!/usr/bin/env sh
# Time dupfind with 1 thread vs one thread per core on a folder you choose.
# Usage: sh bench.sh ~/Downloads
set -eu
cd "$(dirname "$0")"
cargo build --release -q
DIR="${1:-.}"
CORES=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)
for t in 1 "$CORES"; do
    ./target/release/dupfind "$DIR" "$t" > /dev/null
done
