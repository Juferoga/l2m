use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::project::{ProjectRequest, translate_project};
use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};

const OPAQUE_PROGRAM: &str = "{$mode delphi}{$H+}
program TipoOpaco;

uses
  Classes, SysUtils;

type
  TContador = class
  private
    FTotal: Integer;
  public
    procedure Sumar(Sender: TPersistent; N: Integer);
    function Total: Integer;
    function Origen(Sender: TPersistent): TPersistent;
  end;

procedure TContador.Sumar(Sender: TPersistent; N: Integer);
var
  I: Integer;
begin
  if Sender = nil then
    FTotal := FTotal + N
  else
    FTotal := FTotal + N * 2;
  for I := 1 to N do
    FTotal := FTotal + 1;
end;

function TContador.Total: Integer;
begin
  Result := FTotal;
end;

function TContador.Origen(Sender: TPersistent): TPersistent;
begin
  Result := Sender;
end;

function Presente(Sender: TPersistent): Boolean;
begin
  Result := Assigned(Sender);
end;

function Pasar(Sender: TPersistent): TPersistent;
begin
  Result := Sender;
end;

function Entero(V: Variant): Integer;
begin
  Exit(V);
end;

function Dia(D: TDateTime): Double;
begin
  Exit(D);
end;

function Elegir(Sender: TPersistent; Otro: TPersistent): TPersistent;
begin
  if Sender = nil then
    Exit(Otro);
  Exit(Sender);
end;

procedure Rellenar(Sender: TPersistent; out Salida: TPersistent);
begin
  Salida := Sender;
end;

function Equals(Obj: TPersistent): Boolean;
begin
  Result := Obj = nil;
end;

procedure Describir(Lista: TCollection; Veces: Integer);
var
  I, Suma: Integer;
begin
  Suma := 0;
  for I := 1 to Veces do
    Suma := Suma + I;
  WriteLn('suma:', Suma);
  if Lista = nil then
    WriteLn('sin lista')
  else
    WriteLn('con lista');
  if Lista <> nil then
    Lista.Clear;
end;

procedure Reenviar(Sender: TPersistent);
begin
  Describir(nil, 4);
  WriteLn(Presente(Sender));
  WriteLn(Presente(Pasar(Sender)));
  Rellenar(Sender, Sender);
  WriteLn(Presente(Elegir(Sender, nil)));
  WriteLn(Equals(Sender));
end;

var
  C: TContador;
begin
  C := TContador.Create;
  C.Sumar(nil, 3);
  C.Sumar(C.Origen(nil), 2);
  WriteLn('total:', C.Total);
  Reenviar(nil);
  C.Free;
end.
";

const MEMBER_USE: &str = "program Miembros;
type
  TCaja = class
  public
    function Etiqueta(Origen: TCollection): string;
    procedure Marcar(Origen: TCollection; Otro: TCollection);
  end;

function TCaja.Etiqueta(Origen: TCollection): string;
begin
  Result := 'caja';
  Origen.Clear;
  Origen.Count := 3;
  Inc(Origen.Tag);
  if Origen.Count > 0 then
    Result := 'llena';
  Result := Result + '!';
end;

procedure TCaja.Marcar(Origen: TCollection; Otro: TCollection);
var
  N: Integer;
begin
  N := 1;
  N := N + Origen;
  WriteLn(Origen);
  if Origen = Otro then
    N := 2;
  if Origen = nil then
    N := 3;
  Origen := Otro;
  Origen := 5;
end;

var
  K: TCaja;
begin
  K := TCaja.Create;
  K.Marcar(K, nil);
  K.Free;
end.
";

const RETURN_USE: &str = "program Retornos;
function Raiz(Nombre: string): TComponent;
begin
  Result := nil;
  if Nombre = 'x' then
    Exit(nil);
  Result := 7;
end;

function Total(Veces: Integer): Integer;
var
  I: Integer;
begin
  Result := 0;
  for I := 1 to Veces do
    Result := Result + I;
end;

begin
  WriteLn(Total(3));
end.
";

const POINTER_AND_RECORD: &str = "program Otros;
type
  TPunto = record
    X, Y: Integer;
  end;

procedure UsaPuntero(P: PInteger);
begin
  WriteLn('puntero');
end;

procedure UsaRecord(P: TPunto);
begin
  WriteLn('record');
end;

procedure UsaDesconocido(P: TDesconocido; Q: TDesconocido);
begin
  WriteLn('opaco');
end;

begin
  WriteLn('fin');
