use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const THREAD_WORKER: &str = "unit Trabajos;

interface

uses
  Classes;

type
  TTrabajo = class(TThread)
  private
    FPasos: Integer;
    FNombre: string;
  public
    constructor Create(const ANombre: string);
    procedure Paso(N: Integer);
    function Pasos: Integer;
    function Etiqueta: string;
    procedure Execute; override;
  end;

implementation

constructor TTrabajo.Create(const ANombre: string);
begin
  inherited Create(True);
  FNombre := ANombre;
  FPasos := 0;
end;

procedure TTrabajo.Paso(N: Integer);
begin
  if N > 0 then
    FPasos := FPasos + N
  else
    Terminate;
end;

function TTrabajo.Pasos: Integer;
begin
  Result := FPasos;
end;

function TTrabajo.Etiqueta: string;
begin
  Result := FNombre + ':' + IntToStr(FPasos);
end;

procedure TTrabajo.Execute;
var
  I: Integer;
begin
  for I := 1 to 3 do
    Paso(I);
  if Terminated then
    Exit;
end;

end.
";

const FORWARD_HIERARCHY: &str = "program Adelantada;
type
  TBase = class;
  TDerivada = class(TBase)
  public
    function Valor: Integer; override;
  end;
  TBase = class
  public
    function Valor: Integer; virtual;
  end;

function TBase.Valor: Integer;
begin
  Result := 1;
end;

function TDerivada.Valor: Integer;
begin
  Result := inherited Valor + 10;
end;

var
  O: TBase;
begin
  O := TDerivada.Create;
  WriteLn(O.Valor);
  O.Free;
end.
";

const MANY_INTERFACES: &str = "program Interfaces;
type
  ILeer = interface
    function Leer: Integer;
  end;
  IEscribir = interface
    procedure Escribir(V: Integer);
  end;
  TBase = class
  protected
    FValor: Integer;
  public
    function Doble: Integer;
  end;
  TCelda = class(TBase, ILeer, IEscribir)
  public
    function Leer: Integer;
    procedure Escribir(V: Integer);
  end;

function TBase.Doble: Integer;
begin
  Result := FValor * 2;
end;

function TCelda.Leer: Integer;
begin
  Result := FValor;
end;

procedure TCelda.Escribir(V: Integer);
begin
  FValor := V;
end;

var
  C: TCelda;
begin
  C := TCelda.Create;
  C.Escribir(21);
  WriteLn(C.Leer);
  WriteLn(C.Doble);
  C.Free;
end.
";

const FOREIGN_EQUIV: &str = "{$mode delphi}{$H+}
program HerenciaExterna;

uses
  Classes, SysUtils;

type
  TContador = class(TPersistent)
  private
    FTotal: Integer;
    FNombre: string;
  public
    constructor Create(const ANombre: string);
    procedure Sumar(N: Integer);
    function Total: Integer;
    function Describir: string; virtual;
  end;

  TContadorDoble = class(TContador)
  public
    procedure SumarDoble(N: Integer);
    function Describir: string; override;
  end;

constructor TContador.Create(const ANombre: string);
begin
  inherited Create;
  FNombre := ANombre;
  FTotal := 0;
end;

procedure TContador.Sumar(N: Integer);
var
  I: Integer;
begin
  if N < 0 then
    Assign(nil)
  else
    for I := 1 to N do
      FTotal := FTotal + 1;
end;

function TContador.Total: Integer;
begin
  Result := FTotal;
end;

function TContador.Describir: string;
begin
  Result := FNombre + '=' + IntToStr(FTotal);
end;

procedure TContadorDoble.SumarDoble(N: Integer);
begin
  Sumar(N * 2);
end;

function TContadorDoble.Describir: string;
begin
  Result := 'doble ' + inherited Describir;
end;

var
  C: TContador;
  D: TContadorDoble;
