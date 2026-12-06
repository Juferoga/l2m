import json
import math
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(AQUI, "out")


def ruta(etiqueta, sufijo):
    return os.path.join(OUT, f"{etiqueta}{sufijo}")


def cargar_json(path):
    if not os.path.exists(path):
        return None
    with open(path) as f:
        return json.load(f)


def percentil(valores, p):
    if not valores:
        return None
    ordenados = sorted(valores)
    return ordenados[max(0, math.ceil(p / 100 * len(ordenados)) - 1)]


def redondear(x, n=2):
    return None if x is None else round(x, n)


def trend(m):
    if not m:
        return None
    return {
        "avg": redondear(m.get("avg")),
        "p50": redondear(m.get("med")),
        "p90": redondear(m.get("p(90)")),
        "p95": redondear(m.get("p(95)")),
        "p99": redondear(m.get("p(99)")),
        "max": redondear(m.get("max")),
    }


def leer_csv(path, inicio, fin):
    host = []
    contenedores = {}
    if not os.path.exists(path):
        return host, contenedores
    with open(path) as f:
        for linea in f:
            partes = linea.strip().split(",")
            if len(partes) < 6:
                continue
            try:
                ts = int(partes[0])
            except ValueError:
                continue
            if ts < inicio or ts > fin + 3:
                continue
            tipo = partes[1]
            try:
                cpu = float(partes[2])
                mem = float(partes[3])
            except ValueError:
                continue
            if tipo == "host":
                temp = float(partes[4]) if partes[4] else None
                host.append((cpu, mem, temp))
            else:
                contenedores.setdefault(tipo[4:], []).append((cpu, mem))
    return host, contenedores


def resumen_host(filas):
    if not filas:
        return None
    cpus = [f[0] for f in filas]
    temps = [f[2] for f in filas if f[2] is not None]
    return {
        "muestras": len(filas),
        "cpuPromedio": redondear(sum(cpus) / len(cpus), 1),
        "cpuMax": redondear(max(cpus), 1),
        "memMaxMb": int(max(f[1] for f in filas)),
        "tempMaxC": redondear(max(temps), 1) if temps else None,
    }


def resumen_contenedores(contenedores):
    salida = {}
    for nombre, filas in sorted(contenedores.items()):
        cpus = [f[0] for f in filas]
        salida[nombre] = {
            "cpuPromedio": redondear(sum(cpus) / len(cpus), 1),
            "cpuMax": redondear(max(cpus), 1),
            "memMaxMb": int(max(f[1] for f in filas)),
        }
    return salida


def leer_api(path):
    datos = {}
    if not os.path.exists(path):
        return datos
    with open(path) as f:
        for linea in f:
            linea = linea.split(" # ", 1)[0].strip()
            if not linea.startswith("http_server_requests_seconds_"):
                continue
            nombre, valor = linea.rsplit(" ", 1)
            tipo = "count" if nombre.startswith("http_server_requests_seconds_count") else "sum"
            etiquetas = nombre[nombre.index("{") + 1:nombre.rindex("}")]
            campos = dict(p.split("=", 1) for p in etiquetas.replace('"', "").split(",") if "=" in p)
            clave = f"{campos.get('method')} {campos.get('uri')} {campos.get('status')}"
            datos.setdefault(clave, {})[tipo] = float(valor)
    return datos


def delta_api(antes, despues):
    salida = {}
    for clave, d in despues.items():
        a = antes.get(clave, {})
        n = d.get("count", 0) - a.get("count", 0)
        s = d.get("sum", 0) - a.get("sum", 0)
        if n > 0:
            salida[clave] = {"peticiones": int(n), "mediaMs": redondear(1000 * s / n, 3)}
    return salida


def leer_servidor(path):
    if not os.path.exists(path):
        return None
    latencias = []
    terminos = []
    total = 0
    fallidos = 0
    aciertos = 0
    with open(path) as f:
        for linea in f:
            partes = linea.strip().split("\t")
            if len(partes) < 4:
                continue
            total += 1
            if partes[2] != "done":
                fallidos += 1
                continue
            if partes[3] == "1":
                aciertos += 1
                continue
            latencias.append(float(partes[0]))
            terminos.append(float(partes[1]))
    if total == 0:
        return None
    resultado = {"trabajos": total, "fallidos": fallidos, "aciertosCache": aciertos, "calculados": len(latencias)}
    if latencias:
        ventana = max(terminos) - min(terminos)
        resultado.update({
            "p50Ms": redondear(percentil(latencias, 50)),
            "p95Ms": redondear(percentil(latencias, 95)),
            "p99Ms": redondear(percentil(latencias, 99)),
            "maxMs": redondear(max(latencias)),
            "ventanaS": redondear(ventana, 1),
            "trabajosPorSegundo": redondear(len(latencias) / ventana, 2) if ventana > 0 else None,
        })
    return resultado


