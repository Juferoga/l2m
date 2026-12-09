use std::fs;
use std::path::PathBuf;

use migrador_worker::cli;
use migrador_worker::engine::project::{ProjectRequest, translate_project, valid_path};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};
use migrador_worker::project_samples::{PROJECT_SAMPLES, projects_json};

const TARGETS: [TargetLanguage; 5] = TargetLanguage::ALL;

fn repo_samples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../samples")
}

fn file(path: &str, content: &str) -> ProjectFile {
    ProjectFile {
        path: path.into(),
        content: content.into(),
    }
}

fn sample(id: &str) -> ProjectRequest {
    let sample = PROJECT_SAMPLES.iter().find(|s| s.id == id).expect("sample");
    ProjectRequest {
        source: SourceLanguage::parse(sample.source_language).expect("source"),
        target: TargetLanguage::Java,
        name: id.into(),
        files: sample.files.iter().map(|(p, c)| file(p, c)).collect(),
        ignored: vec!["Makefile".into(), "expected-output.txt".into()],
    }
}

#[test]
fn embedded_samples_match_the_repository() {
    if !repo_samples().exists() {
        return;
    }
    for sample in PROJECT_SAMPLES {
        for (path, content) in sample.files {
            let original = fs::read_to_string(repo_samples().join(sample.id).join(path))
                .unwrap_or_else(|_| panic!("falta {}/{}", sample.id, path));
            assert_eq!(
                &original, content,
                "copia desactualizada: {}/{}",
                sample.id, path
            );
        }
    }
    let value: serde_json::Value = serde_json::from_str(&projects_json()).expect("json");
    assert_eq!(value.as_array().expect("array").len(), 6);
    assert!(value[0]["files"][0]["content"].as_str().is_some());
}

#[test]
fn cooperativa_graph_and_layout() {
    let translation = translate_project(&sample("cooperativa-cobol"), None).expect("proyecto");
    let report = &translation.result.report;
    let graph = serde_json::to_value(&report.graph).expect("graph");
    let edges: Vec<String> = graph["edges"]
        .as_array()
        .expect("edges")
        .iter()
        .map(|e| {
            format!(
                "{}-{}->{}",
                e["from"].as_str().unwrap(),
                e["kind"].as_str().unwrap(),
                e["to"].as_str().unwrap()
            )
        })
        .collect();
    for expected in [
        "COOPMAIN-call->ALTASOC",
        "COOPMAIN-call->CALCINT",
        "COOPMAIN-call->CIERRE",
        "CALCINT-copy->PARAMS",
        "ALTASOC-copy->SOCIO",
    ] {
        assert!(
            edges.contains(&expected.to_string()),
            "{expected} en {edges:?}"
        );
    }
    assert_eq!(graph["nodes"].as_array().unwrap().len(), 6);
    assert_eq!(
        translation.result.entrypoint,
        "src/main/java/app/migrated/Coopmain.java"
    );
    let paths: Vec<&str> = translation
        .result
        .files
        .iter()
        .map(|f| f.path.as_str())
        .collect();
    for expected in [
        "pom.xml",
        "README.md",
        "src/main/java/app/migrated/Application.java",
        "src/main/java/app/migrated/TablaSocios.java",
        "src/main/java/app/migrated/Altasoc.java",
    ] {
        assert!(paths.contains(&expected), "{expected} en {paths:?}");
    }
    assert!(paths.iter().all(|p| valid_path(p)));
    assert_eq!(report.ignored, vec!["Makefile", "expected-output.txt"]);
    assert!(report.rules_applied.iter().any(|r| r.id == "COBOL-CALL"));
    assert!(
        report
            .rules_applied
            .iter()
            .any(|r| r.id == "COBOL-COPYBOOK")
    );
}

#[test]
fn every_target_generates_its_skeleton() {
    for id in PROJECT_SAMPLES.iter().map(|s| s.id) {
        for target in TARGETS {
            let mut request = sample(id);
            request.target = target;
            let translation = translate_project(&request, None).expect("proyecto");
            let paths: Vec<&str> = translation
                .result
                .files
                .iter()
                .map(|f| f.path.as_str())
                .collect();
            let manifest = match target {
                TargetLanguage::Java => "pom.xml",
                TargetLanguage::Node => "package.json",
                TargetLanguage::Python => "pyproject.toml",
                TargetLanguage::Rust => "Cargo.toml",
                TargetLanguage::Go => "go.mod",
            };
            assert!(paths.contains(&manifest), "{id} {target:?}: {paths:?}");
            assert!(paths.contains(&translation.result.entrypoint.as_str()));
            assert!(
                translation
                    .result
                    .files
                    .iter()
                    .all(|f| !f.content.contains("COBOL-UNKNOWN")
                        && !f.content.contains("DELPHI-UNKNOWN")),
                "{id} {target:?}"
            );
        }
    }
}

