# Time dupfind with 1 thread vs one thread per core on a folder you choose.
# Usage: .\bench.ps1 $HOME\Downloads      (Linux/macOS: bench.sh)
param([string]$Dir = '.')
Push-Location $PSScriptRoot
cargo build --release -q
$cores = [Environment]::ProcessorCount
foreach ($t in 1, $cores) {
    # Results go to stdout (hidden here); the timing line is on stderr
    & .\target\release\dupfind.exe $Dir $t | Out-Null
}
Pop-Location
