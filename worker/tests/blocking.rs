//! Pendientes bloqueantes (#135): los TODO que cambian el flujo de control se
//! marcan con severidad `blocking`, separados de los informativos.

use migrador_worker::engine::{Options, Request, translate};
use migrador_worker::model::{Severity, SourceLanguage, TargetLanguage, Warning};

fn warnings(code: &str) -> (Vec<Warning>, String, u64) {
    let translation = translate(
        &Request {
            source: SourceLanguage::Cobol,
            target: TargetLanguage::Java,
            code,
            file_name: Some("PRUEBA.cbl"),
        },
        &Options::default(),
    )
    .expect("el programa se traduce");
    let report = translation.result.report;
    (
        report.warnings,
        report.summary,
        translation.metrics.blocking,
    )
}

fn at(warnings: &[Warning], line: u64) -> &Warning {
    warnings
        .iter()
        .find(|warning| warning.line == line)
        .unwrap_or_else(|| panic!("sin pendiente en la línea {line}: {warnings:?}"))
}

const PROGRAM: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRUEBA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-A        PIC 9(4) VALUE 0.
       01  WS-I        PIC 9(4) VALUE 0.
       01  WS-FIN      PIC X VALUE "N".
       01  WS-OTRO     PIC X VALUE "N".
       PROCEDURE DIVISION.
       PRINCIPAL.
           PERFORM VALIDAR
           PERFORM UNTIL WS-FIN = "S"
               ACCEPT WS-FIN
               DISPLAY WS-A
           END-PERFORM
           PERFORM UNTIL WS-I > 3
               ACCEPT WS-OTRO
               ADD 1 TO WS-I
           END-PERFORM
           ACCEPT WS-OTRO
           STOP RUN.
       VALIDAR.
           IF FUNCTION RANDOM(WS-A) > 1
               DISPLAY "RECHAZO"
               EXIT PARAGRAPH
           END-IF
           IF WS-A > 0
               GO TO VALIDAR
           END-IF
           DISPLAY "OK".
"#;

#[test]
fn guard_if_with_exit_paragraph_is_blocking() {
    let (warnings, _, _) = warnings(PROGRAM);
    let guard = at(&warnings, 23);
    assert_eq!(guard.severity, Severity::Blocking, "{guard:?}");
    assert!(guard.message.contains("EXIT PARAGRAPH"), "{guard:?}");
}

#[test]
fn untranslated_go_to_is_blocking() {
    let (warnings, _, _) = warnings(PROGRAM);
    let jump = at(&warnings, 28);
    assert_eq!(jump.code, "COBOL-GOTO");
    assert_eq!(jump.severity, Severity::Blocking);
}

#[test]
fn loop_whose_only_advance_is_a_todo_is_blocking() {
    let (warnings, _, _) = warnings(PROGRAM);
    let advance = at(&warnings, 13);
    assert_eq!(advance.severity, Severity::Blocking, "{advance:?}");
    assert!(advance.message.contains("ciclo"), "{advance:?}");
}

#[test]
fn todos_that_keep_the_flow_stay_informative() {
    let (warnings, summary, blocking) = warnings(PROGRAM);
    assert_ne!(at(&warnings, 17).severity, Severity::Blocking);
    assert_ne!(at(&warnings, 20).severity, Severity::Blocking);
    assert_eq!(blocking, 3, "{warnings:?}");
    assert!(summary.ends_with("(3 bloqueantes)"), "{summary}");
}

#[test]
fn programs_without_jumps_have_no_blocking_note() {
    let (warnings, summary, blocking) = warnings(
        r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. LIMPIO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-A        PIC X VALUE "N".
       PROCEDURE DIVISION.
           ACCEPT WS-A
           DISPLAY WS-A
           STOP RUN.
"#,
    );
    assert_eq!(blocking, 0, "{warnings:?}");
    assert!(!summary.contains("bloqueante"), "{summary}");
}
