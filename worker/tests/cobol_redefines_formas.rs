use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const EDITED: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. EDITADOS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 RESULTADO PIC S9(9)V9(9) VALUE -1234.5.
01 TEST-COMPUTED.
   02 FILLER PIC X(5) VALUE \"[OK]\".
   02 COMPUTED-X.
      03 COMPUTED-A PIC X(20) VALUE SPACE.
      03 COMPUTED-N REDEFINES COMPUTED-A PIC -9(9).9(9).
      03 COMPUTED-0V18 REDEFINES COMPUTED-A PIC -.9(18).
      03 COMPUTED-4V14 REDEFINES COMPUTED-A PIC -9(4).9(14).
      03 CM-18V0 REDEFINES COMPUTED-A.
         04 COMPUTED-18V0 PIC -9(18).
         04 FILLER PIC X.
   02 FILLER PIC X(3) VALUE \"<->\".
01 TOTAL-A PIC X(10) VALUE \"0123456789\".
01 TOTAL-Z REDEFINES TOTAL-A PIC ZZ,ZZZ,ZZ9-.
01 COPIA PIC X(28).
01 FRACCION PIC -.99.
01 BLANCO-A PIC X(6) VALUE \"ABCDEF\".
01 BLANCO-Z REDEFINES BLANCO-A PIC -ZZ.ZZ.
01 CEROS PIC ZZ.ZZ.
01 CEROS-X REDEFINES CEROS PIC X(5).
01 SIN-VALOR PIC -99.9.
01 SIN-VALOR-X REDEFINES SIN-VALOR PIC X(5).
PROCEDURE DIVISION.
    DISPLAY TEST-COMPUTED.
    DISPLAY \"[\" SIN-VALOR-X \"]\".
    MOVE RESULTADO TO COMPUTED-N.
    DISPLAY COMPUTED-A.
    DISPLAY TEST-COMPUTED.
    MOVE 0.0000000001 TO COMPUTED-0V18.
    DISPLAY COMPUTED-0V18.
    MOVE -7.25 TO COMPUTED-4V14.
    DISPLAY COMPUTED-X.
    MOVE 123456789012345678 TO COMPUTED-18V0.
    DISPLAY CM-18V0 \"|\".
    MOVE ZERO TO COMPUTED-N.
    DISPLAY COMPUTED-N.
    COMPUTE COMPUTED-N = RESULTADO * 2.
    DISPLAY COMPUTED-A.
    INITIALIZE COMPUTED-0V18.
    DISPLAY COMPUTED-A \"|\".
    MOVE TEST-COMPUTED TO COPIA.
    DISPLAY COPIA.
    DISPLAY TOTAL-Z.
    MOVE -1234567 TO TOTAL-Z.
    DISPLAY TOTAL-A.
    MOVE 42 TO TOTAL-Z.
    DISPLAY TOTAL-A \"|\".
    MOVE -0.25 TO FRACCION.
    DISPLAY FRACCION \"|\".
    DISPLAY \"[\" CEROS-X \"]\".
    MOVE 0 TO BLANCO-Z.
    DISPLAY \"[\" BLANCO-A \"]\".
    MOVE -3.5 TO BLANCO-Z.
    DISPLAY \"[\" BLANCO-A \"]\".
    MOVE 0 TO CEROS.
    DISPLAY \"[\" CEROS \"]\".
    STOP RUN.
";

const LOCAL: &str = "IDENTIFICATION DIVISION.
PROGRAM-ID. LOCALES.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-CONTADOR PIC 9(3) VALUE 7.
LOCAL-STORAGE SECTION.
01 LS-FECHA PIC 9(8) VALUE 20261208.
01 LS-FECHA-GRP REDEFINES LS-FECHA.
   05 LS-ANIO PIC 9(4).
   05 LS-MES PIC 99.
   05 LS-DIA PIC 99.
01 LS-TEXTO PIC X(6) VALUE \"ABC123\".
01 LS-PARTES REDEFINES LS-TEXTO.
   05 LS-LETRAS PIC XXX.
   05 LS-NUMERO PIC 999.
01 LS-EMPACADO PIC S9(5) COMP-3 VALUE -42.
01 LS-BYTES REDEFINES LS-EMPACADO PIC X(3).
PROCEDURE DIVISION.
    DISPLAY LS-ANIO \"/\" LS-MES \"/\" LS-DIA.
    MOVE 1999 TO LS-ANIO.
    ADD 1 TO LS-DIA.
    DISPLAY LS-FECHA.
    ADD WS-CONTADOR TO LS-NUMERO.
    DISPLAY LS-TEXTO.
    MOVE \"XYZ\" TO LS-LETRAS.
    DISPLAY LS-PARTES.
    IF LS-BYTES = LS-BYTES
        ADD 50 TO LS-EMPACADO
    END-IF.
    DISPLAY LS-EMPACADO.
    STOP RUN.
