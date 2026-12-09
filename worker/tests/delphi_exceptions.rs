use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const FINALLY: &str = "{$mode delphi}{$H+}
program Finalmente;

uses SysUtils;

var
  Traza: Integer;

procedure Basico;
begin
  try
    WriteLn('cuerpo');
  finally
    WriteLn('finally');
  end;
end;

function ConExit(N: Integer): Integer;
begin
  Result := 0;
  try
    if N > 0 then
    begin
      Result := 10 + N;
      Exit;
    end;
    Result := 2;
  finally
    WriteLn('limpieza ', N);
  end;
  Result := Result + 100;
end;

function Devuelve(N: Integer): string;
begin
  try
    if N = 0 then
    begin
      Result := 'cero';
      Exit;
    end;
    Result := 'otro';
  finally
    Traza := Traza + 1;
  end;
end;

procedure EnBucle;
var
  I: Integer;
begin
  for I := 1 to 5 do
  begin
    try
      if I = 2 then
        Continue;
      if I = 4 then
        Break;
      WriteLn('iter ', I);
    finally
      WriteLn('fin ', I);
    end;
  end;
  WriteLn('salio del bucle');
end;

procedure EnMientras;
var
  N: Integer;
begin
  N := 0;
  while N < 10 do
  begin
    N := N + 1;
    try
      try
        if N mod 2 = 0 then
          Continue;
        if N > 5 then
          Break;
        WriteLn('n ', N);
      finally
        WriteLn('interno ', N);
      end;
    finally
      WriteLn('externo ', N);
    end;
  end;
end;

procedure EnRepetir;
var
  K: Integer;
begin
  K := 0;
  repeat
    K := K + 1;
    try
      if K = 3 then
        Break;
      WriteLn('rep ', K);
    finally
      WriteLn('cierra ', K);
    end;
  until K >= 6;
end;

procedure ConExcepcion;
begin
  try
    try
      WriteLn('antes');
      raise Exception.Create('falla');
    finally
      WriteLn('finally interno');
    end;
    WriteLn('no se imprime');
  except
    on E: Exception do
      WriteLn('capturada: ', E.Message);
  end;
end;

procedure FinallyEnHandler;
begin
  try
    raise Exception.Create('primera');
  except
    on E: Exception do
    begin
      try
        WriteLn('manejando ', E.Message);
      finally
        WriteLn('finally dentro del handler');
      end;
    end;
  end;
end;

procedure ExceptDentroDeFinally;
begin
  try
    WriteLn('cuerpo');
  finally
    try
      raise Exception.Create('en finally');
    except
      on E: Exception do
        WriteLn('capturada en finally: ', E.Message);
    end;
  end;
end;

function Atravesada(N: Integer): Integer;
begin
  Result := 0;
  try
    if N = 3 then
      raise Exception.Create('tres');
    Result := N;
  finally
    WriteLn('limpia ', N);
  end;
end;

function Externa(N: Integer): Integer;
begin
  Result := Atravesada(N) * 2;
end;

var
  A, B: Integer;
  T: string;
begin
  Traza := 0;
  Basico;
  A := ConExit(0);
  B := ConExit(1);
  WriteLn(A, ' ', B);
  T := Devuelve(0);
  WriteLn(T, ' ', Traza);
  T := Devuelve(5);
  WriteLn(T, ' ', Traza);
  EnBucle;
  EnMientras;
  EnRepetir;
  ConExcepcion;
  FinallyEnHandler;
  ExceptDentroDeFinally;
  A := Externa(1);
  WriteLn(A);
  try
    A := Externa(3);
    WriteLn('no llega ', A);
  except
    on E: Exception do
      WriteLn('main: ', E.Message);
  end;
  WriteLn('fin');
end.
";

const ONLY_FINALLY: &str = "{$mode delphi}{$H+}
program SoloFinally;

var
  Traza: Integer;

function ConExit(N: Integer): Integer;
begin
  Result := 0;
  try
    if N > 0 then
    begin
      Result := 10 + N;
      Exit;
    end;
    Result := 2;
  finally
    Traza := Traza + 1;
    WriteLn('limpieza ', N);
  end;
  Result := Result + 100;
