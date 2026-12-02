#!/usr/bin/env bash
# gs_scan.sh - flag Ghostscript builds older than 10.08.0
# Usage: ./gs_scan.sh [docker-image ...]   (no args = this host only)
FIXED="10.08.0"
check() {  # $1 = where it was found, $2 = version string
  low=$(printf '%s\n%s\n' "$FIXED" "$2" | sort -V | head -1)
  if [ "$low" != "$FIXED" ]; then
    echo "[!] $1: gs $2 < $FIXED (unless distro backported)"
  else echo "[ok] $1: gs $2"; fi
}
type -ap gs >/dev/null || echo "[-] no gs on this host's PATH"
for bin in $(type -ap gs | sort -u); do
  check "host $bin" "$("$bin" --version)"
done
for img in "$@"; do
  v=$(docker run --rm --network none --entrypoint sh "$img" \
        -c 'gs --version 2>/dev/null')
  [ -n "$v" ] && check "image $img" "$v" || echo "[-] $img: no gs"
done
