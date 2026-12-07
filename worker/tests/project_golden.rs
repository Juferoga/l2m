use std::fs;
use std::path::{Path, PathBuf};

use migrador_worker::engine::project::{ProjectRequest, translate_project};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn sources(dir: &Path, base: &Path, out: &mut Vec<ProjectFile>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .expect("carpeta")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(&path, base, out);
            continue;
        }
        let relative = path
            .strip_prefix(base)
            .expect("ruta")
            .to_string_lossy()
            .replace('\\', "/");
        if matches!(relative.as_str(), "Makefile" | "expected-output.txt") {
            continue;
        }
        out.push(ProjectFile {
            path: relative,
            content: fs::read_to_string(&path).expect("fuente"),
        });
    }
}

fn rendered(name: &str, files: &[ProjectFile], target: TargetLanguage) -> String {
    let source = if files.iter().any(|file| file.path.ends_with(".pas")) {
        SourceLanguage::Delphi
    } else {
        SourceLanguage::Cobol
    };
    let request = ProjectRequest {
        source,
        target,
        name: name.into(),
        files: files.to_vec(),
        ignored: Vec::new(),
    };
    let translation = translate_project(&request, None).expect("proyecto");
    let report = &translation.result.report;
    let mut out = format!(
        "entrada: {}\n{}\n{}\n",
        translation.result.entrypoint,
        report.summary,
        serde_json::to_string_pretty(&report.warnings).expect("warnings")
    );
    for file in &translation.result.files {
        out.push_str(&format!("\n==== {} ====\n{}", file.path, file.content));
    }
    out
}

#[test]
fn project_outputs_match() {
    let golden = root().join("tests/proyectos");
    let mut names: Vec<String> = fs::read_dir(&golden)
        .expect("tests/proyectos")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(!names.is_empty());
    let bless = std::env::var("BLESS").is_ok_and(|value| value == "1");
    let mut failures = Vec::new();
    for name in names {
        let base = root().join("../samples").join(&name);
        let mut files = Vec::new();
        sources(&base, &base, &mut files);
        for target in TargetLanguage::ALL {
            let path = golden.join(&name).join(format!("{}.txt", target.as_str()));
            let actual = rendered(&name, &files, target);
            if bless {
                fs::write(&path, &actual).expect("write");
                continue;
            }
            if fs::read_to_string(&path).unwrap_or_default() != actual {
                failures.push(path.display().to_string());
            }
        }
    }
    assert!(
        failures.is_empty(),
        "salidas distintas (BLESS=1 para regenerar):\n{}",
        failures.join("\n")
    );
}
