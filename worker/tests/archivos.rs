use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{JobResult, SourceLanguage, TargetLanguage};

fn run(code: &str, target: TargetLanguage) -> JobResult {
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

fn program(select: &str, fd: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nENVIRONMENT DIVISION.\nINPUT-OUTPUT SECTION.\nFILE-CONTROL.\n    SELECT ARCH ASSIGN TO \"datos.txt\"\n{select}.\nDATA DIVISION.\nFILE SECTION.\nFD  ARCH.\n{fd}\nWORKING-STORAGE SECTION.\n01 WS-FS PIC XX.\n01 WS-LINEA PIC X(20).\nPROCEDURE DIVISION.\n{procedure}\n    DISPLAY \"FIN\"\n    STOP RUN.\n"
    )
}

fn todos(result: &JobResult) -> Vec<String> {
    result
        .report
        .warnings
        .iter()
        .filter(|warning| warning.code != "COBOL-LEVEL88")
        .map(|warning| format!("{} {}", warning.code, warning.message))
        .collect()
}

const LINE: &str = "        ORGANIZATION IS LINE SEQUENTIAL\n        FILE STATUS IS WS-FS";
const RECORD: &str = "01 REG.\n    05 REG-COD PIC X(4).\n    05 REG-VALOR PIC S9(3)V99.";
const CYCLE: &str = "    OPEN INPUT ARCH\n    READ ARCH INTO WS-LINEA\n        AT END DISPLAY \"VACIO\"\n        NOT AT END DISPLAY REG-COD\n    END-READ\n    CLOSE ARCH";

#[test]
fn line_sequential_file_is_translated_in_every_target() {
    let code = program(LINE, RECORD, CYCLE);
    for target in TargetLanguage::ALL {
        let result = run(&code, target);
        assert!(
            todos(&result).is_empty(),
            "{}: {:?}",
            target.as_str(),
            todos(&result)
        );
        assert!(
            result
                .report
                .rules_applied
                .iter()
                .any(|rule| rule.id == "COBOL-FILE"),
            "{}",
            target.as_str()
        );
        assert!(result.code.contains("datos.txt"), "{}", result.code);
        assert!(
            !result.code.contains("TODO(legacy2modern)"),
            "{}",
            result.code
        );
    }
}

#[test]
fn unsupported_organizations_keep_a_todo_with_reason() {
    let cases = [
        (
            "        ORGANIZATION IS INDEXED\n        RECORD KEY IS REG-COD",
            "INDEXED",
        ),
        ("        ORGANIZATION IS RELATIVE", "RELATIVE"),
        (
            "        ORGANIZATION IS LINE SEQUENTIAL\n        ACCESS MODE IS RANDOM",
            "ACCESS",
        ),
    ];
    for (select, word) in cases {
        let result = run(&program(select, RECORD, CYCLE), TargetLanguage::Java);
        let found = todos(&result);
        assert!(
            found
                .iter()
                .any(|todo| todo.starts_with("COBOL-FILE-IO") && todo.contains(word)),
            "{word}: {found:?}"
        );
        assert!(result.code.contains("FIN"), "{}", result.code);
    }
}

#[test]
fn sequential_fixed_files_with_file_status_translate_in_every_target() {
    for select in [
        "        FILE STATUS IS WS-FS",
        "        ORGANIZATION IS SEQUENTIAL\n        ACCESS MODE IS SEQUENTIAL\n        FILE STATUS IS WS-FS",
    ] {
        let code = program(select, RECORD, CYCLE).replace(
            "FD  ARCH.",
            "FD  ARCH RECORDING MODE IS F RECORD CONTAINS 9 CHARACTERS.",
        );
        for target in TargetLanguage::ALL {
            let result = run(&code, target);
            assert!(
                todos(&result).is_empty(),
                "{}: {:?}",
                target.as_str(),
                todos(&result)
            );
            assert!(
                result
                    .report
                    .rules_applied
                    .iter()
                    .any(|rule| rule.id == "COBOL-FILE")
            );
            assert!(
                !result.code.contains("TODO(legacy2modern)"),
                "{}",
                result.code
            );
        }
    }
}

