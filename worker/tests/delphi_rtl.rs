use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const RTL_PROGRAM: &str = "{$mode delphi}{$H+}{$ASSERTIONS ON}
program RutinasRtl;

uses
  SysUtils, Math, StrUtils;

var
  S, T: string;
  N: Integer;
  X: Double;

function Recorte(const Texto: string): string;
begin
  Result := LeftStr(Texto, 3) + '|' + RightStr(Texto, 3) + '|' + MidStr(Texto, 2, 2);
end;

begin
  S := 'Hola Mundo';
  Delete(S, 5, 1);
  WriteLn(S);
  Insert('--', S, 5);
  WriteLn(S);
  Insert('!', S, 100);
  WriteLn(S);
  Delete(S, 100, 3);
  WriteLn(S);
  SetLength(S, 4);
  WriteLn('[', S, ']');
  Delete(S, 1, 100);
  WriteLn('[', S, ']');
  S := 'abcd';
  Delete(S, 0, 2);
  WriteLn(S);
  Delete(S, 2, -1);
  WriteLn(S);
  Delete(S, Pos('zz', S), 2);
  WriteLn(S);
  Delete(S, 2, MaxInt);
  WriteLn(S);
  Insert('X', S, 0);
  WriteLn(S);
  Insert('Y', S, 50);
  WriteLn(S);
  S := 'abc';
  T := '';
  WriteLn(StringReplace(S, T, 'X', [rfReplaceAll]));
  WriteLn(IntToHex(-1, 4));
  S := 'uno dos uno tres uno';
  WriteLn(StringReplace(S, 'uno', 'X', [rfReplaceAll]));
  WriteLn(StringReplace(S, 'uno', 'X', []));
  WriteLn(StringOfChar('*', 5), StringOfChar('-', 0), StringOfChar('+', -2), '.');
  WriteLn(PosEx('uno', S, 1), ' ', PosEx('uno', S, 2), ' ', PosEx('uno', S, 100), ' ', PosEx('zzz', S));
  WriteLn(IntToHex(255, 4), ' ', IntToHex(255, 1), ' ', IntToHex(4096, 2));
  WriteLn(StrToIntDef('42', 0), ' ', StrToIntDef('x', -1), ' ', StrToIntDef('', 7));
  WriteLn(Round(StrToFloatDef('2.5', 0) * 10), ' ', Round(StrToFloatDef('abc', 1.5) * 10));
  if SameText('ABC', 'abc') then
    WriteLn('igual')
  else
    WriteLn('distinto');
  if SameText('ABC', 'abd') then
    WriteLn('igual')
  else
    WriteLn('distinto');
  WriteLn(Chr(65), Chr(97), ' ', Ord('A'), ' ', Ord('z'));
  WriteLn(Recorte('abcdefgh'));
  WriteLn(Recorte('ab'));
  WriteLn('[', TrimLeft('  ab  '), '][', TrimRight('  ab  '), ']');
  WriteLn(Max(3, 7), ' ', Min(3, 7), ' ', Max(-2, -9), ' ', Min(-2, -9));
  WriteLn(Floor(2.7), ' ', Floor(-2.2), ' ', Ceil(2.2), ' ', Ceil(-2.7), ' ', Ceil(5));
  X := 3.75;
  WriteLn(Round(Frac(X) * 100));
  X := -3.75;
  WriteLn(Round(Frac(X) * 100));
  WriteLn(Round(Power(2, 10)), ' ', Round(Power(9, 0.5) * 10));
  WriteLn(Round(Sin(0.5) * 1000), ' ', Round(Cos(0) * 10), ' ', Round(ArcTan(1) * 4000), ' ', Round(Ln(1)), ' ', Round(Exp(0)));
  WriteLn(Round(Pi * 1000), ' ', MaxInt, ' ', MaxLongint);
  N := EnsureRange(15, 1, 10);
  WriteLn(N, ' ', EnsureRange(-3, 1, 10), ' ', EnsureRange(5, 1, 10));
  if InRange(5, 1, 10) then
    WriteLn('dentro');
  if not InRange(11, 1, 10) then
    WriteLn('fuera');
  WriteLn(IfThen(N > 5, 'alto', 'bajo'), ' ', IfThen(N > 50, 1, 2));
  X := -7.9;
  WriteLn(Round(2.5), ' ', Round(3.5), ' ', Round(-2.5), ' ', Trunc(X), ' ', 7 div 2, ' ', -7 div 2, ' ', -7 mod 3);
  Assert(N = 10);
  Assert(N > 0, 'positivo');
  WriteLn('fin');
end.
";

const ASSERT_PROGRAM: &str = "program Afirmar;
var
  N: Integer;
