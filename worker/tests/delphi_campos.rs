use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const FIELDS_PROGRAM: &str = "{$mode delphi}{$H+}
program CamposOpacos;

uses
  Classes, SysUtils;

type
  TMiLista = TStringStream;

  TAgenda = class
  private
    FLista: TCollection;
    FDueno: TPersistent;
    FCuenta: Integer;
  public
    property Lista: TCollection read FLista write FLista;
    property Dueno: TPersistent read FDueno write FDueno;
    procedure Asignar(Origen: TCollection);
    function Tiene: Boolean;
    function Copia: TCollection;
    function Cuenta: Integer;
  end;

var
  Global: TPersistent;
  Otra: TMiLista = nil;
  Total: Integer;

procedure TAgenda.Asignar(Origen: TCollection);
var
  Previa: TCollection;
begin
  Previa := FLista;
  FLista := Origen;
  if Previa = nil then
    FCuenta := FCuenta + 1
  else
    FCuenta := FCuenta + 10;
  if FLista <> nil then
    FLista.Clear;
end;

function TAgenda.Tiene: Boolean;
begin
  Result := Assigned(FLista) or (FDueno <> nil);
end;

function TAgenda.Copia: TCollection;
var
  Tmp: TCollection;
begin
  Tmp := Lista;
  Result := Tmp;
end;

function TAgenda.Cuenta: Integer;
begin
  Result := FCuenta;
end;

function Vacia(L: TMiLista): Boolean;
var
  Local: TMiLista;
begin
  Local := L;
  Result := Local = nil;
end;

procedure Recorrer(Veces: Integer);
var
  I: Integer;
  Fecha: THandle;
  Actual: TPersistent;
begin
  Actual := Global;
  for I := 1 to Veces do
    Total := Total + I;
  if Actual = nil then
    WriteLn('sin actual');
  if Assigned(Actual) then
    Actual.Free;
  Fecha := 0;
  WriteLn('total:', Total);
end;

var
  A: TAgenda;
  Nada: TCollection;
begin
  Total := 0;
  WriteLn(Assigned(Global));
  WriteLn(Vacia(Otra));
  A := TAgenda.Create;
  WriteLn(A.Tiene);
  A.Asignar(nil);
  A.Asignar(A.Copia);
  Nada := A.Lista;
  WriteLn(Nada = nil);
  A.Dueno := Global;
  A.Lista := Nada;
  WriteLn(A.Tiene);
  WriteLn('cuenta:', A.Cuenta);
  Global := A.Dueno;
  WriteLn(Global <> nil);
  Recorrer(4);
  A.Free;
end.
";

const EXTRA_PROGRAM: &str = "{$mode delphi}{$H+}
program OpacosExtra;

uses
  Classes, SysUtils;

type
  TBase = class
  protected
    FDato: TObject;
    function LeerDato: TObject;
    procedure PonerDato(Valor: TObject);
  public
    property Dato: TObject read LeerDato write PonerDato;
  end;

  THija = class(TBase)
  public
    function Vacia: Boolean;
    procedure Limpiar;
  end;

function TBase.LeerDato: TObject;
begin
  Result := FDato;
end;

procedure TBase.PonerDato(Valor: TObject);
begin
  FDato := Valor;
end;

function THija.Vacia: Boolean;
begin
  Result := FDato = nil;
end;

procedure THija.Limpiar;
begin
  FDato := nil;
end;

procedure Copiar(Origen: TObject; var Destino: TObject);
begin
  Destino := Origen;
end;

procedure Sacar(out Destino: TCollection);
begin
  Destino := nil;
end;

procedure Ignorar;
var
  Sin: TCollection;
begin
  Sin := nil;
end;

function Presente(Valor: TObject): Boolean;
begin
  Result := Valor <> nil;
end;

function Dar(Hija: THija): TObject;
begin
  Result := Hija;
end;

var
  H, Ninguna: THija;
  X, Y, O: TObject;
  L: TCollection;
