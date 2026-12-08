#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

pub fn translate(code: &str, target: TargetLanguage) -> engine::Translation {
    engine::translate(
        &Request {
            source: SourceLanguage::Delphi,
            target,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{}: {error}", target.as_str()))
}

pub fn messages(translation: &engine::Translation) -> Vec<String> {
    translation
        .result
        .report
        .warnings
        .iter()
        .map(|warning| format!("{} {}", warning.code, warning.message))
        .collect()
}

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void warn(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return new Logger() {\n            public void info(String format, Object... args) {\n                StringBuilder out = new StringBuilder();\n                int next = 0;\n                for (int at = 0; at < format.length(); at++) {\n                    if (format.startsWith(\"{}\", at) && next < args.length) {\n                        out.append(args[next++]);\n                        at++;\n                    } else {\n                        out.append(format.charAt(at));\n                    }\n                }\n                System.out.println(out);\n            }\n            public void warn(String format, Object... args) {\n                info(format, args);\n            }\n            public void error(String format, Object... args) {\n                info(format, args);\n            }\n        };\n    }\n}\n",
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

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

fn run_checked(command: &mut Command, label: &str) -> String {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    assert!(
        output.status.success(),
        "{label}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn run_fpc(code: &str, file_name: &str, root: &Path) -> String {
    let dir = root.join("fpc");
    let src = dir.join(file_name);
    write(&src, code);
    run_checked(
        Command::new("fpc")
            .args(["-v0", file_name])
            .current_dir(&dir),
        "fpc",
    );
    let stem = file_name.split('.').next().expect("stem");
    run_checked(&mut Command::new(dir.join(stem)), "fpc-run")
}

fn run_target(code: &str, target: TargetLanguage, root: &Path) -> String {
    let translation = translate(code, target);
    let label = target.as_str();
    let warnings = messages(&translation);
    assert!(warnings.is_empty(), "{label}: {warnings:?}");
    let dir = root.join(label);
    let file = dir.join(&translation.result.file_name);
    write(&file, &translation.result.code);
    match target {
        TargetLanguage::Java => {
            for (path, content) in JAVA_STUBS {
                write(&dir.join("stubs").join(path), content);
            }
            let class = translation.result.file_name.trim_end_matches(".java");
            write(
                &dir.join("Main.java"),
                &format!(
                    "public class Main {{\n    public static void main(String[] args) throws Exception {{\n        new app.migrated.{class}().run();\n    }}\n}}\n"
                ),
            );
            run_checked(
                Command::new("javac")
                    .arg("-d")
                    .arg(dir.join("classes"))
                    .arg("-sourcepath")
                    .arg(dir.join("stubs"))
                    .arg(dir.join("Main.java"))
                    .arg(&file),
                "javac",
            );
            run_checked(
                Command::new("java")
                    .arg("-cp")
                    .arg(dir.join("classes"))
                    .arg("Main"),
                "java",
            )
        }
        TargetLanguage::Node => run_checked(Command::new("node").arg(&file), label),
        TargetLanguage::Python => run_checked(Command::new("python3").arg("-I").arg(&file), label),
        TargetLanguage::Go => {
            write(&dir.join("go.mod"), "module migrated\n\ngo 1.22\n");
            let binary = dir.join("programa");
            run_checked(
                Command::new("go")
                    .args(["build", "-o"])
                    .arg(&binary)
                    .arg(".")
                    .current_dir(&dir)
                    .env("GOCACHE", root.join("gocache")),
                "go-build",
            );
            run_checked(&mut Command::new(binary), label)
        }
        TargetLanguage::Rust => {
            let binary = dir.join("programa");
            run_checked(
                Command::new("rustc")
                    .args(["--edition", "2024", "-D", "warnings", "-o"])
                    .arg(&binary)
                    .arg(&file),
                "rustc",
            );
            run_checked(&mut Command::new(binary), label)
        }
    }
}

pub fn code_of(code: &str, target: TargetLanguage) -> String {
    translate(code, target).result.code
}

pub fn equivalent(code: &str, file_name: &str) {
    let stem = file_name.split('.').next().expect("stem").to_lowercase();
    let root = std::env::temp_dir().join(format!("migrador-{stem}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(code, file_name, &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(code, target, &root);
        if actual != expected {
            failures.push(format!(
                "{}:
esperado:
{expected}
obtenido:
{actual}",
                target.as_str()
            ));
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "difiere de fpc:
{}",
        failures.join(
            "
"
        )
    );
}

pub fn targets_agree(code: &str, expected: &str) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "migrador-acuerdo-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    let failures: Vec<String> = TargetLanguage::ALL
        .into_iter()
        .filter_map(|target| {
            let actual = run_target(code, target, &root);
            (actual != expected).then(|| format!("{}:\n{actual}", target.as_str()))
        })
        .collect();
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "esperado:\n{expected}\n{}",
        failures.join("\n")
    );
}
