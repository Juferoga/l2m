import argparse
import difflib
import json
import os
import shutil
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from equivalence import COMPILE_TIMEOUT, ICON, JAVA_STUBS, export_tar, log, normalize, run, tail, toolchain

TARGETS = ["java", "node", "python", "go", "rust"]
DEFAULT_TARGETS = ["java", "node", "python", "go", "rust"]
DIFF_LIMIT = 60

SPRING_STUBS = {
    "org/springframework/boot/SpringApplication.java": """package org.springframework.boot;

public final class SpringApplication {
    private SpringApplication() {
    }

    public static Object run(Class<?> source, String... args) {
        return null;
    }
}
""",
    "org/springframework/boot/autoconfigure/SpringBootApplication.java": """package org.springframework.boot.autoconfigure;

public @interface SpringBootApplication {
}
""",
}

JAVA_PROJECT_MAIN = """import java.lang.reflect.Constructor;
import java.util.HashMap;
import java.util.Map;

public final class L2mProjectMain {
    private static final Map<Class<?>, Object> BEANS = new HashMap<>();

    private static Object bean(Class<?> type) throws Exception {
        Object existing = BEANS.get(type);
        if (existing != null) {
            return existing;
        }
        Constructor<?> constructor = type.getDeclaredConstructors()[0];
        Class<?>[] params = constructor.getParameterTypes();
        Object[] args = new Object[params.length];
        for (int i = 0; i < params.length; i++) {
            args[i] = bean(params[i]);
        }
        constructor.setAccessible(true);
        Object created = constructor.newInstance(args);
        BEANS.put(type, created);
        return created;
    }

    public static void main(String[] args) throws Exception {
        Object entry = bean(Class.forName(args[0]));
        ((org.springframework.boot.CommandLineRunner) entry).run(new String[0]);
    }
}
"""


def language_of(project):
    names = [p.suffix.lower() for p in project.rglob("*") if p.is_file() and "standalone" not in p.parts]
    if any(ext in (".cbl", ".cob", ".cpy") for ext in names):
        return "cobol"
    return "delphi"


def migrate(source_dir, language, target, out_dir):
    result = run(
        ["migrador-worker", "project", "--from", language, "--to", target, "--dir", str(source_dir), "--out", str(out_dir), "--report"],
        timeout=COMPILE_TIMEOUT,
    )
    if result["timeout"] or result["code"] != 0:
        return None, tail(result["stderr"] or result["stdout"])
    try:
        return json.loads(result["stdout"]), None
    except json.JSONDecodeError as error:
        return None, f"salida no es JSON: {error}"


