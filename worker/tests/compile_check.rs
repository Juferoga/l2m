#[allow(dead_code)]
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use migrador_worker::model::TargetLanguage;

use common::{JDBC_STUBS, cases, translate};

const STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void warn(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return null;\n    }\n}\n",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot;\npublic interface CommandLineRunner {\n    void run(String... args) throws Exception;\n}\n",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype;\npublic @interface Component {\n}\n",
    ),
    (
        "org/springframework/stereotype/Service.java",
        "package org.springframework.stereotype;\npublic @interface Service {\n}\n",
    ),
];

fn tool(candidates: &[&str]) -> Option<String> {
    candidates
        .iter()
        .find(|candidate| {
            Command::new(candidate)
                .arg("--version")
                .output()
                .is_ok_and(|output| output.status.success())
        })
        .map(|candidate| candidate.to_string())
}

fn java_tool() -> Option<String> {
    let candidates = [
        std::env::var("JAVAC").unwrap_or_default(),
        "/opt/homebrew/opt/openjdk@21/bin/javac".to_string(),
        "/opt/homebrew/opt/openjdk/bin/javac".to_string(),
        "javac".to_string(),
    ];
    candidates
        .into_iter()
        .filter(|candidate| !candidate.is_empty())
        .find(|candidate| {
            Command::new(candidate)
                .arg("-version")
                .output()
                .is_ok_and(|output| output.status.success())
        })
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("migrador-compile-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch");
    dir
}

fn check(command: &mut Command, label: &str, failures: &mut Vec<String>) {
    match command.output() {
        Ok(output) if output.status.success() => {}
        Ok(output) => failures.push(format!(
            "{label}\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )),
        Err(error) => failures.push(format!("{label}: {error}")),
    }
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

#[test]
#[ignore]
fn generated_code_compiles() {
    let root = scratch();
    let stubs = root.join("stubs");
    for (path, content) in STUBS.iter().chain(JDBC_STUBS) {
        write(&stubs.join(path), content);
    }
    let node = tool(&["node"]);
    let python = tool(&["python3"]);
    let javac = java_tool();
    let go = Command::new("go")
        .arg("version")
        .output()
        .is_ok_and(|output| output.status.success())
        .then(|| "go".to_string());
    let rustc = tool(&["rustc"]);
    let mut failures = Vec::new();
    let mut counts = [0usize; 5];
    for case in cases() {
        let dir = root.join(&case.name);
        for target in TargetLanguage::ALL {
            let translation = translate(&case, target);
            let file = dir
                .join(target.as_str())
                .join(&translation.result.file_name);
            write(&file, &translation.result.code);
            let label = format!("{} ({})", case.name, target.as_str());
            match target {
                TargetLanguage::Node => {
                    if let Some(node) = &node {
                        check(
                            Command::new(node).arg("--check").arg(&file),
                            &label,
                            &mut failures,
                        );
                        counts[1] += 1;
                    }
                }
                TargetLanguage::Python => {
                    if let Some(python) = &python {
                        check(
                            Command::new(python).args(["-m", "py_compile"]).arg(&file),
                            &label,
                            &mut failures,
                        );
                        counts[2] += 1;
                    }
                }
                TargetLanguage::Java => {
                    if let Some(javac) = &javac {
                        check(
                            Command::new(javac)
                                .arg("-d")
                                .arg(dir.join("classes"))
                                .arg("-sourcepath")
                                .arg(&stubs)
                                .arg(&file),
                            &label,
                            &mut failures,
                        );
                        counts[0] += 1;
                    }
                }
                TargetLanguage::Go => {
                    if let Some(go) = &go {
                        let module = file.parent().expect("parent");
                        write(&module.join("go.mod"), "module migrated\n\ngo 1.22\n");
                        check(
                            Command::new(go).arg("vet").arg("./...").current_dir(module),
                            &label,
                            &mut failures,
                        );
                        counts[3] += 1;
                    }
                }
                TargetLanguage::Rust => {
                    if let Some(rustc) = &rustc {
                        let crate_type = if translation.result.file_name == "main.rs" {
                            "bin"
                        } else {
                            "lib"
                        };
                        let output = file.with_extension("out");
                        check(
                            Command::new(rustc)
                                .args(["--edition", "2024", "--crate-type", crate_type])
                                .args(["-D", "warnings", "-o"])
                                .arg(&output)
                                .arg(&file),
                            &label,
                            &mut failures,
                        );
                        counts[4] += 1;
                    }
                }
            }
        }
    }
    eprintln!(
        "compilados: java={} node={} python={} go={} rust={}{}",
        counts[0],
        counts[1],
        counts[2],
        counts[3],
        counts[4],
        if go.is_none() {
            " (go no instalado, se omitió)"
        } else {
            ""
        }
    );
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "fallas de compilación:\n{}",
        failures.join("\n")
    );
}
