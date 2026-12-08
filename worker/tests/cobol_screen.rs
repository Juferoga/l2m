use migrador_worker::engine::{Options, Request, Translation, translate};
use migrador_worker::model::{Severity, SourceLanguage, TargetLanguage};

fn run(code: &str, target: TargetLanguage) -> Translation {
    translate(
        &Request {
            source: SourceLanguage::Cobol,
            target,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .expect("el programa se traduce")
}

#[test]
fn positioned_displays_keep_their_scope() {
    let code = r#"IDENTIFICATION DIVISION.
PROGRAM-ID. POSICION.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-POS PIC 9(4) VALUE 0102.
PROCEDURE DIVISION.
    IF WS-POS > 0
        DISPLAY "A" AT WS-POS
                "B" FOREGROUND-COLOR 2 AT 0202 WITH HIGHLIGHT
        END-DISPLAY
        MOVE 0302 TO WS-POS
    ELSE
        DISPLAY "C" AT LINE 3 COL 4 END-DISPLAY
    END-IF
    DISPLAY "D" LINE 4 COLUMN 5 END-DISPLAY
    DISPLAY "E" COL 6
    DISPLAY "FIN" END-DISPLAY
    STOP RUN.
"#;
    let translation = run(code, TargetLanguage::Python);
    let result = translation.result;
    assert_eq!(translation.metrics.blocking, 4);
    let lines: Vec<_> = result
        .report
        .warnings
        .iter()
        .map(|warning| {
            assert_eq!(warning.code, "COBOL-SCREEN");
            assert_eq!(warning.severity, Severity::Blocking);
            warning.line
        })
        .collect();
    assert_eq!(lines, [8, 13, 15, 16]);
    assert!(result.code.contains("AT 0202 WITH HIGHLIGHT END-DISPLAY"));
    for (id, line) in [("COBOL-IF", 7), ("COBOL-MOVE", 11), ("COBOL-DISPLAY", 17)] {
        assert!(
            result
                .report
                .rules_applied
                .iter()
                .any(|rule| { rule.id == id && rule.lines == [line] }),
            "{id}: {:?}",
            result.report.rules_applied
        );
    }
}

#[test]
fn screen_section_is_an_explicit_blocker_in_every_target() {
    let code = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. PANTALLA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-CONTADOR PIC 9 VALUE 1.
       LOCAL-STORAGE SECTION.
       01 LS-CONTADOR PIC 9 VALUE 2.
       SCREEN SECTION.
       01 VISTA.
           05 BLANK SCREEN.
           05 ETIQUETA LINE 1 COL 2 VALUE "INICIO".
       PROCEDURE DIVISION.
           DISPLAY VISTA END-DISPLAY
           DISPLAY ETIQUETA END-DISPLAY
           DISPLAY WS-CONTADOR LS-CONTADOR END-DISPLAY
           STOP RUN.
"#;
    for target in TargetLanguage::ALL {
        let translation = run(code, target);
        let result = translation.result;
        assert_eq!(translation.metrics.blocking, 3, "{target:?}");
        assert_eq!(result.report.warnings.len(), 3, "{target:?}");
        let section = &result.report.warnings[0];
        assert_eq!(section.line, 8);
        assert_eq!(section.code, "COBOL-SCREEN");
        assert_eq!(section.severity, Severity::Blocking);
        assert!(section.message.contains("SCREEN SECTION"));
        assert!(result.code.contains("SCREEN SECTION."));
        assert!(result.code.contains("DISPLAY VISTA END-DISPLAY"));
        assert!(result.code.contains("DISPLAY ETIQUETA END-DISPLAY"));
        assert!(!result.code.contains("INICIO"));
        assert!(
            result
                .report
                .rules_applied
                .iter()
                .any(|rule| { rule.id == "COBOL-DISPLAY" && rule.lines == [15] })
        );
    }
}

#[test]
fn positioned_display_can_have_exception_handlers() {
    let code = r#"PROCEDURE DIVISION.
    DISPLAY "A" AT 0102
        ON EXCEPTION DISPLAY "ERROR" END-DISPLAY
        NOT ON EXCEPTION CONTINUE
    END-DISPLAY
    DISPLAY "FIN" END-DISPLAY
    STOP RUN.
"#;
    let translation = run(code, TargetLanguage::Java);
    assert_eq!(translation.metrics.blocking, 1);
    assert!(translation.result.code.contains("CONTINUE END-DISPLAY"));
    assert!(translation.result.code.contains("logger.info(\"FIN\")"));
}

#[test]
fn an_unmatched_end_display_is_still_a_syntax_error() {
    let code = "PROCEDURE DIVISION. DISPLAY \"OK\". END-DISPLAY.";
    let error = translate(
        &Request {
            source: SourceLanguage::Cobol,
            target: TargetLanguage::Python,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .expect_err("END-DISPLAY suelto debe fallar");
    assert!(error.to_string().contains("END-DISPLAY no cierra"));
}