end.
";

const EXIT_MISMATCH: &str = "program Salidas;

function Entero(V: Variant): Integer;
begin
  Exit(V);
end;

function Dia(D: THandle): Double;
begin
  Exit(D);
end;

function Mismo(V: Variant): Variant;
begin
  Exit(V);
end;

begin
  WriteLn('salidas');
end.
";

const OVERLOADS: &str = "program Sobrecargas;

procedure Log(Sender: TPersistent); overload;
begin
  WriteLn('objeto');
end;

procedure Log(Texto: string); overload;
begin
  WriteLn(Texto);
end;

begin
  Log('hola');
end.
";

const OPAQUE_OVERLOADS: &str = "program Sobrecargas;

procedure Log(Sender: TPersistent); overload;
begin
  WriteLn('objeto');
end;

procedure Log(Lista: TCollection); overload;
begin
  WriteLn('lista');
end;

begin
  Log(nil);
end.
";

const LATE_WARNING: &str = "program Avisos;
type
  TPunto = record
    X, Y: Integer;
  end;
  TCaja = class
  public
    procedure Mezclar(S: TCollection; R: PInteger);
    procedure Mirar(S: TCollection);
  end;

procedure TCaja.Mezclar(S: TCollection; R: PInteger);
begin
  WriteLn('mezclar');
end;

procedure TCaja.Mirar(S: TCollection);
begin
  WriteLn('mirar');
end;

procedure Primera(S: TCollection; R: PInteger);
begin
  WriteLn('primera');
end;

procedure Segunda(S: TCollection);
begin
  WriteLn('segunda');
end;

begin
  WriteLn('avisos');
end.
";

const JAVA_CLASH: &str = "program Choques;
type
  TCaja = class
  public
    function Equals(Obj: TPersistent): Boolean;
    function ToString(Obj: TPersistent): string;
  end;

function TCaja.Equals(Obj: TPersistent): Boolean;
begin
  Result := Obj = nil;
end;

function TCaja.ToString(Obj: TPersistent): string;
begin
  Result := 'caja';
end;

function HashCode(Obj: TPersistent): Integer;
begin
  Result := 1;
end;

begin
  WriteLn(HashCode(nil));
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

const OPAQUE_NOTE: &str = "se trató como opaco";

#[test]
fn unknown_types_in_signatures_keep_the_body_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(OPAQUE_PROGRAM, target);
        let warnings = messages(&translation);
        let label = target.as_str();
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("probablemente es una clase o un record")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().any(
                |warning| warning.contains("El tipo TPersistent no se reconoce")
                    && warning.contains(OPAQUE_NOTE)
            ),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().any(
                |warning| warning.contains("El tipo TCollection no se reconoce")
                    && warning.contains(OPAQUE_NOTE)
            ),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(!code.contains("DELPHI-CLASS Sender"), "{label}: {code}");
        assert!(!code.contains("DELPHI-CLASS Presente"), "{label}: {code}");
        assert!(code.contains("DELPHI-CLASS Lista.Clear"), "{label}: {code}");
        assert!(
            translation.metrics.coverage >= 0.9,
            "{label} cobertura {}",
            translation.metrics.coverage
        );
    }
}

#[test]
fn each_unknown_type_is_reported_once_per_program() {
    let translation = translate(OPAQUE_PROGRAM, TargetLanguage::Python);
    let warnings = messages(&translation);
    for name in ["TPersistent", "TCollection"] {
        let count = warnings
            .iter()
            .filter(|warning| warning.contains(&format!("El tipo {name} no se reconoce")))
            .count();
        assert_eq!(count, 1, "{name}: {warnings:?}");
    }
}

#[test]
fn opaque_values_use_each_target_neutral_object_type() {
    let expectations = [
        (
            TargetLanguage::Java,
            "public boolean presente(Object sender)",
        ),
        (TargetLanguage::Java, "public Object pasar(Object sender)"),
        (TargetLanguage::Node, "export function presente(sender)"),
        (
            TargetLanguage::Python,
            "def presente(sender: object) -> bool:",
        ),
        (TargetLanguage::Go, "func presente(sender any) bool"),
        (
            TargetLanguage::Rust,
            "fn presente(sender: Option<std::rc::Rc<dyn std::any::Any>>) -> bool",
        ),
    ];
    for (target, expected) in expectations {
        let code = translate(OPAQUE_PROGRAM, target).result.code;
        assert!(code.contains(expected), "{}: {code}", target.as_str());
    }
}