end;

procedure EnBucle;
var
  I: Integer;
begin
  for I := 1 to 5 do
  begin
    try
      if I = 2 then
        Continue;
      if I = 4 then
        Break;
      WriteLn('iter ', I);
    finally
      WriteLn('fin ', I);
    end;
  end;
  WriteLn('salio del bucle');
end;

var
  A, B: Integer;
begin
  Traza := 0;
  A := ConExit(0);
  B := ConExit(1);
  WriteLn(A, ' ', B, ' ', Traza);
  EnBucle;
  try
    A := 1;
  finally
    WriteLn('final ', A);
  end;
end.
";

const HANDLERS: &str = "{$mode delphi}{$H+}
program Manejadores;

uses SysUtils;

type
  EMiError = class(Exception)
  public
    Codigo: Integer;
    constructor Create(const Msg: string; ACodigo: Integer);
  end;

  EHija = class(EMiError)
  end;

  EOtra = class(Exception)
  end;

  TAyuda = class
  public
    Cuenta: Integer;
    procedure Falla(N: Integer);
    function Usa(N: Integer): string;
  end;

constructor EMiError.Create(const Msg: string; ACodigo: Integer);
begin
  inherited Create(Msg);
  Codigo := ACodigo;
end;

procedure TAyuda.Falla(N: Integer);
begin
  Cuenta := Cuenta + 1;
  if N > 0 then
    raise EMiError.Create('metodo', N);
end;

function TAyuda.Usa(N: Integer): string;
begin
  try
    Falla(N);
    Result := 'ok';
  except
    on E: EMiError do
      Result := 'cap ' + E.Message + ' ' + IntToStr(E.Codigo);
  end;
end;

procedure Lanzar(Que: Integer);
begin
  case Que of
    1: raise Exception.Create('basica');
    2: raise EMiError.Create('propia', 42);
    3: raise EHija.Create('hija', 7);
    4: raise EOtra.Create('otra');
  end;
end;

procedure Nivel2(Que: Integer);
begin
  Lanzar(Que);
  WriteLn('sin excepcion ', Que);
end;

procedure Nivel3(Que: Integer);
begin
  Nivel2(Que);
end;

procedure Probar(Que: Integer);
begin
  try
    Nivel3(Que);
  except
    on E: EHija do
      WriteLn('hija: ', E.Message, ' ', E.Codigo);
    on E: EMiError do
      WriteLn('mi error: ', E.Message, ' ', E.Codigo);
    on E: EOtra do
      WriteLn('otra: ', E.Message);
    on E: Exception do
      WriteLn('generica: ', E.Message);
  end;
end;

procedure Orden(Que: Integer);
begin
  try
    Lanzar(Que);
  except
    on E: Exception do
      WriteLn('primero la base: ', E.Message);
    on E: EMiError do
      WriteLn('nunca llega: ', E.Message);
  end;
end;

procedure ConElse(Que: Integer);
begin
  try
    Lanzar(Que);
  except
    on E: EMiError do
      WriteLn('mi error en else: ', E.Codigo);
    else
      WriteLn('else generico');
  end;
end;

procedure TodoLoCaptura(Que: Integer);
begin
  try
    Lanzar(Que);
    WriteLn('termino sin fallar');
  except
    WriteLn('captura todo');
  end;
end;

procedure Relanza(Que: Integer);
begin
  try
    Lanzar(Que);
  except
    on E: Exception do
    begin
      WriteLn('relanzando ', E.Message);
      raise;
    end;
  end;
end;

procedure CambiaExcepcion;
begin
  try
    try
      raise Exception.Create('original');
    except
      on E: Exception do
        raise EOtra.Create('desde handler: ' + E.Message);
    end;
  except
    on E: EOtra do
      WriteLn(E.Message);
  end;
end;

procedure NoCoincide;
begin
  try
    try
      Lanzar(1);
    except
      on E: EOtra do
        WriteLn('no debe verse');
    end;
  except
    on E: Exception do
      WriteLn('exterior ', E.Message);
  end;
