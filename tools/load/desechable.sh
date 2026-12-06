#!/usr/bin/env bash
set -euo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
RAIZ="$(cd "$AQUI/../.." && pwd)"
SERVIDOR="${SERVIDOR:?define SERVIDOR con el host SSH del servidor de pruebas}"
DIR="l2m-load"
PROYECTO="l2mload"
COMPOSE="cd ~/$DIR && docker compose -p $PROYECTO --profile app"

accion="${1:?uso: desechable.sh up|workers <concurrencia> [replicas]|estado|down}"

case "$accion" in
  up)
    ssh "$SERVIDOR" "mkdir -p ~/$DIR"
    rsync -a --delete --exclude target --exclude node_modules --exclude .git --exclude front --exclude out "$RAIZ/" "$SERVIDOR:~/$DIR/"
    scp -q "$AQUI/desechable/docker-compose.override.yml" "$SERVIDOR:$DIR/docker-compose.override.yml"
    ssh "$SERVIDOR" "$COMPOSE build api worker && $COMPOSE up -d mysql valkey api worker"
    ;;
  workers)
    concurrencia="${2:?concurrencia}"
    replicas="${3:-1}"
    ssh "$SERVIDOR" "WORKER_CONCURRENCY=$concurrencia bash -c '$COMPOSE up -d --force-recreate --scale worker=$replicas --no-deps worker'"
    sleep 12
    ssh "$SERVIDOR" "curl -s -m 5 127.0.0.1:58080/health; echo"
    ;;
  estado)
    ssh "$SERVIDOR" "docker ps --filter name=^$PROYECTO- --format '{{.Names}} {{.Status}}'; curl -s -m 5 127.0.0.1:58080/health; echo"
    ;;
  down)
    ssh "$SERVIDOR" "$COMPOSE down -v"
    ;;
  *)
    echo "accion desconocida: $accion" >&2
    exit 2
    ;;
esac
