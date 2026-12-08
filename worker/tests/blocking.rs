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
               ACCEPT WS-FIN FROM DATE
               DISPLAY WS-A
           END-PERFORM
           PERFORM UNTIL WS-I > 3
               ACCEPT WS-OTRO FROM DATE
               ADD 1 TO WS-I
           END-PERFORM
           ACCEPT WS-OTRO FROM DATE
           STOP RUN.
       VALIDAR.
           IF FUNCTION RANDOM(WS-A) > 1
               DISPLAY "RECHAZO"
               EXIT PARAGRAPH
           END-IF
           IF WS-A > 0
               GO TO VALIDAR DEPENDING ON WS-A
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

const LOOPS: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICLOS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-FIN      PIC X VALUE "N".
           88 FIN-DATOS VALUE "S".
       01  WS-A        PIC 9(4) VALUE 0.
       01  WS-B        PIC 9(4) VALUE 0.
       01  WS-C        PIC 9(4) VALUE 0.
       01  WS-D        PIC 9(4) VALUE 0.
       01  WS-E        PIC 9(4) VALUE 0.
       01  WS-F        PIC 9(4) VALUE 0.
       01  WS-OTRO     PIC X VALUE "N".
       PROCEDURE DIVISION.
       PRINCIPAL.
           PERFORM LEER UNTIL FIN-DATOS
           PERFORM UNTIL WS-A > 5
               ACCEPT WS-OTRO FROM DATE
               IF WS-OTRO = "X"
                   STOP RUN
               END-IF
           END-PERFORM
           PERFORM UNTIL WS-B > 5
               ACCEPT WS-OTRO FROM DATE
               IF WS-OTRO = "X"
                   EXIT PERFORM
               END-IF
           END-PERFORM
           PERFORM UNTIL WS-C > 5
               ACCEPT WS-OTRO FROM DATE
               DISPLAY WS-C
           END-PERFORM
           PERFORM UNTIL WS-D > 5
               PERFORM VARYING WS-D FROM 1 BY 1 UNTIL WS-D > 9
                   DISPLAY WS-D
               END-PERFORM
               ACCEPT WS-OTRO FROM DATE
           END-PERFORM
           PERFORM UNTIL WS-E > 5
               ACCEPT WS-OTRO FROM DATE
               CALL "SUBPROG" USING WS-E
           END-PERFORM
           PERFORM AVANZAR
           STOP RUN.
       LEER.
           ACCEPT WS-FIN FROM DATE.
       AVANZAR.
           PERFORM UNTIL WS-F > 5
               ACCEPT WS-OTRO FROM DATE
               IF WS-OTRO = "X"
                   EXIT PARAGRAPH
               END-IF
           END-PERFORM.
       GUARDAS SECTION.
       SALIDAS.
           IF FUNCTION RANDOM(WS-A) > 1
               GOBACK
           END-IF
           IF FUNCTION RANDOM(WS-B) > 1
               EXIT SECTION
           END-IF
           IF FUNCTION RANDOM(WS-C) > 1
               EXIT PROGRAM
           END-IF
           IF FUNCTION RANDOM(WS-D) > 1
               STOP RUN
           END-IF
           PERFORM UNTIL FUNCTION RANDOM(WS-E) > 1
               EXIT PERFORM
           END-PERFORM.
"#;

fn line_of(source: &str, needle: &str, nth: usize) -> u64 {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(needle))
        .nth(nth)
        .map(|(index, _)| index as u64 + 1)
        .unwrap_or_else(|| panic!("no aparece {needle}"))
}

#[test]
fn a_performed_paragraph_whose_only_advance_is_a_todo_blocks_its_loop() {
    let (warnings, _, _) = warnings(LOOPS);
    let read = at(&warnings, line_of(LOOPS, "ACCEPT WS-FIN", 0));
    assert_eq!(read.severity, Severity::Blocking, "{read:?}");
}

#[test]
fn loops_that_end_or_advance_without_the_todo_stay_informative() {
    let (warnings, _, _) = warnings(LOOPS);
    for (nth, loop_name) in [
        (0, "STOP RUN"),
        (1, "EXIT PERFORM"),
        (3, "VARYING"),
        (4, "CALL"),
        (5, "EXIT PARAGRAPH"),
    ] {
        let accept = at(&warnings, line_of(LOOPS, "ACCEPT WS-OTRO", nth));
        assert_ne!(
            accept.severity,
            Severity::Blocking,
            "{loop_name}: {accept:?}"
        );
    }
}

#[test]
fn a_loop_without_a_named_advance_marks_all_its_todos() {
    let (warnings, _, _) = warnings(LOOPS);
    let accept = at(&warnings, line_of(LOOPS, "ACCEPT WS-OTRO", 2));
    assert_eq!(accept.severity, Severity::Blocking, "{accept:?}");
}

#[test]
fn untranslated_blocks_name_the_jump_they_hide() {
    let (warnings, _, _) = warnings(LOOPS);
    for (nth, jump) in [
        (0, "GOBACK"),
        (1, "EXIT SECTION"),
        (2, "EXIT PROGRAM"),
        (3, "STOP RUN"),
    ] {
        let guard = at(&warnings, line_of(LOOPS, "IF FUNCTION RANDOM", nth));
        assert_eq!(guard.severity, Severity::Blocking, "{jump}: {guard:?}");
        assert!(guard.message.contains(jump), "{jump}: {guard:?}");
    }
    let inner = at(
        &warnings,
        line_of(LOOPS, "PERFORM UNTIL FUNCTION RANDOM", 0),
    );
    assert_ne!(inner.severity, Severity::Blocking, "{inner:?}");
}