end;

procedure HandlerConTry;
begin
  try
    Lanzar(2);
  except
    on E: EMiError do
    begin
      try
        Lanzar(4);
      except
        on E: EOtra do
          WriteLn('interna ', E.Message);
      end;
      WriteLn('externa ', E.Message, ' ', E.Codigo);
    end;
  end;
end;

procedure DesdeVariable;
var
  Ex: EMiError;
begin
  Ex := EMiError.Create('en variable', 9);
  try
    raise Ex;
  except
    on E: EMiError do
      WriteLn(E.Message, ' ', E.Codigo);
  end;
end;

procedure SinEnlace;
var
  Err: Exception;
begin
  Err := Exception.Create('descartada');
  WriteLn(Err.Message);
  Err.Free;
end;

var
  I: Integer;
  Ayuda: TAyuda;
begin
  for I := 0 to 4 do
    Probar(I);
  Orden(2);
  ConElse(2);
  ConElse(4);
  TodoLoCaptura(0);
  TodoLoCaptura(1);
  try
    Relanza(3);
  except
    on E: EMiError do
      WriteLn('afuera ', E.Message, ' ', E.Codigo);
  end;
  CambiaExcepcion;
  NoCoincide;
  HandlerConTry;
  DesdeVariable;
  SinEnlace;
  Ayuda := TAyuda.Create;
  WriteLn(Ayuda.Usa(0));
  WriteLn(Ayuda.Usa(5));
  WriteLn(Ayuda.Cuenta);
  Ayuda.Free;
end.
";

const STANDARD: &str = "{$mode delphi}{$H+}
program Estandar;

uses SysUtils;

procedure Probar(Que: Integer);
begin
  try
    case Que of
      1: raise EConvertError.Create('conversion');
      2: raise EInvalidOp.Create('operacion');
      3: raise EArgumentException.Create('argumento');
      4: raise Exception.CreateFmt('formato %d y %s', [Que, 'texto']);
    end;
    WriteLn('sin falla');
  except
    on E: EConvertError do
      WriteLn('convert: ', E.Message);
    on E: EArgumentException do
      WriteLn('argumento: ', E.Message);
    on E: Exception do
      WriteLn('otra: ', E.Message);
  end;
end;

var
  I: Integer;
begin
  for I := 0 to 4 do
    Probar(I);
end.
";

const OUT_OF_SCOPE: &str = "{$mode delphi}{$H+}
program Fuera;

uses SysUtils;

procedure Uno;
begin
  try
    WriteLn('a');
  except
    on E: EAccesoRaro do
      WriteLn('no se traduce');
  end;
end;

procedure Dos;
begin
  try
    WriteLn('b');
  except
    on E: Exception do
      WriteLn(E.ClassName);
  end;
end;

procedure Tres;
begin
  raise;
end;

procedure Cuatro;
begin
  Abort;
end;

begin
  Uno;
  Dos;
  WriteLn('fin');
end.
";

const FOREIGN: &str = "{$mode delphi}{$H+}
program Hereda;

uses SysUtils, Classes;

type
  EPropia = class(Exception)
  public
    Detalle: string;
  end;

  TRaro = class(TStringList)
  public
    Marca: Integer;
  end;

var
  R: TRaro;
begin
  try
    raise EPropia.Create('x');
  except
    on E: EPropia do
      WriteLn(E.Message);
  end;
  R := TRaro.Create;
  R.Free;
end.
";

const USER_EABORT: &str = "{$mode delphi}{$H+}
program Propia;

uses SysUtils;

type
  EAbort = class(Exception)
  public
    Nivel: Integer;
  end;

begin
  try
    raise EAbort.Create('mia');
  except
    on E: EAbort do
      WriteLn(E.Message);
  end;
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

fn code_of(code: &str, target: TargetLanguage) -> String {
    translate(code, target).result.code
}

