use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use migrador_worker::cli;
use migrador_worker::engine::project::{
    ProjectOptions, ProjectRequest, translate_project_configured,
};
use migrador_worker::engine::{self, Options, Request, Translation};
use migrador_worker::model::{DisplayMode, ProjectFile, SourceLanguage, TargetLanguage};
use migrador_worker::project_samples::PROJECT_SAMPLES;

const REDEFINES: &str = include_str!("cobol_redefines.cbl");

const INTERACTIVE: &str = r#"       IDENTIFICATION DIVISION.
       PROGRAM-ID. INTERACTIVO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NOMBRE PIC X(8).
       01 EDAD PIC 9(3).
       01 TOTAL PIC S9(5)V99.
       01 CONTADOR PIC 9(2) VALUE 0.
       PROCEDURE DIVISION.
           DISPLAY "Nombre: " WITH NO ADVANCING
           ACCEPT NOMBRE
           DISPLAY "Edad: " WITH NO ADVANCING
           ACCEPT EDAD
           DISPLAY "Hola, " NOMBRE "!"
           COMPUTE TOTAL = EDAD * 1.5
           DISPLAY "Total: " TOTAL
           PERFORM VARYING CONTADOR FROM 1 BY 1 UNTIL CONTADOR > 3
               DISPLAY CONTADOR " " WITH NO ADVANCING
           END-PERFORM
           DISPLAY "fin"
           DISPLAY "100% {x} \ listo"
           STOP RUN.
"#;

const STORAGE_PROMPT: &str = "       >>SOURCE FORMAT FREE
identification division.
program-id. STORAGE-PROMPT.
data division.
working-storage section.
01 display-number pic 9(4) value 15.
01 display-text redefines display-number pic x(4).
procedure division.
    display \"[\" display-text \"]\" with no advancing
    add 3 to display-number
    display \"[\" display-text \"]\" with no advancing
    display \"!\"
    display \"[\" display-number \"]\"
    stop run.
";

const DELPHI_WRITES: &str = "program Escritura;
var
  I: Integer;
  Total: Double;
begin
  Write('Valores: ');
  for I := 1 to 3 do
    Write(I, ' ');
  WriteLn;
  Total := 12.5;
  WriteLn('Total: ', Total:0:2);
  WriteLn('100% {x} \\ fin');
end.
";

const JAVA_STUBS: &[(&str, &str)] = &[
    (
        "org/slf4j/Logger.java",
        "package org.slf4j;\npublic class Logger {\n    public void info(String format, Object... args) {\n        System.out.println(\"LOGGER \" + format);\n    }\n    public void error(String format, Object... args) {\n        System.out.println(\"LOGGER \" + format);\n    }\n}\n",
    ),
    (
        "org/slf4j/LoggerFactory.java",
        "package org.slf4j;\npublic class LoggerFactory {\n    public static Logger getLogger(Class<?> type) { return new Logger(); }\n}\n",
    ),
    (
        "org/springframework/boot/CommandLineRunner.java",
        "package org.springframework.boot;\npublic interface CommandLineRunner { void run(String... args) throws Exception; }\n",
    ),
    (
        "org/springframework/stereotype/Component.java",
        "package org.springframework.stereotype;\npublic @interface Component {}\n",
    ),
];

fn translate(
    source: SourceLanguage,
    code: &str,
    target: TargetLanguage,
    display: DisplayMode,
) -> Translation {
    engine::translate(
        &Request {
            source,
            target,
            code,
            file_name: None,
        },
        &Options {
            display,
            ..Options::default()
        },
    )
    .unwrap_or_else(|error| panic!("{target:?}: {error}"))
}

fn code(source: SourceLanguage, text: &str, target: TargetLanguage, mode: DisplayMode) -> String {
    translate(source, text, target, mode).result.code
}

