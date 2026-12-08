#[allow(dead_code)]
mod common;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use migrador_worker::engine::project::{ProjectRequest, translate_project};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};

use common::{cases, translate};

const HOSTILE: &str = "case-security-hostile";

fn hostile() -> common::Case {
    cases()
        .into_iter()
        .find(|case| case.name == HOSTILE)
        .expect("fixture hostil")
}

fn comment_lines(code: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in code.lines().map(str::trim) {
        if line.contains("TODO(legacy2modern)") {
            inside = true;
            out.push(line);
        } else if inside && (line.starts_with("//   ") || line.starts_with("#   ")) {
            out.push(line);
        } else {
            inside = false;
        }
    }
    out
}

#[test]
fn long_todo_blocks_keep_the_statement_and_are_capped() {
    let case = fixture("case-cobol-sql-todo");
    for target in TargetLanguage::ALL {
        let code = translate(&case, target).result.code;
        let lines = comment_lines(&code);
        assert!(
            lines
                .iter()
                .any(|line| line.ends_with("PREPARE S1 FROM :WS-SQL")),
            "{}",
            target.as_str()
        );
        assert!(
            lines
                .iter()
                .any(|line| line.ends_with("AND A.NOTA = 'sin INTO: queda como TODO'")),
            "{}",
            target.as_str()
        );
        assert!(
            lines
                .iter()
                .any(|line| line.ends_with("... (16 lineas mas, ver fuente linea 18)")),
            "{}",
            target.as_str()
        );
        let block: Vec<&&str> = lines
            .iter()
            .skip_while(|line| !line.contains("(linea 18)"))
            .take_while(|line| !line.contains("..."))
            .collect();
        assert_eq!(block.len(), 41, "{}", target.as_str());
        assert!(
            lines.iter().map(|line| line.len()).sum::<usize>() < 3 * 4096,
            "{}",
            target.as_str()
        );
    }
}

fn active_java_escape(code: &str, escape: &str) -> bool {
    code.match_indices(escape).any(|(at, _)| {
        let slashes = code[..at]
            .chars()
            .rev()
            .take_while(|ch| *ch == '\\')
            .count();
        slashes % 2 == 0
    })
}

#[test]
fn sql_text_and_host_variables_never_inject() {
    let case = fixture("case-cobol-sql-run");
    let literal = "\"UPDATE CUENTAS SET SALDO = ?, NOTA = ? WHERE ID = ? AND NOMBRE <> 'O''Brien */ ${y} \\\\u000a \\\"z\\\"'\"";
    for target in TargetLanguage::ALL {
        let code = translate(&case, target).result.code;
        let line = code
            .lines()
            .find(|line| line.contains("O''Brien"))
            .unwrap_or_else(|| panic!("{} sin la sentencia UPDATE", target.as_str()));
        assert!(line.contains(literal), "{}: {line}", target.as_str());
        let params = match target {
            TargetLanguage::Java => ", wsSaldo, wsNota, wsId);",
            TargetLanguage::Node => ", [formatScaled(wsSaldo, 2), wsNota, wsId]);",
            TargetLanguage::Python => ", [ws_saldo, ws_nota, ws_id])",
            TargetLanguage::Go => ", formatScaled(big.NewInt(wsSaldo), 2), wsNota, wsId)",
            TargetLanguage::Rust => "&sql_params);",
        };
        assert!(line.ends_with(params), "{}: {line}", target.as_str());
        if target == TargetLanguage::Rust {
            assert!(code.contains("SqlValue::Text(self.ws_nota.clone())"));
        }
        for escape in ["\\u000a", "\\u000A", "\\u000d", "\\u2028"] {
            assert!(
                !active_java_escape(&code, escape) || target != TargetLanguage::Java,
                "java deja {escape} activo"
            );
        }
        for sql_line in code.lines().filter(|line| {
            line.contains("sqlQuery(")
                || line.contains("sql_query(")
                || line.contains("sqlUpdate(")
                || line.contains("sql_update(")
                || line.contains(".query(\"")
                || line.contains(".update(\"")
        }) {
            assert!(
                !sql_line.contains("\" +"),
                "{}: {sql_line}",
                target.as_str()
            );
            assert!(
                !sql_line.contains("+ \""),
                "{}: {sql_line}",
                target.as_str()
            );
            assert!(!sql_line.contains("`"), "{}: {sql_line}", target.as_str());
        }
    }
}

#[test]
fn todo_markers_are_printable_ascii() {
    for case in cases() {
        for target in TargetLanguage::ALL {
            let translation = translate(&case, target);
            for line in comment_lines(&translation.result.code) {
                assert!(
                    line.chars().all(|ch| (' '..='~').contains(&ch)),
                    "{} ({}): {line}",
                    case.name,
                    target.as_str()
                );
                assert!(
                    !line.contains('\\'),
                    "{} ({}): {line}",
                    case.name,
                    target.as_str()
                );
                assert!(
                    !line.contains("*/"),
                    "{} ({}): {line}",
                    case.name,
                    target.as_str()
                );
            }
        }
    }
}

