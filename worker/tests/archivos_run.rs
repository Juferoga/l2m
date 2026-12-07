#[allow(dead_code)]
mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::model::TargetLanguage;

use common::{cases, translate};

const EXPECTED: &str = include_str!("fixtures/case-cobol-archivos-run/run-output.txt");
const WRITTEN: &str = include_str!("fixtures/case-cobol-archivos-run/salida-esperada.txt");
const INPUT: &str = include_str!("fixtures/case-cobol-archivos-run/entrada.txt");

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n    void error(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return new Logger() {\n            public void info(String format, Object... args) {\n                StringBuilder out = new StringBuilder();\n                int next = 0;\n                for (int at = 0; at < format.length(); at++) {\n                    if (format.startsWith(\"{}\", at) && next < args.length) {\n                        out.append(args[next++]);\n                        at++;\n                    } else {\n                        out.append(format.charAt(at));\n                    }\n                }\n                System.out.println(out);\n            }\n            public void error(String format, Object... args) {\n                info(format, args);\n            }\n        };\n    }\n}\n",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot;\npublic interface CommandLineRunner {\n    void run(String... args) throws Exception;\n}\n",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype;\npublic @interface Component {\n}\n",
    ),
];

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("dir");
    }
    fs::write(path, content).expect("write");
}

fn build(command: &mut Command, label: &str) {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    assert!(
        output.status.success(),
        "{label}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn execute(target: TargetLanguage, root: &Path) -> (String, Option<i32>, String) {
    let case = cases()
        .into_iter()
        .find(|case| case.name == "case-cobol-archivos-run")
        .expect("fixture");
    let translation = translate(&case, target);
    let code = translation.result.code;
    let dir = root.join(target.as_str());
    let file = dir.join(&translation.result.file_name);
    let label = target.as_str();
    write(&dir.join("datos/entrada.txt"), INPUT);
    write(&file, &code);
    let mut program = match target {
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
            build(
                Command::new("javac")
                    .arg("-d")
                    .arg(dir.join("classes"))
                    .arg("-sourcepath")
                    .arg(dir.join("stubs"))
                    .arg(dir.join("Main.java"))
                    .arg(&file),
                label,
            );
            let mut command = Command::new("java");
            command.arg("-cp").arg(dir.join("classes")).arg("Main");
            command
        }
        TargetLanguage::Node => {
            let mut command = Command::new("node");
            command.arg(&file);
            command
        }
        TargetLanguage::Python => {
            let mut command = Command::new("python3");
            command.arg("-I").arg(&file);
            command
        }
        TargetLanguage::Go => {
            write(&dir.join("go.mod"), "module migrated\n\ngo 1.22\n");
            let binary = dir.join("programa");
            build(
                Command::new("go")
                    .args(["build", "-o"])
                    .arg(&binary)
                    .arg(".")
                    .current_dir(&dir)
                    .env("GOCACHE", root.join("gocache")),
                label,
            );
            Command::new(binary)
        }
        TargetLanguage::Rust => {
            let binary = dir.join("programa");
            build(
                Command::new("rustc")
                    .args(["--edition", "2024", "-D", "warnings", "-o"])
                    .arg(&binary)
                    .arg(&file),
                label,
            );
            Command::new(binary)
        }
    };
    let output = program
        .current_dir(&dir)
        .env("DD_entrada", "datos/entrada.txt")
        .output()
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let written = fs::read_to_string(dir.join("salida.txt")).unwrap_or_default();
    (text, output.status.code(), written)
}

#[test]
#[ignore]
fn line_sequential_files_behave_like_gnucobol_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-archivos-run-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let (output, code, written) = execute(target, &root);
        if output != EXPECTED || code != Some(1) || written != WRITTEN {
            failures.push(format!(
                "{} (código {code:?}):\n{output}--- salida.txt:\n{written}",
                target.as_str()
            ));
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "difiere de GnuCOBOL:\n{}",
        failures.join("\n")
    );
}