fn project(
    source: SourceLanguage,
    id: &str,
    target: TargetLanguage,
    display: DisplayMode,
) -> String {
    let sample = PROJECT_SAMPLES
        .iter()
        .find(|sample| sample.id == id)
        .expect("muestra");
    let request = ProjectRequest {
        source,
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
        ignored: vec!["Makefile".into(), "expected-output.txt".into()],
    };
    let translation = translate_project_configured(&request, None, 1, ProjectOptions { display })
        .expect("proyecto");
    translation
        .result
        .files
        .iter()
        .map(|file| file.content.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn logger_is_the_default_for_cobol_and_delphi() {
    let delphi = "program P;\nbegin\n  WriteLn('Total: ', 5);\nend.\n";
    let cobol = "DISPLAY \"VALID\"";
    for target in TargetLanguage::ALL {
        for (source, text) in [
            (SourceLanguage::Cobol, cobol),
            (SourceLanguage::Delphi, delphi),
        ] {
            let default = translate(source, text, target, DisplayMode::default());
            let explicit = translate(source, text, target, DisplayMode::Logger);
            assert_eq!(default.result.code, explicit.result.code, "{target:?}");
            let marker = match target {
                TargetLanguage::Java | TargetLanguage::Node | TargetLanguage::Python => {
                    "logger.info("
                }
                TargetLanguage::Go => "log.Print",
                TargetLanguage::Rust => "println!(",
            };
            assert!(default.result.code.contains(marker), "{target:?}");
            for forbidden in ["System.out.print", "console.log(", "fmt.Print"] {
                assert!(
                    !default.result.code.contains(forbidden),
                    "{target:?} usa {forbidden} por defecto"
                );
            }
        }
    }
}

#[test]
fn stdout_option_replaces_the_logger_in_every_target() {
    let delphi = "program P;\nbegin\n  WriteLn('Total: ', 5);\nend.\n";
    let cobol = "DISPLAY \"VALID\" \" \" 5";
    for (source, text) in [
        (SourceLanguage::Cobol, cobol),
        (SourceLanguage::Delphi, delphi),
    ] {
        for (target, present, absent) in [
            (TargetLanguage::Java, "System.out.println(", "logger.info("),
            (TargetLanguage::Node, "console.log(", "logger.info("),
            (TargetLanguage::Python, "print(", "logger.info("),
            (TargetLanguage::Go, "fmt.Println(", "log."),
            (TargetLanguage::Rust, "println!(", "logger"),
        ] {
            let output = code(source, text, target, DisplayMode::Stdout);
            assert!(output.contains(present), "{source:?} {target:?}:\n{output}");
            assert!(!output.contains(absent), "{source:?} {target:?}:\n{output}");
        }
    }
}

#[test]
fn stdout_text_only_display_uses_plain_literals() {
    let expected = [
        (TargetLanguage::Java, "System.out.println(\"VALID\");"),
        (TargetLanguage::Node, "console.log(\"VALID\");"),
        (TargetLanguage::Python, "print(\"VALID\")"),
        (TargetLanguage::Go, "fmt.Println(\"VALID\")"),
        (TargetLanguage::Rust, "println!(\"VALID\");"),
    ];
    for (target, line) in expected {
        let output = code(
            SourceLanguage::Cobol,
            "DISPLAY \"VALID\"",
            target,
            DisplayMode::Stdout,
        );
        assert!(output.contains(line), "{target:?}:\n{output}");
    }
}

#[test]
fn no_advancing_omits_the_newline_only_with_stdout() {
    let markers = [
        (TargetLanguage::Java, "System.out.print(\"Nombre: \")"),
        (TargetLanguage::Node, "process.stdout.write("),
        (TargetLanguage::Python, "end=\"\", flush=True"),
        (TargetLanguage::Go, "fmt.Print(\"Nombre: \")"),
        (TargetLanguage::Rust, "print!(\"Nombre: \")"),
    ];
    for (target, marker) in markers {
        let stdout = code(
            SourceLanguage::Cobol,
            INTERACTIVE,
            target,
            DisplayMode::Stdout,
        );
        assert!(stdout.contains(marker), "{target:?}:\n{stdout}");
        let logger = code(
            SourceLanguage::Cobol,
            INTERACTIVE,
            target,
            DisplayMode::Logger,
        );
        assert!(!logger.contains(marker), "{target:?}:\n{logger}");
        assert!(!logger.contains("flush"), "{target:?}:\n{logger}");
    }
}

#[test]
fn interactive_program_translates_cleanly_with_stdout() {
    for target in TargetLanguage::ALL {
        let translation = translate(
            SourceLanguage::Cobol,
            INTERACTIVE,
            target,
            DisplayMode::Stdout,
        );
        assert_eq!(translation.metrics.coverage, 1.0, "{target:?}");
        assert!(
            translation.result.report.warnings.is_empty(),
            "{target:?}: {:?}",
            translation.result.report.warnings
        );
    }
}

#[test]
fn delphi_write_warns_with_logger_and_not_with_stdout() {
    for target in TargetLanguage::ALL {
        let logger = translate(
            SourceLanguage::Delphi,
            DELPHI_WRITES,
            target,
            DisplayMode::Logger,
        );
        let warnings: Vec<_> = logger
            .result
            .report
            .warnings
            .iter()
            .filter(|warning| warning.message.contains("Write sin salto de línea"))
            .collect();
        assert!(!warnings.is_empty(), "{target:?}");
        let stdout = translate(
            SourceLanguage::Delphi,
            DELPHI_WRITES,
            target,
            DisplayMode::Stdout,
        );
        assert!(
            stdout.result.report.warnings.is_empty(),
            "{target:?}: {:?}",
            stdout.result.report.warnings
        );
        assert_eq!(stdout.metrics.coverage, 1.0, "{target:?}");
    }
}

#[test]
fn delphi_write_omits_the_newline_with_stdout() {
    let markers = [
        (TargetLanguage::Java, "System.out.print(\"Valores: \")"),
        (
            TargetLanguage::Node,
            "process.stdout.write(String(\"Valores: \"))",
        ),
        (
            TargetLanguage::Python,
            "print(\"Valores: \", end=\"\", flush=True)",
        ),
        (TargetLanguage::Go, "fmt.Print(\"Valores: \")"),
        (TargetLanguage::Rust, "print!(\"Valores: \")"),
    ];
    for (target, marker) in markers {
        let output = code(
            SourceLanguage::Delphi,
            DELPHI_WRITES,
            target,
            DisplayMode::Stdout,
        );
        assert!(output.contains(marker), "{target:?}:\n{output}");
    }
}

#[test]
fn storage_backed_programs_keep_working_with_stdout() {
    for target in TargetLanguage::ALL {
        let logger = code(
            SourceLanguage::Cobol,
            REDEFINES,
            target,
            DisplayMode::Logger,
        );
        let stdout = code(
            SourceLanguage::Cobol,
            REDEFINES,
            target,
            DisplayMode::Stdout,
        );
        assert_eq!(logger, stdout, "{target:?}");
    }
}

#[test]
fn storage_backed_no_advancing_writes_bytes_without_newline() {
    let markers = [
        (
            TargetLanguage::Java,
            "System.out.writeBytes(_cobolBytes(\"\" + \"[\"",
        ),
        (TargetLanguage::Node, "]`)));"),
        (
            TargetLanguage::Python,
            "sys.stdout.buffer.write(_cobol_bytes(f\"[",
        ),
        (TargetLanguage::Go, "fmt.Print(string(_cobolBytes(\"[\""),
        (
            TargetLanguage::Rust,
            "write_all(&mut std::io::stdout().lock()",
        ),
    ];
    for (target, marker) in markers {
        let stdout = code(
            SourceLanguage::Cobol,
            STORAGE_PROMPT,
            target,
            DisplayMode::Stdout,
        );
        assert!(stdout.contains(marker), "{target:?}:\n{stdout}");
        let logger = code(
            SourceLanguage::Cobol,
            STORAGE_PROMPT,
            target,
            DisplayMode::Logger,
        );
        assert!(!logger.contains(marker), "{target:?}:\n{logger}");
    }
}

#[test]
fn project_option_switches_between_logger_and_stdout() {
    for (source, id, logger, stdout) in [
        (
            SourceLanguage::Cobol,
            "cooperativa-cobol",
            "logger.info(",
            "System.out.println(",
        ),
        (
            SourceLanguage::Delphi,
            "facturacion-delphi",
            "logger.info(",
            "System.out.println(",
        ),
    ] {
        let default = project(source, id, TargetLanguage::Java, DisplayMode::default());
        let explicit = project(source, id, TargetLanguage::Java, DisplayMode::Logger);
        let direct = project(source, id, TargetLanguage::Java, DisplayMode::Stdout);
        assert_eq!(default, explicit, "{id}");
        assert!(default.contains(logger), "{id}");
        assert!(!default.contains("System.out.print"), "{id}");
        assert!(direct.contains(stdout), "{id}");
        assert!(!direct.contains("logger.info("), "{id}");
    }
}

#[test]
fn project_option_applies_to_every_target() {
    for target in TargetLanguage::ALL {
        let default = project(
            SourceLanguage::Cobol,
            "cooperativa-cobol",
            target,
            DisplayMode::Logger,
        );
        let stdout = project(
            SourceLanguage::Cobol,
            "cooperativa-cobol",
            target,
            DisplayMode::Stdout,
        );
        if target == TargetLanguage::Rust {
            assert_eq!(default, stdout);
        } else {
            assert_ne!(default, stdout, "{target:?}");
        }
    }
}

fn collect(dir: &Path, out: &mut String) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .expect("carpeta")
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else {
            out.push_str(&fs::read_to_string(path).unwrap_or_default());
        }
    }
}

