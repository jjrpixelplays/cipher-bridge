# Build the bench binary with each profile: compare size and speed.
# Windows PowerShell 5.1 or PowerShell 7.     (Linux/macOS: profiles.sh)
Push-Location $PSScriptRoot
foreach ($p in 'release', 'fast', 'small') {
    cargo build -q --profile $p --bin bench
    $size = (Get-Item "target\$p\bench.exe").Length
    Write-Host "== profile ${p}: binary $size bytes" -ForegroundColor Cyan
    & ".\target\$p\bench.exe"
}
Write-Host '== fast + target-cpu=native (this machine only!)' -ForegroundColor Cyan
$env:RUSTFLAGS = '-C target-cpu=native'
cargo build -q --profile fast --bin bench --target-dir target\native
Remove-Item Env:RUSTFLAGS
& .\target\native\fast\bench.exe
Pop-Location