";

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

fn redefines_warnings(translation: &Translation) -> Vec<String> {
    translation
        .result
        .report
        .warnings
        .iter()
        .filter(|warning| warning.code == "COBOL-REDEFINES")
        .map(|warning| warning.message.clone())
        .collect()
}

#[test]
fn edited_views_translate_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(EDITED, target);
        assert_eq!(
            translation.metrics.coverage, 1.0,
            "{target:?}: {:?}",
            translation.result.report.warnings
        );
        assert_eq!(redefines_warnings(&translation), Vec::<String>::new());
    }
}

#[test]
fn local_storage_views_translate_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(LOCAL, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert_eq!(redefines_warnings(&translation), Vec::<String>::new());
    }
}

#[test]
fn rounded_or_alphanumeric_into_an_edited_view_is_reported() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. REDONDEO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 BASE PIC X(6) VALUE SPACE.
01 EDITADO REDEFINES BASE PIC -999.9.
PROCEDURE DIVISION.
    COMPUTE EDITADO ROUNDED = 2 / 3.
    MOVE BASE TO EDITADO.
    STOP RUN.";
    for target in TargetLanguage::ALL {
        let warnings = redefines_warnings(&translate(source, target));
        assert_eq!(warnings.len(), 2, "{target:?}: {warnings:?}");
        assert!(warnings[0].contains("ROUNDED"), "{target:?}: {warnings:?}");
        assert!(
            warnings[1].contains("no numérico"),
            "{target:?}: {warnings:?}"
        );
    }
}

#[test]
fn linkage_and_occurs_views_stay_reported() {
    let source = "IDENTIFICATION DIVISION.
PROGRAM-ID. PENDIENTES.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 TABLA-DATOS PIC X(6) VALUE \"ABCDEF\".
01 TABLA REDEFINES TABLA-DATOS.
   05 CELDA PIC XX OCCURS 3.
LINKAGE SECTION.
01 ENTRADA PIC X(4).
01 ENTRADA-N REDEFINES ENTRADA PIC 9(4).
PROCEDURE DIVISION.
    DISPLAY TABLA-DATOS.
    STOP RUN.";
    for target in TargetLanguage::ALL {
        let warnings = redefines_warnings(&translate(source, target));
        assert_eq!(warnings.len(), 2, "{target:?}: {warnings:?}");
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
        "package org.slf4j; public final class LoggerFactory { public static Logger getLogger(Class<?> type) { return new Logger() {}; } }",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot; public interface CommandLineRunner { void run(String... args) throws Exception; }",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype; public @interface Component {}",
    ),
];

fn compiled(target: TargetLanguage, file: &Path, dir: &Path) -> Command {
    let binary = dir.join("programa");
    let (compiler, args): (&str, &[&str]) = match target {
        TargetLanguage::Node => return interpreted("node", file),
        TargetLanguage::Python => return interpreted("python3", file),
        TargetLanguage::Java => return java(file, dir),
        TargetLanguage::Go => ("go", &["build", "-o"]),
        TargetLanguage::Rust => ("rustc", &["--edition", "2024", "-D", "warnings", "-o"]),
    };
    run(Command::new(compiler).args(args).arg(&binary).arg(file));
    Command::new(binary)
}

fn interpreted(program: &str, file: &Path) -> Command {
    let mut command = Command::new(program);
    command.arg(file);
    command
}

fn java(file: &Path, dir: &Path) -> Command {
    for (path, stub) in JAVA_STUBS {
        write(&dir.join(path), stub);
    }
    let class = file.file_stem().expect("clase").to_string_lossy();
    let main = dir.join("Main.java");
    write(
        &main,
        &format!(
            "public class Main {{ public static void main(String[] args) throws Exception {{ new app.migrated.{class}().run(); }} }}"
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

fn matches_gnucobol(program: &str) {
    let root = std::env::temp_dir().join(format!("migrador-formas-{}", uuid::Uuid::new_v4()));
    let source = root.join("formas.cbl");
    let original = root.join("original");
    write(&source, program);
    run(Command::new("cobc")
        .args(["-free", "-x", "-o"])
        .arg(&original)
        .arg(source));
    let expected = run(&mut Command::new(original)).stdout;
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let dir = root.join(target.as_str());
        let result = translate(program, target).result;
        let file = dir.join(&result.file_name);
        write(&file, &result.code);
        let actual = run(&mut compiled(target, &file, &dir)).stdout;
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
fn edited_views_match_gnucobol_in_every_target() {
    matches_gnucobol(EDITED);
}

#[test]
#[ignore]
fn local_storage_views_match_gnucobol_in_every_target() {
    matches_gnucobol(LOCAL);
}