#[test]
fn cli_project_writes_stdout_display_when_asked() {
    let samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples/calculo-cobol");
    if !samples.exists() {
        return;
    }
    let arguments = |extra: &[&str], out: &Path| -> Vec<String> {
        let mut list: Vec<String> = ["--from", "cobol", "--to", "java", "--dir"]
            .iter()
            .map(|arg| arg.to_string())
            .collect();
        list.push(samples.to_string_lossy().to_string());
        list.push("--out".into());
        list.push(out.to_string_lossy().to_string());
        list.extend(extra.iter().map(|arg| arg.to_string()));
        list
    };
    let root = std::env::temp_dir().join(format!("migrador-display-cli-{}", uuid::Uuid::new_v4()));
    let default = root.join("default");
    let stdout = root.join("stdout");
    let (status, _, error) = cli::project(&arguments(&[], &default));
    assert_eq!(status, 0, "{error}");
    let (status, _, error) = cli::project(&arguments(&["--display", "stdout"], &stdout));
    assert_eq!(status, 0, "{error}");
    let (mut logger_text, mut stdout_text) = (String::new(), String::new());
    collect(&default, &mut logger_text);
    collect(&stdout, &mut stdout_text);
    fs::remove_dir_all(&root).expect("limpieza");
    assert!(logger_text.contains("logger.info("));
    assert!(!logger_text.contains("System.out.print"));
    assert!(stdout_text.contains("System.out.println("));
    assert!(!stdout_text.contains("logger.info("));
}