def build_and_run(target, tree, entrypoint, scratch):
    if target == "java":
        stubs = scratch / "stubs"
        sources = []
        for relative, content in {**JAVA_STUBS, **SPRING_STUBS}.items():
            path = stubs / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
            sources.append(path)
        main = stubs / "L2mProjectMain.java"
        main.write_text(JAVA_PROJECT_MAIN)
        sources.append(main)
        sources.extend(sorted((tree / "src" / "main" / "java").rglob("*.java")))
        classes = scratch / "classes"
        entry_class = ".".join(Path(entrypoint).relative_to("src/main/java").with_suffix("").parts)
        compile_command = ["javac", "-J-Xmx384m", "-encoding", "UTF-8", "-nowarn", "-d", str(classes)] + [str(s) for s in sources]
        run_command = ["java", "-Duser.language=es", "-Duser.country=CO", "-Xmx256m", "-XX:+UseSerialGC", "-XX:TieredStopAtLevel=1", "-cp", str(classes), "L2mProjectMain", entry_class]
        cwd = tree
    elif target == "node":
        compile_command = ["node", "--check", str(tree / entrypoint)]
        run_command = ["node", entrypoint]
        cwd = tree
    elif target == "python":
        compile_command = ["python3", "-I", "-c", "import ast,pathlib,sys; [ast.parse(p.read_text(), str(p)) for p in pathlib.Path(sys.argv[1]).rglob('*.py')]", str(tree)]
        run_command = ["python3", "-E", "-s", "-m", "app"]
        cwd = tree
    elif target == "go":
        binary = scratch / "program.bin"
        compile_command = ["go", "build", "-o", str(binary), "."]
        run_command = [str(binary)]
        cwd = tree
    else:
        binary = scratch / "program.bin"
        compile_command = ["rustc", "--edition", "2024", "-O", "-o", str(binary), str(tree / "src" / "main.rs")]
        run_command = [str(binary)]
        cwd = tree
    built = run(compile_command, cwd=cwd, timeout=COMPILE_TIMEOUT, merge=True)
    if built["timeout"]:
        return {"status": "timeout", "phase": "compile", "detail": tail(built["stdout"])}
    if built["code"] != 0:
        return {"status": "compile_error", "detail": tail(built["stdout"]), "command": " ".join(compile_command)}
    executed = run(run_command, cwd=cwd, merge=True)
    if executed["timeout"]:
        return {"status": "timeout", "phase": "run", "output": executed["stdout"]}
    if executed["code"] != 0:
        return {"status": "run_error", "exitCode": executed["code"], "output": executed["stdout"], "detail": tail(executed["stdout"])}
    return {"status": "ran", "output": executed["stdout"], "ms": executed["ms"]}


def check(project, language, target, scratch, out):
    work = scratch / project.name / target
    source = work / "source"
    shutil.copytree(project, source, ignore=shutil.ignore_patterns("standalone", "build"))
    tree = work / "generated"
    cell = {"project": project.name, "target": target}
    report, error = migrate(source, language, target, tree)
    if report is None:
        cell.update(status="translate_error", detail=error)
        return cell
    result = report["result"]
    cell.update(
        summary=result["report"]["summary"],
        coverage=report["metrics"].get("coverage"),
        entrypoint=result["entrypoint"],
        files=result["files"],
        warnings=[f"{w['path']}:{w['line']} {w['code']}" for w in result["report"]["warnings"]],
        graph=result["report"]["graph"],
    )
    shutil.copytree(tree, out / "projects" / project.name / target)
    outcome = build_and_run(target, tree, result["entrypoint"], work)
    output = outcome.get("output")
    if output is not None:
        path = out / "projects" / project.name / f"{target}-output.txt"
        path.write_text(output)
    if outcome["status"] != "ran":
        cell.update({k: v for k, v in outcome.items() if k != "output"})
        return cell
    expected = normalize((project / "expected-output.txt").read_text())
    actual = normalize(output)
    if expected == actual:
        cell["status"] = "equivalent"
    else:
        diff = list(difflib.unified_diff(expected.split("\n"), actual.split("\n"), fromfile="expected-output.txt", tofile=f"proyecto {target}", lineterm=""))
        cell["status"] = "differs"
        cell["diff"] = "\n".join(diff[:DIFF_LIMIT] + (["... (diff truncado)"] if len(diff) > DIFF_LIMIT else []))
    return cell


