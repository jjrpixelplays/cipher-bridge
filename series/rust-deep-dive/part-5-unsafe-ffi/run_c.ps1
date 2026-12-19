# Build the Rust static library, then link a C program against it (MSVC).
# Run from "Developer PowerShell for VS 2022", so cl.exe is on PATH.
# (Linux/macOS: run_c.sh, which also runs Valgrind.)
Push-Location $PSScriptRoot
cargo build --release -q

# Ask rustc which Windows system libraries Rust's standard library needs.
# Touching lib.rs forces a rebuild, so rustc prints the list again.
(Get-Item src\lib.rs).LastWriteTime = Get-Date
$note = cargo rustc --release --lib --crate-type staticlib -- `
    --print native-static-libs 2>&1 | ForEach-Object { "$_" } |
    Select-String 'native-static-libs:' | Select-Object -First 1
if ($note) {
    $libs = ($note.Line -replace '.*native-static-libs:\s*', '') -split '\s+' |
        Where-Object { $_ }
} else {
    $libs = 'kernel32.lib advapi32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib' -split ' '
}
Write-Host "System libraries: $($libs -join ' ')" -ForegroundColor DarkGray

cl.exe /nologo /W3 /I include c\main.c target\release\ffi_lab.lib @libs `
    /Fo:target\ /Fe:target\c_demo.exe
if ($LASTEXITCODE -eq 0) { & .\target\c_demo.exe }
Pop-Location
