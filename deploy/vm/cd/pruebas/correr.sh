#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

PRUEBAS="$(pwd)"
SCRIPT="$(cd .. && pwd)/actualizar.sh"
IDENTIDAD="https://github.com/Juferoga/l2m/.github/workflows/images.yml@refs/tags"
total=0
fallas=0

digest() {
  printf 'sha256:%s' "$(printf 'ghcr.io/juferoga/l2m-%s:%s' "$1" "$2" | sha256sum | cut -d' ' -f1)"
}

referencia() {
  printf 'ghcr.io/juferoga/l2m-%s@%s' "$1" "$(digest "$1" "$2")"
}

estado_de() {
  local version="$1" componente
  printf 'L2M_CD_TAG=v%s\n' "$version"
  for componente in api worker front; do
    printf 'L2M_IMAGEN_%s=%s\n' "${componente^^}" "$(referencia "$componente" "$version")"
  done
}

firmar() {
  local componente="$1" version="$2" tag_firma="${3:-v$2}" clase
  for clase in firma procedencia; do
    printf '%s %s %s/%s\n' "$clase" "$(referencia "$componente" "$version")" "$IDENTIDAD" "$tag_firma" >> "${FALSO_DIR}/firmas"
  done
}

firmar_todo() {
  local componente
  for componente in api worker front; do
    firmar "$componente" "$1"
  done
}

publicar() {
  printf '{"tag_name":"%s","prerelease":false,"draft":false}\n' "$1" > "${FALSO_DIR}/release.json"
  echo 200 > "${FALSO_DIR}/codigo"
}

preparar() {
  BASE="$(mktemp -d)"
  export FALSO_DIR="${BASE}/falso"
  export L2M_CD_ESTADO="${BASE}/estado"
  export L2M_CD_DIR_VM="${BASE}/vm"
  export BOOTSTRAP_ENV="${BASE}/no-existe.env"
  export L2M_CD_ESPERA=2
  export L2M_CD_INTERVALO=1
  export PATH="${PRUEBAS}/falsos:${ORIGINAL_PATH}"
  unset L2M_CD_CANAL
  mkdir -p "$FALSO_DIR" "$L2M_CD_ESTADO" "$L2M_CD_DIR_VM"
  touch "${FALSO_DIR}/firmas" "${FALSO_DIR}/compose.log" "${FALSO_DIR}/cosign.log" "${FALSO_DIR}/docker.log"
  printf 'AUTH_PROVIDER=oauth2\nMIGRADOR_HOST=prueba.local\n' > "${L2M_CD_DIR_VM}/.env"
}

correr() {
  set +e
  "$SCRIPT" > "${BASE}/salida.log" 2>&1
  CODIGO=$?
  set -e
}

afirmar() {
  local descripcion="$1"
  shift
  if ! "$@"; then
    echo "  falla: ${descripcion}"
    sed 's/^/    | /' "${BASE}/salida.log"
    touch "${BASE}/fallo"
  fi
}

contiene() {
  grep -q -- "$2" "$1"
}

no_contiene() {
  ! grep -q -- "$2" "$1"
}

iguales() {
  cmp -s "$1" "$2"
}

prueba() {
  local nombre="$1"
  total=$((total + 1))
  preparar
  if ( "$nombre" ) && [ ! -f "${BASE}/fallo" ]; then
    echo "ok - ${nombre}"
  else
    echo "FALLA - ${nombre}"
    fallas=$((fallas + 1))
  fi
  rm -rf "$BASE"
}

sin_release() {
  echo '{"message":"Not Found"}' > "${FALSO_DIR}/release.json"
  echo 404 > "${FALSO_DIR}/codigo"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra sin_release" contiene "${BASE}/salida.log" 'evento=sin_release'
  afirmar "no crea actual.env" test ! -f "${L2M_CD_ESTADO}/actual.env"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
  afirmar "consulta releases/latest" contiene "${FALSO_DIR}/curl.log" '/repos/Juferoga/l2m/releases/latest$'
}

