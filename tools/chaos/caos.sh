#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
TOTAL="${TOTAL:-200}"
API="${API:-http://127.0.0.1:38080}"
OUT="${OUT:-$HERE/out}"
KEEP="${KEEP:-0}"
DC=(docker compose -p l2mrobust -f "$HERE/docker-compose.yml")

mkdir -p "$OUT"
log() { printf '[%s] %s\n' "$(date +%H:%M:%S)" "$*" | tee -a "$OUT/caos.log"; }
sql() { "${DC[@]}" exec -T mysql mysql -N -umigrador -pmigrador migrador -e "$1" 2>/dev/null; }
wait_api() {
  for _ in $(seq 1 120); do
    if curl -fsS "$API/health" >/dev/null 2>&1 || curl -sS "$API/health" 2>/dev/null | grep -q '"db"'; then return 0; fi
    sleep 1
  done
  log "el API no respondió"; return 1
}
count_lines() { [ -f "$1" ] && wc -l < "$1" | tr -d ' ' || echo 0; }

: > "$OUT/caos.log"; : > "$OUT/aceptados-extra.txt"
log "levantando el stack l2mrobust"
"${DC[@]}" up -d --build mysql valkey api worker >>"$OUT/caos.log" 2>&1
wait_api
sleep 5
log "API listo; enviando $TOTAL trabajos"

python3 "$HERE/carga.py" --api "$API" --total "$TOTAL" --accepted "$OUT/aceptados.txt" --stats "$OUT/carga.json" \
  > "$OUT/carga.out" 2>&1 &
LOAD=$!

until [ "$(count_lines "$OUT/aceptados.txt")" -ge $((TOTAL / 3)) ]; do sleep 0.2; done
log "aceptados $(count_lines "$OUT/aceptados.txt"); docker kill del API"
docker kill l2mrobust-api-1 >/dev/null
sleep 4
log "reiniciando el API"
"${DC[@]}" start api >/dev/null 2>&1
wait_api
log "API de vuelta; aceptados hasta ahora $(count_lines "$OUT/aceptados.txt")"

OPEN_SQL="SELECT (SELECT COUNT(*) FROM migration_job WHERE status IN ('queued','running')) + (SELECT COUNT(*) FROM project_job WHERE status IN ('queued','running'))"
RUNNING_SQL="SELECT (SELECT COUNT(*) FROM migration_job WHERE status='running') + (SELECT COUNT(*) FROM project_job WHERE status='running')"
DONE_SQL="SELECT (SELECT COUNT(*) FROM migration_job WHERE status IN ('done','failed')) + (SELECT COUNT(*) FROM project_job WHERE status IN ('done','failed'))"
until [ "$(sql "$RUNNING_SQL")" -ge 2 ] && [ "$(sql "$DONE_SQL")" -ge 20 ]; do sleep 0.2; done
log "a mitad del procesamiento: terminados $(sql "$DONE_SQL"), corriendo $(sql "$RUNNING_SQL"), abiertos $(sql "$OPEN_SQL"); docker kill de un worker"
docker kill l2mrobust-worker-1 >/dev/null
sleep 1
log "docker kill de Valkey (corriendo $(sql "$RUNNING_SQL"), abiertos $(sql "$OPEN_SQL"))"
docker kill l2mrobust-valkey-1 >/dev/null
sleep 1
: > "$OUT/sin-valkey.txt"
SALT="$RANDOM$RANDOM"
for n in 1 2 3 4 5; do
  for intento in 1 2; do
    curl -s -o "$OUT/sin-valkey-$n.json" -D "$OUT/sin-valkey-$n-$intento.h" -w '%{http_code} %{time_total}\n' --max-time 10 \
      -H 'Content-Type: application/json' -H "Idempotency-Key: sin-valkey-$SALT-$n" \
      -d "{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"code\":\"DISPLAY \\\"SIN VALKEY $n $SALT\\\".\"}" \
      "$API/api/migrations" >> "$OUT/sin-valkey.txt" || true
  done
  { sed -n 's/.*"id":"\([^"]*\)".*/\1/p' "$OUT/sin-valkey-$n.json" 2>/dev/null; echo; } >> "$OUT/aceptados-extra.txt" || true
done
REPLAYS_SIN_VALKEY=$(cat "$OUT"/sin-valkey-*-2.h 2>/dev/null | grep -ci '^idempotent-replayed: true' || true)
log "POST con Valkey caido, cada uno dos veces con la misma llave (codigo y segundos): $(tr '\n' ',' < "$OUT/sin-valkey.txt"); replays $REPLAYS_SIN_VALKEY/5; outbox pendiente $(sql "SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL")"
sleep 4
log "outbox pendiente antes de reiniciar Valkey: $(sql "SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL"), reintentos $(sql "SELECT COALESCE(SUM(attempts),0) FROM job_outbox")"
log "reiniciando Valkey"
"${DC[@]}" start valkey >/dev/null 2>&1
sleep 3
log "reiniciando el worker"
"${DC[@]}" start worker >/dev/null 2>&1 || "${DC[@]}" up -d worker >/dev/null 2>&1

wait "$LOAD" || true
log "carga terminada: $(cat "$OUT/carga.json" | tr -d '\n ')"

for i in $(seq 1 600); do
  open=$(sql "$OPEN_SQL")
  [ "$open" -eq 0 ] && break
  sleep 1
done
DRAIN_S=$i
log "cola drenada en ~${DRAIN_S}s tras la carga (abiertos: $open)"