#[test]
fn literals_escape_invisible_characters() {
    let case = hostile();
    for target in TargetLanguage::ALL {
        let code = translate(&case, target).result.code;
        for ch in ['\u{1}', '\u{202e}', '\u{2066}', '\u{2028}'] {
            assert!(
                !code.contains(ch),
                "{} deja U+{:04X} sin escapar",
                target.as_str(),
                ch as u32
            );
        }
        if target == TargetLanguage::Rust {
            for escape in ["\\u0001", "\\u202e", "\\u2066"] {
                assert!(!code.contains(escape), "rust usa {escape}");
            }
        }
    }
}

fn bomb(copies: usize, inner: usize) -> Vec<ProjectFile> {
    let main = format!(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{}       PROCEDURE DIVISION.\n           GOBACK.\n",
        "       COPY A.\n".repeat(copies)
    );
    vec![
        ProjectFile {
            path: "MAIN.cbl".into(),
            content: main,
        },
        ProjectFile {
            path: "A.cpy".into(),
            content: "       COPY N.\n".repeat(inner),
        },
    ]
}

#[test]
fn copy_bomb_is_bounded() {
    let started = Instant::now();
    let result = translate_project(
        &ProjectRequest {
            source: SourceLanguage::Cobol,
            target: TargetLanguage::Java,
            name: "bomba".into(),
            files: bomb(4200, 4300),
            ignored: Vec::new(),
        },
        None,
    );
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    if let Ok(translation) = result {
        let warnings = translation.result.report.warnings.len();
        assert!(warnings < 300, "{warnings} warnings");
    }
}

#[test]
fn warnings_are_capped_in_file_mode() {
    let mut code = String::from(
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MUCHOS.\n       PROCEDURE DIVISION.\n",
    );
    for _ in 0..1500 {
        code.push_str("           EXEC SQL X END-EXEC\n");
    }
    code.push_str("           GOBACK.\n");
    let case = common::Case {
        name: "muchos".into(),
        dir: PathBuf::new(),
        source: SourceLanguage::Cobol,
        code,
    };
    let translation = translate(&case, TargetLanguage::Java);
    assert!(
        translation.result.report.warnings.len()
            <= migrador_worker::engine::rules::MAX_WARNINGS + 1
    );
}

