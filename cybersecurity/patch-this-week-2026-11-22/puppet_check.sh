#!/usr/bin/env bash
# puppet_check.sh - checks after patching CVE-2026-115731 (run as root)
echo "--- Puppet Server version (need Core 8.22.2 / 9.1.3 or later) ---"
puppetserver --version
echo "--- autosign: 'false' is safest; a script needs strong checks ---"
puppet config print autosign --section server
echo "--- every signed certificate: compare with your inventory ---"
puppetserver ca list --all
echo "--- recent changes to the CA directory ---"
find "$(puppet config print cadir --section server)" -newermt "-30 days" \
     -type f -printf '%TY-%Tm-%Td %p\n' 2>/dev/null | sort
echo "--- outbound connections from Puppet Server processes ---"
ss -tnp state established 2>/dev/null | grep -i puppet | grep -v ':8140'
# Unknown certs or odd processes? Treat the CA as compromised: rebuild.
