#!/usr/bin/env sh
# Emit assembly for the library and count SIMD instructions per function.
set -eu
cd "$(dirname "$0")"
cargo rustc -q --release --lib -- --emit asm -C codegen-units=1
asm=$(ls target/release/deps/perf_lab-*.s | head -1)
for f in sum_sq_even_index sum_sq_even_iter sum_sq_even_lanes; do
    body=$(awk "/^_(ZN|R).*${f}[^:]*:\$/{p=1} p&&/\.cfi_endproc/{exit} p" "$asm")
    n=$(echo "$body" | grep -cE '^\s+v?p(add|mul|and|xor|cmp)|xmm|ymm' || true)
    echo "$f: $(echo "$body" | wc -l) lines, $n SIMD-register instructions"
done
echo "Full listing: $asm"