github_caido() {
  publicar v1.1.0
  touch "${FALSO_DIR}/sin_red"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra github_inaccesible" contiene "${BASE}/salida.log" 'evento=github_inaccesible'
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

sin_cambios() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.1.0 > "${L2M_CD_ESTADO}/actual.env"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra sin_cambios" contiene "${BASE}/salida.log" 'evento=sin_cambios'
  afirmar "no llama a cosign" test ! -s "${FALSO_DIR}/cosign.log"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
  afirmar "estado.json sin_cambios" contiene "${L2M_CD_ESTADO}/estado.json" '"resultado": "sin_cambios"'
}

sin_firma() {
  publicar v1.0.0
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra firma_invalida" contiene "${BASE}/salida.log" 'evento=firma_invalida componente=api'
  afirmar "registra despliegue_rechazado" contiene "${BASE}/salida.log" 'evento=despliegue_rechazado tag=v1.0.0 rechazos=3'
  afirmar "no crea actual.env" test ! -f "${L2M_CD_ESTADO}/actual.env"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

identidad_de_otro_tag() {
  publicar v1.1.0
  firmar api 1.1.0 v1.0.9
  firmar worker 1.1.0 v1.0.9
  firmar front 1.1.0 v1.0.9
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "exige la identidad del tag" contiene "${FALSO_DIR}/cosign.log" "${IDENTIDAD}/v1.1.0$"
  afirmar "rechaza" contiene "${BASE}/salida.log" 'evento=despliegue_rechazado tag=v1.1.0 rechazos=3'
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

identidad_de_fork() {
  publicar v1.1.0
  for componente in api worker front; do
    printf 'firma %s https://github.com/atacante/l2m/.github/workflows/images.yml@refs/tags/v1.1.0\n' "$(referencia "$componente" 1.1.0)" >> "${FALSO_DIR}/firmas"
    printf 'procedencia %s https://github.com/atacante/l2m/.github/workflows/images.yml@refs/tags/v1.1.0\n' "$(referencia "$componente" 1.1.0)" >> "${FALSO_DIR}/firmas"
  done
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "rechaza" contiene "${BASE}/salida.log" 'evento=despliegue_rechazado'
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

una_de_tres_sin_firma() {
  publicar v1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  cp "${L2M_CD_ESTADO}/actual.env" "${BASE}/esperado.env"
  firmar api 1.1.0
  firmar front 1.1.0
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "verifica api" contiene "${BASE}/salida.log" 'evento=verificado componente=api'
  afirmar "rechaza worker" contiene "${BASE}/salida.log" 'evento=firma_invalida componente=worker'
  afirmar "rechaza el release" contiene "${BASE}/salida.log" 'rechazos=1'
  afirmar "actual.env intacto" iguales "${L2M_CD_ESTADO}/actual.env" "${BASE}/esperado.env"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

una_de_tres_sin_procedencia() {
  publicar v1.1.0
  firmar_todo 1.1.0
  grep -v "^procedencia $(referencia front 1.1.0) " "${FALSO_DIR}/firmas" > "${FALSO_DIR}/firmas.tmp"
  mv "${FALSO_DIR}/firmas.tmp" "${FALSO_DIR}/firmas"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra procedencia_invalida" contiene "${BASE}/salida.log" 'evento=procedencia_invalida componente=front'
  afirmar "no crea actual.env" test ! -f "${L2M_CD_ESTADO}/actual.env"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

digest_ausente() {
  publicar v1.1.0
  firmar_todo 1.1.0
  echo 'ghcr.io/juferoga/l2m-worker:1.1.0' > "${FALSO_DIR}/ausentes"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra digest_no_resuelto" contiene "${BASE}/salida.log" 'evento=digest_no_resuelto componente=worker'
  afirmar "no llama a cosign" test ! -s "${FALSO_DIR}/cosign.log"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

tag_invalido() {
  publicar 'v1.1.0;reboot'
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra tag_invalido" contiene "${BASE}/salida.log" 'evento=tag_invalido'
  afirmar "no resuelve digests" no_contiene "${FALSO_DIR}/docker.log" 'imagetools'
}

camino_feliz() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  cp "${L2M_CD_ESTADO}/actual.env" "${BASE}/anterior.env"
  estado_de 1.1.0 > "${BASE}/esperado.env"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra desplegado" contiene "${BASE}/salida.log" 'evento=desplegado tag=v1.1.0'
  afirmar "actual.env con los digests" iguales "${L2M_CD_ESTADO}/actual.env" "${BASE}/esperado.env"
  afirmar "anterior.env es el estado previo" iguales "${L2M_CD_ESTADO}/anterior.env" "${BASE}/anterior.env"
  afirmar "pull por digest" contiene "${FALSO_DIR}/compose.log" "^pull $(referencia api 1.1.0) $(referencia worker 1.1.0) $(referencia front 1.1.0)$"
  afirmar "up por digest" contiene "${FALSO_DIR}/compose.log" "^up $(referencia api 1.1.0) "
  afirmar "seis verificaciones" test "$(wc -l < "${FALSO_DIR}/cosign.log")" = 6
  afirmar "solo despliega por digest" no_contiene "${FALSO_DIR}/compose.log" ':1.1.0'
  afirmar "estado.json desplegado" contiene "${L2M_CD_ESTADO}/estado.json" '"resultado": "desplegado"'
}

descarga_fallida() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  cp "${L2M_CD_ESTADO}/actual.env" "${BASE}/previo.env"
  touch "${FALSO_DIR}/pull_falla"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra descarga_fallida" contiene "${BASE}/salida.log" 'evento=descarga_fallida tag=v1.1.0'
  afirmar "actual.env intacto" iguales "${L2M_CD_ESTADO}/actual.env" "${BASE}/previo.env"
  afirmar "no lo marca como fallido" test ! -f "${L2M_CD_ESTADO}/fallido.env"
  afirmar "no levanta nada" no_contiene "${FALSO_DIR}/compose.log" '^up '
}

primer_despliegue() {
  publicar v1.1.0
  firmar_todo 1.1.0
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "sin anterior.env" test ! -f "${L2M_CD_ESTADO}/anterior.env"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra sin_cambios" contiene "${BASE}/salida.log" 'evento=sin_cambios'
}

canal_prerelease() {
  export L2M_CD_CANAL=prerelease
  printf '[{"tag_name":"v1.2.0-rc.1","draft":true},{"tag_name":"v1.1.0-rc.1","prerelease":true,"draft":false},{"tag_name":"v1.0.0","draft":false}]\n' > "${FALSO_DIR}/release.json"
  echo 200 > "${FALSO_DIR}/codigo"
  firmar_todo 1.1.0-rc.1
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "consulta la lista" contiene "${FALSO_DIR}/curl.log" '/releases?per_page=20$'
  afirmar "ignora borradores" contiene "${BASE}/salida.log" 'evento=desplegado tag=v1.1.0-rc.1'
  afirmar "usa el digest del rc" contiene "${L2M_CD_ESTADO}/actual.env" "$(referencia api 1.1.0-rc.1)"
}

salud_fallida_revierte() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  cp "${L2M_CD_ESTADO}/actual.env" "${BASE}/previo.env"
  cp "${L2M_CD_ESTADO}/actual.env" "${FALSO_DIR}/corriendo.env"
  referencia api 1.1.0 > "${FALSO_DIR}/enfermas"
  echo >> "${FALSO_DIR}/enfermas"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra salud_fallida" contiene "${BASE}/salida.log" 'evento=salud_fallida tag=v1.1.0'
  afirmar "registra revertido" contiene "${BASE}/salida.log" 'evento=revertido tag=v1.1.0 restaurado=v1.0.9'
  afirmar "actual.env restaurado" iguales "${L2M_CD_ESTADO}/actual.env" "${BASE}/previo.env"
  afirmar "anterior.env intacto" iguales "${L2M_CD_ESTADO}/anterior.env" "${BASE}/previo.env"
  afirmar "corre lo anterior" contiene "${FALSO_DIR}/corriendo.env" "$(referencia api 1.0.9)"
  afirmar "ultimo up es lo anterior" test "$(tail -n 1 "${FALSO_DIR}/compose.log")" = "up $(referencia api 1.0.9) $(referencia worker 1.0.9) $(referencia front 1.0.9)"
  afirmar "guarda fallido.env" contiene "${L2M_CD_ESTADO}/fallido.env" "$(referencia api 1.1.0)"
  afirmar ".env con lo anterior" contiene "${L2M_CD_DIR_VM}/.env" "^L2M_IMAGEN_API=$(referencia api 1.0.9)$"
  : > "${FALSO_DIR}/compose.log"
  correr
  afirmar "no reintenta el fallido" contiene "${BASE}/salida.log" 'evento=release_fallido_omitido tag=v1.1.0'
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

salud_fallida_sin_anterior() {
  publicar v1.1.0
  firmar_todo 1.1.0
  referencia api 1.1.0 > "${FALSO_DIR}/enfermas"
  echo >> "${FALSO_DIR}/enfermas"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "vuelve a las imagenes locales" contiene "${BASE}/salida.log" 'evento=revertido tag=v1.1.0 restaurado=local'
  afirmar "sin actual.env" test ! -f "${L2M_CD_ESTADO}/actual.env"
  afirmar "ultimo up local" test "$(tail -n 1 "${FALSO_DIR}/compose.log")" = "up local local local"
}

salud_fallida_sin_anterior_respeta_env() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.0 | grep '^L2M_IMAGEN_' >> "${L2M_CD_DIR_VM}/.env"
  cp "${L2M_CD_DIR_VM}/.env" "${BASE}/previo.env"
  referencia api 1.1.0 > "${FALSO_DIR}/enfermas"
  echo >> "${FALSO_DIR}/enfermas"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra revertido" contiene "${BASE}/salida.log" 'evento=revertido tag=v1.1.0 restaurado=local'
  afirmar ".env como estaba" iguales "${L2M_CD_DIR_VM}/.env" "${BASE}/previo.env"
  afirmar "ultimo up con los digests de .env" test "$(tail -n 1 "${FALSO_DIR}/compose.log")" = "up $(referencia api 1.0.0) $(referencia worker 1.0.0) $(referencia front 1.0.0)"
}

env_sincronizado() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  printf 'AUTH_PROVIDER=oauth2\nL2M_IMAGEN_API=%s\nMIGRADOR_HOST=prueba.local\n' "$(referencia api 1.0.0)" > "${L2M_CD_DIR_VM}/.env"
  chmod 600 "${L2M_CD_DIR_VM}/.env"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra env_sincronizado" contiene "${BASE}/salida.log" 'evento=env_sincronizado'
  local componente
  for componente in api worker front; do
    afirmar ".env con ${componente} del release" contiene "${L2M_CD_DIR_VM}/.env" "^L2M_IMAGEN_${componente^^}=$(referencia "$componente" 1.1.0)$"
    afirmar "una sola linea de ${componente}" test "$(grep -c "^L2M_IMAGEN_${componente^^}=" "${L2M_CD_DIR_VM}/.env")" = 1
  done
  afirmar "conserva AUTH_PROVIDER" contiene "${L2M_CD_DIR_VM}/.env" '^AUTH_PROVIDER=oauth2$'
  afirmar "conserva MIGRADOR_HOST" contiene "${L2M_CD_DIR_VM}/.env" '^MIGRADOR_HOST=prueba.local$'
  afirmar "conserva los permisos" test "$(stat -c %a "${L2M_CD_DIR_VM}/.env")" = 600
  afirmar "sin temporales" test -z "$(find "$L2M_CD_DIR_VM" -name '.env.*')"
  : > "${FALSO_DIR}/compose.log"
  (cd "$L2M_CD_DIR_VM" && docker compose -f docker-compose.yml up -d api)
  afirmar "recrear a mano usa el release vigente" contiene "${FALSO_DIR}/compose.log" "^up $(referencia api 1.1.0) "
}

env_viejo_sin_cambios() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.1.0 > "${L2M_CD_ESTADO}/actual.env"
  estado_de 1.1.0-rc.1 | grep '^L2M_IMAGEN_' >> "${L2M_CD_DIR_VM}/.env"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra sin_cambios" contiene "${BASE}/salida.log" 'evento=sin_cambios'
  afirmar "registra env_sincronizado" contiene "${BASE}/salida.log" 'evento=env_sincronizado'
  afirmar ".env con el release vigente" contiene "${L2M_CD_DIR_VM}/.env" "^L2M_IMAGEN_API=$(referencia api 1.1.0)$"
  afirmar "sin el rc" no_contiene "${L2M_CD_DIR_VM}/.env" "$(referencia api 1.1.0-rc.1)"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
  correr
  afirmar "no reescribe si ya coincide" no_contiene "${BASE}/salida.log" 'evento=env_sincronizado'
}

env_no_escribible() {
  publicar v1.1.0
  firmar_todo 1.1.0
  chmod 555 "$L2M_CD_DIR_VM"
  correr
  chmod 755 "$L2M_CD_DIR_VM"
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra env_no_escribible" contiene "${BASE}/salida.log" 'evento=env_no_escribible'
  afirmar "despliega igual" contiene "${BASE}/salida.log" 'evento=desplegado tag=v1.1.0'
}

concurrencia() {
  publicar v1.1.0
  firmar_todo 1.1.0
  flock "${L2M_CD_ESTADO}/cd.lock" sleep 3 &
  local bloqueo=$!
  sleep 0.5
  correr
  wait "$bloqueo"
  afirmar "sale con 75" test "$CODIGO" = 75
  afirmar "registra ocupado" contiene "${BASE}/salida.log" 'evento=ocupado'
  afirmar "no consulta github" test ! -f "${FALSO_DIR}/curl.log"
  afirmar "no toca compose" test ! -s "${FALSO_DIR}/compose.log"
}

sin_configuracion() {
  publicar v1.1.0
  rm "${L2M_CD_DIR_VM}/.env"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra sin_configuracion" contiene "${BASE}/salida.log" 'evento=sin_configuracion'
  afirmar "no consulta github" test ! -f "${FALSO_DIR}/curl.log"
}

preparar_migracion() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  cp "${L2M_CD_ESTADO}/actual.env" "${FALSO_DIR}/corriendo.env"
  echo 9 > "${FALSO_DIR}/esquema"
  printf '%s 10\n' "$(referencia api 1.1.0)" > "${FALSO_DIR}/migraciones"
  referencia api 1.1.0 > "${FALSO_DIR}/enfermas"
  echo >> "${FALSO_DIR}/enfermas"
}

