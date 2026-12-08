#!/usr/bin/env bash
set -euo pipefail

REPO="Juferoga/l2m"
REGISTRO="ghcr.io/juferoga"
IDENTIDAD_BASE="https://github.com/${REPO}/.github/workflows/images.yml@refs/tags/"
EMISOR="https://token.actions.githubusercontent.com"
COMPONENTES=(api worker front)

CONFIG="${BOOTSTRAP_ENV:-/etc/migrador/bootstrap.env}"
if [ -f "$CONFIG" ]; then
  set -a
  . "$CONFIG"
  set +a
fi

CANAL="${L2M_CD_CANAL:-estable}"
ESTADO="${L2M_CD_ESTADO:-/var/lib/l2m-cd}"
DIR_VM="${L2M_CD_DIR_VM:-$(cd "$(dirname "$0")/.." && pwd)}"
ESPERA="${L2M_CD_ESPERA:-300}"
INTERVALO="${L2M_CD_INTERVALO:-5}"
ACTUAL="${ESTADO}/actual.env"
ANTERIOR="${ESTADO}/anterior.env"
FALLIDO="${ESTADO}/fallido.env"
RESPALDO="${ESTADO}/respaldo.sql.gz"
TAG=""

registro() {
  local nivel="$1" evento="$2"
  shift 2
  printf 'nivel=%s evento=%s' "$nivel" "$evento"
  if [ "$#" -gt 0 ]; then
    printf ' %s' "$@"
  fi
  printf '\n'
}

terminar() {
  local resultado="$1" codigo="$2"
  jq -n --arg resultado "$resultado" --arg tag "$TAG" --arg fecha "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    '{fecha: $fecha, resultado: $resultado, tag: $tag}' > "${ESTADO}/estado.json.tmp" \
    && mv "${ESTADO}/estado.json.tmp" "${ESTADO}/estado.json"
  exit "$codigo"
}

umask 027
mkdir -p "$ESTADO"
exec 9>"${ESTADO}/cd.lock"
if ! flock -n 9; then
  registro warn ocupado motivo=otra_ejecucion_en_curso
  exit 75
fi

TEMPORAL="$(mktemp -d)"
trap 'rm -rf "$TEMPORAL"' EXIT

if [ ! -f "${DIR_VM}/.env" ]; then
  registro warn sin_configuracion archivo="${DIR_VM}/.env"
  terminar sin_configuracion 0
fi

imagenes() {
  grep '^L2M_IMAGEN_' "$1" | sort
}

sincronizar_env() {
  local fuente="$1" destino="${DIR_VM}/.env" nuevo
  if [ "$(imagenes "$destino")" = "$(imagenes "$fuente")" ]; then
    return 0
  fi
  if ! nuevo="$(mktemp "${DIR_VM}/.env.XXXXXX" 2>/dev/null)"; then
    registro warn env_no_escribible archivo="$destino"
    return 0
  fi
  if awk -v fuente="$fuente" '
    BEGIN {
      while ((getline linea < fuente) > 0) {
        if (linea ~ /^L2M_IMAGEN_[A-Z]+=/) {
          clave = substr(linea, 1, index(linea, "=") - 1)
          valor[clave] = linea
          orden[++n] = clave
        }
      }
    }
    /^L2M_IMAGEN_[A-Z]+=/ {
      clave = substr($0, 1, index($0, "=") - 1)
      if ((clave in valor) && !(clave in escrita)) {
        print valor[clave]
        escrita[clave] = 1
      }
      next
    }
    { print }
    END {
      for (i = 1; i <= n; i++) {
        if (!(orden[i] in escrita)) {
          print valor[orden[i]]
        }
      }
    }
  ' "$destino" > "$nuevo" \
    && chmod --reference="$destino" "$nuevo" \
    && chown --reference="$destino" "$nuevo" \
    && mv -f "$nuevo" "$destino"; then
    registro info env_sincronizado archivo="$destino"
  else
    rm -f "$nuevo"
    registro warn env_no_escribible archivo="$destino"
  fi
}

if [ -f "$ACTUAL" ]; then
  sincronizar_env "$ACTUAL"
fi

consultar() {
  curl -sS --proto '=https' --max-time 20 \
    -H 'Accept: application/vnd.github+json' \
    -o "$2" -w '%{http_code}' "$1"
}

case "$CANAL" in
  estable)
    url="https://api.github.com/repos/${REPO}/releases/latest"
    filtro='.tag_name // empty'
    ;;
  prerelease)
    url="https://api.github.com/repos/${REPO}/releases?per_page=20"
    filtro='[.[] | select(.draft | not)][0].tag_name // empty'
    ;;
  *)
    registro error canal_invalido canal="$CANAL"
    terminar error 2
    ;;
