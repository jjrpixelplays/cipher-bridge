# Cut NTLM hash leaks like CVE-2026-124194 (pilot on a test group first)
# 1. Block outbound SMB to the internet at the host firewall
New-NetFirewallRule -DisplayName "Block SMB to Internet" `
  -Direction Outbound -Protocol TCP -RemotePort 445 `
  -RemoteAddress Internet -Action Block

# 2. Audit outgoing NTLM (0 = allow, 1 = audit all, 2 = deny all)
$lsa = "HKLM:\SYSTEM\CurrentControlSet\Control\Lsa\MSV1_0"
Set-ItemProperty -Path $lsa -Name RestrictSendingNTLMTraffic -Value 1

# 3. See which servers and apps still rely on NTLM
Get-WinEvent -LogName "Microsoft-Windows-NTLM/Operational" -MaxEvents 50 |
  Select-Object TimeCreated, Id, Message

# Fix or exempt those, then move to 2 (deny) in stages.
# At scale, set both through Group Policy instead of per machine.
