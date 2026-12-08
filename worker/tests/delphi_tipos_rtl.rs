use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const TYPES_PROGRAM: &str = "{$mode delphi}{$H+}
program TiposRtl;

uses
  SysUtils, DateUtils;

const
  Fija: TGUID = '{a1b2c3d4-0000-0000-0000-00000000abcd}';

var
  D, E: TDateTime;
  Dia: TDate;
  Y, M, Dd: Word;
  B, C: TBytes;
  I, Total: Integer;
  G, H, Vacio: TGUID;
  S: string;

procedure Mostrar(const Valor: TDateTime);
begin
  WriteLn(FormatDateTime('yyyy-mm-dd hh:nn:ss', Valor));
end;

function Suma(const Datos: TBytes): Integer;
var
  K: Integer;
begin
  Result := 0;
  for K := 0 to Length(Datos) - 1 do
    Result := Result + Datos[K];
end;

begin
  D := EncodeDate(2024, 2, 29);
  Mostrar(D);
  D := D + 0.5 + 7 / 1440 + 9 / 86400;
  Mostrar(D);
  WriteLn(FormatDateTime('dd/mm/yyyy hh:mm', D));
  WriteLn(FormatDateTime('yyyymmddhhnnss', D));
  WriteLn(FormatDateTime('d/m/yy h:n:s', D));
  WriteLn(FormatDateTime('hh \"h\" nn ''min''', D));
  WriteLn(FormatDateTime('hh mm|hh-mm|Hh:Nn:Ss|yyy', D));
  E := IncDay(D, 400);
  Mostrar(E);
  Mostrar(IncDay(D));
  Mostrar(IncDay(D, -60));
  WriteLn(DaysBetween(D, E), ' ', DaysBetween(E, D), ' ', DaysBetween(D, D + 0.9999));
  DecodeDate(E, Y, M, Dd);
  WriteLn(Y, ' ', M, ' ', Dd);
  DecodeDate(IncDay(D, 1), Y, M, Dd);
  WriteLn(Y, ' ', M, ' ', Dd);
  DecodeDate(-693594, Y, M, Dd);
  WriteLn(Y, ' ', M, ' ', Dd);
  WriteLn(Round(EncodeDate(1899, 12, 30)), ' ', Round(EncodeDate(1, 1, 1)), ' ', Round(EncodeDate(9999, 12, 31)));
  Mostrar(-1.25);
  Mostrar(0.9999999999);
  Mostrar(-0.9999999999);
  Mostrar(EncodeDate(1900, 3, 1));
  Mostrar(EncodeDate(2000, 12, 31));
  Mostrar(EncodeDate(2100, 1, 1));
  Mostrar(EncodeDate(1, 1, 1));
  WriteLn(DaysBetween(2.25, -0.75), ' ', DaysBetween(-1.5, -0.25), ' ', DaysBetween(0, -1.25), ' ', DaysBetween(-0.1, 0.1));
  WriteLn(FormatDateTime('yyyy-mm-dd hh:nn', IncDay(-1.25, 1)), ' ', FormatDateTime('yyyy-mm-dd hh:nn', IncDay(0.5, -1)), ' ', FormatDateTime('yyyy-mm-dd hh:nn', IncDay(-0.25, 1)));
  Dia := EncodeDate(2020, 1, 1);
  WriteLn(Round(Dia), ' ', DaysBetween(Dia, EncodeDate(2021, 1, 1)));
  try
    D := EncodeDate(2023, 2, 29);
    WriteLn('no llega');
  except
    on Ex: EConvertError do
      WriteLn('EConvertError: ', Ex.Message);
  end;
  try
    D := EncodeDate(2023, 13, 1);
  except
    on Ex: Exception do
      WriteLn(Ex.Message);
  end;
  SetLength(B, 4);
  for I := 0 to High(B) do
    B[I] := I * 60;
  C := B;
  C[0] := 7;
  WriteLn(Length(B), ' ', B[0], ' ', B[3], ' ', Suma(B));
  Total := 0;
  for I := Low(C) to High(C) do
    Total := Total + C[I];
  WriteLn(Total, ' ', Length(C));
  SetLength(C, 2);
  WriteLn(Length(C), ' ', Suma(C));
  CreateGUID(G);
  S := GUIDToString(G);
  WriteLn(Length(S), ' ', S[1], S[10], S[15], S[20], S[25], S[38], ' ', S = UpperCase(S));
  H := TGUID.NewGuid;
  WriteLn(GUIDToString(G) <> GUIDToString(H), ' ', Length(GUIDToString(H)));
  WriteLn(GUIDToString(Vacio));
  WriteLn(GUIDToString(Fija));
  WriteLn((Now > 45000) and (Now < 2958466), ' ', Date = Trunc(Date), ' ', (Time >= 0) and (Time < 1));
  WriteLn((Date <= Now) and (Now < Date + 1));
  DecodeDate(Now, Y, M, Dd);
  WriteLn((Y >= 2024) and (M >= 1) and (M <= 12) and (Dd >= 1) and (Dd <= 31));
  WriteLn(Length(FormatDateTime('yyyy-mm-dd hh:nn:ss', Now)));
