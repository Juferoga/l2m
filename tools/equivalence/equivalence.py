import argparse
import concurrent.futures
import difflib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import time
from pathlib import Path

TARGETS = ["java", "node", "python", "go", "rust"]
SOURCE_BY_EXT = {".cbl": "cobol", ".cob": "cobol", ".cpy": "cobol", ".pas": "delphi", ".dpr": "delphi"}
COMPILE_TIMEOUT = 180
RUN_TIMEOUT = 30
DIFF_LIMIT = 40

ICON = {
    "equivalent": "✅",
    "differs": "❌",
    "translate_error": "💥",
    "compile_error": "💥",
    "run_error": "💥",
    "timeout": "💥",
    "original_error": "⚠️",
}

JAVA_STUBS = {
    "org/slf4j/Logger.java": """package org.slf4j;

public interface Logger {
    void trace(String format, Object... args);
    void debug(String format, Object... args);
    void info(String format, Object... args);
    void warn(String format, Object... args);
    void error(String format, Object... args);
}
""",
    "org/slf4j/LoggerFactory.java": """package org.slf4j;

public final class LoggerFactory {
    private LoggerFactory() {
    }

    public static Logger getLogger(Class<?> type) {
        return new StdoutLogger();
    }

    public static Logger getLogger(String name) {
        return new StdoutLogger();
    }

    static final class StdoutLogger implements Logger {
        private static String format(String format, Object... args) {
            StringBuilder out = new StringBuilder();
            int next = 0;
            int index = 0;
            while (index < format.length()) {
                if (index + 1 < format.length() && format.charAt(index) == '{' && format.charAt(index + 1) == '}' && next < args.length) {
                    out.append(String.valueOf(args[next++]));
                    index += 2;
                } else {
                    out.append(format.charAt(index));
                    index++;
                }
            }
            return out.toString();
        }

        private static void print(String format, Object... args) {
            System.out.println(format(format, args));
            System.out.flush();
        }

        public void trace(String format, Object... args) { print(format, args); }
        public void debug(String format, Object... args) { print(format, args); }
        public void info(String format, Object... args) { print(format, args); }
        public void warn(String format, Object... args) { print(format, args); }
        public void error(String format, Object... args) { print(format, args); }
    }
}
""",
    "org/springframework/boot/CommandLineRunner.java": """package org.springframework.boot;

public interface CommandLineRunner {
    void run(String... args) throws Exception;
}
""",
    "org/springframework/stereotype/Component.java": """package org.springframework.stereotype;

public @interface Component {
}
""",
    "org/springframework/stereotype/Service.java": """package org.springframework.stereotype;

public @interface Service {
}
""",
}

JAVA_MAIN = """public final class L2mMain {
    public static void main(String[] args) throws Exception {
        new %s().run(args);
    }
}
"""

GO_MOD = "module l2m.local/run\n\ngo 1.24\n"


def log(message):
    print(message, file=sys.stderr, flush=True)


def run(command, cwd=None, timeout=RUN_TIMEOUT, stdin=None, merge=False):
    started = time.monotonic()
    try:
        completed = subprocess.run(
            command,
            cwd=cwd,
            input=stdin,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT if merge else subprocess.PIPE,
            timeout=timeout,
            text=True,
            errors="replace",
        )
    except subprocess.TimeoutExpired as error:
        return {"code": None, "stdout": error.stdout or "", "stderr": error.stderr or "", "timeout": True, "ms": int((time.monotonic() - started) * 1000)}
    except OSError as error:
        return {"code": 127, "stdout": "", "stderr": str(error), "timeout": False, "ms": 0}
    return {
        "code": completed.returncode,
        "stdout": completed.stdout or "",
        "stderr": completed.stderr or "",
        "timeout": False,
        "ms": int((time.monotonic() - started) * 1000),
    }


def normalize(text):
    lines = text.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    lines = [line.rstrip() for line in lines]
    while lines and lines[-1] == "":
        lines.pop()
    return "\n".join(lines)


def tail(text, limit=1500):
    text = text.strip()
    return text if len(text) <= limit else "..." + text[-limit:]


def stage_data(source, workdir):
    data = source.with_name(source.stem + ".datos")
    if data.is_dir():
        for path in sorted(data.iterdir()):
            if path.is_file():
                shutil.copyfile(path, workdir / path.name)