#[test]
fn missing_targets_are_warnings_with_todo() {
    let cobol = ProjectRequest {
        source: SourceLanguage::Cobol,
        target: TargetLanguage::Java,
        name: "faltantes".into(),
        files: vec![file(
            "MAIN.cbl",
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. MAIN.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY NOEXISTE.\n01 WS-X PIC 9(3) VALUE 1.\nPROCEDURE DIVISION.\n    CALL \"OTRO\" USING WS-X\n    DISPLAY WS-X\n    STOP RUN.\n",
        )],
        ignored: Vec::new(),
    };
    let translation = translate_project(&cobol, None).expect("no debe fallar");
    let codes: Vec<&str> = translation
        .result
        .report
        .warnings
        .iter()
        .map(|w| w.code.as_str())
        .collect();
    assert!(codes.contains(&"COBOL-COPY-MISSING"), "{codes:?}");
    assert!(codes.contains(&"COBOL-CALL-MISSING"), "{codes:?}");
    let main = translation
        .result
        .files
        .iter()
        .find(|f| f.path == translation.result.entrypoint)
        .expect("entrada");
    let class = std::path::Path::new(&main.path)
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        main.content.contains(&format!("public class {class} ")),
        "{class}"
    );
    assert!(
        main.content
            .contains("TODO(legacy2modern): COBOL-CALL-MISSING")
    );

    let delphi = ProjectRequest {
        source: SourceLanguage::Delphi,
        target: TargetLanguage::Python,
        name: "faltantes".into(),
        files: vec![file(
            "app.dpr",
            "program App;\nuses SysUtils, Ausente;\nbegin\n  WriteLn('hola');\nend.\n",
        )],
        ignored: Vec::new(),
    };
    let translation = translate_project(&delphi, None).expect("no debe fallar");
    assert!(
        translation
            .result
            .report
            .warnings
            .iter()
            .any(|w| w.code == "DELPHI-UNIT-MISSING")
    );
}

#[test]
fn broken_files_and_hostile_input_never_panic() {
    let request = ProjectRequest {
        source: SourceLanguage::Cobol,
        target: TargetLanguage::Node,
        name: "roto".into(),
        files: vec![
            file(
                "A.cbl",
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. A.\nPROCEDURE DIVISION.\n    CALL \"B\".\n    STOP RUN.\n",
            ),
            file(
                "B.cbl",
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. B.\nPROCEDURE DIVISION.\n    CALL \"A\".\n    GOBACK.\n",
            ),
            file(
                "C.cbl",
                "IDENTIFICATION DIVISION.\nPROGRAM-ID C\nPROCEDURE DIVISION.\n    IF\n",
            ),
            file("REC.cpy", "COPY REC.\n"),
            file(
                "D.cbl",
                "IDENTIFICATION DIVISION.\nPROGRAM-ID. D.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY REC.\nPROCEDURE DIVISION.\n    CALL WS-DINAMICO.\n    STOP RUN.\n",
            ),
        ],
        ignored: Vec::new(),
    };
    let translation = translate_project(&request, None).expect("no debe fallar");
    assert!(!translation.result.files.is_empty());
    for bad in ["../x", "/etc/passwd", "a\\b", "C:/x", "a//b", "./a", ""] {
        assert!(!valid_path(bad), "{bad}");
    }
}