def markdown(data):
    lines = ["# Equivalencia de proyectos", ""]
    lines.append(f"Motor `{data['toolchain']['engine']}`. Duración {data['durationSeconds']} s.")
    lines.append("")
    lines.append("Cada proyecto de ejemplo se migra completo con `migrador-worker project`, se compila y se ejecuta el proyecto generado sin red y se compara su salida con `expected-output.txt` (salida del original con GnuCOBOL o Free Pascal). Java se compila con `javac` y dobles mínimos de SLF4J y Spring; el arnés crea los beans por constructor y llama a `run`.")
    lines.append("")
    lines.append("Totales: " + ", ".join(f"{ICON.get(k, '')} {k}: {v}" for k, v in data["counts"].items()))
    lines.append("")
    lines.append("| Proyecto | " + " | ".join(TARGETS) + " |")
    lines.append("| --- | " + " | ".join("---" for _ in TARGETS) + " |")
    by = {}
    for cell in data["cells"]:
        by.setdefault(cell["project"], {})[cell["target"]] = cell
    for project, cells in by.items():
        row = [f"`{project}`"]
        for target in TARGETS:
            cell = cells.get(target)
            if cell is None:
                row.append("-")
            elif cell["status"] == "equivalent":
                row.append(ICON["equivalent"])
            else:
                row.append(f"{ICON.get(cell['status'], '')} {cell['status'].replace('_', ' ')}")
        lines.append("| " + " | ".join(row) + " |")
    lines.append("")
    for project, cells in by.items():
        first = next(iter(cells.values()))
        lines.append(f"## `{project}`")
        lines.append("")
        if first.get("graph"):
            lines.append("Grafo:")
            lines.append("")
            lines.append("```json\n" + json.dumps(first["graph"], ensure_ascii=False) + "\n```")
            lines.append("")
        for target in TARGETS:
            cell = cells.get(target)
            if cell is None:
                continue
            lines.append(f"### {ICON.get(cell['status'], '')} {target} ({cell['status']})")
            lines.append("")
            if cell.get("summary"):
                lines.append(f"{cell['summary']}. Entrada `{cell.get('entrypoint')}`.")
                lines.append("")
            if cell.get("warnings"):
                lines.append("Warnings: " + ", ".join(f"`{w}`" for w in cell["warnings"]))
                lines.append("")
            if cell.get("diff"):
                lines.append("```diff\n" + cell["diff"] + "\n```")
                lines.append("")
            elif cell.get("detail"):
                lines.append("```text\n" + cell["detail"] + "\n```")
                lines.append("")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", default=os.environ.get("L2M_SAMPLES", "/work/samples"))
    parser.add_argument("--out", default=os.environ.get("L2M_OUT", "/work/out"))
    parser.add_argument("--scratch", default=os.environ.get("L2M_SCRATCH", "/tmp/l2m-projects"))
    parser.add_argument("--targets", default=",".join(DEFAULT_TARGETS))
    parser.add_argument("--tar", action="store_true")
    args = parser.parse_args()
    started = time.monotonic()
    samples = Path(args.samples)
    out = Path(args.out)
    scratch = Path(args.scratch)
    shutil.rmtree(scratch, ignore_errors=True)
    scratch.mkdir(parents=True)
    out.mkdir(parents=True, exist_ok=True)
    for child in out.iterdir():
        if child.is_dir():
            shutil.rmtree(child)
        else:
            child.unlink()
    versions = toolchain()
    versions["rustc"] = run(["rustc", "--version"], merge=True)["stdout"].strip() or "no disponible"
    targets = [t for t in args.targets.split(",") if t in TARGETS]
    cells = []
    for project in sorted(p for p in samples.iterdir() if (p / "expected-output.txt").exists()):
        language = language_of(project)
        for target in targets:
            try:
                cell = check(project, language, target, scratch, out)
            except Exception as error:
                cell = {"project": project.name, "target": target, "status": "run_error", "detail": f"fallo del arnés: {error!r}"}
            cells.append(cell)
            log(f"{ICON.get(cell['status'], '')} {project.name} -> {target}: {cell['status']}")
    counts = {}
    for cell in cells:
        counts[cell["status"]] = counts.get(cell["status"], 0) + 1
    data = {"toolchain": versions, "durationSeconds": round(time.monotonic() - started, 1), "counts": counts, "cells": cells}
    (out / "projects.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    (out / "projects-report.md").write_text(markdown(data))
    log("totales: " + json.dumps(counts, ensure_ascii=False))
    if args.tar:
        export_tar(out)
    return 0 if all(c["status"] == "equivalent" for c in cells) else 1


if __name__ == "__main__":
    sys.exit(main())
