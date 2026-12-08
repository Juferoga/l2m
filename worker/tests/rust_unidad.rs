use std::fs;
use std::path::PathBuf;
use std::process::Command;

use migrador_worker::engine::project::{ProjectRequest, translate_project};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};

const PRINCIPAL: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. PRINCIPAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  MARCA.
           05  MRC-TOTAL           PIC 9(3).
       PROCEDURE DIVISION.
       0000-INICIO.
           CALL \"CONTAR\" USING MARCA
           CALL \"REPASO\" USING MARCA
           CALL \"CONTAR\" USING MARCA
           DISPLAY \"TOTAL \" MRC-TOTAL
           STOP RUN.
";

const CONTAR: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONTAR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-N                    PIC 9(3) VALUE ZERO.
       LINKAGE SECTION.
       01  MARCA.
           05  MRC-TOTAL           PIC 9(3).
       PROCEDURE DIVISION USING MARCA.
       0000-CONTAR.
           ADD 1 TO WS-N
           MOVE WS-N TO MRC-TOTAL
           GOBACK.
";

const REPASO: &str = "       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPASO.
       DATA DIVISION.
       LINKAGE SECTION.
       01  MARCA.
           05  MRC-TOTAL           PIC 9(3).
       PROCEDURE DIVISION USING MARCA.
       0000-REPASAR.
           CALL \"CONTAR\" USING MARCA
           GOBACK.
";

fn generated() -> Vec<ProjectFile> {
    let request = ProjectRequest {
        source: SourceLanguage::Cobol,
        target: TargetLanguage::Rust,
        name: "unidad".into(),
        files: [
            ("PRINCIPAL.cbl", PRINCIPAL),
            ("CONTAR.cbl", CONTAR),
            ("REPASO.cbl", REPASO),
        ]
        .iter()
        .map(|(path, content)| ProjectFile {
            path: (*path).into(),
            content: (*content).into(),
        })
        .collect(),
        ignored: Vec::new(),
    };
    translate_project(&request, None)
        .expect("proyecto")
        .result
        .files
}

fn content(files: &[ProjectFile], path: &str) -> String {
    files
        .iter()
        .find(|file| file.path == path)
        .map(|file| file.content.clone())
        .unwrap_or_else(|| panic!("falta {path}"))
}

#[test]
fn called_program_is_shared_through_the_run_unit() {
    let files = generated();
    let main = content(&files, "src/main.rs");
    let repaso = content(&files, "src/repaso.rs");
    let contar = content(&files, "src/contar.rs");
    assert!(main.contains("Self::with_run_unit(&mut RunUnit::new())"));
    assert!(main.contains("shared_program(run_unit, crate::contar::Contar::with_run_unit)"));
    assert!(main.contains("self.contar.borrow_mut().call(&mut self.marca);"));
    assert!(repaso.contains("shared_program(run_unit, crate::contar::Contar::with_run_unit)"));
    assert!(contar.contains("pub fn with_run_unit(_run_unit: &mut RunUnit) -> Self"));
}

#[test]
#[ignore]
fn nested_calls_share_working_storage_within_one_execution() {
    if !Command::new("rustc")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        eprintln!("sin rustc: se omite");
        return;
    }
    let dir: PathBuf =
        std::env::temp_dir().join(format!("migrador-rust-unidad-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for file in generated() {
        let Some(name) = file.path.strip_prefix("src/") else {
            continue;
        };
        let text = if name == "main.rs" {
            file.content.replace(
                "Principal::new().run();",
                "Principal::new().run();\n    Principal::new().run();",
            )
        } else {
            file.content
        };
        fs::create_dir_all(&dir).expect("carpeta");
        fs::write(dir.join(name), text).expect("fuente");
    }
    let binary = dir.join("unidad");
    let build = Command::new("rustc")
        .args(["--edition", "2024", "-o"])
        .arg(&binary)
        .arg(dir.join("main.rs"))
        .output()
        .expect("rustc");
    let run = Command::new(&binary).output();
    let _ = fs::remove_dir_all(&dir);
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = run.expect("binario");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "TOTAL 003\nTOTAL 003\n"
    );
}
