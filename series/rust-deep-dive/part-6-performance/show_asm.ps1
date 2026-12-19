# Emit assembly for the library and count SIMD instructions per function.
# Windows PowerShell 5.1 or PowerShell 7.     (Linux/macOS: show_asm.sh)
Push-Location $PSScriptRoot
cargo rustc -q --release --lib -- --emit asm -C codegen-units=1
$asm = Get-ChildItem target\release\deps\perf_lab-*.s |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
$lines = Get-Content $asm.FullName
foreach ($f in 'sum_sq_even_index', 'sum_sq_even_iter', 'sum_sq_even_lanes') {
    $start = $lines | Select-String -Pattern "^_(ZN|R)\S*$f\S*:\s*$" |
        Select-Object -First 1
    if (-not $start) { "${f}: not found"; continue }
    $body = New-Object System.Collections.Generic.List[string]
    for ($i = $start.LineNumber - 1; $i -lt $lines.Count; $i++) {
        $body.Add($lines[$i])
        if ($lines[$i] -match '\.(cfi|seh)_endproc') { break }
    }
    $simd = @($body | Where-Object {
        $_ -match '^\s+v?p(add|mul|and|xor|cmp)' -or $_ -match 'xmm|ymm|zmm'
    }).Count
    '{0}: {1} lines, {2} SIMD-register instructions' -f $f, $body.Count, $simd
}
"Full listing: $($asm.FullName)"
Pop-Location
