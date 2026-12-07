#!/usr/bin/env bash
set -euo pipefail

CONFIG="${BOOTSTRAP_ENV:-/etc/migrador/bootstrap.env}"
if [ -f "$CONFIG" ]; then
  set -a
  . "$CONFIG"
  set +a
fi

ESTADO_CD="${L2M_CD_ESTADO:-/var/lib/l2m-cd}"
if [ -d "$ESTADO_CD" ] && [ -w "$ESTADO_CD" ]; then
  exec 9>"${ESTADO_CD}/cd.lock"
  flock 9
fi

cd "$(dirname "$0")"
ROOT="$(cd ../.. && pwd)"
VERSION="${VERSION:-latest}"
USE_HEATWAVE="${USE_HEATWAVE:-false}"

export MIGRADOR_HOST ACME_EMAIL
./preparar.sh

if [ "$USE_HEATWAVE" = "true" ]; then
  : "${MYSQL_HOST:?MYSQL_HOST}"
  : "${MYSQL_ADMIN_PASSWORD:?MYSQL_ADMIN_PASSWORD}"
  grep -q '^MYSQL_HOST=' .env || printf 'MYSQL_HOST=%s\n' "$MYSQL_HOST" >> .env
  COMPOSE_FILES="-f docker-compose.yml -f docker-compose.heatwave.yml"
else
  COMPOSE_FILES="-f docker-compose.yml"
fi

if [ -f "${ESTADO_CD}/actual.env" ]; then
  set -a
  . "${ESTADO_CD}/actual.env"
  set +a
else
  for componente in api worker front; do
    docker build -t "migrador-${componente}:${VERSION}" -t "migrador-${componente}:latest" "${ROOT}/${componente}"
  done
fi

if [ "$USE_HEATWAVE" = "true" ]; then
  MYSQL_APP_PASSWORD="$(grep '^MYSQL_PASSWORD=' .env | cut -d= -f2)"
  for intento in $(seq 1 60); do
    if docker run --rm -e MYSQL_PWD="$MYSQL_ADMIN_PASSWORD" mysql:8.4.13@sha256:dda33f32f0a2dce4cdbf3ffc3ea4db2a99d8f3fa4f22ad41986995f5b9fa46e5 \
      mysql -h "$MYSQL_HOST" -u "${MYSQL_ADMIN_USER:-admin}" --ssl-mode=REQUIRED \
      -e "CREATE DATABASE IF NOT EXISTS migrador CHARACTER SET utf8mb4; CREATE USER IF NOT EXISTS 'migrador'@'%' IDENTIFIED BY '${MYSQL_APP_PASSWORD}'; ALTER USER 'migrador'@'%' IDENTIFIED BY '${MYSQL_APP_PASSWORD}'; GRANT ALL PRIVILEGES ON migrador.* TO 'migrador'@'%';" ; then
      break
    fi
    sleep 30
  done
fi

docker compose $COMPOSE_FILES up -d --remove-orphans
docker compose $COMPOSE_FILES ps --format 'table {{.Service}}\t{{.Status}}'