#[test]
fn cli_writes_only_inside_an_empty_out_dir() {
    let base = std::env::temp_dir().join(format!("l2m-project-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let input = base.join("in");
    fs::create_dir_all(input.join("copy")).unwrap();
    let sample = PROJECT_SAMPLES
        .iter()
        .find(|s| s.id == "cooperativa-cobol")
        .unwrap();
    for (path, content) in sample.files {
        fs::write(input.join(path), content).unwrap();
    }
    fs::write(input.join("NOTAS.txt"), "x").unwrap();
    let out = base.join("out");
    let args = |out: &PathBuf| -> Vec<String> {
        [
            "--from",
            "cobol",
            "--to",
            "go",
            "--dir",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--report",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    };
    let (code, stdout, stderr) = cli::project(&args(&out));
    assert_eq!(code, 0, "{stderr}");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(report["result"]["report"]["ignored"][0], "NOTAS.txt");
    assert!(out.join("go.mod").exists());
    assert!(out.join("main.go").exists());
    let (code, _, stderr) = cli::project(&args(&out));
    assert_eq!(code, 1);
    assert!(stderr.contains("vacía"), "{stderr}");
    #[cfg(unix)]
    {
        let linked = base.join("linked");
        fs::create_dir_all(&linked).unwrap();
        std::os::unix::fs::symlink("/etc/hosts", linked.join("X.cbl")).unwrap();
        let (code, _, stderr) = cli::project(&[
            "--from".into(),
            "cobol".into(),
            "--to".into(),
            "java".into(),
            "--dir".into(),
            linked.to_str().unwrap().into(),
            "--out".into(),
            base.join("out2").to_str().unwrap().into(),
        ]);
        assert_eq!(code, 1);
        assert!(stderr.contains("enlace"), "{stderr}");
        assert!(!base.join("out2").exists());
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn oversized_files_are_skipped_not_fatal() {
    let small = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CHICO.\n       PROCEDURE DIVISION.\n           DISPLAY \"OK\".\n           STOP RUN.\n";
    let mut big = String::from(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. GRANDE.\n       PROCEDURE DIVISION.\n",
    );
    while big.len() <= 70 * 1024 {
        big.push_str("           DISPLAY \"RELLENO RELLENO RELLENO\".\n");
    }
    big.push_str("           STOP RUN.\n");
    for target in TARGETS {
        let translation = translate_project(
            &ProjectRequest {
                source: SourceLanguage::Cobol,
                target,
                name: "grande".into(),
                files: vec![file("CHICO.cbl", small), file("GRANDE.cbl", &big)],
                ignored: Vec::new(),
            },
            None,
        )
        .expect("el proyecto sigue");
        let report = &translation.result.report;
        let grande = report
            .per_file
            .iter()
            .find(|entry| entry.path == "GRANDE.cbl")
            .expect("perFile de GRANDE");
        assert!(
            grande
                .warnings
                .iter()
                .any(|warning| warning.message.contains("se omitió")),
            "{:?}",
            grande.warnings
        );
        assert!(
            translation
                .result
                .files
                .iter()
                .any(|generated| generated.content.contains("OK"))
        );
    }
}

#[test]
fn delphi_types_cross_units_and_preserve_source_reports() {
    let request = sample("cuentas-delphi");
    for target in TARGETS {
        let mut request = request.clone();
        request.target = target;
        let translated = translate_project(&request, None).expect("cuentas");
        let report = &translated.result.report;
        assert!(
            report.warnings.is_empty(),
            "{target:?}: {:?}",
            report.warnings
        );
        assert_eq!(report.per_file.len(), 4);
        for file in &report.per_file {
            assert!(file.statements > 0, "{}", file.path);
            assert_eq!(file.statements, file.statements_translated, "{}", file.path);
        }
        let output = |name: &str| {
            &report
                .per_file
                .iter()
                .find(|file| file.path == name)
                .expect(name)
                .output
        };
        for generated in &translated.result.files {
            assert!(
                !generated.content.contains("rutina con estado global"),
                "{target:?}: {}",
                generated.path
            );
        }
        assert_eq!(output("banco.pas"), output("cuentas.pas"), "{target:?}");
        assert!(output("banco.pas").contains(&translated.result.entrypoint));
        for separate in ["informes.pas", "tarifas.pas"] {
            assert_ne!(output(separate), output("banco.pas"), "{target:?}");
        }
    }
}

#[test]
fn delphi_implementation_types_stay_private() {
    let mut request = sample("cuentas-delphi");
    request.files = vec![
        file(
            "A.pas",
            "unit A; interface type TPublico = class end; implementation type TInterno = class public procedure Oculto; end; procedure TInterno.Oculto; begin end; end.",
        ),
        file(
            "B.pas",
            "program B; uses A; var V: TInterno; I: TPublico; begin I := nil; V.Oculto; end.",
        ),
    ];
    let output = translate_project(&request, None).expect("project");
    assert!(
        output
            .result
            .report
            .warnings
            .iter()
            .any(|w| w.path == "B.pas" && w.message.contains("TInterno"))
    );
    assert!(
        output
            .result
            .report
            .warnings
            .iter()
            .all(|w| !w.message.contains("TPublico"))
    );
}
