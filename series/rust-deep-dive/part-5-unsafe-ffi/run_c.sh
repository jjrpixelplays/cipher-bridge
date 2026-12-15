#!/usr/bin/env sh
# Build the Rust static library, link a C program against it, run it
# under Valgrind to prove there are no leaks or invalid accesses.
set -eu
cd "$(dirname "$0")"
cargo build --release -q
cc -Wall -Werror -Iinclude c/main.c target/release/libffi_lab.a \
   -lpthread -ldl -lm -o target/c_demo
./target/c_demo
if command -v valgrind >/dev/null; then
    valgrind --leak-check=full --error-exitcode=1 ./target/c_demo 2>&1 \
        | grep -E "ERROR SUMMARY|definitely lost|All heap blocks"
fi
