#!/usr/bin/env bash
set -uo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
ESCENARIO="${1:?uso: run.sh <escenario> <etiqueta> <base_url>}"
ETIQUETA="${2:?}"
BASE="${3:?}"
SERVIDOR="${SERVIDOR:?define SERVIDOR con el host SSH del servidor de pruebas}"
GENERADOR="${GENERADOR:?define GENERADOR con el host SSH del generador de carga}"
PROYECTO="${PROYECTO:-l2mload}"
MYSQL="${MYSQL:-}"
LIMITE_TEMP="${LIMITE_TEMP:-90}"
INTERVALO="${INTERVALO:-3}"
OUT="$AQUI/out"
REMOTO="l2m-k6"
RUN_ID="$(printf '%x' $(( $(date +%s) - 1700000000 )))"

mkdir -p "$OUT"
for sufijo in .json .log .abortado -meta.json -servidor-pruebas.csv -generador-carga.csv -api-antes.txt -api-despues.txt -servidor.tsv -servidor-proyectos.tsv -resumen.json; do
  rm -f "$OUT/$ETIQUETA$sufijo"
done

ENV_K6=""
for v in VUS DURACION RAMPA MESETA PETICIONES SOSTENIDO UMBRAL_E2E_P99; do
  if [ -n "${!v:-}" ]; then
    ENV_K6="$ENV_K6 -e $v=${!v}"
  fi
done

metricas() {
  ssh "$GENERADOR" "curl -s -m 10 $BASE/q/metrics | grep -E '^http_server_requests_seconds_(count|sum)'" > "$1" || true
}

consulta() {
  ssh "$SERVIDOR" "docker exec $MYSQL mysql -umigrador -pmigrador migrador -N -e \"$1\" 2>/dev/null"
}

vigilar() {
  while true; do
    sleep "$INTERVALO"
    t="$(grep ',host,' "$OUT/$ETIQUETA-servidor-pruebas.csv" 2>/dev/null | tail -1 | cut -d, -f5)"
    if [ -n "$t" ] && awk -v t="$t" -v l="$LIMITE_TEMP" 'BEGIN{exit !(t>l)}'; then
      echo "ABORTADO: servidor de pruebas a ${t} C (limite ${LIMITE_TEMP})" | tee "$OUT/$ETIQUETA.abortado"
      ssh "$GENERADOR" "docker kill $REMOTO" >/dev/null 2>&1
      return
    fi
  done
}

ssh "$SERVIDOR" bash -s -- "$INTERVALO" "$PROYECTO" < "$AQUI/monitor_host.sh" > "$OUT/$ETIQUETA-servidor-pruebas.csv" 2>/dev/null &
MSERVIDOR=$!
ssh "$GENERADOR" bash -s -- "$INTERVALO" < "$AQUI/monitor_host.sh" > "$OUT/$ETIQUETA-generador-carga.csv" 2>/dev/null &
MGENERADOR=$!
vigilar &
VIG=$!
limpiar() {
  kill $MSERVIDOR $MGENERADOR $VIG 2>/dev/null
  ssh "$SERVIDOR" "pkill -f '[p]ing -i 0.2 -q -c 6000'" 2>/dev/null
  ssh "$GENERADOR" "pkill -f '[p]ing -i 0.2 -q -c 6000'" 2>/dev/null
}
trap limpiar EXIT

if [ -n "$MYSQL" ]; then
  DESDE="$(consulta "SELECT DATE_FORMAT(UTC_TIMESTAMP(3), '%Y-%m-%d %H:%i:%s.%f')")"
fi
metricas "$OUT/$ETIQUETA-api-antes.txt"
sleep "$INTERVALO"

INICIO="$(date +%s)"
ssh "$GENERADOR" "docker run --rm --name $REMOTO --network host --user \$(id -u):\$(id -g) -v \$HOME/l2m-k6:/work -w /work -e BASE_URL=$BASE -e RUN_ID=$RUN_ID$ENV_K6 grafana/k6 run --quiet --summary-export /work/out/$ETIQUETA.json /work/$ESCENARIO.js" 2>&1 | tee "$OUT/$ETIQUETA.log"
CODIGO="${PIPESTATUS[0]}"
FIN="$(date +%s)"

sleep "$INTERVALO"
metricas "$OUT/$ETIQUETA-api-despues.txt"
if [ -n "$MYSQL" ]; then
  sleep 3
  consulta "SELECT TIMESTAMPDIFF(MICROSECOND, created_at, finished_at)/1000, TIMESTAMPDIFF(MICROSECOND, '1970-01-01', finished_at)/1000000, status, cache_hit FROM migration_job WHERE created_at >= '$DESDE' AND finished_at IS NOT NULL" > "$OUT/$ETIQUETA-servidor.tsv"
  consulta "SELECT TIMESTAMPDIFF(MICROSECOND, created_at, finished_at)/1000, TIMESTAMPDIFF(MICROSECOND, '1970-01-01', finished_at)/1000000, status, cache_hit FROM project_job WHERE created_at >= '$DESDE' AND finished_at IS NOT NULL" > "$OUT/$ETIQUETA-servidor-proyectos.tsv"
fi

scp -q "$GENERADOR:l2m-k6/out/$ETIQUETA.json" "$OUT/$ETIQUETA.json" 2>/dev/null || echo "sin resumen k6 para $ETIQUETA"
echo "{\"inicio\": $INICIO, \"fin\": $FIN, \"codigoK6\": $CODIGO, \"base\": \"$BASE\", \"escenario\": \"$ESCENARIO\", \"proyecto\": \"$PROYECTO\"}" > "$OUT/$ETIQUETA-meta.json"
python3 "$AQUI/resumir.py" "$ETIQUETA"
exit "$CODIGO"