def compile_original(source, language, workdir):
    workdir.mkdir(parents=True, exist_ok=True)
    local = workdir / source.name
    shutil.copyfile(source, local)
    binary = workdir / "original.bin"
    if language == "cobol":
        command = ["cobc", "-x", "-o", str(binary), str(local)]
    else:
        units = workdir / "units"
        units.mkdir(exist_ok=True)
        command = ["fpc", "-Mdelphi", "-v0", "-FU" + str(units), "-o" + str(binary), str(local)]
    built = run(command, cwd=workdir, timeout=COMPILE_TIMEOUT, merge=True)
    if built["timeout"] or built["code"] != 0 or not binary.exists():
        return {"status": "original_error", "detail": tail(built["stdout"]), "command": " ".join(command)}
    stage_data(source, workdir)
    executed = run([str(binary)], cwd=workdir)
    if executed["timeout"] or executed["code"] != 0:
        return {"status": "original_error", "detail": tail(executed["stdout"] + executed["stderr"]), "command": " ".join(command)}
    return {"status": "ok", "stdout": executed["stdout"], "stderr": executed["stderr"], "command": " ".join(command), "ms": executed["ms"]}


def translate(source_text, language, target, file_name):
    result = run(
        ["migrador-worker", "translate", "--from", language, "--to", target, "--report", "--file-name", file_name],
        stdin=source_text,
        timeout=COMPILE_TIMEOUT,
    )
    if result["timeout"] or result["code"] != 0:
        return None, tail(result["stderr"] or result["stdout"])
    try:
        return json.loads(result["stdout"]), None
    except json.JSONDecodeError as error:
        return None, f"salida no es JSON: {error}"


def build_and_run(target, file_name, code, workdir, source=None):
    workdir.mkdir(parents=True, exist_ok=True)
    if target == "java":
        sources = []
        for relative, content in JAVA_STUBS.items():
            path = workdir / "src" / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
            sources.append(path)
        match = re.search(r"^package\s+([\w.]+)\s*;", code, re.MULTILINE)
        package = match.group(1) if match else ""
        class_name = Path(file_name).stem
        program = workdir / "src" / Path(*package.split(".")) / file_name if package else workdir / "src" / file_name
        program.parent.mkdir(parents=True, exist_ok=True)
        program.write_text(code)
        sources.append(program)
        main = workdir / "src" / "L2mMain.java"
        main.write_text(JAVA_MAIN % (f"{package}.{class_name}" if package else class_name))
        sources.append(main)
        classes = workdir / "classes"
        compile_command = ["javac", "-J-Xmx384m", "-encoding", "UTF-8", "-nowarn", "-d", str(classes)] + [str(s) for s in sources]
        run_command = ["java", "-Duser.language=es", "-Duser.country=CO", "-Xmx256m", "-XX:+UseSerialGC", "-XX:TieredStopAtLevel=1", "-cp", str(classes), "L2mMain"]
    elif target == "node":
        program = workdir / file_name
        program.write_text(code)
        compile_command = ["node", "--check", str(program)]
        run_command = ["node", str(program)]
    elif target == "python":
        program = workdir / file_name
        program.write_text(code)
        compile_command = ["python3", "-I", "-c", "import ast,sys; ast.parse(open(sys.argv[1]).read(), sys.argv[1])", str(program)]
        run_command = ["python3", "-I", str(program)]
    elif target == "rust":
        program = workdir / file_name
        program.write_text(code)
        binary = workdir / "program.bin"
        compile_command = ["rustc", "--edition", "2024", "-O", "-D", "warnings", "-o", str(binary), str(program)]
        run_command = [str(binary)]
    else:
        program = workdir / file_name
        program.write_text(code)
        (workdir / "go.mod").write_text(GO_MOD)
        binary = workdir / "program.bin"
        compile_command = ["go", "build", "-o", str(binary), "."]
        run_command = [str(binary)]
    built = run(compile_command, cwd=workdir, timeout=COMPILE_TIMEOUT, merge=True)
    if built["timeout"]:
        return {"status": "timeout", "phase": "compile", "detail": tail(built["stdout"])}
    if built["code"] != 0:
        return {"status": "compile_error", "detail": tail(built["stdout"]), "command": " ".join(compile_command)}
    if source is not None:
        stage_data(source, workdir)
    executed = run(run_command, cwd=workdir, merge=True)
    if executed["timeout"]:
        return {"status": "timeout", "phase": "run", "output": executed["stdout"]}
    if executed["code"] != 0:
        return {"status": "run_error", "exitCode": executed["code"], "output": executed["stdout"], "detail": tail(executed["stdout"])}
    return {"status": "ran", "output": executed["stdout"], "ms": executed["ms"], "command": " ".join(run_command)}


