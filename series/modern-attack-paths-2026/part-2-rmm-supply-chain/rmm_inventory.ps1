# rmm_inventory.ps1 - find remote-access tools, flag unapproved ones
$approved = @("ScreenConnect Client (a1b2c3d4e5f6)")  # your exact one
$patterns = @("ScreenConnect", "AnyDesk", "TeamViewer", "Splashtop",
  "N-able", "Atera", "NinjaRMM", "RustDesk", "Kaseya", "GoTo") -join "|"
$base = "Microsoft\Windows\CurrentVersion\Uninstall\*"
$keys = "HKLM:\Software\$base", "HKLM:\Software\WOW6432Node\$base"

Get-ItemProperty $keys -ErrorAction SilentlyContinue |
  Where-Object { $_.DisplayName -match $patterns } |
  ForEach-Object { [pscustomobject]@{
      Name     = $_.DisplayName
      Version  = $_.DisplayVersion
      Approved = $approved -contains $_.DisplayName } } |
  Sort-Object Approved | Format-Table -AutoSize
# Services too:  Get-Service | Where-Object DisplayName -match $patterns
# Run it fleet-wide through your RMM or Intune and diff the results.