#[test]
fn display_mode_parses_and_prints_its_names() {
    assert_eq!(DisplayMode::parse("stdout"), Some(DisplayMode::Stdout));
    assert_eq!(DisplayMode::parse(" LOGGER "), Some(DisplayMode::Logger));
    assert_eq!(DisplayMode::parse("log"), Some(DisplayMode::Logger));
    assert_eq!(DisplayMode::parse("consola"), None);
    assert_eq!(DisplayMode::default(), DisplayMode::Logger);
    assert_eq!(DisplayMode::Stdout.as_str(), "stdout");
    assert_eq!(DisplayMode::Logger.as_str(), "logger");
}

fn run(command: &mut Command) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
    assert!(
        output.status.success(),
        "{command:?}:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn run_with_stdin(command: &mut Command, input: &Path) -> Output {
    let input = File::open(input).expect("stdin");
    run(command.stdin(Stdio::from(input)))
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("carpeta")).expect("carpeta");
    fs::write(path, text).expect("escritura");
}

fn build(source: SourceLanguage, text: &str, target: TargetLanguage, dir: &Path) -> Command {
    let result = translate(source, text, target, DisplayMode::Stdout).result;
    let file = dir.join(&result.file_name);
    write(&file, &result.code);
    let binary = dir.join("programa");
    match target {
        TargetLanguage::Java => {
            for (path, stub) in JAVA_STUBS {
                write(&dir.join(path), stub);
            }
            let class = file.file_stem().expect("clase").to_string_lossy();
            let main = dir.join("Main.java");
            write(
                &main,
                &format!(
                    "public class Main {{\n    public static void main(String[] args) throws Exception {{\n        new app.migrated.{class}().run();\n    }}\n}}\n"
                ),
            );
            let classes = dir.join("classes");
            run(Command::new("javac")
                .args(["-encoding", "UTF-8", "-d"])
                .arg(&classes)
                .arg("-sourcepath")
                .arg(dir)
                .arg(main)
                .arg(&file));
            let mut command = Command::new("java");
            command.arg("-cp").arg(classes).arg("Main");
            command
        }
        TargetLanguage::Node => {
            let mut command = Command::new("node");
            command.arg(file);
            command
        }
        TargetLanguage::Python => {
            let mut command = Command::new("python3");
            command.arg("-I").arg(file);
            command
        }
        TargetLanguage::Go => {
            run(Command::new("go")
                .args(["build", "-o"])
                .arg(&binary)
                .arg(file));
            Command::new(binary)
        }
        TargetLanguage::Rust => {
            run(Command::new("rustc")
                .args(["--edition", "2024", "-D", "warnings", "-o"])
                .arg(&binary)
                .arg(file));
            Command::new(binary)
        }
    }
}