#[test]
fn opaque_values_are_compared_with_nil_in_every_target() {
    let expectations = [
        (TargetLanguage::Java, "sender != null"),
        (TargetLanguage::Node, "sender !== null"),
        (TargetLanguage::Python, "sender is not None"),
        (TargetLanguage::Go, "sender != nil"),
        (TargetLanguage::Rust, "sender.is_some()"),
    ];
    for (target, expected) in expectations {
        let code = translate(OPAQUE_PROGRAM, target).result.code;
        assert!(code.contains(expected), "{}: {code}", target.as_str());
    }
}

#[test]
fn member_use_on_an_opaque_value_names_the_type() {
    for target in TargetLanguage::ALL {
        let translation = translate(MEMBER_USE, target);
        let warnings = messages(&translation);
        let label = target.as_str();
        for member in ["Clear", "Count", "Tag"] {
            assert!(
                warnings.iter().any(|warning| warning.contains(&format!(
                    "{member} es un miembro de TCollection, un tipo que no se reconoce y se trató como opaco"
                ))),
                "{label}: {member}: {warnings:?}"
            );
        }
        let code = &translation.result.code;
        assert!(
            code.contains("DELPHI-CLASS Origen.Clear"),
            "{label}: {code}"
        );
        assert!(
            code.contains("DELPHI-CLASS Origen.Count := 3"),
            "{label}: {code}"
        );
        assert!(
            code.contains("DELPHI-CLASS Inc(Origen.Tag)"),
            "{label}: {code}"
        );
    }
}

#[test]
fn statements_without_members_survive_around_the_opaque_ones() {
    let python = translate(MEMBER_USE, TargetLanguage::Python).result.code;
    assert!(python.contains("result = \"caja\""), "{python}");
    assert!(python.contains("result = f\"{result}!\""), "{python}");
    assert!(python.contains("return result"), "{python}");
    assert!(python.contains("if origen is None:"), "{python}");
    assert!(python.contains("origen = otro"), "{python}");
}

#[test]
fn opaque_values_only_travel_by_reference_and_compare_with_nil() {
    let translation = translate(MEMBER_USE, TargetLanguage::Python);
    let warnings = messages(&translation);
    for expected in [
        "Operación aritmética sobre valores no numéricos",
        "No se puede mostrar un valor de TCollection, un tipo opaco",
        "Un valor de TCollection, un tipo opaco, solo se compara con nil",
        "Los tipos de la asignación no son compatibles",
    ] {
        assert!(
            warnings.iter().any(|warning| warning.contains(expected)),
            "{expected}: {warnings:?}"
        );
    }
    let code = &translation.result.code;
    assert!(code.contains("DELPHI-UNKNOWN N := N + Origen"), "{code}");
    assert!(code.contains("DELPHI-CLASS WriteLn(Origen)"), "{code}");
    assert!(
        code.contains("DELPHI-CLASS if Origen = Otro then N := 2"),
        "{code}"
    );
    assert!(code.contains("DELPHI-UNKNOWN Origen := 5"), "{code}");
}

#[test]
fn opaque_return_types_keep_nil_and_reject_other_values() {
    for target in TargetLanguage::ALL {
        let translation = translate(RETURN_USE, target);
        let label = target.as_str();
        let code = &translation.result.code;
        assert!(
            code.contains("DELPHI-UNKNOWN Result := 7"),
            "{label}: {code}"
        );
        assert!(!code.contains("DELPHI-CLASS Raiz"), "{label}: {code}");
        let warnings = messages(&translation);
        assert!(
            warnings.iter().any(
                |warning| warning.contains("El tipo TComponent no se reconoce")
                    && warning.contains(OPAQUE_NOTE)
            ),
            "{label}: {warnings:?}"
        );
    }
}

#[test]
fn pointers_stay_untranslated_while_records_translate_in_signatures() {
    for target in TargetLanguage::ALL {
        let translation = translate(POINTER_AND_RECORD, target);
        let warnings = messages(&translation);
        let label = target.as_str();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("UsaPuntero: PInteger parece un tipo puntero")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("UsaRecord: TPunto es un record")),
            "{label}: {warnings:?}"
        );
        assert_eq!(
            warnings
                .iter()
                .filter(|warning| warning.contains("El tipo TDesconocido no se reconoce"))
                .count(),
            1,
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(
            code.contains("DELPHI-POINTER procedure UsaPuntero"),
            "{label}: {code}"
        );
        assert!(
            !code.contains("DELPHI-CLASS procedure UsaRecord"),
            "{label}: {code}"
        );
        assert!(
            !code.contains("procedure UsaDesconocido"),
            "{label}: {code}"
        );
    }
}

