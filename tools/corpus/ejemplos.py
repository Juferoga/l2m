import argparse
import datetime
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
REFERENCE = "java"
LEVELS = ("basico", "medio", "dificil")
LINE_STEPS = (300, 1500)
FILE_STEPS = (3, 10)
COVERAGE_STEPS = (0.75, 0.4)
SUMMARY = re.compile(r"^(\d+) de (\d+) sentencias")
COMMIT = re.compile(r"^[0-9a-f]{40}$")
REPO = re.compile(r"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$")


def fail(message):
    print(f"ejemplos: {message}", file=sys.stderr)
    sys.exit(2)


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except FileNotFoundError:
        fail(f"no existe {path}")
    except ValueError as error:
        fail(f"{path} no es JSON válido: {error}")


def required(mapping, key, where):
    value = mapping.get(key)
    if value is None or value == "":
        fail(f"{where}: falta «{key}»")
    return value


def step(value, limits, ascending=True):
    if value is None:
        return 1
    low, high = limits
    if ascending:
        return 0 if value <= low else 1 if value <= high else 2
    return 0 if value >= low else 1 if value >= high else 2


def level(lines, files, coverage):
    points = step(lines, LINE_STEPS) + step(files, FILE_STEPS) + step(coverage, COVERAGE_STEPS, ascending=False)
    return LEVELS[0] if points <= 1 else LEVELS[1] if points <= 3 else LEVELS[2]


def rounded(value):
    return None if value is None else round(value, 4)


def encode_path(path):
    return "".join(ch if ch.isascii() and (ch.isalnum() or ch in "-_.~/") else "".join(f"%{b:02X}" for b in ch.encode("utf-8")) for ch in path)


def github(repo, commit, raiz, incluir):
    ruta = raiz
    if len(incluir) == 1 and incluir[0] != ".":
        ruta = os.path.normpath(os.path.join(raiz, incluir[0])).replace(os.sep, "/")
    ruta = ruta.strip("/")
    url = f"https://github.com/{repo}/tree/{commit}"
    return url if ruta in ("", ".") else f"{url}/{encode_path(ruta)}"


def unit_candidates(repo, project):
    named = {p["name"] for p in repo.get("projects", []) if "name" in p}
    if project in named:
        return [project]
    for spec in repo.get("projects", []):
        parent = spec.get("perSubdir")
        if parent and project.startswith(parent + "/"):
            short = project[len(parent) + 1:]
            return [project] if short in named else [project, short]
    fail(f"proyecto {repo['name']}/{project} no está en el manifiesto")


def corpus_entry(entry, manifest_repos, locked_repos, locked_projects, records, meta):
    ident = entry["id"]
    repo = manifest_repos.get(entry["repo"]) or fail(f"{ident}: repo {entry['repo']} no está en el manifiesto")
    locked = locked_projects.get(ident) or fail(f"{ident}: no está en el lock; corra «make catalogo»")
    pinned = locked_repos.get(entry["repo"]) or fail(f"{ident}: el lock no fija el repo {entry['repo']}")
    owner = required(pinned, "repo", ident)
    commit = required(pinned, "commit", ident)
    if not REPO.match(owner) or not COMMIT.match(commit):
        fail(f"{ident}: repo o commit no válidos en el lock")
    if commit != repo.get("commit"):
        fail(f"{ident}: el commit del lock no coincide con el del manifiesto; corra «make catalogo»")
    rows = []
    for unit in unit_candidates(repo, entry["project"]):
        rows = [r for r in records if r.get("repo") == entry["repo"] and r.get("mode") == "project" and r.get("unit") == unit]
        if rows:
            break
    if not rows:
        fail(f"{ident}: no hay registros de modo project para {entry['repo']}/{entry['project']} en corpus.json")
    by_target = {r["target"]: r for r in rows}
    reference = by_target.get(REFERENCE) or fail(f"{ident}: falta el destino {REFERENCE} en corpus.json")
    files = required(reference, "files", ident)
    lines = required(reference, "lines", ident)
    coverage = {t: rounded(r.get("coverage")) for t, r in sorted(by_target.items()) if r.get("status") == "ok" and r.get("coverage") is not None}
    return {
        "nivel": level(lines, files, coverage.get(REFERENCE)),
        "origen": "corpus",
        "lenguaje": required(locked, "lenguaje", ident),
        "archivos": files,
        "lineas": lines,
        "cobertura": coverage or None,
        "estado": required(reference, "status", ident),
        "motor": required(meta, "engineVersion", "corpus.json"),
        "fecha": required(meta, "startedAt", "corpus.json")[:10],
        "licencia": required(pinned, "licencia", ident),
        "github": github(owner, commit, required(locked, "raiz", ident), locked.get("incluir") or ["."]),
    }


def house_files(folder):
    found = []
    for base, dirs, names in os.walk(folder):
        dirs.sort()
        for name in sorted(names):
            path = os.path.join(base, name)
            found.append((os.path.relpath(path, folder).replace(os.sep, "/"), path))
    return found


