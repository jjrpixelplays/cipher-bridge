# Run the two deliberately buggy examples on Windows.
# Windows PowerShell 5.1 or PowerShell 7.   (Linux/macOS: catch_ub.sh)
# Valgrind doesn't run on Windows: Miri (nightly) is the Windows option,
# or run catch_ub.sh inside WSL.
Push-Location $PSScriptRoot

Write-Host "== 1. Debug build: Rust's built-in UB checks stop the bad read" -ForegroundColor Cyan
cargo run -q --example out_of_bounds 2>&1 | ForEach-Object { "$_" } |
    Select-String 'precondition' | Select-Object -First 1

Write-Host '== 2. Release build: checks are off, it silently reads garbage' -ForegroundColor Cyan
cargo run -q --release --example out_of_bounds

Write-Host '== 3. use_after_free: a plain run prints garbage (or may crash)' -ForegroundColor Cyan
cargo run -q --example use_after_free

Write-Host '== 4. Miri (nightly) reports the use-after-free as UB' -ForegroundColor Cyan
if (rustup toolchain list | Select-String 'nightly') {
    cargo +nightly miri run -q --example use_after_free 2>&1 |
        ForEach-Object { "$_" } | Select-Object -First 6
} else {
    'Miri not installed: rustup toolchain install nightly --component miri'
}
Pop-Location
