#!/usr/bin/env sh
# Compile each broken example and show the compiler's verdict.
# Usage: sh show_errors.sh            (needs rustc on your PATH)
cd "$(dirname "$0")/broken" || exit 1
for f in *.rs; do
    echo "=== $f ==="
    # --emit=metadata checks the code without producing a binary
    rustc --edition 2024 --emit=metadata -o /dev/null "$f" 2>&1 \
        | grep -v 'aborting due' | grep -E '^(error|warning)(\[|:)|^ *--> |^ *[0-9]+ \|' | head -8
    echo
done
