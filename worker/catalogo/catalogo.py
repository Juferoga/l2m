import argparse
import hashlib
import json
import os
import posixpath
import re
import shutil
import sys
import tarfile
import tempfile
import urllib.request

REPO = re.compile(r"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$")
NAME = re.compile(r"^[A-Za-z0-9._-]+$")
COMMIT = re.compile(r"^[0-9a-f]{40}$")
SHA256 = re.compile(r"^[0-9a-f]{64}$")
LICENSE = re.compile(r"^(LICEN[CS]E|NOTICE|COPYING)(\.(txt|md))?$", re.IGNORECASE)
MAX_DOWNLOAD = 300 * 1024 * 1024
MAX_FILE = 1024 * 1024
MAX_FILES = 100
MAX_BYTES = 64 * 1024
MAX_LINES = 5000
MAX_PROJECTS = 12


def fail(message):
    print(f"catalogo: {message}", file=sys.stderr)
    sys.exit(2)


def safe_relative(path):
    path = posixpath.normpath(path)
    if path == ".":
        return path
    if path.startswith("/") or path.startswith("..") or "\\" in path or "\0" in path:
        fail(f"ruta no permitida: {path}")
    return path


def resolve(manifest):
    repos = {r["name"]: r for r in manifest["repos"]}
    entries = manifest.get("catalogo", [])
    if not entries or len(entries) > MAX_PROJECTS:
        fail(f"el catálogo debe tener entre 1 y {MAX_PROJECTS} proyectos")
    locked_repos = {}
    projects = []
    seen = set()
    for entry in entries:
        repo = repos.get(entry["repo"]) or fail(f"repo desconocido: {entry['repo']}")
        name = entry["project"]
        spec = next((p for p in repo.get("projects", []) if p.get("name") == name), None)
        if spec is not None:
            root, include = spec["root"], spec.get("include", ["."])
        else:
            parent = next((p["perSubdir"] for p in repo.get("projects", []) if "perSubdir" in p and name.startswith(p["perSubdir"] + "/")), None)
            if parent is None:
                fail(f"proyecto desconocido: {entry['repo']}/{name}")
            root, include = name, ["."]
        ident = entry["id"]
        if not NAME.match(ident) or ident in seen:
            fail(f"id no permitido o repetido: {ident}")
        seen.add(ident)
        slug = re.sub(r"[^A-Za-z0-9._-]", "-", name.rsplit("/", 1)[-1])
        projects.append({
            "id": ident,
            "titulo": entry["titulo"],
            "lenguaje": repo["language"],
            "repo": repo["name"],
            "proyecto": name,
            "dir": f"{repo['name']}/{slug}",
            "raiz": safe_relative(root),
            "incluir": [safe_relative(i) for i in include],
        })
        locked_repos[repo["name"]] = {
            "nombre": repo["name"],
            "repo": repo["repo"],
            "commit": repo["commit"],
            "licencia": repo["license"],
        }
    dirs = [p["dir"] for p in projects]
    if len(set(dirs)) != len(dirs):
        fail("dos proyectos caen en la misma carpeta")
    return {
        "version": 1,
        "extensiones": manifest["extensions"],
        "repos": list(locked_repos.values()),
        "proyectos": projects,
    }


def check_repo(repo):
    if not REPO.match(repo["repo"]) or not NAME.match(repo["nombre"]) or not COMMIT.match(repo["commit"]):
        fail(f"repo no válido: {repo}")


def download(repo, folder):
    check_repo(repo)
    url = f"https://codeload.github.com/{repo['repo']}/tar.gz/{repo['commit']}"
    target = os.path.join(folder, f"{repo['nombre']}.tar.gz")
    digest = hashlib.sha256()
    size = 0
    request = urllib.request.Request(url, headers={"User-Agent": "legacy2modern-catalogo"})
    with urllib.request.urlopen(request, timeout=120) as response, open(target, "wb") as out:
        if response.geturl() != url:
            fail(f"redirección inesperada para {url}")
        while True:
            chunk = response.read(1 << 20)
            if not chunk:
                break
            size += len(chunk)
            if size > MAX_DOWNLOAD:
                fail(f"{url} supera {MAX_DOWNLOAD} bytes")
            digest.update(chunk)
            out.write(chunk)
    print(f"{repo['nombre']} {repo['commit']} bytes={size}", file=sys.stderr)
    return target, digest.hexdigest()


def inside(rel, root, include):
    for folder in include:
        base = posixpath.normpath(posixpath.join(root, folder))
        if base == "." or rel.startswith(base + "/"):
            return True
    return False


