use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{DisplayMode, JobResult, SourceLanguage, TargetLanguage};

const PROGRAM: &str = include_str!("cobol_initialize_occurs.cbl");

fn translate_with(code: &str, target: TargetLanguage, display: DisplayMode) -> Translation {
    engine::translate(
        &Request {
            source: SourceLanguage::Cobol,
            target,
            code,
            file_name: None,
        },
        &Options {
            display,
            ..Options::default()
        },
    )
    .unwrap_or_else(|error| panic!("{target:?}: {error}"))
}

fn translate(code: &str, target: TargetLanguage) -> Translation {
    translate_with(code, target, DisplayMode::default())
}

fn run_target(target: TargetLanguage, code: &str) -> JobResult {
    translate(code, target).result
}

fn cobol(working: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{working}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    )
}

fn messages(result: &JobResult) -> Vec<String> {
    result
        .report
        .warnings
        .iter()
        .map(|warning| warning.message.clone())
        .collect()
}

const TABLE: &str = "01 WS-TABLA.\n   05 WS-FILA OCCURS 3 TIMES.\n      10 WS-COD PIC X(3) VALUE \"ABC\".\n      10 FILLER PIC X VALUE \"-\".\n      10 WS-CANT PIC 9(3) VALUE 7.\n      10 WS-PRECIO PIC S9(3)V99 VALUE -1.25.\n01 WS-LISTA.\n   05 WS-ITEM PIC 9(3) OCCURS 4 TIMES VALUE 1.\n01 WS-I PIC 9 VALUE 2.";

#[test]
fn initialize_of_a_group_with_occurs_translates_in_every_target() {
    let code = cobol(
        TABLE,
        "    INITIALIZE WS-TABLA.\n    INITIALIZE WS-LISTA.\n    INITIALIZE WS-ITEM.\n    INITIALIZE WS-FILA(2).\n    INITIALIZE WS-FILA(WS-I).\n    INITIALIZE WS-ITEM(1).\n    DISPLAY WS-COD(1) WS-CANT(2) WS-PRECIO(3) WS-ITEM(4).",
    );
    for target in TargetLanguage::ALL {
        let translation = translate(&code, target);
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        let notes = messages(&translation.result);
        assert!(
            notes.iter().all(|note| !note.contains("INITIALIZE")),
            "{target:?}: {notes:?}"
        );
        assert!(
            !translation.result.code.contains("TODO"),
            "{}",
            translation.result.code
        );
    }
}

#[test]
fn initialize_of_the_whole_table_loops_once_per_distinct_size() {
    let code = cobol(
        TABLE,
        "    INITIALIZE WS-TABLA WS-LISTA.\n    DISPLAY WS-COD(1) WS-CANT(2) WS-PRECIO(3) WS-ITEM(4).",
    );
    let result = run_target(TargetLanguage::Python, &code);
    for fragment in [
        "for l2m_indice in range(0, 3):\n        ws_cod[l2m_indice] = \"   \"\n        ws_cant[l2m_indice] = 0\n        ws_precio[l2m_indice] = Decimal(\"0\")\n",
        "for l2m_indice in range(0, 4):\n        ws_item[l2m_indice] = 0\n",
    ] {
        assert!(
            result.code.contains(fragment),
            "sin {fragment}:\n{}",
            result.code
        );
    }
}

#[test]
fn initialize_with_subscript_touches_a_single_element() {
    let code = cobol(
        TABLE,
        "    INITIALIZE WS-FILA(2).\n    INITIALIZE WS-FILA(WS-I).\n    INITIALIZE WS-ITEM(4).\n    DISPLAY WS-COD(1) WS-CANT(2) WS-PRECIO(3) WS-ITEM(4).",
    );
    let result = run_target(TargetLanguage::Python, &code);
    for fragment in [
        "ws_cod[1] = \"   \"\n    ws_cant[1] = 0\n    ws_precio[1] = Decimal(\"0\")\n",
        "ws_cod[ws_i - 1] = \"   \"\n    ws_cant[ws_i - 1] = 0\n",
        "ws_item[3] = 0\n",
    ] {
        assert!(
            result.code.contains(fragment),
            "sin {fragment}:\n{}",
            result.code
        );
    }
    assert!(!result.code.contains("for l2m_indice"), "{}", result.code);
}

#[test]
fn initialize_reaches_tables_nested_in_plain_groups_and_skips_filler() {
    let working = "01 WS-RESUMEN.\n   05 WS-TITULO PIC X(4) VALUE \"TOTL\".\n   05 WS-DETALLE.\n      10 WS-NIVEL OCCURS 2 TIMES.\n         15 WS-LETRA PIC X VALUE \"Z\".\n         15 FILLER PIC X VALUE \"-\".\n         15 WS-NUM PIC 9(2) VALUE 9.\n   05 WS-EXTRA PIC 9(2) VALUE 5.";
    let code = cobol(
        working,
        "    INITIALIZE WS-RESUMEN.\n    INITIALIZE WS-NIVEL(1).\n    DISPLAY WS-TITULO WS-LETRA(2) WS-NUM(1) WS-EXTRA.",
    );
    let result = run_target(TargetLanguage::Python, &code);
    for fragment in [
        "ws_titulo = \"    \"\n    ws_extra = 0\n",
        "for l2m_indice in range(0, 2):\n        ws_letra[l2m_indice] = \" \"\n        ws_num[l2m_indice] = 0\n",
        "ws_letra[0] = \" \"\n    ws_num[0] = 0\n",
    ] {
        assert!(
            result.code.contains(fragment),
            "sin {fragment}:\n{}",
            result.code
        );
    }
    assert!(!result.code.contains("TODO"), "{}", result.code);
}

