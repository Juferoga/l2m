#!/usr/bin/env bash
set -euo pipefail
DESTINO="${ORACLE_SSH:-oracle}"
REMOTO="${REMOTE_DIR:-migrador}"
ssh "$DESTINO" "cd ${REMOTO} && docker compose down ${1:-}"