begin
  N := 3;
  Assert(N = 4, 'se esperaba 4');
  WriteLn('no llega');
end.
";

const SHADOW_PROGRAM: &str = "program Sombra;
function Max(A: Integer; B: Integer): Integer;
begin
  Result := A;
  if B > A then
    Result := B;
end;

procedure Delete(Valor: Integer);
begin
  WriteLn('propio ', Valor);
end;

begin
  WriteLn(Max(1, 2));
  Delete(5);
end.
";

const UNSUPPORTED_PROGRAM: &str = "program Variantes;
var
  S: string;
  N: Integer;
  X: Double;
begin
  S := 'abc';
  N := 3;
  X := 1.5;
  S := StringReplace(S, 'a', 'b', [rfReplaceAll, rfIgnoreCase]);
  Delete(N, 1, 1);
  SetLength(N, 4);
  WriteLn(Ord(X));
  WriteLn(IfThen(N > 1, 1, 2.5));
  WriteLn(PosEx(N, S));
end.
";

fn translate(code: &str, target: TargetLanguage) -> engine::Translation {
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

fn messages(translation: &engine::Translation) -> Vec<String> {
    translation
        .result
        .report
        .warnings
        .iter()
        .map(|warning| format!("{} {}", warning.code, warning.message))
        .collect()
}

#[test]
fn common_rtl_routines_translate_without_gaps_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(RTL_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("no está declarad")
                    && !warning.contains("no está soportada")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
    }
}

#[test]
fn string_helpers_are_only_emitted_when_used() {
    let plain = "program Simple;\nbegin\n  WriteLn('hola');\nend.\n";
    for target in TargetLanguage::ALL {
        let code = translate(plain, target).result.code;
        assert!(!code.contains("_rtl"), "{}: {code}", target.as_str());
    }
    let used = "program Uso;\nvar\n  S: string;\nbegin\n  S := 'abc';\n  Delete(S, 2, 1);\n  WriteLn(S);\nend.\n";
    for target in TargetLanguage::ALL {
        let code = translate(used, target).result.code;
        let helper = if matches!(target, TargetLanguage::Python | TargetLanguage::Rust) {
            "_rtl_delete"
        } else {
            "_rtlDelete"
        };
        assert!(code.contains(helper), "{}: {code}", target.as_str());
    }
}

#[test]
fn failed_assertion_stops_the_program_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(ASSERT_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings.iter().all(|warning| !warning.contains("Assert")),
            "{label}: {warnings:?}"
        );
        assert!(
            translation
                .result
                .code
                .contains("Assertion failed: se esperaba 4"),
            "{label}: {}",
            translation.result.code
        );
    }
}

#[test]
fn user_routines_shadow_the_rtl_mapping() {
    for target in TargetLanguage::ALL {
        let translation = translate(SHADOW_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        assert!(
            !translation.result.code.contains("_rtl"),
            "{label}: {}",
            translation.result.code
        );
    }
}

#[test]
fn variants_that_cannot_match_free_pascal_stay_as_clear_todos() {
    let translation = translate(UNSUPPORTED_PROGRAM, TargetLanguage::Java);
    let warnings = messages(&translation);
    for expected in [
        "StringReplace con opciones distintas de rfReplaceAll no se traduce",
        "Delete solo se traduce sobre cadenas",
        "SetLength solo se traduce sobre cadenas",
        "Ord solo se traduce sobre enteros, caracteres y enumeraciones",
        "IfThen solo se traduce con dos valores del mismo tipo",
        "PosEx requiere dos cadenas y un entero",
    ] {
        assert!(
            warnings.iter().any(|warning| warning.contains(expected)),
            "{expected}: {warnings:?}"
        );
    }
}

#[test]
fn rtl_constants_do_not_become_implicit_variables() {
    let code =
        "program Constantes;\nvar\n  N: Integer;\nbegin\n  N := MaxInt;\n  WriteLn(N);\nend.\n";
    for target in TargetLanguage::ALL {
        let translation = translate(code, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        assert!(
            translation.result.code.contains("2147483647"),
            "{}: {}",
            target.as_str(),
            translation.result.code
        );
    }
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
                    .env(
                        "GOCACHE",
                        std::env::var_os("GOCACHE").unwrap_or_else(|| root.join("gocache").into()),
                    ),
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

#[test]
#[ignore]
fn common_rtl_routines_match_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-rtl-equiv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(RTL_PROGRAM, "RutinasRtl.pas", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(RTL_PROGRAM, target, &root);
        if actual != expected {
            failures.push(format!(
                "{}:\nesperado:\n{expected}\nobtenido:\n{actual}",
                target.as_str()
            ));
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "difiere de fpc:\n{}",
        failures.join("\n")
    );
}