def check_cell(program, target, scratch, out):
    source = program["path"]
    language = program["language"]
    text = source.read_text()
    report, error = translate(text, language, target, source.name)
    cell = {"program": program["id"], "target": target}
    if report is None:
        cell.update(status="translate_error", detail=error)
        return cell
    result = report["result"]
    file_name = result["fileName"]
    code = result["code"]
    warnings = result["report"]["warnings"]
    cell.update(
        fileName=file_name,
        summary=result["report"]["summary"],
        coverage=report["metrics"].get("coverage"),
        warnings=[f"{w['code']}@{w['line']}" for w in warnings],
    )
    translated = out / "translated" / program["id"] / target / file_name
    translated.parent.mkdir(parents=True, exist_ok=True)
    translated.write_text(code)
    outcome = build_and_run(target, file_name, code, scratch / program["id"] / target, source)
    if outcome["status"] != "ran":
        cell.update({k: v for k, v in outcome.items() if k != "output"})
        if "output" in outcome:
            write_output(out, program["id"], target, outcome["output"])
        return cell
    expected = normalize(program["original"]["stdout"])
    actual = normalize(outcome["output"])
    write_output(out, program["id"], target, outcome["output"])
    if expected == actual:
        cell["status"] = "equivalent"
    else:
        diff = list(
            difflib.unified_diff(
                expected.split("\n"),
                actual.split("\n"),
                fromfile=f"original ({language})",
                tofile=f"traducido ({target})",
                lineterm="",
            )
        )
        cell["status"] = "differs"
        cell["diffLines"] = len(diff)
        cell["diff"] = "\n".join(diff[:DIFF_LIMIT] + (["... (diff truncado)"] if len(diff) > DIFF_LIMIT else []))
    return cell


def write_output(out, program_id, name, text):
    path = out / "outputs" / program_id / f"{name}.txt"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def discover(samples):
    programs = []
    for path in sorted(samples.glob("*/standalone/*")):
        language = SOURCE_BY_EXT.get(path.suffix.lower())
        if language and path.suffix.lower() != ".cpy":
            programs.append({"id": f"{path.parent.parent.name}/{path.stem}", "path": path, "language": language})
    return programs


def project_baseline(project, scratch, out):
    copy = scratch / "projects" / project.name
    shutil.copytree(project, copy, ignore=shutil.ignore_patterns("build", "standalone"))
    built = run(["make", "-s", "--no-print-directory", "build"], cwd=copy, timeout=COMPILE_TIMEOUT, merge=True)
    entry = {"project": project.name, "build": "ok" if built["code"] == 0 else "error", "buildLog": tail(built["stdout"])}
    if built["code"] == 0:
        executed = run(["make", "-s", "--no-print-directory", "run"], cwd=copy)
        entry["runExitCode"] = executed["code"]
        entry["stderr"] = tail(executed["stderr"])
        write_output(out, f"projects/{project.name}", "original-output", executed["stdout"])
        expected_file = project / "expected-output.txt"
        if expected_file.exists():
            same = normalize(expected_file.read_text()) == normalize(executed["stdout"])
            entry["matchesExpected"] = same
            if not same:
                entry["expectedDiff"] = "\n".join(
                    difflib.unified_diff(
                        normalize(expected_file.read_text()).split("\n"),
                        normalize(executed["stdout"]).split("\n"),
                        fromfile="expected-output.txt",
                        tofile="ejecucion",
                        lineterm="",
                    )
                )
        else:
            entry["matchesExpected"] = None
    files = []
    for path in sorted(p for p in project.rglob("*") if p.is_file() and p.suffix.lower() in SOURCE_BY_EXT and "standalone" not in p.parts):
        language = SOURCE_BY_EXT[path.suffix.lower()]
        row = {"file": str(path.relative_to(project)), "language": language, "targets": {}}
        for target in TARGETS:
            report, error = translate(path.read_text(), language, target, path.name)
            if report is None:
                row["targets"][target] = {"status": "translate_error", "detail": error}
                continue
            result = report["result"]
            row["targets"][target] = {
                "fileName": result["fileName"],
                "summary": result["report"]["summary"],
                "coverage": report["metrics"].get("coverage"),
                "warnings": [f"{w['code']}@{w['line']}" for w in result["report"]["warnings"]],
            }
        files.append(row)
    entry["files"] = files
    return entry


