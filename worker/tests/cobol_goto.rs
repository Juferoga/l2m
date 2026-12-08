use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{Severity, SourceLanguage, TargetLanguage};

const PROGRAM: &str = include_str!("cobol_goto.cbl");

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
fn goto_program_translates_cleanly_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(PROGRAM, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert_eq!(translation.metrics.blocking, 0, "{target:?}");
        assert!(
            translation.result.report.warnings.is_empty(),
            "{target:?}: {:?}",
            translation.result.report.warnings
        );
        assert!(
            !translation.result.code.contains("TODO(legacy2modern)"),
            "{target:?}:\n{}",
            translation.result.code
        );
        let keyword = match target {
            TargetLanguage::Java | TargetLanguage::Node | TargetLanguage::Go => "switch",
            TargetLanguage::Python | TargetLanguage::Rust => "match",
        };
        assert!(
            translation.result.code.contains(keyword),
            "{target:?} sin {keyword}:\n{}",
            translation.result.code
        );
    }
}

#[test]
fn sample_goto_sql_improves_coverage_and_removes_goto_warning() {
    let source = include_str!("fixtures/sample-cobol-legado-goto-sql/input.cbl");
    for target in TargetLanguage::ALL {
        let translation = translate(source, target);
        assert!(
            translation.metrics.coverage > 0.9048,
            "{target:?}: {}",
            translation.metrics.coverage
        );
        assert_eq!(translation.metrics.blocking, 0, "{target:?}");
        assert!(
            !translation
                .result
                .report
                .warnings
                .iter()
                .any(|warning| warning.code == "COBOL-GOTO"),
            "{target:?}: {:?}",
            translation.result.report.warnings
        );
    }
}

#[test]
fn goto_depending_on_stays_blocking_todo() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. DEP.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-N PIC 9 VALUE 1.
PROCEDURE DIVISION.
INICIO.
    GO TO P1 P2 DEPENDING ON WS-N
    GO TO P1 DEPENDING ON WS-N
    STOP RUN.
P1.
    DISPLAY \"1\".
P2.
    DISPLAY \"2\".";
    for target in TargetLanguage::ALL {
        let translation = translate(source, target);
        let gotos: Vec<_> = translation
            .result
            .report
            .warnings
            .iter()
            .filter(|warning| warning.code == "COBOL-GOTO")
            .collect();
        assert_eq!(gotos.len(), 2, "{target:?}: {gotos:?}");
        assert!(
            gotos
                .iter()
                .all(|warning| warning.severity == Severity::Blocking),
            "{target:?}: {gotos:?}"
        );
    }
}

#[test]
fn cross_section_goto_stays_blocking_todo() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. CRUCE.
PROCEDURE DIVISION.
SEC-A SECTION.
A-1.
    GO TO B-1
    STOP RUN.
FIN.
    DISPLAY \"A\".
SEC-B SECTION.
B-1.
    GO TO FIN OF SEC-A
    STOP RUN.
FIN.
    DISPLAY \"B\".";
    for target in TargetLanguage::ALL {
        let translation = translate(source, target);
        let gotos: Vec<_> = translation
            .result
            .report
            .warnings
            .iter()
            .filter(|warning| warning.code == "COBOL-GOTO")
            .collect();
        assert_eq!(gotos.len(), 2, "{target:?}: {gotos:?}");
        assert!(
            gotos
                .iter()
                .all(|warning| warning.severity == Severity::Blocking),
            "{target:?}: {gotos:?}"
        );
    }
}

#[test]
fn bare_and_missing_goto_stay_blocking_todo() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. INVALIDOS.
PROCEDURE DIVISION.
INICIO.
    GO TO.
    GO TO NO-EXISTE
    STOP RUN.";
    for target in TargetLanguage::ALL {
        let translation = translate(source, target);
        let gotos: Vec<_> = translation
            .result
            .report
            .warnings
            .iter()
            .filter(|warning| warning.code == "COBOL-GOTO")
            .collect();
        assert_eq!(gotos.len(), 2, "{target:?}: {gotos:?}");
        assert!(
            gotos
                .iter()
                .all(|warning| warning.severity == Severity::Blocking),
            "{target:?}: {gotos:?}"
        );
    }
}

