use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const SHARED_RECORD: &str = include_str!("cobol_redefines.cbl");

fn translate(code: &str, target: TargetLanguage) -> Translation {
    engine::translate(
        &Request {
            source: SourceLanguage::Cobol,
            target,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{target:?}: {error}"))
}

#[test]
fn shared_views_translate_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(SHARED_RECORD, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert!(
            !translation.result.code.contains("TODO(legacy2modern)"),
            "{target:?}: {:?}",
            translation.result.report.warnings,
        );
    }
}

#[test]
fn unsupported_or_unresolved_views_are_reported() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. SHARED-FALLBACK.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 ANCHOR-TEXT PIC XX VALUE 'OK'.
01 UNKNOWN-FIELD REDEFINES MISSING PIC XX.
01 UNRESOLVED REDEFINES.
01 FLOAT-ALIAS REDEFINES ANCHOR-TEXT COMP-1.
PROCEDURE DIVISION.
    DISPLAY ANCHOR-TEXT.
    STOP RUN.";
    for target in TargetLanguage::ALL {
        let translation = translate(source, target);
        let report = translation.result.report;
        let warnings: Vec<_> = report
            .warnings
            .iter()
            .filter(|warning| warning.code == "COBOL-REDEFINES")
            .collect();
        assert_eq!(warnings.len(), 3, "{target:?}: {report:?}");
        assert!(translation.result.code.contains("OK"), "{target:?}");
    }
}

fn run(command: &mut Command) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
    assert!(
        output.status.success(),
        "{command:?}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    output
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("directorio")).expect("directorio");
    fs::write(path, text).expect("escritura");
}

fn java(file: &Path, dir: &Path) -> Command {
    for (path, text) in [
        (
            "org/slf4j/Logger.java",
            "package org.slf4j; public interface Logger {}",
        ),
        (
            "org/slf4j/LoggerFactory.java",
            "package org.slf4j; public final class LoggerFactory {
                public static Logger getLogger(Class<?> type) { return new Logger() {}; }
            }",
        ),
        (
            "org/springframework/boot/CommandLineRunner.java",
            "package org.springframework.boot; public interface CommandLineRunner {
                void run(String... args) throws Exception;
            }",
        ),
        (
            "org/springframework/stereotype/Component.java",
            "package org.springframework.stereotype; public @interface Component {}",
        ),
    ] {
        write(&dir.join(path), text);
    }
    let class = file.file_stem().unwrap().to_str().unwrap();
    let main = dir.join("Main.java");
    write(
        &main,
        &format!(
            "public class Main {{
            public static void main(String[] args) throws Exception {{
                new app.migrated.{class}().run();
            }}
        }}"
        ),
    );
    let classes = dir.join("classes");
    run(Command::new("javac")
        .args(["-encoding", "UTF-8", "-d"])
        .arg(&classes)
        .arg("-sourcepath")
        .arg(dir)
        .arg(main)
        .arg(file));
    let mut command = Command::new("java");
    command.arg("-cp").arg(classes).arg("Main");
    command
}

fn build(target: TargetLanguage, dir: &Path) -> Command {
    let translation = translate(SHARED_RECORD, target);
    let file = dir.join(translation.result.file_name);
    write(&file, &translation.result.code);
    let binary = dir.join("programa");
    match target {
        TargetLanguage::Java => java(&file, dir),
        TargetLanguage::Python | TargetLanguage::Node => {
            let mut command = Command::new(if target == TargetLanguage::Node {
                "node"
            } else {
                "python3"
            });
            command.arg(file);
            command
        }
        TargetLanguage::Go => {
            run(Command::new("go")
                .args(["build", "-o"])
                .arg(&binary)
                .arg(file));
            Command::new(binary)
        }
        TargetLanguage::Rust => {
            run(Command::new("rustc")
                .args(["--edition", "2024", "-D", "warnings", "-o"])
                .arg(&binary)
                .arg(file));
            Command::new(binary)
        }
    }
}

#[test]
#[ignore]
fn redefines_matches_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-redefines-{}", uuid::Uuid::new_v4()));
    let source = root.join("shared.cbl");
    let original = root.join("original");
    write(&source, SHARED_RECORD);
    run(Command::new("cobc")
        .args(["-free", "-x", "-o"])
        .arg(&original)
        .arg(source));
    let expected = run(&mut Command::new(original)).stdout;
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run(&mut build(target, &root.join(target.as_str()))).stdout;
        if actual != expected {
            failures.push(format!("{target:?}:\n{}", actual.escape_ascii()));
        }
    }
    fs::remove_dir_all(&root).expect("limpieza");
    assert!(
        failures.is_empty(),
        "GnuCOBOL:\n{}\n{}",
        expected.escape_ascii(),
        failures.join("\n"),
    );
}