def house_language(ident, files, extensions):
    languages = set()
    for rel, _ in files:
        suffix = rel.rsplit(".", 1)[-1].lower() if "." in rel else ""
        languages.update(lang for lang, exts in extensions.items() if suffix in exts)
    if len(languages) != 1:
        fail(f"{ident}: no se pudo deducir un único lenguaje de sus archivos")
    return languages.pop()


def house_coverage(ident, files, equivalence):
    if equivalence is None:
        return None, None, None, None
    project = next((p for p in equivalence.get("projects", []) if p.get("project") == ident), None)
    if project is None or sorted(f.get("file") for f in project.get("files", [])) != sorted(rel for rel, _ in files):
        return None, None, None, None
    totals = {}
    for entry in project["files"]:
        for target, data in entry.get("targets", {}).items():
            if data.get("status") == "translate_error":
                continue
            match = SUMMARY.match(data.get("summary") or "")
            if not match:
                return None, None, None, None
            done, total = totals.get(target, (0, 0))
            totals[target] = (done + int(match.group(1)), total + int(match.group(2)))
    coverage = {t: rounded(d / n) for t, (d, n) in sorted(totals.items()) if n}
    state = "ok" if project.get("build") == "ok" and project.get("matchesExpected") else project.get("build")
    return coverage or None, state, equivalence.get("toolchain", {}).get("engine"), equivalence.get("fecha")


def house_entry(ident, folder, extensions, equivalence):
    files = house_files(folder)
    if not files:
        fail(f"{ident}: la carpeta {folder} está vacía")
    lines = 0
    for _, path in files:
        with open(path, "rb") as handle:
            lines += handle.read().count(b"\n")
    coverage, state, engine, date = house_coverage(ident, files, equivalence)
    return {
        "nivel": level(lines, len(files), (coverage or {}).get(REFERENCE)),
        "origen": "casa",
        "lenguaje": house_language(ident, files, extensions),
        "archivos": len(files),
        "lineas": lines,
        "cobertura": coverage,
        "estado": state,
        "motor": engine,
        "fecha": date,
    }


def equivalence_report(path):
    if not path or not os.path.exists(path):
        return None
    report = load(path)
    report["fecha"] = datetime.date.fromtimestamp(os.path.getmtime(path)).isoformat()
    return report


def build(args):
    manifest = load(args.manifest)
    lock = load(args.lock)
    corpus = load(args.corpus)
    meta = required(corpus, "meta", "corpus.json")
    records = required(corpus, "records", "corpus.json")
    manifest_repos = {r["name"]: r for r in required(manifest, "repos", "manifest.json")}
    locked_repos = {r["nombre"]: r for r in required(lock, "repos", "lock")}
    locked_projects = {p["id"]: p for p in required(lock, "proyectos", "lock")}
    catalog = required(manifest, "catalogo", "manifest.json")
    if {e["id"] for e in catalog} != set(locked_projects):
        fail("el catálogo del manifiesto y el lock no tienen los mismos ids; corra «make catalogo»")
    samples = {}
    for entry in catalog:
        samples[entry["id"]] = corpus_entry(entry, manifest_repos, locked_repos, locked_projects, records, meta)
    equivalence = equivalence_report(args.equivalence)
    extensions = required(manifest, "extensions", "manifest.json")
    for ident in sorted(os.listdir(args.house)):
        folder = os.path.join(args.house, ident)
        if not os.path.isdir(folder):
            continue
        if ident in samples:
            fail(f"{ident}: el id está a la vez en la casa y en el corpus")
        samples[ident] = house_entry(ident, folder, extensions, equivalence)
    return {
        "version": 1,
        "referencia": REFERENCE,
        "regla": {
            "lineas": list(LINE_STEPS),
            "archivos": list(FILE_STEPS),
            "cobertura": list(COVERAGE_STEPS),
            "niveles": {"basico": [0, 1], "medio": [2, 3], "dificil": [4, 6]},
        },
        "ejemplos": dict(sorted(samples.items())),
    }


def main():
    parser = argparse.ArgumentParser(prog="ejemplos", description="Metadatos de los ejemplos de proyecto")
    parser.add_argument("--manifest", default=os.path.join(HERE, "manifest.json"))
    parser.add_argument("--lock", default=os.path.join(ROOT, "worker", "catalogo", "catalogo.lock.json"))
    parser.add_argument("--corpus", default=os.path.join(ROOT, "out", "corpus.json"))
    parser.add_argument("--equivalence", default=os.path.join(ROOT, "out", "equivalence.json"))
    parser.add_argument("--house", default=os.path.join(ROOT, "worker", "src", "project_samples"))
    parser.add_argument("--out", default=os.path.join(ROOT, "api", "src", "main", "resources", "samples", "project-meta.json"))
    args = parser.parse_args()
    result = build(args)
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as handle:
        json.dump(result, handle, indent=2, ensure_ascii=False)
        handle.write("\n")
    for ident, sample in result["ejemplos"].items():
        coverage = (sample["cobertura"] or {}).get(REFERENCE)
        print(f"{ident} nivel={sample['nivel']} archivos={sample['archivos']} lineas={sample['lineas']} {REFERENCE}={coverage}", file=sys.stderr)


if __name__ == "__main__":
    main()