migracion_tolerada_revierte() {
  preparar_migracion
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "respalda antes de desplegar" contiene "${BASE}/salida.log" 'evento=respaldo esquema=9'
  afirmar "guarda el respaldo" test -s "${L2M_CD_ESTADO}/respaldo.sql.gz"
  afirmar "la migracion corrio" test "$(cat "${FALSO_DIR}/esquema")" = 10
  afirmar "revierte sin restaurar" contiene "${BASE}/salida.log" 'evento=revertido tag=v1.1.0 restaurado=v1.0.9$'
  afirmar "no restaura el respaldo" no_contiene "${BASE}/salida.log" 'evento=restaurando_respaldo'
  afirmar "no toca la base" test ! -f "${FALSO_DIR}/restaurado"
}

migracion_intolerante_restaura() {
  preparar_migracion
  printf '%s 9\n' "$(referencia api 1.0.9)" > "${FALSO_DIR}/intolerantes"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra restaurando_respaldo" contiene "${BASE}/salida.log" 'evento=restaurando_respaldo tag=v1.1.0 esquema_antes=9 esquema_despues=10'
  afirmar "detiene api y worker" contiene "${FALSO_DIR}/compose.log" '^stop api worker$'
  afirmar "restaura el esquema" test "$(cat "${FALSO_DIR}/esquema")" = 9
  afirmar "revierte con respaldo" contiene "${BASE}/salida.log" 'evento=revertido tag=v1.1.0 restaurado=v1.0.9 respaldo=restaurado'
  afirmar "ultimo up es lo anterior" test "$(tail -n 1 "${FALSO_DIR}/compose.log")" = "up $(referencia api 1.0.9) $(referencia worker 1.0.9) $(referencia front 1.0.9)"
  afirmar "guarda fallido.env" contiene "${L2M_CD_ESTADO}/fallido.env" "$(referencia api 1.1.0)"
}

