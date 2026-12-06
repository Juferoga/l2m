#!/usr/bin/env bash
INTERVALO="${1:-3}"
PROYECTO="${2:-}"

leer() {
  awk '/^cpu /{print $2+$3+$4+$5+$6+$7+$8, $5+$6}' /proc/stat
}

temperatura() {
  local t
  t="$(sensors 2>/dev/null | awk '/Package id 0/{sub(/^\+/,"",$4); sub(/[^0-9.].*/,"",$4); print $4; exit}')"
  if [ -z "$t" ]; then
    t="$(awk '{printf "%.1f",$1/1000}' /sys/class/thermal/thermal_zone0/temp 2>/dev/null)"
  fi
  echo "$t"
}

GW="$(ip route | awk '/^default/{print $3; exit}')"
if [ -n "$GW" ]; then
  LC_ALL=C ping -i 0.2 -q -c 6000 "$GW" >/dev/null 2>&1 &
fi

read -r t0 i0 < <(leer)
while true; do
  sleep "$INTERVALO"
  read -r t1 i1 < <(leer)
  cpu="$(awk -v t0="$t0" -v t1="$t1" -v i0="$i0" -v i1="$i1" 'BEGIN{d=t1-t0; if (d>0) printf "%.1f",100*(1-(i1-i0)/d); else print 0}')"
  t0="$t1"
  i0="$i1"
  mem="$(awk '/MemTotal/{t=$2} /MemAvailable/{a=$2} END{printf "%d",(t-a)/1024}' /proc/meminfo)"
  echo "$(date +%s),host,$cpu,$mem,$(temperatura),$(cut -d' ' -f1 /proc/loadavg)"
  if [ -n "$PROYECTO" ]; then
    ids="$(docker ps -q --filter "name=^${PROYECTO}-")"
    if [ -n "$ids" ]; then
      docker stats --no-stream --format '{{.Name}},{{.CPUPerc}},{{.MemUsage}}' $ids | awk -F, -v ts="$(date +%s)" '
        {
          cpu=$2; sub(/%/,"",cpu)
          split($3, m, " ")
          v=m[1]
          if (v ~ /GiB$/) { sub(/GiB/,"",v); v=v*1024 } else if (v ~ /MiB$/) { sub(/MiB/,"",v) } else if (v ~ /KiB$/) { sub(/KiB/,"",v); v=v/1024 } else { v=0 }
          printf "%s,ctr:%s,%s,%d,,\n", ts, $1, cpu, v
        }'
    fi
  fi
done