begin
  H := THija.Create;
  WriteLn(H.Vacia);
  H.Dato := nil;
  X := H.Dato;
  Copiar(X, Y);
  WriteLn(Y = nil);
  Sacar(L);
  WriteLn(Assigned(L));
  H.Limpiar;
  Ignorar;
  WriteLn(H.Vacia);
  O := H;
  WriteLn(Assigned(O));
  Ninguna := nil;
  O := Ninguna;
  WriteLn(Assigned(O));
  WriteLn(Presente(Ninguna));
  WriteLn(Presente(H));
  WriteLn(Dar(Ninguna) = nil);
  WriteLn(Dar(H) <> nil);
  H.Dato := H;
  WriteLn(H.Vacia);
  H.Dato := Ninguna;
  WriteLn(H.Vacia);
  H.Free;
end.
";

const MISUSE: &str = "program Malos;
type
  TPunto = record
    X, Y: Integer;
  end;

const
  Fija: TCollection = nil;

var
  G: TComponent = 5;
  Varias: array[1..3] of TCollection;

procedure Usar;
var
  Ptr: PInteger;
  Punto: TPunto;
  Lista: TCollection;
  N: Integer;
  S: string;
  B: Boolean;
begin
  N := 1;
  Lista := nil;
  Lista.Add('x');
  N := N + Lista;
  WriteLn(Lista);
  N := Lista.Count;
  S := 'x' + Lista;
  B := not Lista;
  if Lista then
    WriteLn('si');
  N := -Lista;
  S := Lista[0];
  case Lista of
    1: WriteLn('uno');
  end;
  Inc(Lista);
  S := Format('%s', [Lista]);
  S := IntToStr(Lista);
  WriteLn(N);
end;

begin
  Usar;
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
const UNKNOWN_TYPE: &str = "probablemente es una clase o un record";

#[test]
fn opaque_fields_variables_and_properties_keep_their_routines_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(FIELDS_PROGRAM, target);
        let warnings = messages(&translation);
        let label = target.as_str();
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains(UNKNOWN_TYPE)),
            "{label}: {warnings:?}"
        );
        for name in ["TCollection", "TPersistent", "TMiLista", "THandle"] {
            assert_eq!(
                warnings
                    .iter()
                    .filter(
                        |warning| warning.contains(&format!("El tipo {name} no se reconoce"))
                            && warning.contains(OPAQUE_NOTE)
                    )
                    .count(),
                1,
                "{label}: {name}: {warnings:?}"
            );
        }
        let code = &translation.result.code;
        assert!(
            code.contains("DELPHI-CLASS FLista.Clear"),
            "{label}: {code}"
        );
        assert!(code.contains("DELPHI-CLASS Actual.Free"), "{label}: {code}");
        assert!(
            code.contains("DELPHI-UNKNOWN Fecha := 0"),
            "{label}: {code}"
        );
        for name in [
            "Previa", "Tmp", "Local", "Global", "FLista", "Lista", "Dueno", "Otra",
        ] {
            assert!(
                !code.contains(&format!("DELPHI-CLASS {name} :")),
                "{label}: {name}: {code}"
            );
        }
        assert!(
            translation.metrics.coverage >= 0.9,
            "{label} cobertura {}",
            translation.metrics.coverage
        );
    }
}

#[test]
fn opaque_storage_uses_each_target_neutral_type_and_starts_as_nil() {
    let expectations = [
        (TargetLanguage::Java, "protected Object lista = null;"),
        (TargetLanguage::Java, "Object previa = null;"),
        (TargetLanguage::Java, "private Object otra = null;"),
        (TargetLanguage::Python, "self.lista = None"),
        (TargetLanguage::Python, "previa = None"),
        (TargetLanguage::Node, "this.lista = null;"),
        (TargetLanguage::Node, "let previa = null;"),
        (TargetLanguage::Go, "lista  any"),
        (TargetLanguage::Go, "var previa any"),
        (
            TargetLanguage::Rust,
            "lista: Option<std::rc::Rc<dyn std::any::Any>>",
        ),
        (TargetLanguage::Rust, "global: None,"),
    ];
    for (target, expected) in expectations {
        let code = translate(FIELDS_PROGRAM, target).result.code;
        assert!(
            code.contains(expected),
            "{}: {expected}: {code}",
            target.as_str()
        );
    }
}

