#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
umask 077

REVISORES="${REVISORES:-revisor1 revisor2 revisor3}"
ADMIN="${ADMIN:-admin}"
AUTHELIA_IMAGE="authelia/authelia:4.39@sha256:bd97cff4fcbf715b5ff1f9ae286afbe6033afce385302520b0368122d43a6f54"
AUTH_PROVIDER="${AUTH_PROVIDER:-oauth2}"
SECRETOS_GOOGLE="${L2M_SECRETS:-$HOME/.config/l2m/secrets.env}"

secreto() {
  openssl rand -hex "${1:-32}"
}

clave() {
  openssl rand -base64 24 | tr -d '/+=' | cut -c1-20
}

if [ ! -f .env ]; then
  host="${MIGRADOR_HOST:-m-$(openssl rand -hex 4).lab.juferoga.pro}"
  cat > .env <<ENV
MIGRADOR_HOST=${host}
ACME_EMAIL=${ACME_EMAIL:-admin@juferoga.pro}
TLS_PROFILE=${TLS_PROFILE:-acme}
AUTH_PROVIDER=${AUTH_PROVIDER}
OAUTH2_PROXY_COOKIE_SECRET=$(secreto 16)
AUDIT_HASH_KEY=$(secreto 32)
MIGRADOR_DEFAULT_ROLE=${MIGRADOR_DEFAULT_ROLE:-migrador}
AUTHELIA_JWT_SECRET=$(secreto)
AUTHELIA_SESSION_SECRET=$(secreto)
AUTHELIA_STORAGE_ENCRYPTION_KEY=$(secreto)
MYSQL_PASSWORD=$(secreto 16)
MYSQL_ROOT_PASSWORD=$(secreto 16)
VALKEY_PASSWORD=$(secreto 16)
GRAFANA_ADMIN_PASSWORD=$(secreto 16)
WORKER_CONCURRENCY=2
ENV
  echo "Creado .env para https://${host}"
fi

grep -q '^OAUTH2_PROXY_COOKIE_SECRET=' .env || printf 'OAUTH2_PROXY_COOKIE_SECRET=%s\n' "$(secreto 16)" >> .env
grep -q '^AUDIT_HASH_KEY=' .env || printf 'AUDIT_HASH_KEY=%s\n' "$(secreto 32)" >> .env

faltan=0
for variable in GOOGLE_OAUTH_CLIENT_ID GOOGLE_OAUTH_CLIENT_SECRET ADMIN_EMAILS; do
  if grep -q "^${variable}=" .env; then
    continue
  fi
  if [ -n "${!variable:-}" ]; then
    printf '%s=%s\n' "$variable" "${!variable}" >> .env
  elif [ -f "$SECRETOS_GOOGLE" ] && grep -q "^${variable}=" "$SECRETOS_GOOGLE"; then
    grep "^${variable}=" "$SECRETOS_GOOGLE" | tail -1 >> .env
  else
    echo "Falta ${variable}: agregalo a ${SECRETOS_GOOGLE} o a .env" >&2
    faltan=1
  fi
done

for variable in MAILTRAP_API_TOKEN MAIL_FROM MAIL_ENABLED MAIL_DAILY_CAP DOMAIN GRAFANA_OTLP_ENDPOINT GRAFANA_INSTANCE_ID GRAFANA_OTLP_TOKEN; do
  if grep -q "^${variable}=" .env; then
    continue
  fi
  if [ -n "${!variable:-}" ]; then
    printf '%s=%s\n' "$variable" "${!variable}" >> .env
  elif [ -f "$SECRETOS_GOOGLE" ] && grep -q "^${variable}=" "$SECRETOS_GOOGLE"; then
    grep "^${variable}=" "$SECRETOS_GOOGLE" | tail -1 >> .env
  fi
done

if [ "$AUTH_PROVIDER" != "authelia" ]; then
  chmod 600 .env
  if [ "$faltan" = "0" ]; then
    echo "Login con Google listo en .env (sin imprimir secretos)."
  fi
  exit 0
fi

if [ -f secrets/users_database.yml ] && [ "${1:-}" != "--rotar" ]; then
  echo "Usuarios ya creados (usa --rotar para regenerar claves)."
  exit 0
fi

mkdir -p secrets
docker pull -q "$AUTHELIA_IMAGE" >/dev/null
host="$(grep '^MIGRADOR_HOST=' .env | cut -d= -f2)"
usuarios="secrets/users_database.yml"
credenciales="secrets/credenciales.txt"
printf 'users:\n' > "$usuarios"
printf 'URL: https://%s\n\n' "$host" > "$credenciales"

agregar() {
  local usuario="$1" grupo="$2" password digest
  password="$(clave)"
  digest="$(docker run --rm "$AUTHELIA_IMAGE" authelia crypto hash generate argon2 --password "$password" | sed -n 's/^Digest: //p')"
  cat >> "$usuarios" <<USER
  ${usuario}:
    disabled: false
    displayname: '${usuario}'
    password: '${digest}'
    groups:
      - '${grupo}'
USER
  printf '%s\t%s\t%s\n' "$usuario" "$password" "$grupo" >> "$credenciales"
}

agregar "$ADMIN" admins
for revisor in $REVISORES; do
  agregar "$revisor" revisores
done

chmod 600 "$usuarios" "$credenciales" .env
echo "Usuarios en $usuarios. Claves en $credenciales (no se suben a git)."
