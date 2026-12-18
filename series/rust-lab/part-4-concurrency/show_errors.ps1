# Compile each broken example and show the compiler's verdict.
# Windows PowerShell 5.1 or PowerShell 7. Usage: .\show_errors.ps1
# (Linux/macOS: show_errors.sh)
$out = Join-Path ([IO.Path]::GetTempPath()) 'rustlab-errors'
New-Item -ItemType Directory -Force -Path $out | Out-Null
Push-Location (Join-Path $PSScriptRoot 'broken')
foreach ($f in Get-ChildItem -Filter *.rs | Sort-Object Name) {
    Write-Host "=== $($f.Name) ===" -ForegroundColor Cyan
    # --emit=metadata checks the code without producing a program
    $lines = & rustc --edition 2024 --emit=metadata --out-dir $out $f.Name 2>&1 |
        ForEach-Object { "$_" }
    $lines | Where-Object {
        $_ -match '^(error|warning)(\[|:)' -or $_ -match '^\s*--> ' -or
        $_ -match '^\s*\d+ \|'
    } | Where-Object { $_ -notmatch 'aborting due' } | Select-Object -First 8
    Write-Host ''
}
Pop-Location
