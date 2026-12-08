#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SECRETS="${L2M_SECRETS:-$HOME/.config/l2m/secrets.env}"
CARPETA="L2M"
CARPETA_UID="l2m"
DASHBOARDS=(l2m-expo.json l2m-servicio.json l2m-front.json l2m-logs.json l2m-trafico.json)
ALERTAS="l2m-alertas.json"
PUBLICO_UID="l2m-publico"
SITIOS_PUBLICOS='(l2m|grafana|presentacion|www[.]presentacion)[.]juferoga[.]pro'
COPIAS=(
  "l2m-expo.json|l2m-publico-expo|11 12"
  "l2m-servicio.json|l2m-publico-servicio|30"
  "l2m-front.json|l2m-publico-front|"
  "l2m-logs.json|l2m-publico-logs|9 11 12"
  "l2m-trafico.json|l2m-publico-trafico|3 10 16 20 21 24 25 26 28"
)

fallar() {
  printf 'importar.sh: %s\n' "$1" >&2
  exit "${2:-1}"
}

leer_variable() {
  local nombre="$1" linea valor
  [[ -r "$SECRETS" ]] || return 0
  linea="$(grep -E "^[[:space:]]*(export[[:space:]]+)?${nombre}=" "$SECRETS" | tail -n 1 || true)"
  [[ -n "$linea" ]] || return 0
  valor="${linea#*=}"
  valor="${valor%$'\r'}"
  valor="${valor#\"}"
  valor="${valor%\"}"
  valor="${valor#\'}"
  valor="${valor%\'}"
  printf '%s' "$valor"
}

MODO="importar"
case "${1:-}" in
  "") ;;
  --ocultar-publicos) MODO="ocultar" ;;
  --mostrar-publicos) MODO="mostrar" ;;
  *) fallar "opción desconocida: $1 (usa --ocultar-publicos o --mostrar-publicos)" 2 ;;
esac

for herramienta in curl jq; do
  command -v "$herramienta" >/dev/null 2>&1 || fallar "falta '$herramienta' en el PATH" 3
done

GRAFANA_URL="${GRAFANA_URL:-$(leer_variable GRAFANA_URL)}"
GRAFANA_SA_TOKEN="${GRAFANA_SA_TOKEN:-$(leer_variable GRAFANA_SA_TOKEN)}"