#[test]
fn alias_of_an_external_class_is_opaque_under_its_own_name() {
    for target in TargetLanguage::ALL {
        let translation = translate(FIELDS_PROGRAM, target);
        let code = &translation.result.code;
        let label = target.as_str();
        assert!(
            !code.contains("TMiLista = TStringStream"),
            "{label}: {code}"
        );
        assert!(
            !code.contains("DELPHI-CLASS function Vacia"),
            "{label}: {code}"
        );
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("El tipo TStringStream no se reconoce")),
            "{label}: {warnings:?}"
        );
    }
}

#[test]
fn misuse_of_opaque_variables_is_a_todo_of_that_statement_only() {
    for target in TargetLanguage::ALL {
        let translation = translate(MISUSE, target);
        let code = &translation.result.code;
        let label = target.as_str();
        assert!(
            code.contains("DELPHI-CLASS Lista.Add('x')"),
            "{label}: {code}"
        );
        assert!(
            code.contains("DELPHI-CLASS N := Lista.Count"),
            "{label}: {code}"
        );
        assert!(
            code.contains("DELPHI-CLASS WriteLn(Lista)"),
            "{label}: {code}"
        );
        assert!(!code.contains("DELPHI-CLASS Lista :"), "{label}: {code}");
        assert!(
            !code.contains("DELPHI-CLASS Punto : TPunto"),
            "{label}: {code}"
        );
        assert!(
            !code.contains("DELPHI-CLASS procedure Usar"),
            "{label}: {code}"
        );
        for statement in [
            "S := 'x' + Lista",
            "B := not Lista",
            "if Lista then",
            "N := - Lista",
            "S := Lista[0]",
            "case Lista of",
            "Inc(Lista)",
            "S := Format('%s', [Lista])",
            "S := IntToStr(Lista)",
        ] {
            assert!(
                code.lines()
                    .any(|line| line.contains("TODO(legacy2modern)") && line.contains(statement)),
                "{label}: {statement}: {code}"
            );
        }
        let warnings = messages(&translation);
        for expected in [
            "Add es un miembro de TCollection, un tipo que no se reconoce y se trató como opaco",
            "El valor inicial de un TComponent, un tipo opaco, no se traduce; se usó nil",
            "Ptr: PInteger parece un tipo puntero",
            "Varias: El tipo TCollection no se reconoce",
        ] {
            assert!(
                warnings.iter().any(|warning| warning.contains(expected)),
                "{label}: {expected}: {warnings:?}"
            );
        }
    }
}

#[test]
fn opaque_values_cross_var_params_method_properties_and_inheritance() {
    for target in TargetLanguage::ALL {
        let translation = translate(EXTRA_PROGRAM, target);
        let code = &translation.result.code;
        let label = target.as_str();
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
        let lower = code.to_ascii_lowercase();
        for routine in ["vacia", "limpiar", "copiar", "sacar", "ignorar"] {
            assert!(
                lower.contains(&format!("{routine}(")),
                "{label}: {routine}: {code}"
            );
        }
    }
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
        warnings.iter().any(|warning| warning.contains(OPAQUE_NOTE)),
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
fn opaque_fields_and_variables_match_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-campos-equiv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let mut failures = Vec::new();
    for (program, file, tag) in [
        (FIELDS_PROGRAM, "CamposOpacos.pas", "campos"),
        (EXTRA_PROGRAM, "OpacosExtra.pas", "extra"),
    ] {
        let base = root.join(tag);
        let expected = run_fpc(program, file, &base);
        for target in TargetLanguage::ALL {
            let actual = run_target(program, target, &base);
            if actual != expected {
                failures.push(format!(
                    "{tag} {}:\nesperado:\n{expected}\nobtenido:\n{actual}",
                    target.as_str()
                ));
            }
        }
    }
    let _ = fs::remove_dir_all(&root);
    assert!(
        failures.is_empty(),
        "difiere de fpc:\n{}",
        failures.join("\n")
    );
}
