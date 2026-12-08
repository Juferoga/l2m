#[allow(dead_code)]
mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use migrador_worker::model::{JobResult, SourceLanguage, TargetLanguage};

use common::{Case, cases, translate};

const EXPECTED: &str = include_str!("fixtures/case-cobol-archivos-run/run-output.txt");
const WRITTEN: &str = include_str!("fixtures/case-cobol-archivos-run/salida-esperada.txt");
const INPUT: &str = include_str!("fixtures/case-cobol-archivos-run/entrada.txt");
const FIXED_PROGRAM: &str = include_str!("common/fixed_sequential.cbl");
const FIXED_INPUT: &[u8] = b"1uA\r\n\xff07Z  \x0025B";
const FIXED_OUTPUT: &[u8] = b"1uA\r\n\xff07Z  \x0025B  \x00OK    ";

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return new Logger() {\n            public void info(String format, Object... args) {\n                StringBuilder out = new StringBuilder();\n                int next = 0;\n                for (int at = 0; at < format.length(); at++) {\n                    if (format.startsWith(\"{}\", at) && next < args.length) {\n                        out.append(args[next++]);\n                        at++;\n                    } else {\n                        out.append(format.charAt(at));\n                    }\n                }\n                System.out.println(out);\n            }\n            public void error(String format, Object... args) {\n                info(format, args);\n            }\n        };\n    }\n}\n",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot;\npublic interface CommandLineRunner {\n    void run(String... args) throws Exception;\n}\n",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype;\npublic @interface Component {\n}\n",
    ),
];

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

fn build(command: &mut Command, label: &str) {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    assert!(
        output.status.success(),
        "{label}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn execute_generated(
    target: TargetLanguage,
    root: &Path,
    dir: &Path,
    result: &JobResult,
) -> Output {
    let file = dir.join(&result.file_name);
    let label = target.as_str();
    write(&file, &result.code);
    let mut program = match target {
        TargetLanguage::Java => {
            for (path, content) in JAVA_STUBS {
                write(&dir.join("stubs").join(path), content);
            }
            let class = result.file_name.trim_end_matches(".java");
            write(
                &dir.join("Main.java"),
                &format!(
                    "public class Main {{\n    public static void main(String[] args) throws Exception {{\n        new app.migrated.{class}().run();\n    }}\n}}\n"
                ),
            );
            build(
                Command::new("javac")
                    .arg("-d")
                    .arg(dir.join("classes"))
                    .arg("-sourcepath")
                    .arg(dir.join("stubs"))
                    .arg(dir.join("Main.java"))
                    .arg(&file),
                label,
            );
            let mut command = Command::new("java");
            command.arg("-cp").arg(dir.join("classes")).arg("Main");
            command
        }
        TargetLanguage::Node => {
            let mut command = Command::new("node");
            command.arg(&file);
            command
        }
        TargetLanguage::Python => {
            let mut command = Command::new("python3");
            command.arg("-I").arg(&file);
            command
        }
        TargetLanguage::Go => {
            write(&dir.join("go.mod"), "module migrated\n\ngo 1.22\n");
            let binary = dir.join("programa");
            build(
                Command::new("go")
                    .args(["build", "-o"])
                    .arg(&binary)
                    .arg(".")
                    .current_dir(dir)
                    .env(
                        "GOCACHE",
                        std::env::var_os("GOCACHE").unwrap_or_else(|| root.join("gocache").into()),
                    ),
                label,
            );
            Command::new(binary)
        }
        TargetLanguage::Rust => {
            let binary = dir.join("programa");
            build(
                Command::new("rustc")
                    .args(["--edition", "2024", "-D", "warnings", "-o"])
                    .arg(&binary)
                    .arg(&file),
                label,
            );
            Command::new(binary)
        }
    };
    program
        .current_dir(dir)
        .env("DD_entrada", "datos/entrada.txt")
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"))
}

fn execute(target: TargetLanguage, root: &Path) -> (String, Option<i32>, String) {
    let case = cases()
        .into_iter()
        .find(|case| case.name == "case-cobol-archivos-run")
        .expect("fixture");
    let dir = root.join(target.as_str());
    write(&dir.join("datos/entrada.txt"), INPUT);
    let output = execute_generated(target, root, &dir, &translate(&case, target).result);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let written = fs::read_to_string(dir.join("salida.txt")).unwrap_or_default();
    (text, output.status.code(), written)
}

fn fixed_input(dir: &Path) {
    fs::create_dir_all(dir.join("datos")).expect("dir");
    fs::write(dir.join("datos/entrada.txt"), FIXED_INPUT).expect("entrada");
    fs::write(dir.join("salida.bin"), b"archivo existente").expect("salida existente");
}

#[test]
#[ignore]
fn fixed_sequential_files_match_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-archivos-fijos-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let reference = root.join("gnucobol");
    fixed_input(&reference);
    write(&reference.join("fijos.cbl"), FIXED_PROGRAM);
    build(
        Command::new("cobc")
            .args(["-free", "-x", "-o", "fijos", "fijos.cbl"])
            .current_dir(&reference),
        "cobc",
    );
    let expected = Command::new(reference.join("fijos"))
        .current_dir(&reference)
        .env("DD_entrada", "datos/entrada.txt")
        .output()
        .expect("ejecutar GnuCOBOL");
    assert!(expected.status.success(), "{expected:?}");
    let expected_fixed = fs::read(reference.join("salida.bin")).expect("salida de registros fijos");
    let expected_line = fs::read(reference.join("salida.txt")).expect("salida de texto");
    assert_eq!(expected_fixed, FIXED_OUTPUT);
    assert_eq!(expected_line, b"FIN\n");

    for target in TargetLanguage::ALL {
        let dir = root.join(target.as_str());
        fixed_input(&dir);
        let case = Case {
            name: "archivos-fijos".into(),
            dir: dir.clone(),
            source: SourceLanguage::Cobol,
            code: FIXED_PROGRAM.into(),
        };
        let result = translate(&case, target).result;
        assert!(
            result.report.warnings.is_empty(),
            "{:?}",
            result.report.warnings
        );
        let actual = execute_generated(target, &root, &dir, &result);
        let label = target.as_str();
        assert_eq!(
            actual.status.code(),
            expected.status.code(),
            "{label}: {actual:?}"
        );
        assert_eq!(
            String::from_utf8_lossy(&[actual.stdout, actual.stderr].concat()),
            String::from_utf8_lossy(&expected.stdout),
            "{label}"
        );
        assert_eq!(
            fs::read(dir.join("salida.bin")).expect("salida fija"),
            expected_fixed,
            "{label}"
        );
        assert_eq!(
            fs::read(dir.join("salida.txt")).expect("salida de texto"),
            expected_line,
            "{label}"
        );
    }
    fs::remove_dir_all(&root).expect("limpiar");
}

#[test]
#[ignore]
fn line_sequential_files_behave_like_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-archivos-run-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let (output, code, written) = execute(target, &root);
        if output != EXPECTED || code != Some(1) || written != WRITTEN {
            failures.push(format!(
                "{} (código {code:?}):\n{output}--- salida.txt:\n{written}",
                target.as_str()
            ));
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "difiere de GnuCOBOL:\n{}",
        failures.join("\n")
    );
}

const GROUPS: &str = include_str!("../../samples/cooperativa-cobol/standalone/GRUPOS.cbl");

fn group_case(code: &str) -> Case {
    Case {
        name: "grupos COBOL".into(),
        dir: Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf(),
        source: SourceLanguage::Cobol,
        code: code.into(),
    }
}

#[test]
fn whole_groups_translate_in_every_target() {
    let case = group_case(GROUPS);
    for target in TargetLanguage::ALL {
        let translation = translate(&case, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert!(
            translation
                .result
                .report
                .warnings
                .iter()
                .all(|warning| warning.code == "COBOL-OCCURS"),
            "{target:?}: {:?}",
            translation.result.report.warnings
        );
    }
}

#[test]
fn whole_groups_with_binary_fields_report_an_unsupported_layout() {
    let case = group_case(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\n\
         WORKING-STORAGE SECTION.\n01 WS-REC.\n05 WS-NUM PIC 999 COMP.\n\
         PROCEDURE DIVISION.\nDISPLAY WS-REC.\nSTOP RUN.\n",
    );
    for target in TargetLanguage::ALL {
        let translation = translate(&case, target);
        assert!(
            translation.result.report.warnings.iter().any(|warning| {
                warning.code == "COBOL-UNKNOWN" && warning.message.contains("WS-NUM")
            }),
            "{target:?}"
        );
    }
}

#[test]
#[ignore]
fn whole_groups_match_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-grupos-{}", uuid::Uuid::new_v4()));
    let source = root.join("GRUPOS.cbl");
    write(&source, GROUPS);
    let binary = root.join("original");
    build(
        Command::new("cobc")
            .args(["-x", "-o"])
            .arg(&binary)
            .arg(&source),
        "GnuCOBOL",
    );
    let original = Command::new(binary).output().expect("GnuCOBOL");
    assert!(original.status.success(), "{:?}", original.stderr);
    let case = group_case(GROUPS);
    for target in TargetLanguage::ALL {
        let result = translate(&case, target).result;
        let output = execute_generated(target, &root, &root.join(target.as_str()), &result);
        assert!(
            output.status.success(),
            "{target:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let actual = [output.stdout, output.stderr].concat();
        assert_eq!(
            actual,
            original.stdout,
            "{target:?}:\n{}\nGnuCOBOL:\n{}",
            String::from_utf8_lossy(&actual),
            String::from_utf8_lossy(&original.stdout)
        );
    }
    fs::remove_dir_all(root).expect("limpieza");
}