faltan=()
[[ -n "$GRAFANA_URL" ]] || faltan+=(GRAFANA_URL)
[[ -n "$GRAFANA_SA_TOKEN" ]] || faltan+=(GRAFANA_SA_TOKEN)
if ((${#faltan[@]} > 0)); then
  fallar "faltan ${faltan[*]} en $SECRETS (ver docs/contenido/observabilidad.md, sección Importar los dashboards). No se importó nada." 2
fi

GRAFANA_URL="${GRAFANA_URL%/}"
[[ "$GRAFANA_URL" =~ ^https?:// ]] || fallar "GRAFANA_URL debe empezar por https:// (por ejemplo https://<stack>.grafana.net)" 2

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
umask 077
printf 'header = "Authorization: Bearer %s"\n' "$GRAFANA_SA_TOKEN" >"$TMP/auth.conf"
unset GRAFANA_SA_TOKEN

api() {
  local metodo="$1" ruta="$2" cuerpo="${3:-}" codigo
  local args=(-sS -K "$TMP/auth.conf" -X "$metodo" -H "Accept: application/json" -o "$TMP/respuesta" -w '%{http_code}')
  if [[ -n "$cuerpo" ]]; then
    args+=(-H "Content-Type: application/json" --data-binary "@$cuerpo")
  fi
  codigo="$(curl "${args[@]}" "$GRAFANA_URL$ruta")" || fallar "no se pudo conectar con $GRAFANA_URL" 4
  case "$codigo" in
    2??) cat "$TMP/respuesta" ;;
    401 | 403) fallar "$metodo $ruta respondió $codigo: el token no es válido o el service account no tiene rol Admin" 5 ;;
    *) fallar "$metodo $ruta respondió $codigo: $(head -c 300 "$TMP/respuesta")" 6 ;;
  esac
}

printf '{"isEnabled": true, "share": "public", "timeSelectionEnabled": true, "annotationsEnabled": false}\n' >"$TMP/compartir.json"
printf '{"isEnabled": true}\n' >"$TMP/activar.json"
printf '{"isEnabled": false}\n' >"$TMP/desactivar.json"

compartir() {
  local uid="$1" activar="${2:-no}" actual token
  actual="$(api GET "/api/dashboards/uid/$uid/public-dashboards" 2>/dev/null)" || actual=""
  token="$(jq -r '.accessToken // empty' <<<"${actual:-null}" 2>/dev/null || true)"
  if [[ -z "$token" ]]; then
    token="$(api POST "/api/dashboards/uid/$uid/public-dashboards" "$TMP/compartir.json" | jq -r '.accessToken')"
  elif [[ "$activar" == "si" ]] && [[ "$(jq -r '.isEnabled' <<<"$actual")" != "true" ]]; then
    api PATCH "/api/dashboards/uid/$uid/public-dashboards/$(jq -r '.uid' <<<"$actual")" "$TMP/activar.json" >/dev/null
  fi
  api GET "/api/dashboards/uid/$uid/public-dashboards" |
    jq -r --arg d "$uid" --arg url "$GRAFANA_URL" '"\($d): \($url)/public-dashboards/\(.accessToken) \(if .isEnabled then "activo" else "oculto" end)"'
}

if [[ "$MODO" == "ocultar" ]]; then
  api GET "/api/dashboards/public-dashboards?perpage=1000" >"$TMP/publicos.json"
  jq -r --arg p "$PUBLICO_UID" '.publicDashboards[] | select(.dashboardUid != $p and .isEnabled) | [.dashboardUid, .uid] | @tsv' "$TMP/publicos.json" >"$TMP/ocultar.tsv"
  while IFS=$'\t' read -r tablero pd; do
    api PATCH "/api/dashboards/uid/$tablero/public-dashboards/$pd" "$TMP/desactivar.json" >/dev/null
    printf '%s: enlace público desactivado\n' "$tablero"
  done <"$TMP/ocultar.tsv"
  printf 'Públicos activos: %s\n' "$(api GET "/api/dashboards/public-dashboards?perpage=1000" | jq -r '[.publicDashboards[] | select(.isEnabled) | .dashboardUid] | join(", ")')"
  exit 0
fi

if [[ "$MODO" == "mostrar" ]]; then
  for copia in "${COPIAS[@]}"; do
    IFS='|' read -r _ uid _ <<<"$copia"
    compartir "$uid" si
  done
  exit 0
fi

[[ -r "$DIR/$ALERTAS" ]] || fallar "no existe $DIR/$ALERTAS" 8

api GET /api/datasources >"$TMP/datasources.json"

fuente() {
  local tipo="$1" sufijo="$2"
  jq -r --arg tipo "$tipo" --arg sufijo "$sufijo" '
    [.[] | select(.type == $tipo and (.name | startswith("grafanacloud-")))
         | select(.name | test("usage|alert-state|ml-metrics") | not)] as $c
    | ([$c[] | select(.name | endswith($sufijo))] + $c) | first // empty
    | [.uid, .name] | @tsv' "$TMP/datasources.json"
}

IFS=$'\t' read -r PROM_UID PROM_NOMBRE <<<"$(fuente prometheus -prom)" || true
IFS=$'\t' read -r LOGS_UID LOGS_NOMBRE <<<"$(fuente loki -logs)" || true
IFS=$'\t' read -r TRAZAS_UID TRAZAS_NOMBRE <<<"$(fuente tempo -traces)" || true

[[ -n "${PROM_UID:-}" ]] || fallar "no hay datasource prometheus 'grafanacloud-*' en el stack" 7
[[ -n "${LOGS_UID:-}" ]] || fallar "no hay datasource loki 'grafanacloud-*' en el stack" 7
[[ -n "${TRAZAS_UID:-}" ]] || fallar "no hay datasource tempo 'grafanacloud-*' en el stack" 7
printf 'Datasources: %s, %s, %s\n' "$PROM_NOMBRE" "$LOGS_NOMBRE" "$TRAZAS_NOMBRE"

api GET "/api/folders?limit=1000" >"$TMP/carpetas.json"
FOLDER_UID="$(jq -r --arg t "$CARPETA" --arg u "$CARPETA_UID" '[.[] | select(.uid == $u or .title == $t)][0].uid // empty' "$TMP/carpetas.json")"
if [[ -z "$FOLDER_UID" ]]; then
  FOLDER_UID="$(api GET "/api/search?type=dash-folder&query=$CARPETA" | jq -r --arg u "$CARPETA_UID" '[.[] | select(.uid == $u)][0].uid // empty')"
fi
if [[ -z "$FOLDER_UID" ]]; then
  jq -n --arg t "$CARPETA" --arg u "$CARPETA_UID" '{title: $t, uid: $u}' >"$TMP/carpeta.json"
  FOLDER_UID="$(api POST /api/folders "$TMP/carpeta.json" | jq -r '.uid')"
  printf 'Carpeta %s creada\n' "$CARPETA"
fi

for archivo in "${DASHBOARDS[@]}"; do
  [[ -r "$DIR/$archivo" ]] || fallar "no existe $DIR/$archivo" 8
  jq --arg folder "$FOLDER_UID" \
    --arg pu "$PROM_UID" --arg pn "$PROM_NOMBRE" \
    --arg lu "$LOGS_UID" --arg ln "$LOGS_NOMBRE" \
    --arg tu "$TRAZAS_UID" --arg tn "$TRAZAS_NOMBRE" '
    def fijar($u; $n): .current = {selected: true, text: $n, value: $u};
    {
      dashboard: (del(.id) | .templating.list |= map(
        if .type == "datasource" and .query == "prometheus" then fijar($pu; $pn)
        elif .type == "datasource" and .query == "loki" then fijar($lu; $ln)
        elif .type == "datasource" and .query == "tempo" then fijar($tu; $tn)
        else . end)),
      folderUid: $folder,
      overwrite: true,
      message: "importar.sh"
    }' "$DIR/$archivo" >"$TMP/cuerpo.json"
  api POST /api/dashboards/db "$TMP/cuerpo.json" | jq -r --arg f "$archivo" '"\($f): \(.status) v\(.version) \(.url)"'
done

GRUPO="$(jq -r '.title' "$DIR/$ALERTAS")"
jq --arg folder "$FOLDER_UID" --arg pu "$PROM_UID" '
  .title as $grupo
  | .folderUid = $folder
  | .rules |= map(
      .folderUID = $folder
      | .ruleGroup = $grupo
      | .data |= map(if .datasourceUid == "__PROM_UID__" then .datasourceUid = $pu else . end))' \
  "$DIR/$ALERTAS" >"$TMP/alertas.json"
api GET /api/v1/provisioning/alert-rules >"$TMP/reglas.json"
for indice in $(jq -r '.rules | keys[]' "$TMP/alertas.json"); do
  jq ".rules[$indice]" "$TMP/alertas.json" >"$TMP/regla.json"
  uid="$(jq -r '.uid' "$TMP/regla.json")"
  if jq -e --arg u "$uid" 'any(.[]; .uid == $u)' "$TMP/reglas.json" >/dev/null; then
    api PUT "/api/v1/provisioning/alert-rules/$uid" "$TMP/regla.json" >/dev/null
  else
    api POST /api/v1/provisioning/alert-rules "$TMP/regla.json" >/dev/null
  fi
done
api PUT "/api/v1/provisioning/folder/$FOLDER_UID/rule-groups/$GRUPO" "$TMP/alertas.json" |
  jq -r --arg f "$ALERTAS" '"\($f): grupo \(.title), \(.rules | length) reglas"'

jq --arg folder "$FOLDER_UID" --arg pu "$PROM_UID" --arg uid "$PUBLICO_UID" '
  def sinvars: walk(if type == "string" then gsub("\\$\\{prom\\}"; $pu) | gsub("\\$entorno"; "gcp") else . end);
  {
    dashboard: (del(.id)
      | .uid = $uid
      | .title = "Legacy2Modern en producción"
      | .tags = ["l2m", "publico"]
      | .panels |= map(select((.datasource.type // "prometheus") == "prometheus"))
      | .templating.list = []
      | .links = []
      | sinvars),
    folderUid: $folder,
    overwrite: true,
    message: "importar.sh"
  }' "$DIR/l2m-expo.json" >"$TMP/publico.json"
api POST /api/dashboards/db "$TMP/publico.json" | jq -r '"l2m-publico: \(.status) v\(.version) \(.url)"'
TOKEN_PUBLICO="$(api GET "/api/dashboards/uid/$PUBLICO_UID/public-dashboards" 2>/dev/null | jq -r '.accessToken // empty' || true)"
if [[ -z "$TOKEN_PUBLICO" ]]; then
  TOKEN_PUBLICO="$(api POST "/api/dashboards/uid/$PUBLICO_UID/public-dashboards" "$TMP/compartir.json" | jq -r '.accessToken')"
fi
printf 'Tablero público: %s/public-dashboards/%s\n' "$GRAFANA_URL" "$TOKEN_PUBLICO"

for copia in "${COPIAS[@]}"; do
  IFS='|' read -r archivo uid quitar <<<"$copia"
  jq --arg folder "$FOLDER_UID" --arg uid "$uid" --arg quitar "$quitar" \
    --arg pu "$PROM_UID" --arg lu "$LOGS_UID" --arg tu "$TRAZAS_UID" --arg sitios "$SITIOS_PUBLICOS" '
    def valor($v):
      ($v.current.value // $v.query // "") | (if type == "array" then .[0] else . end) | tostring
      | if . == "$__all" then ($v.allValue // ".*") else . end;
    def fijar($vars):
      walk(if type == "string" then
        gsub(" \\|~ `\\(\\?i\\)\\$\\{buscar:regex\\}`"; "")
        | gsub(" \\| level=~\"\\$level\""; "")
        | gsub(" \\| host=~\"\\$sitio\""; " | host=~\"" + $sitios + "\"")
        | gsub("\\$\\{prom\\}"; $pu) | gsub("\\$\\{logs\\}"; $lu) | gsub("\\$\\{traces\\}"; $tu)
        | gsub("\\$entorno\\b"; "gcp") | gsub("\\$service\\b"; "l2m-.*")
        | reduce $vars[] as $v (.; gsub("\\$\\{" + $v.name + "(:[a-z]+)?\\}|\\$" + $v.name + "\\b"; valor($v)))
      else . end);
    def sinfilasvacias:
      sort_by(.gridPos.y, .gridPos.x) | . as $p
      | [range(0; length) as $i | $p[$i]
         | select(.type != "row" or ($i + 1 < ($p | length) and $p[$i + 1].type != "row"))];
    def compactar:
      reduce .[] as $q ([];
        . as $hechos | $q.gridPos as $g
        | ([$hechos[].gridPos | select(.x < $g.x + $g.w and $g.x < .x + .w) | .y + .h] | max // 0) as $y
        | $hechos + [$q | .gridPos.y = $y]);
    def ensanchar:
      group_by(.gridPos.y)
      | map(sort_by(.gridPos.x)
          | if (map(.gridPos.w) | add) < 24 then
              length as $n | (24 / $n | floor) as $b | (24 % $n) as $r
              | [range(0; $n) as $i | .[$i]
                 | .gridPos.x = $i * $b + ([$i, $r] | min)
                 | .gridPos.w = $b + (if $i < $r then 1 else 0 end)]
            else . end)
      | add // [];
    ($quitar | split(" ") | map(select(. != ""))) as $ids
    | [.templating.list[] | select(.type != "datasource")] as $vars
    | {
        dashboard: (del(.id)
          | .uid = $uid
          | .title = "\(.title) · público"
          | .tags = ["l2m", "publico"]
          | .panels |= (map(select(
                ((.id | tostring) as $i | any($ids[]; . == $i) | not)
                and .type != "logs" and .type != "traces"
                and (.datasource.type // "") != "tempo")
              | del(.links))
              | sinfilasvacias | compactar | ensanchar)
          | .links = []
          | .templating.list = []
          | fijar($vars)),
        folderUid: $folder,
        overwrite: true,
        message: "importar.sh"
      }' "$DIR/$archivo" >"$TMP/copia.json"
  api POST /api/dashboards/db "$TMP/copia.json" | jq -r --arg u "$uid" '"\($u): \(.status) v\(.version) \(.url)"'
  compartir "$uid"
done
