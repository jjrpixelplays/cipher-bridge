# Install Rust on Windows (official rustup method). Run in PowerShell.
# Linux, macOS, WSL: use install.sh instead.

# 1. Install rustup. Either use winget...
winget install --id Rustlang.Rustup -e
# ...or download and run rustup-init.exe from https://rustup.rs
# Rust on Windows needs the Microsoft C++ build tools. If they're missing,
# rustup-init offers to install them for you: accept the default.

# 2. Close this window and open a NEW PowerShell window, then check:
rustc --version     # you want 1.100 or newer
cargo --version

# 3. Extra tools used in this series
rustup component add rustfmt clippy

# Later: a new stable release every six weeks
# rustup update stable