def main():
    etiqueta = sys.argv[1]
    k6 = cargar_json(ruta(etiqueta, ".json"))
    meta = cargar_json(ruta(etiqueta, "-meta.json")) or {}
    resumen = {"etiqueta": etiqueta, "escenario": meta.get("escenario"), "base": meta.get("base")}
    if k6:
        m = k6["metrics"]
        reqs = m.get("http_reqs", {})
        duracion = reqs.get("count", 0) / reqs["rate"] if reqs.get("rate") else None
        resumen["duracionS"] = redondear(duracion, 1)
        resumen["peticiones"] = reqs.get("count")
        resumen["rps"] = redondear(reqs.get("rate"))
        resumen["erroresHttpPct"] = redondear(100 * m.get("http_req_failed", {}).get("value", 0), 3)
        resumen["errores5xxPct"] = redondear(100 * m.get("l2m_5xx", {}).get("value", 0), 3)
        resumen["latenciaHttpMs"] = trend(m.get("http_req_duration"))
        por_ruta = {}
        for nombre, valor in m.items():
            if nombre.startswith("http_req_duration{name:"):
                por_ruta[nombre[len("http_req_duration{name:"):-1]] = trend(valor)
        if por_ruta:
            resumen["latenciaPorRutaMs"] = por_ruta
        for nombre in ("l2m_e2e_ms", "l2m_a_done_ms"):
            if nombre in m:
                resumen[nombre] = trend(m[nombre])
        if "l2m_jobs_done" in m:
            resumen["trabajosHechos"] = m["l2m_jobs_done"]["count"]
            resumen["trabajosPorSegundoCliente"] = redondear(m["l2m_jobs_done"]["rate"], 2)
        for nombre in ("l2m_jobs_failed", "l2m_jobs_timeout", "l2m_busy_503", "l2m_status_202", "l2m_status_429", "l2m_status_5xx", "l2m_sostenido_202", "l2m_sostenido_429"):
            if nombre in m:
                resumen[nombre] = m[nombre]["count"]
        if "checks" in m:
            resumen["checks"] = {"ok": m["checks"].get("passes"), "fallos": m["checks"].get("fails")}
        resumen["umbralesCumplidos"] = {
            nombre: not any(resultado.values())
            for nombre, resultado in (
                (n, v.get("thresholds", {})) for n, v in m.items() if v.get("thresholds")
            )
        }
    inicio = meta.get("inicio", 0)
    fin = meta.get("fin", 2 ** 40)
    for nombre, sufijo in (("servidorPruebas", "-servidor-pruebas.csv"), ("generadorCarga", "-generador-carga.csv")):
        host, contenedores = leer_csv(ruta(etiqueta, sufijo), inicio, fin)
        resumen[nombre] = resumen_host(host)
        if contenedores:
            resumen[f"{nombre}Contenedores"] = resumen_contenedores(contenedores)
    api = delta_api(leer_api(ruta(etiqueta, "-api-antes.txt")), leer_api(ruta(etiqueta, "-api-despues.txt")))
    if api:
        resumen["servidorApi"] = api
    servidor = leer_servidor(ruta(etiqueta, "-servidor.tsv"))
    if servidor:
        resumen["servidorTrabajos"] = servidor
    servidor_p = leer_servidor(ruta(etiqueta, "-servidor-proyectos.tsv"))
    if servidor_p:
        resumen["servidorProyectos"] = servidor_p
    if os.path.exists(ruta(etiqueta, ".abortado")):
        resumen["abortado"] = True
    with open(ruta(etiqueta, "-resumen.json"), "w") as f:
        json.dump(resumen, f, indent=2, ensure_ascii=False)
    print(json.dumps(resumen, indent=1, ensure_ascii=False))


main()