#[test]
fn variable_or_inconsistent_sequential_record_lengths_keep_a_todo() {
    for (clause, record, reason) in [
        ("RECORDING MODE V", RECORD, "RECORDING MODE V"),
        (
            "RECORD IS VARYING FROM 5 TO 9 CHARACTERS",
            RECORD,
            "longitud variable",
        ),
        (
            "RECORD CONTAINS 5 TO 9 CHARACTERS",
            RECORD,
            "longitud variable",
        ),
        ("RECORD CONTAINS 5 CHARACTERS", RECORD, "RECORD CONTAINS 5"),
        (
            "",
            "01 REG PIC X(4).\n01 REG-ALT PIC X(5).",
            "distintas longitudes",
        ),
    ] {
        let code = program("        FILE STATUS IS WS-FS", record, CYCLE)
            .replace("FD  ARCH.", &format!("FD  ARCH {clause}."));
        let result = run(&code, TargetLanguage::Java);
        let found = todos(&result);
        assert!(
            found
                .iter()
                .any(|todo| todo.starts_with("COBOL-FILE-IO") && todo.contains(reason)),
            "{reason}: {found:?}"
        );
    }
}

#[test]
fn fixed_sequential_write_with_advancing_keeps_a_todo() {
    let code = program(
        "        FILE STATUS IS WS-FS",
        RECORD,
        "    OPEN OUTPUT ARCH\n    WRITE REG AFTER ADVANCING 1 LINE\n    CLOSE ARCH",
    );
    let result = run(&code, TargetLanguage::Java);
    let found = todos(&result);
    assert!(
        found
            .iter()
            .any(|todo| todo.starts_with("COBOL-FILE-IO") && todo.contains("ADVANCING")),
        "{found:?}"
    );
}

#[test]
fn rewrite_delete_and_start_stay_as_todo() {
    for verb in ["REWRITE REG", "DELETE ARCH", "START ARCH KEY = REG-COD"] {
        let procedure = format!("    OPEN INPUT ARCH\n    {verb}\n    CLOSE ARCH");
        let result = run(&program(LINE, RECORD, &procedure), TargetLanguage::Node);
        let found = todos(&result);
        assert!(
            found.iter().any(|todo| todo.starts_with("COBOL-FILE-IO")),
            "{verb}: {found:?}"
        );
        assert!(
            result.code.contains("TODO(legacy2modern)"),
            "{}",
            result.code
        );
    }
}

#[test]
fn record_layouts_outside_display_are_rejected() {
    let packed = "01 REG.\n    05 REG-COD PIC X(4).\n    05 REG-VALOR PIC S9(5) COMP-3.";
    let result = run(&program(LINE, packed, CYCLE), TargetLanguage::Python);
    let found = todos(&result);
    assert!(
        found.iter().any(|todo| todo.starts_with("COBOL-FILE-IO")),
        "{found:?}"
    );
}

#[test]
fn file_without_status_aborts_like_libcob() {
    let select = "        ORGANIZATION IS LINE SEQUENTIAL";
    let result = run(&program(select, RECORD, CYCLE), TargetLanguage::Go);
    assert!(todos(&result).is_empty(), "{:?}", todos(&result));
    assert!(result.code.contains("libcob: error"), "{}", result.code);
}

#[test]
fn environment_override_uses_dd_prefix() {
    let result = run(&program(LINE, RECORD, CYCLE), TargetLanguage::Rust);
    assert!(result.code.contains("DD_"), "{}", result.code);
    assert!(result.code.contains("dd_"), "{}", result.code);
}

#[test]
fn open_with_several_modes_in_one_statement() {
    let code = include_str!("fixtures/rule-cobol-file/input.cbl");
    for target in TargetLanguage::ALL {
        let result = run(code, target);
        assert!(
            todos(&result).is_empty(),
            "{}: {:?}",
            target.as_str(),
            todos(&result)
        );
        assert!(result.code.contains("entrada.txt"), "{}", result.code);
        assert!(result.code.contains("salida.txt"), "{}", result.code);
    }
}
