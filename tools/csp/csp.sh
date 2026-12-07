#!/usr/bin/env bash
set -euo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
RAIZ="$(cd "$AQUI/../.." && pwd)"
SERVIDOR="${SERVIDOR:?define SERVIDOR con el host SSH del servidor de pruebas}"
DIR="${DIR:-l2m-csp}"
PROYECTO="${PROYECTO:-l2mcsp}"
PLAYWRIGHT="${PLAYWRIGHT:-1.65.2}"
COMPOSE="cd ~/$DIR && docker compose -p $PROYECTO -f docker-compose.yml -f tools/csp/docker-compose.override.yml --profile app --profile auth"

accion="${1:?uso: csp.sh up|correr|down}"

case "$accion" in
  up)
    ssh "$SERVIDOR" "mkdir -p ~/$DIR"
    rsync -a --delete --exclude target --exclude node_modules --exclude .git --exclude out --exclude site "$RAIZ/" "$SERVIDOR:~/$DIR/"
    ssh "$SERVIDOR" "$COMPOSE build api worker front && $COMPOSE up -d --wait mysql valkey && $COMPOSE up -d api worker front oauth2-proxy caddy caddy-vm"
    ssh "$SERVIDOR" "for i in \$(seq 1 90); do curl -sf -m 2 127.0.0.1:34180/health >/dev/null && exit 0; sleep 2; done; exit 1"
    ;;
  correr)
    ssh "$SERVIDOR" "docker run --rm --network host --ipc host -v \$HOME/$DIR/tools:/tools:ro -w /tmp \
      -e BASES=http://127.0.0.1:34180,https://localhost:38443 -e NAVEGADORES=${NAVEGADORES:-chromium,firefox,webkit} \
      mcr.microsoft.com/playwright:v$PLAYWRIGHT-noble \
      sh -c 'npm i -s --no-audit --no-fund playwright@$PLAYWRIGHT >/dev/null && cp /tools/csp/paginas.mjs /tmp/ && mkdir -p /load/fixtures && cp /tools/load/fixtures/programa.cbl /load/fixtures/ && node /tmp/paginas.mjs'"
    ;;
  down)
    ssh "$SERVIDOR" "$COMPOSE down -v --rmi local && rm -rf ~/$DIR"
    ;;
  *)
    echo "acción desconocida: $accion" >&2
    exit 2
    ;;
esac
