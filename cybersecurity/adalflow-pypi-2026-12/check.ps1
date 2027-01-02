# Looks for the bad AdalFlow releases WITHOUT starting Python or pip.
# usage: powershell -ExecutionPolicy Bypass -File check.ps1 [folder]      (no folder: drive C)
param([string]$Where = 'C:\')
$found = 0
function Hit($text) { Write-Output "FOUND  $text"; $script:found = 1 }
$quiet = @{ Recurse = $true; Force = $true; ErrorAction = 'SilentlyContinue' }

# 1. A bad release, 1.1.5 to 1.1.13
foreach ($dir in Get-ChildItem $Where @quiet -Directory -Filter 'adalflow-*.dist-info') {
    $line = Select-String -LiteralPath (Join-Path $dir.FullName 'METADATA') -Pattern '^Version: (\S+)' -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($line -and $line.Matches[0].Groups[1].Value -match '^1\.1\.([5-9]|1[0-3])$') { Hit "version $($Matches[0]) in $($dir.FullName)" }
}

# 2. The startup files that stay after an uninstall
foreach ($name in 'zzzz_adlrt.pth', '_adlrt.py') {
    foreach ($file in Get-ChildItem $Where @quiet -File -Filter $name) { Hit $file.FullName }
}

# 3. The hidden folder, and the programs that it downloads on Windows
if (Test-Path (Join-Path $HOME '.cache/.adl')) { Hit (Join-Path $HOME '.cache/.adl') }
if ($env:TEMP) { foreach ($file in Get-ChildItem $env:TEMP -Force -File -Filter 'adl_windows-*.exe' -ErrorAction SilentlyContinue) { Hit $file.FullName } }

if ($found -eq 0) { Write-Output "Nothing found in $Where" }
exit $found
