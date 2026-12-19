# Run the two deliberately buggy examples on Windows.
# Valgrind doesn't run on Windows: Miri (nightly) catches both bugs,
# or run catch_bugs.sh inside WSL.        (Linux/macOS: catch_bugs.sh)
# Building needs cl.exe: run from "Developer PowerShell for VS 2022".
Push-Location $PSScriptRoot

Write-Host '== leak.rs: into_raw() without from_raw(), plain run' -ForegroundColor Cyan
cargo run -q --example leak
Write-Host '   (runs fine: nothing tells you 13 bytes leaked)'

Write-Host '== uninit.rs: assume_init() on memory nobody wrote, plain run' -ForegroundColor Cyan
cargo run -q --example uninit

if (rustup toolchain list | Select-String 'nightly') {
    foreach ($ex in 'leak', 'uninit') {
        Write-Host "== Miri: $ex" -ForegroundColor Cyan
        cargo +nightly miri run -q --example $ex 2>&1 |
            ForEach-Object { "$_" } | Select-Object -First 8
    }
} else {
    'Miri not installed: rustup toolchain install nightly --component miri'
}
Pop-Location
