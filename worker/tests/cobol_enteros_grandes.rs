use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{DisplayMode, SourceLanguage, TargetLanguage};

const WIDE: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENTEROS-GRANDES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-A PIC 9(18) VALUE 999999999999999998.
       01 WS-B PIC 9(18).
       01 WS-C PIC S9(18) COMP-3 VALUE 0.
       01 WS-D PIC S9(18) VALUE -999999999999999999.
       01 WS-E PIC 9(16) VALUE 1234567890123456.
       01 WS-F PIC 9(4) VALUE 1234.
       01 WS-G PIC S9(17) VALUE ZERO.
       01 WS-H PIC 9(18) COMP VALUE 999999999999999999.
       01 WS-I PIC S9(16)V99 VALUE -12345678901234.56.
       01 WS-P PIC 9(15) VALUE 999999999999999.
       01 WS-S PIC S9(18) VALUE ZERO.
       01 WS-T PIC 9(18) OCCURS 2.
       PROCEDURE DIVISION.
           MOVE WS-A TO WS-B
           ADD 1 TO WS-B
           COMPUTE WS-C = WS-A - 1
           DISPLAY WS-A WS-B WS-C
           DISPLAY WS-D
           ADD 1 TO WS-B
           DISPLAY WS-B
           SUBTRACT 1 FROM WS-B
           DISPLAY WS-B
           ADD 1 TO WS-A ON SIZE ERROR DISPLAY "SIZE A1" END-ADD
           DISPLAY WS-A
           ADD 1 TO WS-A ON SIZE ERROR DISPLAY "SIZE A2" END-ADD
           DISPLAY WS-A
           SUBTRACT 1 FROM WS-D
           DISPLAY WS-D
           MOVE -999999999999999999 TO WS-D
           ADD WS-D TO WS-S
           SUBTRACT WS-H FROM WS-S
           DISPLAY WS-S
           SUBTRACT 999999999999999999 FROM WS-S
               ON SIZE ERROR DISPLAY "SIZE S"
           END-SUBTRACT
           DISPLAY WS-S
           MOVE WS-D TO WS-A
           DISPLAY WS-A
           MOVE WS-H TO WS-F
           DISPLAY WS-F
           MOVE WS-F TO WS-S
           DISPLAY WS-S
           MOVE WS-E TO WS-G
           ADD WS-F TO WS-G
           DISPLAY WS-G
           ADD WS-P TO WS-G
           DISPLAY WS-G
           MULTIPLY 1000 BY WS-E
           DISPLAY WS-E
           MOVE WS-H TO WS-E
           DISPLAY WS-E
           DIVIDE 7 INTO WS-H
           DISPLAY WS-H
           COMPUTE WS-G = WS-H * 3
           DISPLAY WS-G
           IF WS-H > 142857142857142856
               DISPLAY "MAYOR"
           END-IF
           IF WS-H = 142857142857142857
               DISPLAY "IGUAL"
           END-IF
           IF WS-D < WS-F
               DISPLAY "MENOR"
           END-IF
           MOVE 999999999999999999 TO WS-T(1)
           SUBTRACT 1 FROM WS-T(1) GIVING WS-T(2)
           DISPLAY WS-T(1) " " WS-T(2)
           ADD WS-I TO WS-G
           DISPLAY WS-G WS-I
           STOP RUN.
"#;

const LOOPS: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONTADORES-GRANDES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-B PIC 9(18).
       01 WS-K PIC 9(18).
       01 WS-T PIC 9(18) VALUE 999999999999999999.
       PROCEDURE DIVISION.
           PERFORM VARYING WS-K FROM 999999999999999990 BY 3
                   UNTIL WS-K > 999999999999999995
               DISPLAY WS-K
           END-PERFORM
           PERFORM VARYING WS-K FROM 999999999999999999 BY -2
                   UNTIL WS-K < 999999999999999996
               DISPLAY WS-K
           END-PERFORM
           DISPLAY WS-K
           COMPUTE WS-B = FUNCTION INTEGER-PART(WS-T)
           DISPLAY WS-B
           COMPUTE WS-B = FUNCTION REM(WS-T, 1000)
           DISPLAY WS-B
           STOP RUN.
"#;

fn translation(target: TargetLanguage) -> Translation {
    translation_of(WIDE, target)
}

fn translation_of(code: &str, target: TargetLanguage) -> Translation {
    engine::translate(
        &Request {
            source: SourceLanguage::Cobol,
            target,
            code,
            file_name: None,
        },
        &Options {
            display: DisplayMode::Stdout,
            ..Options::default()
        },
    )
    .unwrap_or_else(|error| panic!("{target:?}: {error}"))
}

