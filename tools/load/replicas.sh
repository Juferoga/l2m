#!/usr/bin/env bash
set -euo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
RAIZ="$(cd "$AQUI/../.." && pwd)"
SERVIDOR="${SERVIDOR:?define SERVIDOR con el host SSH del servidor de pruebas}"
DIR="${DIR:-l2m-replicas}"
PROYECTO="${PROYECTO:-l2mrl}"
PUERTOS="38081 38082"
COMPOSE="cd ~/$DIR && docker compose -p $PROYECTO --profile app"
OUT="$AQUI/out"

accion="${1:?uso: replicas.sh up|correr <etiqueta>|valkey stop|start|down}"

metricas() {
  for p in $PUERTOS; do
    ssh "$SERVIDOR" "curl -s -m 10 127.0.0.1:$p/q/metrics" \
      | grep -E '^http_server_requests_seconds_count\{.*method="POST".*uri="/api/migrations"' \
      | sed -E "s/^.*status=\"([0-9]+)\".* ([0-9.E+]+)$/$p \1 \2/" || true
  done
}

case "$accion" in
  up)
    ssh "$SERVIDOR" "mkdir -p ~/$DIR"
    rsync -a --delete --exclude target --exclude node_modules --exclude .git --exclude front --exclude out "$RAIZ/" "$SERVIDOR:~/$DIR/"
    scp -q "$AQUI/replicas/docker-compose.override.yml" "$SERVIDOR:$DIR/docker-compose.override.yml"
    ssh "$SERVIDOR" "$COMPOSE build api && $COMPOSE up -d --wait --no-deps mysql valkey && $COMPOSE up -d --no-deps --scale api=2 api"
    for p in $PUERTOS; do
      ssh "$SERVIDOR" "for i in \$(seq 1 60); do curl -sf -m 2 127.0.0.1:$p/health >/dev/null && exit 0; sleep 2; done; exit 1"
    done
    ssh "$SERVIDOR" "docker ps --filter name=^$PROYECTO-api- --format '{{.Names}} {{.Ports}}'"
    ;;
  correr)
    etiqueta="${2:?etiqueta}"
    mkdir -p "$OUT"
    metricas > "$OUT/$etiqueta-antes.txt"
    ssh "$SERVIDOR" "mkdir -p ~/$DIR/k6/out"
    rsync -a --exclude out --exclude replicas "$AQUI/" "$SERVIDOR:$DIR/k6/"
    bases="$(for p in $PUERTOS; do printf 'http://127.0.0.1:%s,' "$p"; done)"
    set +e
    ssh "$SERVIDOR" "docker run --rm --network host --user \$(id -u):\$(id -g) -v \$HOME/$DIR/k6:/work -w /work -e BASES=${bases%,} -e RUN_ID=$(date +%s) -e PETICIONES=${PETICIONES:-45} -e SOSTENIDO=${SOSTENIDO:-20} grafana/k6 run --quiet --summary-export /work/out/$etiqueta.json /work/rate_limit.js" 2>&1 | tee "$OUT/$etiqueta.log"
    codigo="${PIPESTATUS[0]}"
    set -e
    scp -q "$SERVIDOR:$DIR/k6/out/$etiqueta.json" "$OUT/$etiqueta.json" || true
    metricas > "$OUT/$etiqueta-despues.txt"
    awk 'FILENAME == ARGV[1] { a[$1" "$2]=$3; next } { k=$1" "$2; printf "replica :%s  status %s  %d\n", $1, $2, $3-a[k] }' \
      "$OUT/$etiqueta-antes.txt" "$OUT/$etiqueta-despues.txt" | tee "$OUT/$etiqueta-replicas.txt"
    exit "$codigo"
    ;;
  valkey)
    ssh "$SERVIDOR" "$COMPOSE ${2:?stop|start} valkey"
    ;;
  down)
    ssh "$SERVIDOR" "$COMPOSE down -v --rmi local && rm -rf ~/$DIR"
    ;;
  *)
    echo "acción desconocida: $accion" >&2
    exit 2
    ;;
esac