#[test]
fn supported_exceptions_translate_without_todo_in_every_target() {
    for source in [FINALLY, HANDLERS, STANDARD, FOREIGN, USER_EABORT] {
        for target in TargetLanguage::ALL {
            let translation = translate(source, target);
            let label = target.as_str();
            let code = &translation.result.code;
            assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
            let warnings = messages(&translation);
            assert!(
                warnings
                    .iter()
                    .all(|warning| !warning.contains("secuencial")
                        && !warning.contains("no se traduce; el cuerpo")),
                "{label}: {warnings:?}"
            );
            if source != FOREIGN {
                assert!(
                    (translation.metrics.coverage - 1.0).abs() < f64::EPSILON,
                    "{label} cobertura {}\n{warnings:?}",
                    translation.metrics.coverage
                );
            }
        }
    }
}

#[test]
fn exception_roots_stop_being_foreign_parents() {
    for target in TargetLanguage::ALL {
        let warnings = messages(&translate(HANDLERS, target));
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("sin heredar de")
                    && !warning.contains("foreign")
                    && !warning.contains("que no se traduce")),
            "{}: {warnings:?}",
            target.as_str()
        );
    }
    let warnings = messages(&translate(FOREIGN, TargetLanguage::Java));
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("TRaro") && warning.contains("TStringList")),
        "{warnings:?}"
    );
    assert!(
        warnings.iter().all(|warning| !warning.contains("EPropia")),
        "{warnings:?}"
    );
}

#[test]
fn java_uses_native_try_catch_finally_over_a_runtime_exception_root() {
    let code = code_of(HANDLERS, TargetLanguage::Java);
    assert!(code.contains("extends RuntimeException"), "{code}");
    assert!(code.contains("try {"), "{code}");
    assert!(code.contains("catch ("), "{code}");
    assert!(code.contains("instanceof"), "{code}");
    assert!(code.contains("throw "), "{code}");
    let code = code_of(FINALLY, TargetLanguage::Java);
    assert!(code.contains("finally {"), "{code}");
}

#[test]
fn python_uses_native_try_except_finally_over_the_builtin_exception() {
    let code = code_of(HANDLERS, TargetLanguage::Python);
    assert!(code.contains("(Exception):"), "{code}");
    assert!(code.contains("try:"), "{code}");
    assert!(code.contains("except "), "{code}");
    assert!(code.contains("isinstance("), "{code}");
    assert!(code.contains("raise"), "{code}");
    let code = code_of(FINALLY, TargetLanguage::Python);
    assert!(code.contains("finally:"), "{code}");
}

#[test]
fn node_uses_native_try_catch_finally_over_error() {
    let code = code_of(HANDLERS, TargetLanguage::Node);
    assert!(code.contains("extends Error"), "{code}");
    assert!(code.contains("try {"), "{code}");
    assert!(code.contains("catch ("), "{code}");
    assert!(code.contains("instanceof"), "{code}");
    assert!(code.contains("throw "), "{code}");
    let code = code_of(FINALLY, TargetLanguage::Node);
    assert!(code.contains("finally {"), "{code}");
}

#[test]
fn go_uses_panic_and_recover_with_a_flow_variable() {
    let code = code_of(HANDLERS, TargetLanguage::Go);
    assert!(code.contains("recover()"), "{code}");
    assert!(code.contains("panic("), "{code}");
    assert!(code.contains("defer func()"), "{code}");
    let code = code_of(FINALLY, TargetLanguage::Go);
    assert!(code.contains("flujo"), "{code}");
    assert!(code.contains("defer func()"), "{code}");
}

#[test]
fn rust_uses_catch_unwind_and_resumes_with_a_marker_payload() {
    let code = code_of(HANDLERS, TargetLanguage::Rust);
    assert!(code.contains("catch_unwind"), "{code}");
    assert!(code.contains("resume_unwind"), "{code}");
    assert!(code.contains("thread_local!"), "{code}");
    let code = code_of(FINALLY, TargetLanguage::Rust);
    assert!(code.contains("flujo"), "{code}");
}