fn translate(target: TargetLanguage) -> String {
    translation(target).result.code
}

#[test]
fn node_declares_wide_integers_as_bigint() {
    let code = translate(TargetLanguage::Node);
    for line in [
        "let wsA = 999999999999999998n;",
        "let wsB = 0n;",
        "let wsD = -999999999999999999n;",
        "let wsE = 1234567890123456n;",
        "let wsH = 999999999999999999n;",
        "let wsS = 0n;",
        "let wsT = new Array(2).fill(0n);",
    ] {
        assert!(code.contains(line), "{line}\n{code}");
    }
    assert!(!code.contains("Number(wsA"), "{code}");
    assert!(!code.contains("BigInt(Number("), "{code}");
}

#[test]
fn node_keeps_narrow_integers_as_numbers() {
    let code = translate(TargetLanguage::Node);
    assert!(code.contains("let wsF = 1234;"), "{code}");
    assert!(code.contains("let wsP = 999999999999999;"), "{code}");
    assert!(code.contains("wsF = Number(fitPic(wsH, 4));"), "{code}");
}

#[test]
fn node_divides_wide_integers_in_bigint() {
    let code = translate(TargetLanguage::Node);
    assert!(code.contains("wsH / 7n"), "{code}");
    assert!(
        code.contains("console.log(fmtPic(wsD, 18, 0, true));"),
        "{code}"
    );
}

#[test]
fn node_steps_wide_counters_in_bigint() {
    let code = translation_of(LOOPS, TargetLanguage::Node).result.code;
    assert!(code.contains("wsK += 3n)"), "{code}");
    assert!(code.contains("wsK -= 2n)"), "{code}");
    assert!(!code.contains("Number("), "{code}");
}

#[test]
fn wide_overflow_by_one_is_truncated_in_every_target() {
    for (target, line) in [
        (TargetLanguage::Node, "wsD = fitPic(wsD - 1n, 18, true);"),
        (
            TargetLanguage::Java,
            "wsD = fitInt(Math.subtractExact((long) wsD, 1L), 18, true);",
        ),
        (
            TargetLanguage::Python,
            "ws_d = fit_pic(ws_d - 1, 18, signed=True)",
        ),
        (TargetLanguage::Go, "wsD = fitInt(wsD-1, 18, true)"),
        (
            TargetLanguage::Rust,
            "self.ws_d = fit_pic(i128::from(self.ws_d - 1), 18, true);",
        ),
    ] {
        let code = translate(target);
        assert!(code.contains(line), "{target:?}: {line}\n{code}");
    }
}

#[test]
fn wide_moves_between_equal_pictures_skip_the_fit() {
    for (target, line) in [
        (TargetLanguage::Node, "wsB = wsA;"),
        (TargetLanguage::Python, "ws_b = ws_a"),
        (TargetLanguage::Go, "wsB = wsA"),
    ] {
        let code = translate(target);
        assert!(code.contains(line), "{target:?}: {line}\n{code}");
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

const JAVA_STUBS: [(&str, &str); 4] = [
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
];

fn build(program: &str, target: TargetLanguage, dir: &Path) -> Command {
    let result = translation_of(program, target).result;
    let file = dir.join(&result.file_name);
    write(&file, &result.code);
    let binary = dir.join("programa");
    match target {
        TargetLanguage::Java => {
            for (path, stub) in JAVA_STUBS {
                write(&dir.join(path), stub);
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
                .arg(&file));
            let mut command = Command::new("java");
            command.arg("-cp").arg(classes).arg("Main");
            command
        }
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

fn compare_with_cobc(program: &str, targets: &[TargetLanguage]) {
    let root = std::env::temp_dir().join(format!("migrador-enteros-{}", uuid::Uuid::new_v4()));
    let source = root.join("enteros.cbl");
    let original = root.join("original");
    write(&source, program);
    run(Command::new("cobc")
        .args(["-x", "-o"])
        .arg(&original)
        .arg(source));
    let expected = run(&mut Command::new(original)).stdout;
    let mut failures = Vec::new();
    for &target in targets {
        let actual = run(&mut build(program, target, &root.join(target.as_str()))).stdout;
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

#[test]
#[ignore]
fn wide_integers_match_gnucobol_in_every_target() {
    compare_with_cobc(WIDE, &TargetLanguage::ALL);
}

#[test]
#[ignore]
fn wide_counters_and_intrinsics_match_gnucobol_in_node_go_and_rust() {
    compare_with_cobc(
        LOOPS,
        &[
            TargetLanguage::Node,
            TargetLanguage::Go,
            TargetLanguage::Rust,
        ],
    );
}