salud_fallida_sin_migracion_no_restaura() {
  publicar v1.1.0
  firmar_todo 1.1.0
  estado_de 1.0.9 > "${L2M_CD_ESTADO}/actual.env"
  printf '%s\n%s\n' "$(referencia api 1.1.0)" "$(referencia api 1.0.9)" > "${FALSO_DIR}/enfermas"
  correr
  afirmar "sale con 1" test "$CODIGO" = 1
  afirmar "registra reversion_fallida" contiene "${BASE}/salida.log" 'evento=reversion_fallida tag=v1.1.0'
  afirmar "no restaura sin cambio de esquema" no_contiene "${BASE}/salida.log" 'evento=restaurando_respaldo'
  afirmar "no toca la base" test ! -f "${FALSO_DIR}/restaurado"
}

sin_mysql_despliega() {
  publicar v1.1.0
  firmar_todo 1.1.0
  touch "${FALSO_DIR}/sin_mysql"
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra respaldo_omitido" contiene "${BASE}/salida.log" 'evento=respaldo_omitido esquema=desconocido'
  afirmar "sin respaldo" test ! -f "${L2M_CD_ESTADO}/respaldo.sql.gz"
  afirmar "despliega" contiene "${BASE}/salida.log" 'evento=desplegado tag=v1.1.0'
}