def extract(lock, repo, archive, out):
    projects = [p for p in lock["proyectos"] if p["repo"] == repo["nombre"]]
    prefix = f"{repo['repo'].split('/')[1]}-{repo['commit']}/"
    licenses = 0
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar:
            if tar.pax_headers.get("comment") != repo["commit"]:
                fail(f"{repo['nombre']}: el tar no corresponde al commit {repo['commit']}")
            if not member.name.startswith(prefix) or not member.isreg() or member.size > MAX_FILE:
                continue
            rel = posixpath.normpath(member.name[len(prefix):])
            if rel.startswith("..") or rel.startswith("/") or "\\" in rel or "\0" in rel or ":" in rel:
                continue
            if "/" not in rel and LICENSE.match(rel):
                write(tar, member, os.path.join(out, repo["nombre"], rel))
                licenses += 1
                continue
            extension = rel.rsplit(".", 1)[-1].lower() if "." in posixpath.basename(rel) else ""
            for project in projects:
                if extension not in lock["extensiones"][project["lenguaje"]]:
                    continue
                if not inside(rel, project["raiz"], project["incluir"]):
                    continue
                inner = rel if project["raiz"] == "." else rel[len(project["raiz"]) + 1:]
                if any(part.startswith(".") for part in inner.split("/")) or len(inner.split("/")) > 8:
                    continue
                write(tar, member, os.path.join(out, *project["dir"].split("/"), *inner.split("/")))
    if licenses == 0:
        fail(f"{repo['nombre']}: no se encontró LICENSE ni NOTICE")


def write(tar, member, target):
    os.makedirs(os.path.dirname(target), mode=0o755, exist_ok=True)
    source = tar.extractfile(member)
    with open(target, "wb") as handle:
        shutil.copyfileobj(source, handle)
    os.chmod(target, 0o644)


def measure(out, project):
    files = 0
    total = 0
    lines = 0
    for folder, _, names in os.walk(os.path.join(out, *project["dir"].split("/"))):
        for name in names:
            with open(os.path.join(folder, name), "rb") as handle:
                data = handle.read()
            files += 1
            total += len(data)
            lines += len(data.decode("utf-8", "replace").splitlines())
    if files == 0 or files > MAX_FILES or total > MAX_BYTES or lines > MAX_LINES:
        fail(f"{project['id']}: {files} archivos, {total} bytes, {lines} líneas fuera de los límites")
    return files, total, lines


def materialize(lock, out, folder):
    if os.path.exists(out) and os.listdir(out):
        fail(f"{out} debe no existir o estar vacía")
    os.makedirs(out, mode=0o755, exist_ok=True)
    for repo in lock["repos"]:
        if not SHA256.match(repo.get("sha256", "")):
            fail(f"{repo['nombre']}: falta sha256 en el lock")
        archive, digest = download(repo, folder)
        if digest != repo["sha256"]:
            fail(f"{repo['nombre']}: sha256 {digest} no coincide con {repo['sha256']}")
        extract(lock, repo, archive, out)
        os.remove(archive)
    index = {"version": 1, "proyectos": []}
    for project in lock["proyectos"]:
        files, total, lines = measure(out, project)
        repo = next(r for r in lock["repos"] if r["nombre"] == project["repo"])
        print(f"{project['id']} archivos={files} bytes={total} lineas={lines}", file=sys.stderr)
        ruta = project["raiz"]
        if len(project["incluir"]) == 1 and project["incluir"][0] != ".":
            ruta = posixpath.normpath(posixpath.join(ruta, project["incluir"][0]))
        index["proyectos"].append({
            "id": project["id"],
            "titulo": project["titulo"],
            "lenguaje": project["lenguaje"],
            "dir": project["dir"],
            "origen": {
                "repo": repo["repo"],
                "commit": repo["commit"],
                "licencia": repo["licencia"],
                "ruta": ruta,
            },
        })
    with open(os.path.join(out, "catalogo.json"), "w", encoding="utf-8") as handle:
        json.dump(index, handle, indent=2, ensure_ascii=False)
        handle.write("\n")
    for folder_path, dirs, names in os.walk(out):
        os.chmod(folder_path, 0o755)
        for name in names:
            os.chmod(os.path.join(folder_path, name), 0o644)


def main():
    parser = argparse.ArgumentParser(prog="catalogo")
    sub = parser.add_subparsers(dest="command", required=True)
    lock_cmd = sub.add_parser("bloquear")
    lock_cmd.add_argument("--manifest", required=True)
    lock_cmd.add_argument("--lock", required=True)
    build_cmd = sub.add_parser("materializar")
    build_cmd.add_argument("--lock", required=True)
    build_cmd.add_argument("--salida", required=True)
    args = parser.parse_args()
    if args.command == "bloquear":
        with open(args.manifest, encoding="utf-8") as handle:
            lock = resolve(json.load(handle))
        with tempfile.TemporaryDirectory() as folder:
            for repo in lock["repos"]:
                archive, repo["sha256"] = download(repo, folder)
                extract(lock, repo, archive, os.path.join(folder, "prueba"))
                os.remove(archive)
            for project in lock["proyectos"]:
                files, total, lines = measure(os.path.join(folder, "prueba"), project)
                print(f"{project['id']} archivos={files} bytes={total} lineas={lines}", file=sys.stderr)
        with open(args.lock, "w", encoding="utf-8") as handle:
            json.dump(lock, handle, indent=2, ensure_ascii=False)
            handle.write("\n")
    else:
        with open(args.lock, encoding="utf-8") as handle:
            lock = json.load(handle)
        for repo in lock["repos"]:
            check_repo(repo)
        with tempfile.TemporaryDirectory() as folder:
            materialize(lock, args.salida, folder)


if __name__ == "__main__":
    main()
