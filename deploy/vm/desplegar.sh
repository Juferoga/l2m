#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

ROOT="$(cd ../.. && pwd)"
DESTINO="${ORACLE_SSH:-oracle}"
REMOTO="${REMOTE_DIR:-migrador}"
VERSION="${VERSION:-$(date -u +%Y%m%d%H%M)}"
HEATWAVE="${HEATWAVE:-0}"
OBSERVABILIDAD_LOCAL="${OBSERVABILIDAD_LOCAL:-0}"
PLATFORM="${PLATFORM:-linux/arm64}"
if [ "$HEATWAVE" = "1" ]; then
  COMPOSE_FILES="-f docker-compose.yml -f docker-compose.heatwave.yml"
else
  COMPOSE_FILES="-f docker-compose.yml"
fi

if [ ! -f .env ]; then
  echo "Falta configuracion: corre ./preparar.sh primero." >&2
  exit 1
fi
AUTH_PROVIDER="$(grep '^AUTH_PROVIDER=' .env | cut -d= -f2)"
AUTH_PROVIDER="${AUTH_PROVIDER:-oauth2}"
if [ "$AUTH_PROVIDER" = "authelia" ]; then
  if [ ! -f secrets/users_database.yml ]; then
    echo "Falta secrets/users_database.yml: corre AUTH_PROVIDER=authelia ./preparar.sh." >&2
    exit 1
  fi
  COMPOSE_FILES="${COMPOSE_FILES} --profile authelia"
fi
if [ "$OBSERVABILIDAD_LOCAL" = "1" ]; then
  COMPOSE_FILES="${COMPOSE_FILES} --profile observabilidad-local"
  DETENER_LOCAL=""
else
  DETENER_LOCAL="&& docker compose ${COMPOSE_FILES} stop jaeger prometheus grafana"
fi
for variable in GOOGLE_OAUTH_CLIENT_ID GOOGLE_OAUTH_CLIENT_SECRET OAUTH2_PROXY_COOKIE_SECRET ADMIN_EMAILS GRAFANA_OTLP_ENDPOINT GRAFANA_INSTANCE_ID GRAFANA_OTLP_TOKEN; do
  if ! grep -q "^${variable}=." .env; then
    echo "Falta ${variable} en .env (corre ./preparar.sh)." >&2
    exit 1
  fi
done

for componente in api worker front; do
  docker build --platform "$PLATFORM" -t "migrador-${componente}:${VERSION}" -t "migrador-${componente}:latest" "${ROOT}/${componente}"
done

docker save "migrador-api:${VERSION}" "migrador-worker:${VERSION}" "migrador-front:${VERSION}" \
  migrador-api:latest migrador-worker:latest migrador-front:latest \
  | gzip -1 | ssh "$DESTINO" 'gunzip | docker load'

ssh "$DESTINO" "mkdir -p ${REMOTO}/secrets ${REMOTO}/grafana ${REMOTO}/presentacion && chmod 700 ${REMOTO}/secrets && touch ${REMOTO}/secrets/users_database.yml"
rsync -az --exclude 'secrets/credenciales.txt' \
  docker-compose.yml docker-compose.heatwave.yml Caddyfile prometheus.yml .env authelia grafana secrets "${DESTINO}:${REMOTO}/"
rsync -az "${ROOT}/observability/local/grafana/dashboards" "${DESTINO}:${REMOTO}/grafana/"
rsync -az "${ROOT}/observability/cloud/alloy" "${DESTINO}:${REMOTO}/"
ssh "$DESTINO" "cd ${REMOTO} && chmod 600 .env && chmod 600 secrets/users_database.yml && docker compose ${COMPOSE_FILES} up -d --remove-orphans ${DETENER_LOCAL} && docker compose ${COMPOSE_FILES} restart alloy && docker image prune -f >/dev/null && docker compose ${COMPOSE_FILES} ps --format 'table {{.Service}}\t{{.Status}}'"

echo "Desplegado ${VERSION} en https://$(grep '^MIGRADOR_HOST=' .env | cut -d= -f2)"
