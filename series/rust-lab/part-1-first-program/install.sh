#!/usr/bin/env sh
# Install Rust with rustup (Linux, macOS, WSL) - the official method.
# Windows (native): download rustup-init.exe from https://rustup.rs instead.
set -eu

# 1. Download and run the official installer (HTTPS + TLS 1.2 only)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

# 2. Load cargo into this shell (new terminals do this automatically)
. "$HOME/.cargo/env"

# 3. Check the versions: you want rustc 1.100 or newer
rustc --version
cargo --version

# 4. Extra tools used in this series
rustup component add clippy rustfmt

# Later: keep up to date with a new stable release every six weeks
# rustup update stable
