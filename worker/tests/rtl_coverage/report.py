"""Run the embedded RTL fragments and map native line counts back to their files."""
import argparse
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import xml.etree.ElementTree as ET

TESTS = Path(__file__).resolve().parent
WORKER = TESTS.parents[1]


def assemble(directory, language, test, prefix="", suffix=""):
    extension = Path(test).suffix
    fragments = WORKER / "src/engine/emit" / language / "rtl"
    lines = prefix.splitlines()
    spans = []
    for name in ("cadenas", "lista", "diccionario", "bits"):
        path = fragments / (name + extension)
        if not path.exists():
            continue
        start = len(lines)
        lines.extend(path.read_text().splitlines())
        spans.append((path.relative_to(WORKER), start, len(lines)))
    lines.extend((TESTS / test).read_text().splitlines())
    lines.extend(suffix.splitlines())
    (directory / test).write_text("\n".join(lines) + "\n")
    return spans


def record(report, spans, counts):
    for path, start, end in spans:
        measured = [(line - start, hits) for line, hits in sorted(counts.items())
                    if start < line <= end]
        if not any(hits for _, hits in measured):
            raise ValueError(f"No executed lines for {path}")
        file = ET.SubElement(report, "file", path=str(path))
        for line, hits in measured:
            ET.SubElement(file, "lineToCover", lineNumber=str(line),
                          covered=str(hits > 0).lower())


def python_report(directory, report):
    test = "collections_test.py"
    spans = assemble(directory, "python", test)
    subprocess.run([sys.executable, "-m", "trace", "--count", "--missing",
                    "--coverdir", ".", test], cwd=directory, check=True)
    counts = {}
    for number, row in enumerate((directory / "collections_test.cover").read_text().splitlines(), 1):
        prefix = row[:7].strip()
        if prefix == ">>>>>>":
            counts[number] = 0
        elif prefix.endswith(":"):
            counts[number] = int(prefix[:-1])
    record(report, spans, counts)


def node_report(directory, report):
    test = "collections.js"
    spans = assemble(directory, "node", test)
    subprocess.run(["node", "--test", "--experimental-test-coverage",
                    "--test-reporter=spec", "--test-reporter-destination=stdout",
                    "--test-reporter=lcov", "--test-reporter-destination=node.lcov",
                    test], cwd=directory, check=True)
    counts = {}
    selected = False
    for row in (directory / "node.lcov").read_text().splitlines():
        if row.startswith("SF:"):
            selected = Path(row[3:]).name == test
        elif selected and row.startswith("DA:"):
            line, hits = row[3:].split(",")
            counts[int(line)] = int(hits)
    record(report, spans, counts)


def java_report(directory, report, agent, cli):
    test = "CollectionsTest.java"
    spans = assemble(directory, "java", test, "class CollectionsTest {", "}")
    subprocess.run(["javac", "--release", "17", "-g", "-d", "classes", test],
                   cwd=directory, check=True)
    subprocess.run(["java", "-ea", f"-javaagent:{agent}", "-cp", "classes",
                    "CollectionsTest"], cwd=directory, check=True)
    subprocess.run(["java", "-jar", cli, "report", "jacoco.exec", "--classfiles",
                    "classes", "--xml", "java.xml"], cwd=directory, check=True)
    source = ET.parse(directory / "java.xml").find(f".//sourcefile[@name='{test}']")
    counts = {int(line.attrib["nr"]): int(line.attrib["ci"]) for line in source.findall("line")}
    record(report, spans, counts)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("jacoco_agent", type=Path)
    parser.add_argument("jacoco_cli", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    report = ET.Element("coverage", version="1")
    with TemporaryDirectory() as tmp:
        directory = Path(tmp)
        python_report(directory, report)
        node_report(directory, report)
        java_report(directory, report, args.jacoco_agent.resolve(), args.jacoco_cli.resolve())
    ET.ElementTree(report).write(args.output, encoding="utf-8", xml_declaration=True)