end.
";

const UNSUPPORTED_PROGRAM: &str = "program FechasRaras;
uses
  SysUtils;
var
  D: TDateTime;
  F: string;
  N: Integer;
begin
  D := 45000.5;
  F := 'yyyy';
  WriteLn(FormatDateTime('dddd', D));
  WriteLn(FormatDateTime('mmm yyyy', D));
  WriteLn(FormatDateTime('hh:nn am/pm', D));
  WriteLn(FormatDateTime('', D));
  WriteLn(FormatDateTime(F, D));
  N := CreateGUID(F);
  WriteLn(Now(1));
end.
";

const SHADOW_PROGRAM: &str = "program Propias;
function EncodeDate(Y, M, D: Integer): Integer;
begin
  Result := Y * 10000 + M * 100 + D;
end;

function Now: Integer;
begin
  Result := 7;
end;

begin
  WriteLn(EncodeDate(2024, 1, 2), ' ', Now);
end.
";

const OWN_TYPES_PROGRAM: &str = "program Propios;
type
  TDate = record
    Dia, Mes: Integer;
  end;

var
  D: TDate;
  Now: Integer;

begin
  D.Dia := 5;
  D.Mes := 7;
  Now := 3;
  WriteLn(D.Dia + D.Mes, ' ', Now, ' ', Date > 45000);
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
fn rtl_types_and_dates_translate_without_gaps_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(TYPES_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
    }
}

#[test]
fn date_routines_are_only_emitted_when_used() {
    let plain =
        "program Simple;\nvar\n  D: TDateTime;\nbegin\n  D := 1.5;\n  WriteLn(D:0:1);\nend.\n";
    for target in TargetLanguage::ALL {
        let code = translate(plain, target).result.code;
        for routine in ["DaysInMonth", "days_in_month", "EncodeDate", "encode_date"] {
            assert!(!code.contains(routine), "{}: {code}", target.as_str());
        }
    }
    let used = "program Uso;\nbegin\n  WriteLn(DaysBetween(1.0, 3.5));\nend.\n";
    for target in TargetLanguage::ALL {
        let translation = translate(used, target);
        let code = &translation.result.code;
        let lowered = code.to_ascii_lowercase().replace('_', "");
        assert!(
            lowered.contains("daysbetween"),
            "{}: {code}",
            target.as_str()
        );
        assert!(
            !lowered.contains("encodedate"),
            "{}: {code}",
            target.as_str()
        );
        assert!(messages(&translation).is_empty(), "{}", target.as_str());
    }
}

