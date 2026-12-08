#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SECRETS="${L2M_SECRETS:-$HOME/.config/l2m/secrets.env}"
CARPETA="L2M"
CARPETA_UID="l2m"
DASHBOARDS=(l2m-expo.json l2m-servicio.json l2m-front.json l2m-logs.json l2m-trafico.json)
ALERTAS="l2m-alertas.json"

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

PUBLICO_UID="l2m-publico"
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
printf '{"isEnabled": true, "share": "public", "timeSelectionEnabled": true, "annotationsEnabled": false}\n' >"$TMP/compartir.json"
TOKEN_PUBLICO="$(api GET "/api/dashboards/uid/$PUBLICO_UID/public-dashboards" 2>/dev/null | jq -r '.accessToken // empty' || true)"
if [[ -z "$TOKEN_PUBLICO" ]]; then
  TOKEN_PUBLICO="$(api POST "/api/dashboards/uid/$PUBLICO_UID/public-dashboards" "$TMP/compartir.json" | jq -r '.accessToken')"
fi
printf 'Tablero público: %s/public-dashboards/%s\n' "$GRAFANA_URL" "$TOKEN_PUBLICO"
