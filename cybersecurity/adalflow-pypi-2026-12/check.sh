#!/bin/sh
# Looks for the bad AdalFlow releases WITHOUT starting Python or pip.
# usage: sh check.sh [folder]        (no folder: the whole computer)
where=${1:-/}; found=0
exec 2>/dev/null                     # no "permission denied" lines
IFS='
'; set -f                            # file names may contain spaces
hit() { echo "FOUND  $1"; found=1; }

# 1. A bad release, 1.1.5 to 1.1.13
for f in $(find "$where" -path '*/adalflow-*.dist-info/METADATA'); do
  v=$(sed -n 's/^Version: //p' "$f" | head -n 1)
  case $v in 1.1.[5-9] | 1.1.1[0-3]) hit "version $v in $f" ;; esac
done

# 2. The startup files that stay after an uninstall
for f in $(find "$where" -name zzzz_adlrt.pth -o -name _adlrt.py); do
  hit "$f"
done

# 3. The timer that starts it again
crontab -l | grep -q adalflow && hit "a crontab line"

# 4. Hidden folders, and on Linux as root: a service and a login hook
for f in "$HOME/.cache/.adl" /usr/lib/adl /usr/share/doc/libpam-runtime/.adl \
         /etc/cron.d/dbus-session-helper /etc/systemd/system/dbus-session-helper.service; do
  [ -e "$f" ] && hit "$f"
done
grep -rq 'adl/hook.sh' /etc/pam.d && hit "a login hook in /etc/pam.d"

# 5. Projects that ask for a bad release or for one of the attacker's packages
for f in $(grep -rlE 'adalflow-(runtime|common)|adalflow.*1\.1\.([5-9]|1[0-3])([^0-9]|$)' "$where" \
             --include='requirements*.txt' --include='*.lock' --include=pyproject.toml); do
  hit "a bad release is listed in $f"
done

if [ $found = 0 ]; then echo "Nothing found in $where"; fi
exit $found