begin
  C := TContador.Create('caja');
  C.Sumar(5);
  C.Sumar(7);
  WriteLn(C.Describir);
  WriteLn('total:', C.Total);
  D := TContadorDoble.Create('par');
  D.SumarDoble(4);
  WriteLn(D.Describir);
  C.Free;
  D.Free;
end.
";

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
fn methods_of_a_class_with_untranslated_parent_are_translated_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(THREAD_WORKER, target);
        let warnings = messages(&translation);
        let label = target.as_str();
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("es un método de una clase que no se traduce")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().any(|warning| warning
                .contains("DELPHI-CLASS La clase TTrabajo se tradujo sin heredar de TThread")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().any(|warning| warning
                .contains("Terminate no está declarado; puede ser un miembro heredado de TThread")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().any(|warning| warning
                .contains("Execute: redefine un método de TThread, que no se traduce")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("inherited Create viene de TThread")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(code.contains("DELPHI-CLASS Terminate"), "{label}: {code}");
        assert!(!code.contains("procedure TTrabajo.Paso"), "{label}: {code}");
        assert!(
            !code.contains("function TTrabajo.Etiqueta"),
            "{label}: {code}"
        );
        assert!(
            translation.metrics.coverage >= 0.75,
            "{label} cobertura {}",
            translation.metrics.coverage
        );
    }
}

#[test]
fn untranslated_parent_class_becomes_a_plain_class_in_java() {
    let code = translate(THREAD_WORKER, TargetLanguage::Java).result.code;
    assert!(code.contains("class Trabajo "), "{code}");
    assert!(!code.contains("extends Thread"), "{code}");
    assert!(code.contains("void paso(int n)"), "{code}");
}

#[test]
fn unknown_member_through_an_object_points_to_the_untranslated_parent() {
    let code = "program P;
type
  TVentana = class(TForm)
  public
    Clics: Integer;
  end;
var
  V: TVentana;
begin
  V := TVentana.Create;
  V.Clics := 2;
  V.Caption := 'hola';
  V.Free;
end.
";
    let translation = translate(code, TargetLanguage::Python);
    let warnings = messages(&translation);
    assert!(
        warnings.iter().any(|warning| warning
            .contains("Caption no es un miembro de TVentana; puede venir de TForm")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .all(|warning| !warning.contains("V: El tipo TVentana")),
        "{warnings:?}"
    );
}

#[test]
fn class_declared_after_its_descendant_keeps_the_hierarchy() {
    for target in TargetLanguage::ALL {
        let translation = translate(FORWARD_HIERARCHY, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        assert!(
            (translation.metrics.coverage - 1.0).abs() < f64::EPSILON,
            "{} cobertura {}",
            target.as_str(),
            translation.metrics.coverage
        );
    }
    let code = translate(FORWARD_HIERARCHY, TargetLanguage::Java)
        .result
        .code;
    assert!(code.contains("class Derivada extends Base"), "{code}");
}

#[test]
fn many_interfaces_keep_the_translated_base_class() {
    for target in TargetLanguage::ALL {
        let translation = translate(MANY_INTERFACES, target);
        let warnings = messages(&translation);
        assert_eq!(
            warnings,
            vec![
                "DELPHI-CLASS La clase TCelda se tradujo sin heredar de ILeer, IEscribir; lo que use de ahí queda como TODO"
                    .to_string()
            ],
            "{}",
            target.as_str()
        );
    }
    let code = translate(MANY_INTERFACES, TargetLanguage::Java).result.code;
    assert!(code.contains("class Celda extends Base"), "{code}");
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
        warnings
            .iter()
            .all(|warning| warning.starts_with("DELPHI-CLASS")),
        "{label}: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("se tradujo sin heredar de TPersistent")),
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
fn class_with_untranslated_parent_matches_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!(
        "migrador-foreign-parent-equiv-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(FOREIGN_EQUIV, "HerenciaExterna.pas", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(FOREIGN_EQUIV, target, &root);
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
