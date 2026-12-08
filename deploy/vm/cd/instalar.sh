#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

COSIGN_VERSION="v3.1.6"
COSIGN_SHA256_AMD64="318a99ade4156a0c4113aa983b46c0a0830fa7896a096c63121ee47b610a94c6"
COSIGN_SHA256_ARM64="bbb2ebc765f483cf9fac42da8763dddc2b55b350ee12ea0c44a520a6d6d52334"
DESTINO_COSIGN="${DESTINO_COSIGN:-/usr/local/bin/cosign}"
UNIDADES="${UNIDADES:-/etc/systemd/system}"
DIR_CD="$(pwd)"
CONFIG_CD="${CONFIG_CD:-/etc/migrador/cd.env}"
DIR_VM="$(cd .. && pwd)"
if [ -f "$CONFIG_CD" ] && grep -q '^L2M_CD_DIR_VM=.' "$CONFIG_CD"; then
  DIR_VM="$(grep '^L2M_CD_DIR_VM=' "$CONFIG_CD" | tail -n 1 | cut -d= -f2-)"
fi

case "$(uname -m)" in
  x86_64) arquitectura=amd64; esperado="$COSIGN_SHA256_AMD64" ;;
  aarch64 | arm64) arquitectura=arm64; esperado="$COSIGN_SHA256_ARM64" ;;
  *) echo "Arquitectura no soportada: $(uname -m)" >&2; exit 1 ;;
esac

if [ "${1:-}" != "--solo-cosign" ] && [ "$(id -u)" != "0" ]; then
  echo "Corre como root: sudo $0" >&2
  exit 1
fi

for comando in curl jq flock sha256sum docker; do
  command -v "$comando" > /dev/null || { echo "Falta ${comando}." >&2; exit 1; }
done

if [ -x "$DESTINO_COSIGN" ] && printf '%s  %s\n' "$esperado" "$DESTINO_COSIGN" | sha256sum -c --status; then
  echo "cosign ${COSIGN_VERSION} ya instalado en ${DESTINO_COSIGN}"
else
  temporal="$(mktemp -d)"
  trap 'rm -rf "$temporal"' EXIT
  curl -fsSL --proto '=https' --tlsv1.2 -o "${temporal}/cosign" \
    "https://github.com/sigstore/cosign/releases/download/${COSIGN_VERSION}/cosign-linux-${arquitectura}"
  if ! printf '%s  %s\n' "$esperado" "${temporal}/cosign" | sha256sum -c --status; then
    echo "El sha256 de cosign no coincide; no se instala." >&2
    exit 1
  fi
  install -D -m 0755 "${temporal}/cosign" "$DESTINO_COSIGN"
  echo "cosign ${COSIGN_VERSION} instalado en ${DESTINO_COSIGN}"
fi

if [ "${1:-}" = "--solo-cosign" ]; then
  exit 0
fi

docker buildx version > /dev/null
install -d -m 0750 /var/lib/l2m-cd
sed -e "s|/opt/migrador/repo/deploy/vm/cd|${DIR_CD}|" -e "s|^ReadWritePaths=.*|ReadWritePaths=-${DIR_VM}|" l2m-cd.service > "${UNIDADES}/l2m-cd.service"
install -m 0644 l2m-cd.timer "${UNIDADES}/l2m-cd.timer"
chmod 0644 "${UNIDADES}/l2m-cd.service"
systemctl daemon-reload
systemctl enable --now l2m-cd.timer
systemctl list-timers l2m-cd.timer --no-pager
