use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const CALCULATOR: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALCULADORA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NUMERO-1 PIC 9(4).
       01 NUMERO-2 PIC 9(4).
       01 TOTAL PIC 9(5).
       01 IMPORTE PIC S9(3)V99.
       01 ETIQUETAS.
          05 ETIQUETA PIC X(5) OCCURS 2 TIMES.
       PROCEDURE DIVISION.
           ACCEPT NUMERO-1
           IF NUMERO-1 > 0
               ACCEPT NUMERO-2 END-ACCEPT
           ELSE
               MOVE 0 TO NUMERO-2
           END-IF
           COMPUTE TOTAL = NUMERO-1 + NUMERO-2
           PERFORM LEER-DETALLE
           DISPLAY TOTAL ":" IMPORTE
                   ":[" ETIQUETA(1) "][" ETIQUETA(2) "]"
           STOP RUN.
       LEER-DETALLE.
           ACCEPT IMPORTE
           ACCEPT ETIQUETA(1)
           ACCEPT ETIQUETA(2).
"#;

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
fn accept_stdin_translates_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(CALCULATOR, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert!(translation.result.report.warnings.is_empty(), "{target:?}");
        assert!(!translation.result.code.contains("TODO"), "{target:?}");
    }
}

#[test]
fn accept_from_date_time_and_day_are_reported_with_their_source() {
    let code = "ACCEPT WS-DATE FROM DATE YYYYMMDD END-ACCEPT\n\
                ACCEPT WS-TIME FROM TIME\n\
                ACCEPT WS-DAY FROM DAY YYYYDDD\n\
                DISPLAY \"LISTO\"";
    for target in TargetLanguage::ALL {
        let result = translate(code, target).result;
        assert_eq!(result.report.warnings.len(), 3, "{target:?}");
        for (warning, source) in result.report.warnings.iter().zip(["DATE", "TIME", "DAY"]) {
            assert_eq!(warning.code, "COBOL-UNKNOWN", "{target:?}");
            assert!(warning.message.contains(&format!("ACCEPT FROM {source}")));
        }
        assert!(result.code.contains("LISTO"), "{target:?}");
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
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn run_with_stdin(command: &mut Command, input: &Path) -> Output {
    let input = File::open(input).expect("stdin");
    run(command.stdin(Stdio::from(input)))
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
    let main = dir.join("Main.java");
    let class = file.file_stem().expect("clase").to_string_lossy();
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
    let result = translate(CALCULATOR, target).result;
    let file = dir.join(result.file_name);
    write(&file, &result.code);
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
fn accept_stdin_matches_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-accept-run-{}", uuid::Uuid::new_v4()));
    let source = root.join("CALCULADORA.cbl");
    write(&source, CALCULATOR);
    let original = root.join("original");
    run(Command::new("cobc")
        .args(["-x", "-o"])
        .arg(&original)
        .arg(source));
    let mut targets: Vec<_> = TargetLanguage::ALL
        .into_iter()
        .map(|target| (target, build(target, &root.join(target.as_str()))))
        .collect();

    let input = root.join("stdin.txt");
    for (stdin, expected) in [
        (
            "120\n45\n-3.459\n a \nabcdef",
            "00165:-003.45:[ a   ][abcde]\n",
        ),
        ("7\r\n2\r\n.5\n\n", "00009:+000.50:[     ][     ]\n"),
        ("0\n-4.25\nx\n y", "00000:-004.25:[x    ][ y   ]\n"),
    ] {
        write(&input, stdin);
        let baseline = run_with_stdin(&mut Command::new(&original), &input);
        assert_eq!(
            baseline.stdout,
            expected.as_bytes(),
            "GnuCOBOL con {stdin:?}"
        );
        for (target, command) in &mut targets {
            let output = run_with_stdin(command, &input);
            let actual = [output.stdout, output.stderr].concat();
            assert_eq!(
                String::from_utf8_lossy(&actual),
                expected,
                "{target:?} con {stdin:?}"
            );
        }
    }
    fs::remove_dir_all(root).expect("limpieza");
}
