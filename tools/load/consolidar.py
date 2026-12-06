import datetime
import glob
import json
import os

AQUI = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(AQUI, "out")
PROGRESO = os.path.join(AQUI, "..", "..", "docs", "contenido", "progreso", "progreso.json")


def resumen(etiqueta):
    path = os.path.join(OUT, f"{etiqueta}-resumen.json")
    if not os.path.exists(path):
        return None
    with open(path) as f:
        return json.load(f)


def k6(etiqueta):
    path = os.path.join(OUT, f"{etiqueta}.json")
    with open(path) as f:
        return json.load(f)["metrics"]


def pct(t):
    return {"p50": t["p50"], "p95": t["p95"], "p99": t["p99"]} if t else None


def recursos(r):
    return {
        "servidorPruebasCpuPromedioPct": r["servidorPruebas"]["cpuPromedio"],
        "servidorPruebasCpuMaxPct": r["servidorPruebas"]["cpuMax"],
        "servidorPruebasTempMaxC": r["servidorPruebas"]["tempMaxC"],
        "generadorCargaCpuPromedioPct": r["generadorCarga"]["cpuPromedio"],
        "generadorCargaCpuMaxPct": r["generadorCarga"]["cpuMax"],
    }


def contenedores(r):
    return {
        nombre.split("-")[1]: v["cpuPromedio"]
        for nombre, v in r.get("servidorPruebasContenedores", {}).items()
        if nombre.split("-")[1] in ("api", "worker", "mysql", "valkey")
    }


def base(etiqueta):
    r = resumen(etiqueta)
    return {
        "peticiones": r["peticiones"],
        "avgMs": r["latenciaHttpMs"]["avg"],
        **pct(r["latenciaHttpMs"]),
        "maxMs": r["latenciaHttpMs"]["max"],
        "servidorMediaMs": r["servidorApi"]["GET /health 200"]["mediaMs"],
    }


def lectura(etiqueta):
    r = resumen(etiqueta)
    m = k6(etiqueta)
    return {
        "vusMax": 50,
        "rps": r["rps"],
        "peticiones": r["peticiones"],
        "http": pct(r["latenciaHttpMs"]),
        "porRuta": {ruta: pct(t) for ruta, t in r["latenciaPorRutaMs"].items()},
        "erroresPct": r["erroresHttpPct"],
        "errores5xxPct": r["errores5xxPct"],
        "bajadaMBs": round(m["data_received"]["rate"] / 1e6, 2),
        "servidorMediaMs": {ruta: v["mediaMs"] for ruta, v in r["servidorApi"].items()},
        "contenedoresCpuPromedioPct": contenedores(r),
        **recursos(r),
    }


def fria(etiqueta, vus, concurrencia):
    r = resumen(etiqueta)
    s = r["servidorTrabajos"]
    return {
        "concurrenciaWorker": concurrencia,
        "vus": vus,
        "trabajosPorSegundo": s["trabajosPorSegundo"],
        "trabajosPorSegundoCliente": r["trabajosPorSegundoCliente"],
        "trabajos": r["trabajosHechos"],
        "extremoAExtremoMs": pct(r["l2m_e2e_ms"]),
        "servidorMs": {"p50": s["p50Ms"], "p95": s["p95Ms"], "p99": s["p99Ms"]},
        "rps": r["rps"],
        "erroresPct": r["erroresHttpPct"],
        "errores5xxPct": r["errores5xxPct"],
        "fallidos": r.get("l2m_jobs_failed", 0),
        "contenedoresCpuPromedioPct": contenedores(r),
        **recursos(r),
    }


def proyecto(etiqueta, vus):
    r = resumen(etiqueta)
    s = r["servidorProyectos"]
    return {
        "vus": vus,
        "rps": r["rps"],
        "proyectosPorSegundo": s["trabajosPorSegundo"],
        "extremoAExtremoMs": pct(r["l2m_e2e_ms"]),
        "servidorMs": {"p50": s["p50Ms"], "p95": s["p95Ms"], "p99": s["p99Ms"]},
        "httpMs": pct(r["latenciaHttpMs"]),
        "ocupado503": r.get("l2m_busy_503", 0),
        "erroresPct": r["erroresHttpPct"],
        "errores5xxPct": r["errores5xxPct"],
        "fallidos": r.get("l2m_jobs_failed", 0),
        **recursos(r),
    }


