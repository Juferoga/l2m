#!/usr/bin/env bash
set -euo pipefail
target="${1:?uso: check.sh host[:puerto] [sni]}"
case "$target" in *:*) ;; *) target="$target:443" ;; esac
sni="${2:-${target%%:*}}"
probe() {
  local group="$1"
  if openssl version 2>/dev/null | grep -qE '^OpenSSL 3\.([5-9]|[1-9][0-9])'; then
    echo | openssl s_client -connect "$target" -servername "$sni" -groups "$group" 2>/dev/null
  else
    echo | docker run --rm -i --network host alpine:3.22 sh -c "apk add -q --no-cache openssl >/dev/null && openssl s_client -connect '$target' -servername '$sni' -groups '$group'" 2>/dev/null
  fi | sed -n -e 's/^Negotiated TLS1.3 group: //p' -e 's/^Peer Temp Key: \([^,]*\),.*/\1/p' | head -1
}
pq="$(probe X25519MLKEM768 || true)"
classic="$(probe X25519 || true)"
printf 'objetivo            %s (sni %s)\n' "$target" "$sni"
printf 'post-cuantico       %s\n' "${pq:-no negociado}"
printf 'clasico (fallback)  %s\n' "${classic:-no negociado}"
if [ "$pq" = "X25519MLKEM768" ]; then
  echo "resultado           OK: intercambio de llaves hibrido ML-KEM (FIPS 203)"
else
  echo "resultado           FALLA: el servidor no negocio X25519MLKEM768"
  exit 1
fi