def toolchain():
    probes = {
        "engine": ["migrador-worker", "version"],
        "cobc": ["cobc", "--version"],
        "fpc": ["fpc", "-iV"],
        "javac": ["javac", "-version"],
        "node": ["node", "--version"],
        "python3": ["python3", "--version"],
        "go": ["go", "version"],
        "rustc": ["rustc", "--version"],
    }
    versions = {}
    for name, command in probes.items():
        result = run(command, merge=True)
        versions[name] = result["stdout"].strip().split("\n")[0] if result["code"] == 0 else "no disponible"
    return versions


def markdown(data):
    lines = ["# Reporte de equivalencia", ""]
    lines.append(f"Motor `{data['toolchain']['engine']}`. Duración {data['durationSeconds']} s.")
    lines.append("")
    lines.append("Herramientas: " + ", ".join(f"`{k}`: {v}" for k, v in data["toolchain"].items() if k != "engine"))
    lines.append("")
    lines.append("Criterio: salida estándar del original contra salida estándar más error estándar del traducido. Solo se normalizan CRLF, espacios al final de cada línea y líneas vacías al final.")
    lines.append("")
    counts = data["counts"]
    lines.append("Totales: " + ", ".join(f"{ICON.get(k, '')} {k}: {v}" for k, v in counts.items()))
    lines.append("")
    lines.append("## Matriz")
    lines.append("")
    lines.append("| Programa | " + " | ".join(TARGETS) + " |")
    lines.append("| --- | " + " | ".join("---" for _ in TARGETS) + " |")
    by_program = {}
    for cell in data["cells"]:
        by_program.setdefault(cell["program"], {})[cell["target"]] = cell
    for program in data["programs"]:
        cells = by_program.get(program["id"], {})
        row = [f"`{program['id']}`"]
        for target in TARGETS:
            cell = cells.get(target)
            if cell is None:
                row.append(ICON["original_error"])
            else:
                label = cell["status"].replace("_", " ")
                row.append(f"{ICON[cell['status']]} {label}" if cell["status"] != "equivalent" else ICON["equivalent"])
        lines.append("| " + " | ".join(row) + " |")
    lines.append("")
    lines.append("## Originales")
    lines.append("")
    for program in data["programs"]:
        original = program["original"]
        lines.append(f"### `{program['id']}` ({program['language']})")
        lines.append("")
        if original["status"] != "ok":
            lines.append(f"El original no compiló o no corrió: `{original['command']}`")
            lines.append("")
            lines.append("```text\n" + original.get("detail", "") + "\n```")
        else:
            lines.append("```text\n" + normalize(original["stdout"]) + "\n```")
            if original["stderr"].strip():
                lines.append("")
                lines.append("stderr del original (no entra en la comparación):")
                lines.append("")
                lines.append("```text\n" + tail(original["stderr"], 400) + "\n```")
        lines.append("")
    lines.append("## Detalle de diferencias y errores")
    lines.append("")
    for cell in data["cells"]:
        if cell["status"] == "equivalent":
            continue
        lines.append(f"### {ICON[cell['status']]} `{cell['program']}` → {cell['target']} ({cell['status']})")
        lines.append("")
        if cell.get("warnings"):
            lines.append("Warnings del motor: " + ", ".join(f"`{w}`" for w in cell["warnings"]))
            lines.append("")
        if cell.get("diff"):
            lines.append("```diff\n" + cell["diff"] + "\n```")
        elif cell.get("detail"):
            lines.append("```text\n" + cell["detail"] + "\n```")
        lines.append("")
    lines.append("## Proyectos completos (línea base para un futuro modo proyecto)")
    lines.append("")
    for project in data["projects"]:
        lines.append(f"### `{project['project']}`")
        lines.append("")
        state = project.get("matchesExpected")
        verdict = "coincide con `expected-output.txt`" if state else ("no existe `expected-output.txt`" if state is None else "NO coincide con `expected-output.txt`")
        lines.append(f"Compilación: {project['build']}. Ejecución del original: {verdict}.")
        lines.append("")
        if project.get("expectedDiff"):
            lines.append("```diff\n" + project["expectedDiff"] + "\n```")
            lines.append("")
        lines.append("| Archivo | " + " | ".join(TARGETS) + " |")
        lines.append("| --- | " + " | ".join("---" for _ in TARGETS) + " |")
        for row in project["files"]:
            cells = []
            for target in TARGETS:
                info = row["targets"][target]
                if info.get("status") == "translate_error":
                    cells.append("💥 " + info["detail"].replace("|", "/").replace("\n", " ")[:120])
                else:
                    cov = info["coverage"]
                    warns = ", ".join(sorted(set(w.split("@")[0] for w in info["warnings"]))) or "sin warnings"
                    cells.append(f"cobertura {cov:.2f}; {warns}")
            lines.append(f"| `{row['file']}` | " + " | ".join(cells) + " |")
        lines.append("")
    return "\n".join(lines) + "\n"


