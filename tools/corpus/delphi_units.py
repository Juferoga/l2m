"""Compare two worker binaries on identical Delphi project inputs from the corpus."""
import argparse
from collections import Counter, defaultdict, deque
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

UNIT = re.compile(r"\bunit\s+([\w.]+)\s*;", re.I)
USES = re.compile(r"\buses\s+([^;]+);", re.I)
DECL = re.compile(r"\b([TI]\w+)\s*=\s*(?:packed\s+)?(?:class|interface|record|object)\b", re.I)
DIAGNOSTIC = re.compile(r"(?:heredado de |sin heredar de |redefine un método de |El tipo )(\w+)|es un miembro de (\w+)")
COMMENTS = re.compile(r"\{[^}]*\}|\(\*.*?\*\)|//[^\n]*", re.S)


def batches(paths):
    units = defaultdict(list)
    uses = {}
    declared = defaultdict(set)
    groups = defaultdict(list)
    oversized = []
    for path in paths:
        source = COMMENTS.sub(" ", path.read_bytes().decode("latin-1"))
        for name in DECL.findall(source):
            declared[name.lower()].add(path)
        if path.stat().st_size > 65536:
            oversized.append(path)
            continue
        unit = UNIT.search(source)
        if unit:
            units[unit[1].lower()].append(path)
        groups[path.parent, None if unit else path].append(path)
        uses[path] = [m[1].lower() for clause in USES.findall(source) for item in clause.split(",")
                      if (m := re.match(r"\s*([\w.]+)", item))]
    for siblings in groups.values():
        for start in range(0, len(siblings), 12):
            subjects = siblings[start:start + 12]
            included = set(subjects)
            pending = deque(subjects)
            while pending and len(included) < 64:
                path = pending.popleft()
                for unit in uses[path]:
                    candidates = units[unit]
                    local = [p for p in candidates if p.parent == path.parent]
                    matches = local or candidates
                    if len(matches) == 1 and matches[0] not in included:
                        included.add(matches[0])
                        pending.append(matches[0])
                        if len(included) == 64:
                            break
            yield subjects, included, declared
    if oversized:
        yield oversized, set(), declared


def measure(binary, directory, output, names, subjects, declared):
    try:
        proc = subprocess.run([binary, "project", "--from", "delphi", "--to", "java",
                               "--dir", directory, "--out", output, "--report"],
                              capture_output=True, timeout=45, check=True)
        files = {f["path"]: f for f in json.loads(proc.stdout)["result"]["report"]["perFile"]}
    except (ValueError, subprocess.SubprocessError) as error:
        return {str(p): {"error": type(error).__name__} for p in subjects}
    results = {}
    for path in subjects:
        f = files.get(names[path])
        if not f or not f["output"]:
            results[str(path)] = {"error": "omitted"}
            continue
        counts = Counter()
        for warning in f["warnings"]:
            match = DIAGNOSTIC.search(warning["message"])
            if match:
                name = next(value for value in match.groups() if value).lower()
                if declared[name] - {path}:
                    counts[name] += 1
        results[str(path)] = dict(local=sum(counts.values()), types=counts,
                                  statements=f["statements"], translated=f["statementsTranslated"])
    return results


def compare(job, binaries):
    subjects, included, declared = job
    if not included:
        return {str(p): {"excluded": "size"} for p in subjects}
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        directory = root / "source"
        directory.mkdir()
        names = {}
        for i, path in enumerate(sorted(included)):
            names[path] = f"unit{i}{path.suffix.lower()}"
            (directory / names[path]).write_bytes(path.read_bytes())
        runs = [measure(binary, directory, root / str(i), names, subjects, declared)
                for i, binary in enumerate(binaries)]
        return {str(p): {"before": runs[0][str(p)], "after": runs[1][str(p)]} for p in subjects}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("corpus", "baseline", "candidate", "output"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--jobs", type=int, default=4)
    args = parser.parse_args()
    manifest = json.loads(Path(__file__).with_name("manifest.json").read_text())
    binaries = [args.baseline.resolve(), args.candidate.resolve()]
    with ThreadPoolExecutor(args.jobs) as pool, args.output.open("w") as out:
        for repo in manifest["repos"]:
            if repo["language"] != "delphi":
                continue
            root = args.corpus / repo["name"]
            if not root.is_dir():
                raise FileNotFoundError(root)
            paths = sorted(p for p in root.rglob("*") if p.suffix.lower() in {".pas", ".dpr"})
            for result in pool.map(lambda job: compare(job, binaries), batches(paths)):
                for path, row in result.items():
                    print(json.dumps(dict(repo=repo["name"], path=os.path.relpath(path, root), **row)), file=out)
            out.flush()
            print(repo["name"], len(paths), flush=True)


if __name__ == "__main__":
    main()