sql "DROP TABLE IF EXISTS caos_aceptados; CREATE TABLE caos_aceptados (id VARCHAR(40) PRIMARY KEY)"
while read -r id; do [ -n "$id" ] && echo "INSERT IGNORE INTO caos_aceptados VALUES ('$id');"; done < <(cat "$OUT/aceptados.txt" "$OUT/aceptados-extra.txt" 2>/dev/null) \
  | "${DC[@]}" exec -T mysql mysql -umigrador -pmigrador migrador 2>/dev/null

REPORT=$(sql "
SELECT CONCAT_WS('\n',
 CONCAT('aceptados_202=', (SELECT COUNT(*) FROM caos_aceptados)),
 CONCAT('jobs_en_bd=', (SELECT COUNT(*) FROM migration_job) + (SELECT COUNT(*) FROM project_job)),
 CONCAT('aceptados_igual_filas=', IF((SELECT COUNT(*) FROM caos_aceptados) = (SELECT COUNT(*) FROM migration_job) + (SELECT COUNT(*) FROM project_job), 'si', 'no')),
 CONCAT('filas_sin_202=', (SELECT COUNT(*) FROM migration_job j WHERE NOT EXISTS (SELECT 1 FROM caos_aceptados a WHERE a.id=j.id)) + (SELECT COUNT(*) FROM project_job p WHERE NOT EXISTS (SELECT 1 FROM caos_aceptados a WHERE a.id=p.id))),
 CONCAT('duplicados=', (SELECT COUNT(*) - COUNT(DISTINCT file_name) FROM migration_job WHERE file_name IS NOT NULL) + (SELECT COUNT(*) - COUNT(DISTINCT project_name) FROM project_job) + (SELECT COUNT(*) - COUNT(DISTINCT source_code) FROM migration_job WHERE file_name IS NULL)),
 CONCAT('llaves_idempotencia=', (SELECT COUNT(*) FROM idempotency_key)),
 CONCAT('done=', (SELECT COUNT(*) FROM migration_job WHERE status='done') + (SELECT COUNT(*) FROM project_job WHERE status='done')),
 CONCAT('failed=', (SELECT COUNT(*) FROM migration_job WHERE status='failed') + (SELECT COUNT(*) FROM project_job WHERE status='failed')),
 CONCAT('perdidos_aceptados_sin_fila=', (SELECT COUNT(*) FROM caos_aceptados a WHERE NOT EXISTS (SELECT 1 FROM migration_job j WHERE j.id=a.id) AND NOT EXISTS (SELECT 1 FROM project_job p WHERE p.id=a.id))),
 CONCAT('perdidos_sin_terminar=', (SELECT COUNT(*) FROM migration_job WHERE status IN ('queued','running')) + (SELECT COUNT(*) FROM project_job WHERE status IN ('queued','running'))),
 CONCAT('procesados_dos_veces=', (SELECT COUNT(*) FROM (SELECT job_id FROM migration_event WHERE message LIKE 'Resultado registrado%' GROUP BY job_id HAVING COUNT(*) > 1) d)),
 CONCAT('terminados_sin_resultado_registrado=', (SELECT COUNT(*) FROM migration_job j WHERE j.status IN ('done','failed') AND j.cache_hit = FALSE AND NOT EXISTS (SELECT 1 FROM migration_event e WHERE e.job_id=j.id AND e.message LIKE 'Resultado registrado%')) + (SELECT COUNT(*) FROM project_job j WHERE j.status IN ('done','failed') AND j.cache_hit = FALSE AND NOT EXISTS (SELECT 1 FROM migration_event e WHERE e.job_id=j.id AND e.message LIKE 'Resultado registrado%'))),
 CONCAT('retomados_por_lease_vencido=', (SELECT COUNT(*) FROM migration_job WHERE runs > 1) + (SELECT COUNT(*) FROM project_job WHERE runs > 1)),
 CONCAT('cache_hit_api=', (SELECT COUNT(*) FROM migration_job WHERE cache_hit) + (SELECT COUNT(*) FROM project_job WHERE cache_hit)),
 CONCAT('outbox_pendientes=', (SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL)),
 CONCAT('outbox_reintentos=', (SELECT COALESCE(SUM(attempts),0) FROM job_outbox)),
 CONCAT('outbox_republicados=', (SELECT COUNT(*) FROM job_outbox WHERE publications > 1)),
 CONCAT('errores_dlq=', (SELECT COUNT(*) FROM migration_job WHERE error LIKE 'Se agotaron%') + (SELECT COUNT(*) FROM project_job WHERE error LIKE 'Se agotaron%'))
)")
printf '%b\nreplays_con_valkey_caido=%s/5\n' "$REPORT" "$REPLAYS_SIN_VALKEY" | tee "$OUT/resultado.txt" | tee -a "$OUT/caos.log"
curl -s "$API/q/metrics" 2>/dev/null | grep -E '^migrador_outbox' | tee "$OUT/metricas-outbox.txt" >/dev/null || true
for c in l2mrobust-worker-1 l2mrobust-worker-2; do
  docker logs "$c" 2>&1 | grep -cE 'lease|descarta' | sed "s/^/$c mensajes_descartados_o_lease=/" | tee -a "$OUT/caos.log" || true
done

if [ "$KEEP" != "1" ]; then
  log "bajando el stack l2mrobust"
  "${DC[@]}" down -v >>"$OUT/caos.log" 2>&1
fi

grep -q '^perdidos_aceptados_sin_fila=0$' "$OUT/resultado.txt" \
  && grep -q '^perdidos_sin_terminar=0$' "$OUT/resultado.txt" \
  && grep -q '^procesados_dos_veces=0$' "$OUT/resultado.txt" \
  && grep -q '^aceptados_igual_filas=si$' "$OUT/resultado.txt" \
  && grep -q '^duplicados=0$' "$OUT/resultado.txt"
