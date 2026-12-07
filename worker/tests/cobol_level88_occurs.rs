use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{JobResult, SourceLanguage, TargetLanguage};

fn run(target: TargetLanguage, code: &str) -> JobResult {
    engine::translate(
        &Request {
            source: SourceLanguage::Cobol,
            target,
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

const TABLE: &str = "01 WS-I PIC 9(2) VALUE 1.
01 WS-N PIC 9(3) VALUE 0.
01 WS-TABLA.
   05 WS-VENTA OCCURS 5 TIMES.
      10 WS-TIPO PIC X.
         88 TIPO-RETAIL VALUE \"R\".
         88 TIPO-MAYOR VALUE \"M\" \"W\".
      10 WS-NIVEL PIC 9.
         88 NIVEL-BAJO VALUE 1 THRU 3.";

fn assert_translated(code: &str) {
    for target in TargetLanguage::ALL {
        let result = run(target, code);
        assert!(
            !result.code.contains("TODO(legacy2modern)"),
            "{target:?}:\n{}",
            result.code
        );
        assert!(
            !messages(&result)
                .iter()
                .any(|message| message.contains("depende del arreglo")),
            "{target:?}: {:?}",
            messages(&result)
        );
    }
}

#[test]
fn level88_with_subscript_in_if() {
    let code = cobol(
        TABLE,
        "    MOVE \"R\" TO WS-TIPO(1)\n    IF TIPO-RETAIL(WS-I)\n        DISPLAY \"RETAIL\"\n    END-IF.",
    );
    assert_translated(&code);
    let python = run(TargetLanguage::Python, &code).code;
    assert!(python.contains("ws_tipo[ws_i - 1] == \"R\""), "{python}");
}

#[test]
fn level88_with_subscript_inside_not_or() {
    let code = cobol(
        TABLE,
        "    IF NOT (TIPO-RETAIL(WS-I) OR\n            TIPO-MAYOR(WS-I))\n        DISPLAY \"INVALIDO\"\n    END-IF.",
    );
    assert_translated(&code);
    let python = run(TargetLanguage::Python, &code).code;
    assert!(python.contains("ws_tipo[ws_i - 1] == \"M\""), "{python}");
    assert!(python.contains("ws_tipo[ws_i - 1] == \"W\""), "{python}");
}

#[test]
fn level88_with_subscript_in_evaluate_true() {
    let code = cobol(
        TABLE,
        "    EVALUATE TRUE\n        WHEN TIPO-RETAIL(WS-I)\n            ADD 1 TO WS-N\n        WHEN TIPO-MAYOR(WS-I)\n            ADD 2 TO WS-N\n    END-EVALUATE.",
    );
    assert_translated(&code);
}

#[test]
fn level88_thru_with_subscript() {
    let code = cobol(
        TABLE,
        "    IF NIVEL-BAJO(2)\n        DISPLAY \"BAJO\"\n    END-IF.",
    );
    assert_translated(&code);
    let python = run(TargetLanguage::Python, &code).code;
    assert!(python.contains("ws_nivel[1] >= 1"), "{python}");
    assert!(python.contains("ws_nivel[1] <= 3"), "{python}");
}

#[test]
fn set_level88_with_subscript() {
    let code = cobol(
        TABLE,
        "    SET TIPO-MAYOR(WS-I) TO TRUE\n    DISPLAY WS-TIPO(WS-I).",
    );
    assert_translated(&code);
    let python = run(TargetLanguage::Python, &code).code;
    assert!(python.contains("ws_tipo[ws_i - 1] = \"M\""), "{python}");
}

#[test]
fn level88_on_array_without_subscript_stays_todo() {
    let code = cobol(
        TABLE,
        "    IF TIPO-RETAIL\n        DISPLAY \"RETAIL\"\n    END-IF.",
    );
    let result = run(TargetLanguage::Python, &code);
    assert!(
        result.code.contains("TODO(legacy2modern)"),
        "{}",
        result.code
    );
    assert!(
        messages(&result)
            .iter()
            .any(|message| message.contains("no tiene subíndice")),
        "{:?}",
        messages(&result)
    );
}

#[test]
fn level88_subscript_on_scalar_stays_todo() {
    let code = cobol(
        "01 WS-I PIC 9 VALUE 1.\n01 WS-FLAG PIC X.\n   88 FLAG-ON VALUE \"S\".",
        "    IF FLAG-ON(WS-I)\n        DISPLAY \"SI\"\n    END-IF.",
    );
    let result = run(TargetLanguage::Python, &code);
    assert!(
        result.code.contains("TODO(legacy2modern)"),
        "{}",
        result.code
    );
}

#[test]
fn level88_in_nested_table_stays_todo() {
    let code = cobol(
        "01 WS-I PIC 9 VALUE 1.\n01 WS-J PIC 9 VALUE 1.\n01 WS-MATRIZ.\n   05 WS-FILA OCCURS 3 TIMES.\n      10 WS-CELDA PIC X OCCURS 2 TIMES.\n         88 CELDA-LLENA VALUE \"X\".",
        "    IF CELDA-LLENA(WS-I, WS-J)\n        DISPLAY \"LLENA\"\n    END-IF.",
    );
    let result = run(TargetLanguage::Python, &code);
    assert!(
        result.code.contains("TODO(legacy2modern)"),
        "{}",
        result.code
    );
    assert!(
        messages(&result)
            .iter()
            .any(|message| message.contains("varias dimensiones")),
        "{:?}",
        messages(&result)
    );
}