fn run(command: &mut Command) -> String {
    let output = command.output().expect("ejecutar");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic interface Logger {\n    void info(String format, Object... args);\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic final class LoggerFactory {\n    public static Logger getLogger(Class<?> type) {\n        return (format, args) -> {\n            StringBuilder out = new StringBuilder();\n            int next = 0;\n            for (int at = 0; at < format.length(); at++) {\n                if (format.startsWith(\"{}\", at) && next < args.length) {\n                    out.append(args[next++]);\n                    at++;\n                } else {\n                    out.append(format.charAt(at));\n                }\n            }\n            System.out.println(out);\n        };\n    }\n}\n",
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
        "Main.java",
        "public class Main {\n    public static void main(String[] args) throws Exception {\n        Object program = Class.forName(\"app.migrated.\" + args[0]).getDeclaredConstructor().newInstance();\n        ((org.springframework.boot.CommandLineRunner) program).run();\n    }\n}\n",
    ),
];

fn execute(case: &common::Case, target: TargetLanguage, root: &std::path::Path) -> String {
    let translation = translate(case, target);
    let dir = root.join(&case.name).join(target.as_str());
    fs::create_dir_all(&dir).expect("dir");
    let file = dir.join(&translation.result.file_name);
    fs::write(&file, &translation.result.code).expect("write");
    match target {
        TargetLanguage::Java => {
            for (path, content) in JAVA_STUBS {
                let stub = dir.join("src").join(path);
                fs::create_dir_all(stub.parent().expect("parent")).expect("dir");
                fs::write(stub, content).expect("stub");
            }
            let class = translation
                .result
                .file_name
                .trim_end_matches(".java")
                .to_string();
            let classes = dir.join("classes");
            run(Command::new("javac")
                .arg("-d")
                .arg(&classes)
                .arg("-sourcepath")
                .arg(dir.join("src"))
                .arg(dir.join("src/Main.java"))
                .arg(&file));
            run(Command::new("java")
                .arg("-cp")
                .arg(&classes)
                .arg("Main")
                .arg(class))
        }
        TargetLanguage::Node => run(Command::new("node").arg(&file)),
        TargetLanguage::Python => run(Command::new("python3").arg(&file)),
        TargetLanguage::Go => run(Command::new("go")
            .arg("run")
            .arg(&file)
            .env(
                "GOCACHE",
                std::env::var_os("GOCACHE").unwrap_or_else(|| root.join("gocache").into()),
            )
            .env("HOME", root)),
        TargetLanguage::Rust => {
            let binary = dir.join("programa");
            run(Command::new("rustc")
                .args(["--edition", "2024", "-o"])
                .arg(&binary)
                .arg(&file));
            run(&mut Command::new(&binary))
        }
    }
}

fn outputs(case: &common::Case, root: &std::path::Path) -> Vec<(TargetLanguage, String)> {
    let outputs: Vec<(TargetLanguage, String)> = TargetLanguage::ALL
        .into_iter()
        .map(|target| (target, execute(case, target, root)))
        .collect();
    let expected = &outputs[0].1;
    for (target, output) in &outputs {
        assert_eq!(
            output,
            expected,
            "{}: {} difiere de java",
            case.name,
            target.as_str()
        );
    }
    outputs
}

fn fixture(name: &str) -> common::Case {
    cases()
        .into_iter()
        .find(|case| case.name == name)
        .expect("fixture")
}

#[test]
#[ignore]
fn hostile_program_runs_without_injection() {
    let root = std::env::temp_dir().join(format!("migrador-hostile-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let outputs = outputs(&hostile(), &root);
    let _ = fs::remove_dir_all(&root);
    for (target, output) in &outputs {
        assert!(!output.contains("PWNED"), "{}: {output}", target.as_str());
    }
    let expected = &outputs[0].1;
    assert!(expected.contains("HOLA {} 005"), "{expected}");
    assert!(expected.contains("fin\\005"), "{expected}");
}

#[test]
#[ignore]
fn adversarial_programs_agree_across_targets() {
    let root = std::env::temp_dir().join(format!("migrador-adversarial-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let checks: &[(&str, &[&str])] = &[
        ("case-security-negation", &["+0010 +0010\nC OK"]),
        ("case-security-negation-delphi", &["20 10\nX OK"]),
        (
            "case-security-helper-names",
            &["   10.25 0000001.46 0083\nP1\nP2"],
        ),
        ("case-security-python-context", &["0000001.4600050005"]),
        ("case-security-large-fields", &["[ABC   ", "   ]\n0002"]),
    ];
    for (name, expected) in checks {
        let outputs = outputs(&fixture(name), &root);
        for needle in *expected {
            assert!(outputs[0].1.contains(needle), "{name}: {}", outputs[0].1);
        }
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn unary_operators_never_merge() {
    for name in ["case-security-negation", "case-security-negation-delphi"] {
        let case = fixture(name);
        for target in TargetLanguage::ALL {
            let code = translate(&case, target).result.code;
            for line in code.lines().filter(|line| !line.contains("TODO(")) {
                for merged in ["--", "++", "- -", "-+", "+-", "!!"] {
                    let body = line.split('"').step_by(2).collect::<String>();
                    assert!(!body.contains(merged), "{name} {}: {line}", target.as_str());
                }
            }
        }
    }
}

fn bundle(programs: usize, copies: usize) -> Vec<ProjectFile> {
    let mut files = vec![ProjectFile {
        path: "BIG.cpy".into(),
        content: (0..1400)
            .map(|line| format!("           DISPLAY \"L{line}\" WS-N.\n"))
            .collect(),
    }];
    for index in 0..programs {
        files.push(ProjectFile {
            path: format!("P{index}.cbl"),
            content: format!(
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P{index}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01 WS-N PIC 9(4) VALUE 1.\n       PROCEDURE DIVISION.\n       MAIN-PARA.\n{}           GOBACK.\n",
                "           COPY BIG.\n".repeat(copies)
            ),
        });
    }
    files
}

#[test]
fn project_copy_bomb_hits_the_global_budget() {
    for target in TargetLanguage::ALL {
        let started = Instant::now();
        let result = translate_project(
            &ProjectRequest {
                source: SourceLanguage::Cobol,
                target,
                name: "bomba".into(),
                files: bundle(80, 70),
                ignored: Vec::new(),
            },
            Some(Instant::now() + Duration::from_secs(30)),
        );
        assert!(
            started.elapsed() < Duration::from_secs(35),
            "{}: {:?}",
            target.as_str(),
            started.elapsed()
        );
        let Err(error) = result else {
            panic!("el proyecto debe superar el presupuesto");
        };
        assert!(
            error.to_string().contains("tokens"),
            "{}: {error}",
            target.as_str()
        );
    }
}

#[test]
fn project_output_is_capped() {
    let fields: String = (0..16)
        .map(|index| format!("       01 WS-T{index} PIC X(60000) VALUE SPACES.\n"))
        .collect();
    let files = (0..30)
        .map(|index| ProjectFile {
            path: format!("P{index}.cbl"),
            content: format!(
                "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. P{index}.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n{fields}       PROCEDURE DIVISION.\n           GOBACK.\n"
            ),
        })
        .collect();
    let started = Instant::now();
    let result = translate_project(
        &ProjectRequest {
            source: SourceLanguage::Cobol,
            target: TargetLanguage::Python,
            name: "salida".into(),
            files,
            ignored: Vec::new(),
        },
        None,
    );
    let limite = if cfg!(debug_assertions) { 60 } else { 10 };
    assert!(started.elapsed() < Duration::from_secs(limite));
    let Err(error) = result else {
        panic!("la salida debe superar el límite");
    };
    assert!(error.to_string().contains("bytes"), "{error}");
}