#[test]
fn leading_goto_into_implicit_section_translates() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. LIDER.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-X PIC 9 VALUE 1.
PROCEDURE DIVISION.
    IF WS-X = 1
        GO TO FIN
    END-IF
    DISPLAY \"NO\".
FIN.
    DISPLAY \"SI\"
    STOP RUN.";
    for target in TargetLanguage::ALL {
        let translation = translate(source, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert_eq!(translation.metrics.blocking, 0, "{target:?}");
        assert!(translation.result.report.warnings.is_empty(), "{target:?}");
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
    fs::create_dir_all(path.parent().expect("carpeta")).expect("carpeta");
    fs::write(path, text).expect("escritura");
}

fn java(file: &Path, dir: &Path) -> Command {
    for (path, text) in [
        (
            "org/slf4j/Logger.java",
            r#"package org.slf4j;
public class Logger {
    public void info(String format, Object... args) {
        var values = java.util.Arrays.stream(args).map(String::valueOf).iterator();
        System.out.println(java.util.regex.Pattern.compile("\\{\\}")
            .matcher(format).replaceAll(match -> java.util.regex.Matcher.quoteReplacement(values.next())));
    }
}
"#,
        ),
        (
            "org/slf4j/LoggerFactory.java",
            "package org.slf4j;\npublic class LoggerFactory {\n    public static Logger getLogger(Class<?> type) { return new Logger(); }\n}\n",
        ),
        (
            "org/springframework/boot/CommandLineRunner.java",
            "package org.springframework.boot;\npublic interface CommandLineRunner { void run(String... args) throws Exception; }\n",
        ),
        (
            "org/springframework/stereotype/Component.java",
            "package org.springframework.stereotype;\npublic @interface Component {}\n",
        ),
    ] {
        write(&dir.join(path), text);
    }
    let class = file.file_stem().expect("clase").to_string_lossy();
    let main = dir.join("Main.java");
    write(
        &main,
        &format!(
            "public class Main {{\n    public static void main(String[] args) throws Exception {{\n        new app.migrated.{class}().run();\n    }}\n}}\n"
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
    let translation = translate(PROGRAM, target);
    let file = dir.join(translation.result.file_name);
    write(&file, &translation.result.code);
    let binary = dir.join("programa");
    match target {
        TargetLanguage::Java => java(&file, dir),
        TargetLanguage::Node => {
            let mut command = Command::new("node");
            command.arg(file);
            command
        }
        TargetLanguage::Python => {
            let mut command = Command::new("python3");
            command.arg("-I").arg(file);
            command
        }
        TargetLanguage::Go => {
            let formatted = run(Command::new("gofmt").arg("-l").arg(&file));
            assert!(
                formatted.stdout.is_empty(),
                "gofmt -l:\n{}",
                String::from_utf8_lossy(&formatted.stdout)
            );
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
fn goto_matches_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-goto-{}", uuid::Uuid::new_v4()));
    let source = root.join("SALTOS.cbl");
    let original = root.join("original");
    write(&source, PROGRAM);
    run(Command::new("cobc")
        .args(["-x", "-o"])
        .arg(&original)
        .arg(source));
    let expected = run(&mut Command::new(original)).stdout;
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let output = run(&mut build(target, &root.join(target.as_str())));
        let actual = [output.stdout, output.stderr].concat();
        if actual != expected {
            failures.push(format!("{target:?}:\n{}", String::from_utf8_lossy(&actual)));
        }
    }
    fs::remove_dir_all(&root).expect("limpieza");
    assert!(
        failures.is_empty(),
        "GnuCOBOL:\n{}\n{}",
        String::from_utf8_lossy(&expected),
        failures.join("\n"),
    );
}
