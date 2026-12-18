# Build loghunt in release mode, then time Rust vs Python on the same log.
# Windows PowerShell 5.1 or PowerShell 7. Usage: .\bench\run_bench.ps1
# (Linux/macOS: run_bench.sh)
Push-Location (Join-Path $PSScriptRoot '..')
cargo build --release -q
$py = if (Get-Command py -ErrorAction SilentlyContinue) { 'py' } else { 'python' }
if (-not (Test-Path bench\access.log)) {
    Write-Host 'Generating 1,000,000 log lines...'
    & $py bench\gen_log.py 1000000 bench\access.log
}

$sw = [Diagnostics.Stopwatch]::StartNew()
$rust = & .\target\release\loghunt.exe bench\access.log
$sw.Stop()
Write-Host ("--- Rust:   {0:N2} s" -f $sw.Elapsed.TotalSeconds) -ForegroundColor Green

$sw = [Diagnostics.Stopwatch]::StartNew()
$python = & $py bench\loghunt.py bench\access.log
$sw.Stop()
Write-Host ("--- Python: {0:N2} s" -f $sw.Elapsed.TotalSeconds) -ForegroundColor Yellow

if (Compare-Object $rust $python) { Write-Host 'Outputs DIFFER' -ForegroundColor Red }
else { Write-Host 'Outputs match.'; $rust }
Pop-Location