fn compare_with_cobc(program: &str, name: &str, free: bool, inputs: &[&str]) {
    let root = std::env::temp_dir().join(format!("migrador-display-{}", uuid::Uuid::new_v4()));
    let source = root.join(format!("{name}.cbl"));
    write(&source, program);
    let original = root.join("original");
    let mut compiler = Command::new("cobc");
    if free {
        compiler.arg("-free");
    }
    run(compiler.args(["-x", "-o"]).arg(&original).arg(source));
    let mut targets: Vec<_> = TargetLanguage::ALL
        .into_iter()
        .map(|target| {
            (
                target,
                build(
                    SourceLanguage::Cobol,
                    program,
                    target,
                    &root.join(target.as_str()),
                ),
            )
        })
        .collect();
    let stdin = root.join("stdin.txt");
    let mut failures = Vec::new();
    for input in inputs {
        write(&stdin, input);
        let expected = run_with_stdin(&mut Command::new(&original), &stdin).stdout;
        for (target, command) in &mut targets {
            let actual = run_with_stdin(command, &stdin).stdout;
            if actual != expected {
                failures.push(format!(
                    "{target:?} con {input:?}:\nesperado: {}\nobtenido: {}",
                    expected.escape_ascii(),
                    actual.escape_ascii()
                ));
            }
        }
    }
    fs::remove_dir_all(&root).expect("limpieza");
    assert!(failures.is_empty(), "GnuCOBOL:\n{}", failures.join("\n"));
}

#[test]
#[ignore]
fn interactive_display_matches_gnucobol_stdout_in_every_target() {
    compare_with_cobc(
        INTERACTIVE,
        "INTERACTIVO",
        false,
        &["Ana\n30\n", "Beatriz1234\n7\r\n", "\n0\n"],
    );
}

#[test]
#[ignore]
fn storage_backed_no_advancing_matches_gnucobol_stdout_in_every_target() {
    compare_with_cobc(STORAGE_PROMPT, "STORAGE-PROMPT", true, &[""]);
}

#[test]
#[ignore]
fn shared_storage_display_matches_gnucobol_stdout_in_every_target() {
    compare_with_cobc(REDEFINES, "shared", true, &[""]);
}

#[test]
#[ignore]
fn delphi_write_and_writeln_match_fpc_stdout_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-display-{}", uuid::Uuid::new_v4()));
    let fpc = root.join("fpc");
    write(&fpc.join("Escritura.pas"), DELPHI_WRITES);
    run(Command::new("fpc")
        .args(["-v0", "Escritura.pas"])
        .current_dir(&fpc));
    let expected = run(&mut Command::new(fpc.join("Escritura"))).stdout;
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let mut command = build(
            SourceLanguage::Delphi,
            DELPHI_WRITES,
            target,
            &root.join(target.as_str()),
        );
        let actual = run(&mut command).stdout;
        if actual != expected {
            failures.push(format!(
                "{target:?}:\nesperado: {}\nobtenido: {}",
                expected.escape_ascii(),
                actual.escape_ascii()
            ));
        }
    }
    fs::remove_dir_all(&root).expect("limpieza");
    assert!(failures.is_empty(), "fpc:\n{}", failures.join("\n"));
}
