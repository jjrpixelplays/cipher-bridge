# Create a demo folder with known duplicates (about 150 MB of random data).
# Usage: .\make_demo.ps1            -> creates $HOME\dupdemo
param([string]$Root = (Join-Path $HOME 'dupdemo'))
$photos = Join-Path $Root 'photos'
$backup = Join-Path $Root 'backup'
New-Item -ItemType Directory -Force -Path $photos, $backup | Out-Null
$rng = [Security.Cryptography.RandomNumberGenerator]::Create()
function New-RandomFile([string]$Path, [int]$Bytes) {
    $buf = New-Object byte[] $Bytes
    $rng.GetBytes($buf)
    [IO.File]::WriteAllBytes($Path, $buf)
}
foreach ($i in 1..100) { New-RandomFile (Join-Path $photos "img$i.bin") 1MB }
New-RandomFile (Join-Path $photos 'video.bin') 50MB
Copy-Item (Join-Path $photos 'img7.bin'), (Join-Path $photos 'video.bin') $backup
Write-Host "Created $Root : 101 files + 2 duplicates in backup\"
