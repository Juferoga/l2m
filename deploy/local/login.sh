#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
umask 077

SECRETOS="${L2M_SECRETS:-$HOME/.config/l2m/secrets.env}"
COOKIE_SECRET_FILE="${L2M_COOKIE_SECRET_FILE:-$HOME/.config/l2m/local-cookie-secret}"

leer() {
  local valor
  valor="$(grep "^$1=" "$SECRETOS" 2>/dev/null | tail -1 | cut -d= -f2-)" || true
  valor="${valor%\"}"
  valor="${valor#\"}"
  valor="${valor%\'}"
  valor="${valor#\'}"
  printf '%s' "$valor"
}

faltan=0
for variable in GOOGLE_OAUTH_CLIENT_ID GOOGLE_OAUTH_CLIENT_SECRET ADMIN_EMAILS; do
  if [ -z "${!variable:-}" ]; then
    valor="$(leer "$variable")"
    if [ -z "$valor" ]; then
      echo "Falta ${variable}: agregalo a ${SECRETOS}" >&2
      faltan=1
      continue
    fi
    export "$variable=$valor"
  fi
done
[ "$faltan" = "0" ] || exit 1

if [ -z "${OAUTH2_PROXY_COOKIE_SECRET:-}" ]; then
  if [ ! -s "$COOKIE_SECRET_FILE" ]; then
    mkdir -p "$(dirname "$COOKIE_SECRET_FILE")"
    openssl rand -hex 16 > "$COOKIE_SECRET_FILE"
  fi
  OAUTH2_PROXY_COOKIE_SECRET="$(cat "$COOKIE_SECRET_FILE")"
  export OAUTH2_PROXY_COOKIE_SECRET
fi

export MIGRADOR_AUTH_REQUIRED="${MIGRADOR_AUTH_REQUIRED:-true}"
export DOMAIN="${DOMAIN_LOCAL:-localhost:4180}"

if [ -z "${L2M_API_PORT:-}" ] && lsof -nP -iTCP:8080 -sTCP:LISTEN >/dev/null 2>&1; then
  export L2M_API_PORT=18080
  echo "El puerto 8080 esta ocupado; el API queda en 127.0.0.1:${L2M_API_PORT}."
fi

if [ "${1:-}" = "--down" ]; then
  exec docker compose --profile app --profile auth down
fi

docker compose --profile app --profile auth up -d --build "$@"
echo "Login local en http://localhost:4180"