#[test]
fn try_finally_alone_does_not_emit_rootless_rust_helpers() {
    let program =
        "program P; var x: Integer; begin x := 0; try x := 1; finally WriteLn(x); end; end.";
    for source in [program, ONLY_FINALLY] {
        let code = code_of(source, TargetLanguage::Rust);
        assert!(!code.contains("RefCell<>"), "{code}");
        assert!(!code.contains("TODO"), "{code}");
        assert!(!code.contains("delphi_raise"), "{code}");
        assert!(code.contains("catch_unwind"), "{code}");
        assert!(code.contains("resume_unwind"), "{code}");
    }
}

#[test]
fn standard_exception_classes_are_synthesized_only_when_mentioned() {
    for target in TargetLanguage::ALL {
        let code = code_of(STANDARD, target);
        for name in ["EConvertError", "EInvalidOp", "EArgumentException"] {
            assert!(code.contains(name), "{}: {name}\n{code}", target.as_str());
        }
        assert!(!code.contains("EDivByZero"), "{}: {code}", target.as_str());
    }
    let plain = code_of(FINALLY, TargetLanguage::Java);
    assert!(!plain.contains("EConvertError"), "{plain}");
}

#[test]
fn user_classes_named_like_standard_ones_replace_the_synthetic_ones() {
    for target in TargetLanguage::ALL {
        let translation = translate(USER_EABORT, target);
        let label = target.as_str();
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
        assert!(
            code.to_ascii_lowercase().contains("nivel"),
            "{label}: {code}"
        );
        assert!(!code.contains("EConvertError"), "{label}: {code}");
    }
}

#[test]
fn out_of_scope_constructs_report_clear_messages_and_keep_the_rest() {
    for target in TargetLanguage::ALL {
        let translation = translate(OUT_OF_SCOPE, target);
        let warnings = messages(&translation);
        let label = target.as_str();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("EAccesoRaro")
                    && warning.contains("no es una clase de excepción")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("ClassName") && warning.contains("Exception")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("raise sin expresión")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().any(|warning| warning.contains("Abort")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(code.contains("TODO(legacy2modern)"), "{label}: {code}");
    }
}

#[test]
fn raise_statements_translate_to_the_target_throw() {
    let java = code_of(HANDLERS, TargetLanguage::Java);
    assert!(java.contains("throw new"), "{java}");
    let node = code_of(HANDLERS, TargetLanguage::Node);
    assert!(node.contains("throw new"), "{node}");
    let python = code_of(HANDLERS, TargetLanguage::Python);
    assert!(python.contains("raise "), "{python}");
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

fn run_target(code: &str, target: TargetLanguage, root: &Path) -> String {
    let translation = translate(code, target);
    let label = target.as_str();
    let generated = &translation.result.code;
    assert!(
        !generated.contains("TODO(legacy2modern)"),
        "{label}: {generated}"
    );
    let dir = root.join(label);
    let file = dir.join(&translation.result.file_name);
    write(&file, generated);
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

fn equivalent(code: &str, file_name: &str) {
    equivalent_in(code, file_name, &TargetLanguage::ALL);
}

fn equivalent_in(code: &str, file_name: &str, targets: &[TargetLanguage]) {
    let root = std::env::temp_dir().join(format!(
        "migrador-exceptions-equiv-{}-{}",
        file_name.trim_end_matches(".pas"),
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(code, file_name, &root);
    let mut failures = Vec::new();
    for target in targets.iter().copied() {
        let actual = run_target(code, target, &root);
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
#[ignore]
fn finally_semantics_match_fpc_in_every_target() {
    equivalent(FINALLY, "Finalmente.pas");
}

#[test]
#[ignore]
fn try_finally_alone_matches_fpc_in_every_target() {
    equivalent(ONLY_FINALLY, "SoloFinally.pas");
}

#[test]
#[ignore]
fn handlers_dispatch_like_fpc_in_every_target() {
    equivalent(HANDLERS, "Manejadores.pas");
}

#[test]
#[ignore]
fn user_classes_named_like_standard_ones_match_fpc_in_every_target() {
    equivalent(USER_EABORT, "Propia.pas");
}

#[test]
#[ignore]
fn standard_exceptions_and_create_fmt_match_fpc_in_every_target() {
    equivalent(STANDARD, "Estandar.pas");
}
