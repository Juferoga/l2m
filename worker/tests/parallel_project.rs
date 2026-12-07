use migrador_worker::engine::project::{ProjectRequest, translate_project_with};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};
use migrador_worker::project_samples::PROJECT_SAMPLES;

fn sample(id: &str, target: TargetLanguage) -> ProjectRequest {
    let sample = PROJECT_SAMPLES
        .iter()
        .find(|sample| sample.id == id)
        .expect("sample");
    ProjectRequest {
        source: SourceLanguage::parse(sample.source_language).expect("source"),
        target,
        name: id.into(),
        files: sample
            .files
            .iter()
            .map(|(path, content)| ProjectFile {
                path: (*path).into(),
                content: (*content).into(),
            })
            .collect(),
        ignored: vec!["Makefile".into()],
    }
}

fn synthetic(programs: usize, blocks: usize, target: TargetLanguage) -> ProjectRequest {
    let mut files = Vec::new();
    for book in 0..4 {
        files.push(ProjectFile {
            path: format!("copy/LIBRO{book:02}.cpy"),
            content: format!(
                "       01  LIB{book:02}-REG.\n           05  LIB{book:02}-ID       PIC 9(6).\n           05  LIB{book:02}-SALDO    PIC S9(9)V99.\n"
            ),
        });
    }
    let mut main = String::from(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PRINCIPAL.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TOTAL        PIC 9(7) VALUE 0.\n       PROCEDURE DIVISION.\n",
    );
    for index in 0..programs {
        let mut text = format!(
            "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PROG{index:03}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY LIBRO{:02}.\n       01  WS-A            PIC S9(7) VALUE 10.\n       01  WS-B            PIC 9(5) VALUE 3.\n       01  WS-COUNT        PIC 9(5) VALUE 0.\n       LINKAGE SECTION.\n       01  LK-TOTAL        PIC 9(7).\n       PROCEDURE DIVISION USING LK-TOTAL.\n       MAIN-PARA.\n",
            index % 4
        );
        for block in 0..blocks {
            text.push_str(&format!(
                "           IF WS-A > {block} AND WS-B < {}\n               ADD {block} TO WS-COUNT\n           ELSE\n               SUBTRACT 1 FROM WS-COUNT\n           END-IF\n           EVALUATE TRUE\n               WHEN WS-COUNT > {}\n                   DISPLAY \"ALTO {block} \" WS-COUNT\n               WHEN OTHER\n                   CONTINUE\n           END-EVALUATE\n",
                block + 7,
                block * 3
            ));
        }
        if index + 1 < programs && index % 5 == 0 {
            text.push_str(&format!(
                "           CALL \"PROG{:03}\" USING LK-TOTAL\n",
                index + 1
            ));
        }
        text.push_str("           ADD WS-COUNT TO LK-TOTAL\n           GOBACK.\n");
        files.push(ProjectFile {
            path: format!("PROG{index:03}.cbl"),
            content: text,
        });
        main.push_str(&format!(
            "           CALL \"PROG{index:03}\" USING WS-TOTAL\n"
        ));
    }
    main.push_str("           DISPLAY \"TOTAL \" WS-TOTAL\n           STOP RUN.\n");
    files.push(ProjectFile {
        path: "PRINCIPAL.cbl".into(),
        content: main,
    });
    ProjectRequest {
        source: SourceLanguage::Cobol,
        target,
        name: "sintetico".into(),
        files,
        ignored: Vec::new(),
    }
}

fn fingerprint(request: &ProjectRequest, workers: usize) -> String {
    let translation = translate_project_with(request, None, workers).expect("proyecto");
    let mut value = serde_json::to_value(&translation.result).expect("json");
    let metrics = serde_json::to_value(&translation.metrics).expect("métricas");
    value["metrics"] = metrics;
    value["metrics"]["totalMs"] = serde_json::Value::Null;
    serde_json::to_string(&value).expect("texto")
}

fn assert_identical(request: &ProjectRequest) {
    let serial = fingerprint(request, 1);
    for workers in [2, 4, 8] {
        for _ in 0..3 {
            assert!(
                fingerprint(request, workers) == serial,
                "{} con {workers} hilos difiere de la ejecución en serie",
                request.name
            );
        }
    }
}

#[test]
fn parallel_samples_match_the_serial_output_for_every_target() {
    for target in TargetLanguage::ALL {
        assert_identical(&sample("cooperativa-cobol", target));
        assert_identical(&sample("facturacion-delphi", target));
    }
}

#[test]
fn parallel_synthetic_project_matches_the_serial_output() {
    for target in [
        TargetLanguage::Java,
        TargetLanguage::Python,
        TargetLanguage::Rust,
    ] {
        assert_identical(&synthetic(40, 12, target));
    }
}

#[test]
fn parallel_limit_errors_match_the_serial_error() {
    let mut request = synthetic(6, 2, TargetLanguage::Java);
    request.files.push(ProjectFile {
        path: "ROTO.cbl".into(),
        content: "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. ROTO.\n       PROCEDURE DIVISION.\n           IF (((((\n".into(),
    });
    assert_identical(&request);
    let mut too_many = synthetic(2, 1, TargetLanguage::Java);
    too_many.files.extend((0..300).map(|index| ProjectFile {
        path: format!("X{index}.cbl"),
        content: "       DISPLAY 1.\n".into(),
    }));
    let serial = translate_project_with(&too_many, None, 1).map(|_| ());
    let parallel = translate_project_with(&too_many, None, 8).map(|_| ());
    assert_eq!(format!("{serial:?}"), format!("{parallel:?}"));
}
