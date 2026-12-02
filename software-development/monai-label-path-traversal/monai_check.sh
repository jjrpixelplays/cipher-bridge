#!/usr/bin/env bash
# monai_check.sh - is this host running a vulnerable MONAI Label?
v=$(pip show monailabel 2>/dev/null | awk '/^Version:/{print $2}')
[ -z "$v" ] && { echo "[-] monailabel not installed here"; exit 0; }
echo "[!] monailabel $v: <= 0.8.5 affected (fix only in main, PR #1915)"
pid=$(pgrep -f "monailabel" | head -1)
if [ -n "$pid" ]; then
  echo "    runs as: $(ps -o user= -p "$pid")"
  if tr '\0' '\n' < "/proc/$pid/environ" 2>/dev/null |
       grep -qi '^MONAI_LABEL_AUTH_ENABLE=true'
  then echo "    auth: on"; else echo "[!] auth: OFF (the default)"; fi
  ss -ltnp 2>/dev/null | awk -v p="pid=$pid," '$0~p {print "  port:", $4}'
fi
# Startup files Python runs automatically: the attackers' RCE trick
for d in $(python3 -c 'import site; print(*site.getsitepackages())'); do
  for f in "$d"/sitecustomize.py "$d"/usercustomize.py "$d"/*.pth; do
    [ -e "$f" ] && echo "    review: $f ($(date -r "$f" +%F))"
  done
done