esac

if ! codigo="$(consultar "$url" "${TEMPORAL}/release.json")"; then
  registro error github_inaccesible url="$url"
  terminar error 1
fi
if [ "$codigo" = "404" ]; then
  registro info sin_release canal="$CANAL"
  terminar sin_release 0
fi
if [ "$codigo" != "200" ]; then
  registro error github_respuesta codigo="$codigo"
  terminar error 1
fi
TAG="$(jq -r "$filtro" "${TEMPORAL}/release.json" 2>/dev/null || true)"
if [ -z "$TAG" ]; then
  registro info sin_release canal="$CANAL"
  terminar sin_release 0
fi
if ! [[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  registro error tag_invalido
  TAG=""
  terminar error 1
fi
version="${TAG#v}"
registro info release tag="$TAG" canal="$CANAL"

printf 'L2M_CD_TAG=%s\n' "$TAG" > "${TEMPORAL}/nuevo.env"
for componente in "${COMPONENTES[@]}"; do
  digest="$(docker buildx imagetools inspect "${REGISTRO}/l2m-${componente}:${version}" --format '{{json .Manifest}}' 2>/dev/null | jq -r '.digest // empty' || true)"
  if ! [[ "$digest" =~ ^sha256:[0-9a-f]{64}$ ]]; then
    registro error digest_no_resuelto componente="$componente" tag="$TAG"
    terminar rechazado 1
  fi
  printf 'L2M_IMAGEN_%s=%s/l2m-%s@%s\n' "${componente^^}" "$REGISTRO" "$componente" "$digest" >> "${TEMPORAL}/nuevo.env"
done

if [ -f "$ACTUAL" ] && [ "$(imagenes "$ACTUAL")" = "$(imagenes "${TEMPORAL}/nuevo.env")" ]; then
  registro info sin_cambios tag="$TAG"
  terminar sin_cambios 0
fi
if [ -f "$FALLIDO" ] && [ "$(imagenes "$FALLIDO")" = "$(imagenes "${TEMPORAL}/nuevo.env")" ]; then
  registro warn release_fallido_omitido tag="$TAG"
  terminar omitido 0
fi

identidad="${IDENTIDAD_BASE}${TAG}"
rechazos=0
while IFS='=' read -r variable referencia; do
  componente="${variable#L2M_IMAGEN_}"
  componente="${componente,,}"
  if ! cosign verify --certificate-identity "$identidad" --certificate-oidc-issuer "$EMISOR" \
    "$referencia" > "${TEMPORAL}/firma-${componente}.log" 2>&1; then
    registro error firma_invalida componente="$componente" referencia="$referencia" \
      detalle="\"$(tail -n 1 "${TEMPORAL}/firma-${componente}.log" | tr -d '"')\""
    rechazos=$((rechazos + 1))
    continue
  fi
  if ! cosign verify-attestation --type slsaprovenance1 \
    --certificate-identity "$identidad" --certificate-oidc-issuer "$EMISOR" \
    "$referencia" > "${TEMPORAL}/procedencia-${componente}.log" 2>&1; then
    registro error procedencia_invalida componente="$componente" referencia="$referencia" \
      detalle="\"$(tail -n 1 "${TEMPORAL}/procedencia-${componente}.log" | tr -d '"')\""
    rechazos=$((rechazos + 1))
    continue
  fi
  registro info verificado componente="$componente" referencia="$referencia"
done < <(grep '^L2M_IMAGEN_' "${TEMPORAL}/nuevo.env")

if [ "$rechazos" -gt 0 ]; then
  registro error despliegue_rechazado tag="$TAG" rechazos="$rechazos"
  terminar rechazado 1
fi

compose=(docker compose -f docker-compose.yml)
if [ "${USE_HEATWAVE:-false}" = "true" ]; then
  compose+=(-f docker-compose.heatwave.yml)
fi
if grep -q '^AUTH_PROVIDER=authelia$' "${DIR_VM}/.env"; then
  compose+=(--profile authelia)
fi

componer() {
  local archivo="$1"
  shift
  (
    unset L2M_IMAGEN_API L2M_IMAGEN_WORKER L2M_IMAGEN_FRONT
    if [ -n "$archivo" ]; then
      set -a
      . "$archivo"
      set +a
    fi
    cd "$DIR_VM"
    "${compose[@]}" "$@" "${COMPONENTES[@]}"
  )
}

saludable() {
  local esperadas="{}"
  if [ -n "$1" ]; then
    esperadas="$(grep '^L2M_IMAGEN_' "$1" | jq -R -n '[inputs | capture("^L2M_IMAGEN_(?<k>[A-Z]+)=(?<v>.+)$") | {key: (.k | ascii_downcase), value: .v}] | from_entries')"
  fi
  (
    cd "$DIR_VM"
    componer "" ps --format json \
      | jq -e -s --argjson esperadas "$esperadas" \
        'flatten | length == 3 and all(.State == "running" and (.Health == "" or .Health == "healthy") and ($esperadas[.Service] == null or $esperadas[.Service] == .Image))' > /dev/null \
      && "${compose[@]}" exec -T front wget -q -T 5 -O - http://127.0.0.1:8080/health \
        | jq -e '.status == "ok" and .db == true and .cache == true and .workers >= 1' > /dev/null
  )
}

esperar_salud() {
  local limite=$((SECONDS + ESPERA))
  while [ "$SECONDS" -lt "$limite" ]; do
    if saludable "$1" 2>/dev/null; then
      return 0
    fi
    sleep "$INTERVALO"
  done
  return 1
}

mysql_local() {
  if [ "${USE_HEATWAVE:-false}" = "true" ]; then
    return 1
  fi
  (
    cd "$DIR_VM"
    "${compose[@]}" exec -T mysql sh -c "MYSQL_PWD=\"\$MYSQL_ROOT_PASSWORD\" exec $1"
  )
}

esquema() {
  local version
  version="$(mysql_local "mysql -uroot -N -B -e 'SELECT COALESCE(MAX(installed_rank), 0) FROM migrador.flyway_schema_history'" 2>/dev/null || true)"
  if [[ "$version" =~ ^[0-9]+$ ]]; then
    printf '%s' "$version"
  fi
}

esquema_antes="$(esquema)"
if [ -n "$esquema_antes" ] \
  && mysql_local "mysqldump -uroot --single-transaction --routines --triggers --events --no-tablespaces --set-gtid-purged=OFF --add-drop-database --databases migrador" \
    2> "${TEMPORAL}/respaldo.log" | gzip > "${RESPALDO}.tmp"; then
  mv "${RESPALDO}.tmp" "$RESPALDO"
  registro info respaldo esquema="$esquema_antes" archivo="$RESPALDO"
else
  rm -f "${RESPALDO}.tmp" "$RESPALDO"
  registro warn respaldo_omitido esquema="${esquema_antes:-desconocido}"
fi

if ! componer "${TEMPORAL}/nuevo.env" pull --quiet; then
  registro error descarga_fallida tag="$TAG"
  terminar error 1
fi

grep '^L2M_IMAGEN_' "${DIR_VM}/.env" > "${TEMPORAL}/env-previo.env" || true
if [ -f "$ACTUAL" ]; then
  cp "$ACTUAL" "$ANTERIOR"
else
  rm -f "$ANTERIOR"
fi
cp "${TEMPORAL}/nuevo.env" "${ACTUAL}.tmp"
mv "${ACTUAL}.tmp" "$ACTUAL"
sincronizar_env "$ACTUAL"
registro info desplegando tag="$TAG"

if componer "$ACTUAL" up -d && esperar_salud "$ACTUAL"; then
  rm -f "$FALLIDO"
  registro info desplegado tag="$TAG"
  terminar desplegado 0
fi

registro error salud_fallida tag="$TAG" espera="$ESPERA"
mv "$ACTUAL" "$FALLIDO"
if [ -f "$ANTERIOR" ]; then
  cp "$ANTERIOR" "$ACTUAL"
  restaurar="$ACTUAL"
  previo="$(grep '^L2M_CD_TAG=' "$ANTERIOR" | cut -d= -f2)"
  sincronizar_env "$ACTUAL"
else
  restaurar=""
  previo="local"
  sincronizar_env "${TEMPORAL}/env-previo.env"
fi
if componer "$restaurar" up -d && esperar_salud "$restaurar"; then
  registro warn revertido tag="$TAG" restaurado="$previo"
  terminar revertido 1
fi
esquema_despues="$(esquema)"
if [ -f "$RESPALDO" ] && [ -n "$esquema_despues" ] && [ "$esquema_despues" != "$esquema_antes" ]; then
  registro warn restaurando_respaldo tag="$TAG" esquema_antes="$esquema_antes" esquema_despues="$esquema_despues"
  if (cd "$DIR_VM" && "${compose[@]}" stop api worker) > /dev/null 2>&1 \
    && gzip -dc "$RESPALDO" | mysql_local "mysql -uroot" \
    && componer "$restaurar" up -d && esperar_salud "$restaurar"; then
    registro warn revertido tag="$TAG" restaurado="$previo" respaldo=restaurado
    terminar revertido 1
  fi
fi
registro error reversion_fallida tag="$TAG" restaurado="$previo"
terminar reversion_fallida 1