def export_tar(out):
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w") as archive:
        for path in sorted(out.rglob("*")):
            archive.add(path, arcname=str(path.relative_to(out)), recursive=False)
    sys.stdout.buffer.write(buffer.getvalue())
    sys.stdout.buffer.flush()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", default=os.environ.get("L2M_SAMPLES", "/work/samples"))
    parser.add_argument("--out", default=os.environ.get("L2M_OUT", "/work/out"))
    parser.add_argument("--scratch", default=os.environ.get("L2M_SCRATCH", "/tmp/l2m"))
    parser.add_argument("--jobs", type=int, default=int(os.environ.get("L2M_JOBS", "2")))
    parser.add_argument("--only", default="")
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
    log("herramientas: " + json.dumps(versions, ensure_ascii=False))

    programs = [p for p in discover(samples) if args.only in p["id"]]
    for program in programs:
        program["original"] = compile_original(program["path"], program["language"], scratch / program["id"] / "original")
        if program["original"]["status"] == "ok":
            write_output(out, program["id"], "original", program["original"]["stdout"])
        log(f"original {program['id']}: {program['original']['status']}")

    jobs = [(p, t) for p in programs if p["original"]["status"] == "ok" for t in TARGETS]
    cells = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        futures = {pool.submit(check_cell, p, t, scratch, out): (p, t) for p, t in jobs}
        for future in concurrent.futures.as_completed(futures):
            program, target = futures[future]
            try:
                cell = future.result()
            except Exception as error:
                cell = {"program": program["id"], "target": target, "status": "run_error", "detail": f"fallo del arnés: {error!r}"}
            cells.append(cell)
            log(f"{ICON[cell['status']]} {cell['program']} -> {target}: {cell['status']}")
    order = {p["id"]: i for i, p in enumerate(programs)}
    cells.sort(key=lambda c: (order[c["program"]], TARGETS.index(c["target"])))

    projects = []
    if not args.only:
        for project in sorted(p for p in samples.iterdir() if (p / "Makefile").exists()):
            log(f"proyecto {project.name}")
            projects.append(project_baseline(project, scratch, out))

    counts = {}
    for cell in cells:
        counts[cell["status"]] = counts.get(cell["status"], 0) + 1
    broken_originals = [p["id"] for p in programs if p["original"]["status"] != "ok"]
    if broken_originals:
        counts["original_error"] = len(broken_originals)

    data = {
        "toolchain": versions,
        "durationSeconds": round(time.monotonic() - started, 1),
        "counts": counts,
        "programs": [
            {"id": p["id"], "language": p["language"], "source": str(p["path"].relative_to(samples)), "original": p["original"]}
            for p in programs
        ],
        "cells": cells,
        "projects": projects,
    }
    (out / "equivalence.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    (out / "equivalence-report.md").write_text(markdown(data))
    log("totales: " + json.dumps(counts, ensure_ascii=False))
    log(f"duracion: {data['durationSeconds']} s")

    failed = any(c["status"] != "equivalent" for c in cells) or bool(broken_originals)
    failed = failed or any(p.get("matchesExpected") is False or p.get("build") != "ok" for p in projects)
    if args.tar:
        export_tar(out)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
