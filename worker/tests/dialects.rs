use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{JobResult, SourceLanguage, TargetLanguage};

fn run(source: SourceLanguage, code: &str) -> JobResult {
    engine::translate(
        &Request {
            source,
            target: TargetLanguage::Python,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .result
}

fn messages(result: &JobResult) -> Vec<String> {
    result
        .report
        .warnings
        .iter()
        .map(|warning| warning.message.clone())
        .collect()
}

fn cobol(working: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{working}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    )
}

#[test]
fn cobol_set_to_entry_becomes_todo() {
    let code = cobol(
        "01 WS-PTR USAGE PROCEDURE-POINTER.",
        "    SET WS-PTR TO ENTRY \"OTRO\".\n    DISPLAY \"FIN\".",
    );
    let result = run(SourceLanguage::Cobol, &code);
    assert!(result.code.contains("FIN"), "{}", result.code);
    assert!(
        messages(&result)
            .iter()
            .any(|message| message.contains("SET TO ENTRY")),
        "{:?}",
        messages(&result)
    );
}

#[test]
fn cobol_prefixed_literals_are_text() {
    let code = cobol(
        "01 WS-B PIC X(2).\n01 WS-Z PIC X(4).",
        "    MOVE X\"0A0D\" TO WS-B.\n    MOVE x'41' TO WS-B.\n    MOVE Z\"HOLA\" TO WS-Z.\n    MOVE N\"ÑU\" TO WS-Z.",
    );
    let result = run(SourceLanguage::Cobol, &code);
    assert!(result.code.contains("\\n\\r"), "{}", result.code);
    assert!(result.code.contains("\"A \""), "{}", result.code);
    assert!(result.code.contains("HOLA"), "{}", result.code);
    let notes = messages(&result);
    assert!(notes.iter().any(|m| m.contains("Z\"HOLA\"")), "{notes:?}");
    assert!(notes.iter().any(|m| m.contains("N\"ÑU\"")), "{notes:?}");
}

#[test]
fn cobol_perform_until_exit_loops_forever() {
    let code = cobol(
        "01 WS-N PIC 9(3) VALUE 0.",
        "    PERFORM UNTIL EXIT\n        ADD 1 TO WS-N\n        IF WS-N > 3\n            EXIT PERFORM\n        END-IF\n    END-PERFORM.\n    DISPLAY WS-N.",
    );
    let result = run(SourceLanguage::Cobol, &code);
    assert!(result.code.contains("while True"), "{}", result.code);
    assert!(result.code.contains("break"), "{}", result.code);
    assert!(
        !messages(&result)
            .iter()
            .any(|m| m.contains("no reconocida")),
        "{:?}",
        messages(&result)
    );
}

#[test]
fn delphi_conditional_directives_take_one_branch() {
    let code = "program Demo;\n{$IFDEF FPC}\nuses Fpc;\n{$ELSE}\nuses SysUtils;\n{$ENDIF}\nbegin\n  {$IFNDEF WINDOWS}\n  {$IF Defined(LINUX)}\n  WriteLn('linux');\n  {$ELSE}\n  WriteLn('otro');\n  {$IFEND}\n  {$ELSE}\n  WriteLn('windows');\n  {$ENDIF}\n  {$IF CompilerVersion >= 20}\n  WriteLn('nuevo');\n  {$ENDIF}\nend.\n";
    let result = run(SourceLanguage::Delphi, code);
    assert!(result.code.contains("otro"), "{}", result.code);
    assert!(result.code.contains("nuevo"), "{}", result.code);
    for absent in ["linux", "windows", "Fpc"] {
        assert!(!result.code.contains(absent), "{}", result.code);
    }
    assert!(
        messages(&result)
            .iter()
            .any(|m| m.contains("CompilerVersion")),
        "{:?}",
        messages(&result)
    );
}

#[test]
fn cobol_source_format_free_directive_keeps_the_whole_program() {
    let code = "       >>SOURCE FORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. VENTAS.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 WS-I PIC 9(2) VALUE ZERO.\n01 WS-TOTAL PIC 9(5) VALUE ZERO.\n01 WS-TABLA.\n   05 WS-MONTO PIC 9(3) OCCURS 3 TIMES.\n01 WS-ESTADO PIC X VALUE 'N'.\n   88 ESTADO-LISTO VALUE 'S'.\nPROCEDURE DIVISION.\nPRINCIPAL.\n    MOVE 10 TO WS-MONTO(1)\n    MOVE 20 TO WS-MONTO(2)\n    MOVE 30 TO WS-MONTO(3)\n    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3\n        ADD WS-MONTO(WS-I) TO WS-TOTAL\n    END-PERFORM\n    SET ESTADO-LISTO TO TRUE\n    IF ESTADO-LISTO\n        DISPLAY \"TOTAL: \" WS-TOTAL\n    END-IF\n    STOP RUN.\n";
    let result = run(SourceLanguage::Cobol, code);
    assert!(!result.code.contains("TODO"), "{}", result.code);
    assert!(
        result
            .report
            .warnings
            .iter()
            .all(|warning| warning.code != "COBOL-UNKNOWN"),
        "{:?}",
        messages(&result)
    );
    for name in ["ws_monto", "ws_total", "TOTAL: "] {
        assert!(result.code.contains(name), "{}", result.code);
    }
    assert!(
        !result.code.contains("def data_division"),
        "{}",
        result.code
    );
}