def main():
    caliente = resumen("caliente")
    limite = resumen("ratelimit-desplegado")
    concurrencias = [1, 2, 4, 8, 16]
    saturada = [fria(f"fria-c{c}-v96", 96, c) for c in concurrencias]
    moderada = [fria(f"fria-c{c}-v24", 24, c) for c in (1, 2, 4, 8)]
    fines = []
    for ruta in glob.glob(os.path.join(OUT, "*-meta.json")):
        with open(ruta) as f:
            fines.append(json.load(f)["fin"])
    hora = datetime.datetime.fromtimestamp(max(fines), datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    temp_max = max(
        r["servidorPruebas"]["tempMaxC"]
        for r in (resumen(os.path.basename(p)[: -len("-resumen.json")]) for p in glob.glob(os.path.join(OUT, "*-resumen.json")))
        if r and r.get("servidorPruebas") and r["servidorPruebas"].get("tempMaxC") is not None
    )
    carga = {
        "hora": hora,
        "herramienta": "k6 v2.4.0 (imagen grafana/k6) en el generador de carga; sistema medido en el servidor de pruebas",
        "tunel": {
            "ruta": "generador de carga <- túnel SSH <- máquina local <- servidor de pruebas (127.0.0.1)",
            "latenciaBaseHealthMs": {
                "desplegado": base("base-desplegado"),
                "desechable": base("base-desechable"),
            },
            "anchoDeBandaMaxMBs": max(
                lectura("lectura-desplegado")["bajadaMBs"], lectura("lectura-desechable")["bajadaMBs"]
            ),
        },
        "tempMaxServidorPruebasC": temp_max,
        "escenarios": {
            "lectura": {
                "desplegado": lectura("lectura-desplegado"),
                "desechable": lectura("lectura-desechable"),
            },
            "cacheCaliente": {
                "vus": 20,
                "rps": caliente["rps"],
                "post": pct(caliente["latenciaPorRutaMs"]["POST /api/migrations"]),
                "hastaDoneMs": pct(caliente["l2m_a_done_ms"]),
                "servidorPostMediaMs": caliente["servidorApi"]["POST /api/migrations 202"]["mediaMs"],
                "erroresPct": caliente["erroresHttpPct"],
                "errores5xxPct": caliente["errores5xxPct"],
                "contenedoresCpuPromedioPct": contenedores(caliente),
                **recursos(caliente),
            },
            "cacheFria": {
                "saturada96Vus": saturada,
                "moderada24Vus": moderada,
                "ligera4Vus": fria("fria-c2-v4", 4, 2),
            },
            "proyecto": {
                "cooperativaCobol4Vus": proyecto("proyecto", 4),
                "cooperativaCobol12Vus": proyecto("proyecto-v12", 12),
            },
            "rateLimit": {
                "objetivo": "stack desplegado l2m (30 por minuto por cliente)",
                "rafaga45": {
                    "aceptadas": limite["l2m_status_202"] - limite["l2m_sostenido_202"] - 1,
                    "limitadas": limite["l2m_status_429"] - limite["l2m_sostenido_429"],
                    "errores5xx": limite["l2m_status_5xx"],
                },
                "sostenido20sA1PorSegundo": {
                    "aceptadas": limite["l2m_sostenido_202"],
                    "limitadas": limite["l2m_sostenido_429"],
                },
                "retryAfterSegundos": 2,
                "errores5xxPct": limite["errores5xxPct"],
                "checks": limite["checks"],
            },
        },
        "cacheFriaPorWorkers": {str(f["concurrenciaWorker"]): f["trabajosPorSegundo"] for f in saturada},
    }
    with open(PROGRESO) as f:
        datos = json.load(f)
    datos["carga"] = carga
    with open(PROGRESO, "w") as f:
        json.dump(datos, f, indent=2, ensure_ascii=False)
    print(json.dumps(carga, indent=1, ensure_ascii=False))


main()