#[test]
fn opaque_parameters_cross_unit_boundaries_in_every_target() {
    for target in TargetLanguage::ALL {
        let request = ProjectRequest {
            source: SourceLanguage::Delphi,
            target,
            name: "opaco".into(),
            files: vec![
                ProjectFile {
                    path: "Utiles.pas".into(),
                    content: "unit Utiles;

interface

function Visible(Sender: TPersistent; Veces: Integer): Integer;

implementation

function Visible(Sender: TPersistent; Veces: Integer): Integer;
begin
  if Sender = nil then
    Result := Veces
  else
    Result := Veces * 2;
end;

end.
"
                    .into(),
                },
                ProjectFile {
                    path: "app.dpr".into(),
                    content: "program App;

uses
  Utiles;

begin
  WriteLn(Visible(nil, 3));
end.
"
                    .into(),
                },
            ],
            ignored: Vec::new(),
        };
        let translation = translate_project(&request, None).expect("project");
        let label = target.as_str();
        let all: String = translation
            .result
            .files
            .iter()
            .map(|file| file.content.clone())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!all.contains("DELPHI-CLASS Visible"), "{label}: {all}");
        assert!(!all.contains("DELPHI-UNKNOWN WriteLn"), "{label}: {all}");
        let calls = all.to_ascii_lowercase();
        assert!(calls.contains("visible("), "{label}: {all}");
    }
}

#[test]
fn exit_of_an_opaque_value_into_a_plain_result_is_a_todo_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(EXIT_MISMATCH, target);
        let label = target.as_str();
        let code = &translation.result.code;
        assert!(code.contains("DELPHI-UNKNOWN Exit(V)"), "{label}: {code}");
        assert!(code.contains("DELPHI-UNKNOWN Exit(D)"), "{label}: {code}");
        assert_eq!(
            code.matches("DELPHI-UNKNOWN Exit(V)").count(),
            1,
            "{label}: {code}"
        );
    }
}

#[test]
fn opaque_overload_does_not_hide_a_fully_known_overload() {
    for target in TargetLanguage::ALL {
        let translation = translate(OVERLOADS, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("sobrecargada")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(
            !code.contains("TODO(legacy2modern): DELPHI-UNKNOWN Log('hola')"),
            "{label}: {code}"
        );
        assert!(code.contains("hola"), "{label}: {code}");
    }
}

#[test]
fn opaque_overloads_keep_the_first_one_only() {
    let translation = translate(OPAQUE_OVERLOADS, TargetLanguage::Python);
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("Log está sobrecargada")),
        "{warnings:?}"
    );
    assert!(
        translation.result.code.contains("log(None)"),
        "{}",
        translation.result.code
    );
}

#[test]
fn opaque_note_is_only_reported_for_translated_signatures() {
    let translation = translate(LATE_WARNING, TargetLanguage::Python);
    let notes: Vec<_> = translation
        .result
        .report
        .warnings
        .iter()
        .filter(|warning| {
            warning
                .message
                .contains("El tipo TCollection no se reconoce")
        })
        .collect();
    assert_eq!(notes.len(), 1, "{notes:?}");
    let source_line = LATE_WARNING
        .lines()
        .position(|line| line.starts_with("    procedure Mirar"))
        .expect("line")
        + 1;
    assert_eq!(notes[0].line, source_line as u64);
}

#[test]
fn names_that_clash_with_java_object_methods_are_renamed() {
    let code = translate(JAVA_CLASH, TargetLanguage::Java).result.code;
    assert!(!code.contains(" equals("), "{code}");
    assert!(!code.contains(" toString("), "{code}");
    assert!(!code.contains(" hashCode("), "{code}");
}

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
    assert!(
        warnings.iter().all(
            |warning| ["DELPHI-CLASS", "DELPHI-UNKNOWN", "DELPHI-VAR-PARAM"]
                .iter()
                .any(|code| warning.starts_with(code))
        ),
        "{label}: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("se trató como opaco")),
        "{label}: {warnings:?}"
    );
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
fn routines_with_external_type_parameters_match_fpc_in_every_target() {
    let root =
        std::env::temp_dir().join(format!("migrador-opaque-type-equiv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(OPAQUE_PROGRAM, "TipoOpaco.pas", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(OPAQUE_PROGRAM, target, &root);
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