#[test]
fn rtl_types_are_no_longer_unknown() {
    let code = "program Tipos;\nvar\n  B: TBytes;\n  D: TDateTime;\n  T: TTime;\n  G: TGUID;\nbegin\n  SetLength(B, 1);\n  D := 1;\n  T := 0.5;\n  CreateGUID(G);\n  WriteLn(Length(B), ' ', D + T:0:1, ' ', Length(GUIDToString(G)));\nend.\n";
    for target in TargetLanguage::ALL {
        let translation = translate(code, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
    }
}

#[test]
fn clock_reads_in_decode_date_are_taken_once() {
    let code = "program Reloj;\nvar\n  Y, M, D: Word;\nbegin\n  DecodeDate(Now, Y, M, D);\n  WriteLn(Y);\nend.\n";
    for target in TargetLanguage::ALL {
        let translation = translate(code, target);
        assert!(
            messages(&translation).is_empty(),
            "{}: {:?}",
            target.as_str(),
            messages(&translation)
        );
        let generated = &translation.result.code;
        let (read, expected) = match target {
            TargetLanguage::Java => ("LocalDateTime.now()", 1),
            TargetLanguage::Node => ("Date.now()", 1),
            TargetLanguage::Python => ("datetime.now()", 1),
            TargetLanguage::Go => ("_rtlNow()", 2),
            TargetLanguage::Rust => ("_rtl_now()", 2),
        };
        assert_eq!(
            generated.matches(read).count(),
            expected,
            "{}: {generated}",
            target.as_str()
        );
    }
}

#[test]
fn date_variants_that_cannot_match_free_pascal_stay_as_clear_todos() {
    let translation = translate(UNSUPPORTED_PROGRAM, TargetLanguage::Java);
    let warnings = messages(&translation);
    for expected in [
        "El especificador dddd de FormatDateTime no está soportado",
        "El especificador mmm de FormatDateTime no está soportado",
        "El especificador a de FormatDateTime no está soportado",
        "FormatDateTime con formato vacío no se traduce",
        "FormatDateTime solo se traduce con un formato literal y una fecha",
        "CreateGUID solo se traduce como sentencia",
        "Now no recibe argumentos",
    ] {
        assert!(
            warnings.iter().any(|warning| warning.contains(expected)),
            "{expected}: {warnings:?}"
        );
    }
}

#[test]
fn user_routines_shadow_the_date_routines() {
    for target in TargetLanguage::ALL {
        let translation = translate(SHADOW_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        let code = translation.result.code.to_ascii_lowercase();
        assert!(!code.contains("daysinmonth"), "{label}: {code}");
        assert!(!code.contains("days_in_month"), "{label}: {code}");
        assert!(!code.contains("1899"), "{label}: {code}");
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

#[test]
#[ignore]
fn rtl_types_and_dates_match_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-tipos-rtl-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(TYPES_PROGRAM, "TiposRtl.pas", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(TYPES_PROGRAM, target, &root);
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

#[test]
fn user_types_and_globals_keep_their_meaning() {
    for target in TargetLanguage::ALL {
        let translation = translate(OWN_TYPES_PROGRAM, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
        assert!(
            code.contains("1899") || code.contains("25569") || code.contains("25_569"),
            "{label}: {code}"
        );
    }
}

#[test]
fn snippets_may_still_use_date_names_as_variables() {
    let snippet = "Time := 10;\nWriteLn(Time);\n";
    for target in TargetLanguage::ALL {
        let translation = translate(snippet, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        let code = &translation.result.code;
        assert!(
            !code.contains("1899") && !code.contains("25569"),
            "{label}: {code}"
        );
        assert!(
            !code.contains("_rtl_now") && !code.contains("_rtlNow"),
            "{label}: {code}"
        );
    }
}

#[test]
fn internal_date_helpers_are_not_visible_to_user_code() {
    let code = "program Ajeno;\nbegin\n  WriteLn(RtlPad(5, 3));\nend.\n";
    let warnings = messages(&translate(code, TargetLanguage::Java));
    assert!(
        warnings.iter().any(|warning| warning.contains("RtlPad")),
        "{warnings:?}"
    );
}