#[test]
fn initialize_of_a_depending_on_table_is_reported_and_a_single_element_is_translated() {
    let working = "01 WS-N PIC 9 VALUE 2.\n01 WS-TABLA.\n   05 WS-FILA OCCURS 1 TO 5 TIMES DEPENDING ON WS-N.\n      10 WS-COD PIC X(2) VALUE \"AB\".\n      10 WS-CANT PIC 9 VALUE 3.";
    let whole = cobol(working, "    INITIALIZE WS-TABLA.\n    DISPLAY WS-COD(1).");
    let single = cobol(
        working,
        "    INITIALIZE WS-FILA(2).\n    DISPLAY WS-COD(1).",
    );
    for target in TargetLanguage::ALL {
        let result = run_target(target, &whole);
        assert!(result.code.contains("TODO"), "{target:?}: {}", result.code);
        assert!(
            messages(&result)
                .iter()
                .any(|note| note.contains("OCCURS DEPENDING ON")
                    && note.contains("solo inicializa los elementos activos")),
            "{target:?}: {:?}",
            messages(&result)
        );
        let result = run_target(target, &single);
        assert!(!result.code.contains("TODO"), "{target:?}: {}", result.code);
    }
}

#[test]
fn initialize_with_a_subscript_read_from_the_table_evaluates_it_once() {
    let code = cobol(
        TABLE,
        "    MOVE 1 TO WS-CANT(1).\n    INITIALIZE WS-FILA(WS-CANT(1)).\n    DISPLAY WS-COD(1) WS-CANT(1) WS-PRECIO(1).",
    );
    let result = run_target(TargetLanguage::Python, &code);
    assert!(
        result.code.contains(
            "l2m_subindice = ws_cant[0] - 1\n    ws_cod[l2m_subindice] = \"   \"\n    ws_cant[l2m_subindice] = 0\n    ws_precio[l2m_subindice] = Decimal(\"0\")\n"
        ),
        "{}",
        result.code
    );
}

#[test]
fn initialize_of_a_table_inside_a_table_keeps_a_clear_todo() {
    let working = "01 WS-TABLA.\n   05 WS-FILA OCCURS 2 TIMES.\n      10 WS-CELDA PIC 9 OCCURS 3 TIMES VALUE 4.";
    let code = cobol(working, "    INITIALIZE WS-TABLA.\n    DISPLAY \"FIN\".");
    for target in TargetLanguage::ALL {
        let result = run_target(target, &code);
        assert!(result.code.contains("TODO"), "{target:?}: {}", result.code);
        assert!(
            messages(&result)
                .iter()
                .any(|note| note.contains("varias dimensiones")),
            "{target:?}: {:?}",
            messages(&result)
        );
    }
}

#[test]
fn initialize_with_a_subscript_on_a_scalar_or_reference_modification_is_reported() {
    let working = "01 WS-UNO PIC 9(3) VALUE 5.\n01 WS-TEXTO PIC X(4) VALUE \"ABCD\".";
    for (procedure, expected) in [
        ("    INITIALIZE WS-UNO(1).", "no es un arreglo"),
        (
            "    INITIALIZE WS-TEXTO(1:2).",
            "modificación de referencia",
        ),
    ] {
        let code = cobol(working, procedure);
        let result = run_target(TargetLanguage::Python, &code);
        assert!(result.code.contains("TODO"), "{}", result.code);
        assert!(
            messages(&result).iter().any(|note| note.contains(expected)),
            "{expected}: {:?}",
            messages(&result)
        );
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
            "package org.slf4j; public interface Logger { void info(String format, Object... args); }",
        ),
        (
            "org/slf4j/LoggerFactory.java",
            "package org.slf4j; public final class LoggerFactory {
                public static Logger getLogger(Class<?> type) {
                    return new Logger() {
                        public void info(String format, Object... args) {
                            StringBuilder out = new StringBuilder();
                            int next = 0;
                            for (int at = 0; at < format.length(); at++) {
                                if (format.startsWith(\"{}\", at) && next < args.length) {
                                    out.append(args[next++]);
                                    at++;
                                } else {
                                    out.append(format.charAt(at));
                                }
                            }
                            System.out.println(out);
                        }
                    };
                }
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
    let translation = translate_with(PROGRAM, target, DisplayMode::Stdout);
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
fn initialize_of_tables_matches_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-initialize-{}", uuid::Uuid::new_v4()));
    let source = root.join("initialize.cbl");
    let original = root.join("original");
    write(&source, PROGRAM);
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
