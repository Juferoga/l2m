#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
BIN="${BIN:-$ROOT/worker/target/release/migrador-worker}"
RUNS="${RUNS:-15}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

python3 "$HERE/proyecto_sintetico.py" "$WORK/sintetico" "${PROGRAMS:-80}" "${BLOCKS:-35}"

measure() {
  local dir="$1" threads="$2" times=()
  for _ in $(seq 1 "$RUNS"); do
    rm -rf "$WORK/out"
    local start end
    start=$(date +%s%N)
    PROJECT_FILE_CONCURRENCY="$threads" "$BIN" project --from cobol --to java --dir "$dir" --out "$WORK/out" >/dev/null 2>&1
    end=$(date +%s%N)
    times+=($(( (end - start) / 1000000 )))
  done
  printf '%s\n' "${times[@]}" | sort -n | awk '{a[NR]=$1} END {printf "%d", a[int((NR+1)/2)]}'
}

digest() {
  rm -rf "$WORK/out"
  if ! PROJECT_FILE_CONCURRENCY="$2" "$BIN" project --from cobol --to java --dir "$1" --out "$WORK/out" >/dev/null 2>&1; then
    echo "error (límite del motor)"
    return
  fi
  (cd "$WORK/out" && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-16)
}

printf '| proyecto | archivos | hilos | mediana (ms) | huella de la salida |\n|---|---|---|---|---|\n'
for name in cooperativa sintetico; do
  if [ "$name" = cooperativa ]; then dir="$ROOT/samples/cooperativa-cobol"; else dir="$WORK/sintetico"; fi
  files=$(find "$dir" -type f \( -name '*.cbl' -o -name '*.cpy' \) | wc -l | tr -d ' ')
  for threads in 1 2 4 8; do
    printf '| %s | %s | %s | %s | %s |\n' "$name" "$files" "$threads" "$(measure "$dir" "$threads")" "$(digest "$dir" "$threads")"
  done
done