heatwave_sin_respaldo() {
  export USE_HEATWAVE=true
  publicar v1.1.0
  firmar_todo 1.1.0
  correr
  afirmar "sale con 0" test "$CODIGO" = 0
  afirmar "registra respaldo_omitido" contiene "${BASE}/salida.log" 'evento=respaldo_omitido'
  afirmar "no usa el mysql local" no_contiene "${FALSO_DIR}/docker.log" 'exec -T mysql'
}

ORIGINAL_PATH="$PATH"
for nombre in migracion_tolerada_revierte migracion_intolerante_restaura salud_fallida_sin_migracion_no_restaura \
  sin_mysql_despliega heatwave_sin_respaldo \
  sin_release github_caido sin_cambios sin_firma identidad_de_otro_tag identidad_de_fork \
  una_de_tres_sin_firma una_de_tres_sin_procedencia digest_ausente tag_invalido camino_feliz \
  descarga_fallida primer_despliegue canal_prerelease salud_fallida_revierte salud_fallida_sin_anterior concurrencia \
  sin_configuracion salud_fallida_sin_anterior_respeta_env env_sincronizado env_viejo_sin_cambios env_no_escribible; do
  prueba "$nombre"
done

echo "${total} pruebas, ${fallas} fallas"
[ "$fallas" = 0 ]
