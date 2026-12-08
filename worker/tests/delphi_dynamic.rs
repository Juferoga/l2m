use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const SCALARS: &str = "{$mode delphi}{$H+}
program Dinamicos;

type
  TEnteros = array of Integer;
  TTextos = array of string;

  TBolsa = class
  public
    Datos: TEnteros;
    procedure Agregar(V: Integer);
    function Suma: Integer;
  end;

procedure TBolsa.Agregar(V: Integer);
begin
  SetLength(Datos, Length(Datos) + 1);
  Datos[High(Datos)] := V;
end;

function TBolsa.Suma: Integer;
var
  I: Integer;
begin
  Result := 0;
  for I := 0 to High(Datos) do
    Result := Result + Datos[I];
end;

function Cuadrados(N: Integer): TEnteros;
var
  I: Integer;
begin
  SetLength(Result, N);
  for I := 0 to N - 1 do
    Result[I] := I * I;
end;

function Total(const A: array of Integer): Integer;
var
  I: Integer;
begin
  Result := 0;
  for I := Low(A) to High(A) do
    Result := Result + A[I];
end;

procedure Marcar(A: TEnteros);
begin
  if Length(A) > 0 then
    A[0] := -1;
end;

procedure Duplicar(var A: TEnteros);
var
  I: Integer;
begin
  for I := 0 to High(A) do
    A[I] := A[I] * 2;
end;

procedure Tocar(A: array of Integer);
begin
  if Length(A) > 0 then
    A[0] := 12345;
end;

function Primero(const T: TTextos): string;
begin
  if Length(T) = 0 then
    Result := '(vacio)'
  else
    Result := T[0];
end;

var
  A, B, C: TEnteros;
  S: TTextos;
  Bolsa: TBolsa;
  I: Integer;
begin
  WriteLn(Length(A), ' ', High(A), ' ', Low(A));
  SetLength(A, 3);
  for I := 0 to High(A) do
    A[I] := I + 1;
  WriteLn(Length(A), ' ', A[0], A[1], A[2]);
  SetLength(A, 5);
  WriteLn(Length(A), ' ', A[2], ' ', A[3], ' ', A[4]);
  SetLength(A, 2);
  WriteLn(Length(A), ' ', A[0], ' ', A[1]);
  SetLength(A, 0);
  WriteLn(Length(A), ' ', High(A));
  A := Cuadrados(5);
  WriteLn(Total(A), ' ', Length(A));
  B := A;
  B[1] := 100;
  WriteLn(A[1], ' ', B[1]);
  SetLength(B, 7);
  B[1] := 7;
  WriteLn(A[1], ' ', B[1], ' ', Length(A), ' ', Length(B), ' ', B[6]);
  C := Copy(A);
  C[2] := 55;
  WriteLn(A[2], ' ', C[2]);
  Marcar(A);
  WriteLn(A[0]);
  Tocar(A);
  WriteLn(A[0]);
  Duplicar(A);
  WriteLn(A[3]);
  WriteLn(Primero(S));
  SetLength(S, 3);
  S[1] := 'uno';
  WriteLn('[', S[0], '][', S[1], '][', S[2], ']');
  SetLength(S, 5);
  S[4] := 'cuatro';
  WriteLn('[', S[2], '][', S[4], '] ', Length(S), ' ', Primero(S));
  Bolsa := TBolsa.Create;
  Bolsa.Agregar(4);
  Bolsa.Agregar(5);
  Bolsa.Agregar(6);
  WriteLn(Bolsa.Suma, ' ', Length(Bolsa.Datos), ' ', Bolsa.Datos[1]);
  Bolsa.Datos[0] := 40;
  WriteLn(Bolsa.Suma);
  Bolsa.Free;
end.
";

const RECORDS: &str = "{$mode delphi}{$H+}
program DinamicosRecords;

type
  TPunto = record
    X, Y: Integer;
  end;
  TPuntos = array of TPunto;

function Crear(N: Integer): TPuntos;
var
  I: Integer;
begin
  SetLength(Result, N);
  for I := 0 to N - 1 do
  begin
    Result[I].X := I;
    Result[I].Y := I * 10;
  end;
end;

function SumaX(const P: TPuntos): Integer;
var
  I: Integer;
begin
  Result := 0;
  for I := 0 to High(P) do
    Result := Result + P[I].X;
end;

procedure Subir(P: TPuntos);
var
  I: Integer;
begin
  for I := 0 to High(P) do
    P[I].Y := P[I].Y + 1;
end;

var
  P, Q: TPuntos;
  Pt: TPunto;
  I: Integer;
begin
  P := Crear(2);
  SetLength(P, 4);
  WriteLn(P[2].X, ' ', P[3].Y, ' ', Length(P));
  P[3].X := 9;
  Pt := P[3];
  Pt.X := 1;
  WriteLn(P[3].X, ' ', Pt.X);
  P[0] := Pt;
  Pt.X := 77;
  WriteLn(P[0].X, ' ', P[1].Y);
  Subir(P);
  WriteLn(P[1].Y, ' ', P[2].Y);
  SetLength(P, 1);
  WriteLn(Length(P), ' ', P[0].X, ' ', SumaX(P));
  Q := P;
  Q[0].X := 5;
  WriteLn(P[0].X);
  SetLength(Q, 3);
  Q[2].X := 3;
  WriteLn(Length(P), ' ', Length(Q), ' ', Q[2].X, ' ', Q[1].X, ' ', Q[0].X);
  Q[0].X := 6;
  WriteLn(P[0].X, ' ', Q[0].X);
  Q := Copy(P);
  Q[0].Y := 321;
  WriteLn(P[0].Y, ' ', Q[0].Y);
  for I := 0 to High(Q) do
    WriteLn(Q[I].X, ' ', Q[I].Y);
end.
";

const EDGES: &str = "{$mode delphi}{$H+}
program Bordes;

type
  TReales = array of Double;
  TBanderas = array of Boolean;
  TLargos = array of Int64;
  TEnteros = array of Integer;

  TNodo = class
  public
    Valor: Integer;
    constructor Create(V: Integer);
  end;
  TNodos = array of TNodo;

  TRegistro = record
    Nombre: string;
    Notas: TEnteros;
  end;

  TCaja = class
  public
    Items: TNodos;
    procedure Poner(N: TNodo);
    function Suma: Integer;
  end;

constructor TNodo.Create(V: Integer);
begin
  Valor := V;
end;

procedure TCaja.Poner(N: TNodo);
begin
  SetLength(Items, Length(Items) + 1);
  Items[High(Items)] := N;
end;

function TCaja.Suma: Integer;
var
  I: Integer;
begin
  Result := 0;
  I := 0;
  while I < Length(Items) do
  begin
    Result := Result + Items[I].Valor;
    Inc(I);
  end;
end;

function Crear(N: Integer): TEnteros;
var
  I: Integer;
begin
  SetLength(Result, N);
  for I := 0 to N - 1 do
    Result[I] := (I + 1) * 3;
end;

function Vacio: TEnteros;
begin
  Result := nil;
end;

function Doble(const A: array of Integer): TEnteros;
var
  I: Integer;
begin
  SetLength(Result, Length(A));
  for I := Low(A) to High(A) do
    Result[I] := A[I] * 2;
end;

var
  R: TReales;
  F: TBanderas;
  L: TLargos;
  Caja: TCaja;
  E, E2: TEnteros;
  Reg: TRegistro;
  Otro: TRegistro;
begin
  SetLength(R, 3);
  R[0] := 1.5;
  R[2] := R[0] * 2;
  WriteLn(R[0]:0:2, ' ', R[1]:0:2, ' ', R[2]:0:2);
  SetLength(F, 2);
  F[1] := True;
  WriteLn(F[0], ' ', F[1]);
  SetLength(L, 2);
  L[0] := 3000000000;
  L[1] := L[0] + 1;
  WriteLn(L[0], ' ', L[1]);
  Caja := TCaja.Create;
  Caja.Poner(TNodo.Create(5));
  Caja.Poner(TNodo.Create(7));
  WriteLn(Caja.Suma, ' ', Length(Caja.Items));
  Caja.Items[0].Valor := 50;
  WriteLn(Caja.Suma, ' ', Caja.Items[1].Valor);
  WriteLn(Crear(4)[2], ' ', Length(Crear(6)));
  E := Vacio;
  WriteLn(Length(E));
  E := Doble([1, 2, 3]);
  WriteLn(E[0], E[1], E[2]);
  E2 := Doble(E);
  WriteLn(E2[2]);
  Inc(E[0], 10);
  Dec(E[1]);
  WriteLn(E[0], ' ', E[1]);
  E[2] := E[2] + E[0] * 2;
  WriteLn(E[2]);
  E := nil;
  WriteLn(Length(E));
  E := [4, 5];
  WriteLn(Length(E), ' ', E[1]);
  if Length(E2) > 2 then
    WriteLn('grande');
  SetLength(Reg.Notas, 2);
  Reg.Notas[1] := 9;
  Reg.Nombre := 'x';
  Otro := Reg;
  Otro.Notas[0] := 4;
  WriteLn(Reg.Nombre, Length(Reg.Notas), Reg.Notas[1], Reg.Notas[0]);
  E[High(E)] := E[Low(E)];
  WriteLn(E[1]);
  Caja.Free;
end.
";

const GROWING: &str = "{$mode delphi}{$H+}
program Crecer;

type
  TEnteros = array of Integer;

procedure Anadir(var A: TEnteros; V: Integer);
begin
  SetLength(A, Length(A) + 1);
  A[High(A)] := V;
end;

procedure Reiniciar(var A: TEnteros; N: Integer);
begin
  SetLength(A, N);
end;

procedure Sube(var X: Integer);
begin
  X := X + 1;
end;

var
  L: TEnteros;
  I: Integer;
begin
  Anadir(L, 3);
  Anadir(L, 4);
  Anadir(L, 5);
  for I := 0 to High(L) do
    WriteLn(L[I]);
  Reiniciar(L, 1);
  WriteLn(Length(L), ' ', L[0]);
  Sube(L[0]);
  WriteLn(L[0]);
end.
";

const NESTED: &str = "program Anidados;
type
  TMatriz = array of array of Integer;
var
  M: TMatriz;
  V: array of Integer;
begin
  SetLength(V, 2);
  V[0] := 1;
  WriteLn(V[0]);
  SetLength(M, 2);
end.
";

const LITERAL: &str = "{$mode delphi}{$H+}
program Literal;
type
  TEnteros = array of Integer;
function Total(const A: array of Integer): Integer;
var
  I: Integer;
begin
  Result := 0;
  for I := 0 to High(A) do
    Result := Result + A[I];
end;
begin
  WriteLn(Total([1, 2, 3]));
end.
";

const NIL_COMPARE: &str = "{$mode delphi}{$H+}
program Vacios;
type
  TEnteros = array of Integer;
var
  A: TEnteros;
begin
  SetLength(A, 0);
  if A = nil then
    WriteLn('vacio');
  if A <> nil then
    WriteLn('lleno');
  if nil = A then
    WriteLn('al reves');
end.
";

const REFERENCE_COMPARE: &str = "{$mode delphi}{$H+}
program Referencias;
type
  TEnteros = array of Integer;
var
  A, B: TEnteros;
begin
  SetLength(A, 1);
  B := A;
  if A = B then
    WriteLn('iguales');
  WriteLn('fin');
end.
";

const REFERENCE_DIFFERENT: &str = "{$mode delphi}{$H+}
program Referencias;
type
  TEnteros = array of Integer;
var
  A, B: TEnteros;
begin
  SetLength(A, 1);
  if A <> B then
    WriteLn('distintos');
  WriteLn('fin');
end.
";

const NIL_EQUIVALENCE: &str = "{$mode delphi}{$H+}
program Nulos;

type
  TEnteros = array of Integer;

function EsVacio(const A: TEnteros): Boolean;
begin
  Result := A = nil;
end;

function HayDatos(const A: TEnteros): Boolean;
begin
  Result := A <> nil;
end;

procedure Mostrar(const A: TEnteros);
begin
  if A = nil then
    WriteLn('nil')
  else
    WriteLn('con ', Length(A));
  if A <> nil then
    WriteLn('lleno')
  else
    WriteLn('vacio');
  WriteLn(EsVacio(A), ' ', HayDatos(A));
end;

var
  A: TEnteros;
begin
  Mostrar(A);
  if A = nil then
    WriteLn('inicial nil');
  SetLength(A, 0);
  Mostrar(A);
  SetLength(A, 3);
  Mostrar(A);
  if A <> nil then
    WriteLn('tres');
  SetLength(A, 1);
  Mostrar(A);
  SetLength(A, 0);
  Mostrar(A);
  if A = nil then
    WriteLn('reducido nil');
  A := nil;
  Mostrar(A);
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
fn supported_dynamic_arrays_translate_without_todo_in_every_target() {
    for source in [SCALARS, RECORDS, GROWING, EDGES] {
        for target in TargetLanguage::ALL {
            let translation = translate(source, target);
            let label = target.as_str();
            let code = &translation.result.code;
            assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
            let warnings = messages(&translation);
            assert!(
                warnings
                    .iter()
                    .all(|warning| !warning.contains("arreglos dinámicos")
                        && !warning.starts_with("DELPHI-UNKNOWN")),
                "{label}: {warnings:?}"
            );
            assert!(
                (translation.metrics.coverage - 1.0).abs() < f64::EPSILON,
                "{label} cobertura {}\n{warnings:?}",
                translation.metrics.coverage
            );
        }
    }
}

#[test]
fn array_of_array_reports_a_clear_message_and_keeps_the_rest() {
    for target in TargetLanguage::ALL {
        let translation = translate(NESTED, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("arreglos dinámicos de arreglos no se traducen")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(code.contains("TODO(legacy2modern)"), "{label}: {code}");
        let shown = match target {
            TargetLanguage::Python => "v[0]",
            TargetLanguage::Go => "v[0]",
            TargetLanguage::Rust => "v.borrow()[0]",
            TargetLanguage::Java => "v[0]",
            TargetLanguage::Node => "v[0]",
        };
        assert!(code.contains(shown), "{label}: {shown}\n{code}");
    }
}

#[test]
fn dynamic_arrays_use_the_native_sequence_of_each_target() {
    let expectations = [
        (
            TargetLanguage::Java,
            ["int[] a", "a.length", "a[i] = ", "String[] s"],
        ),
        (
            TargetLanguage::Node,
            ["let a = ", "a.length", "a[i] = ", "let s = "],
        ),
        (
            TargetLanguage::Python,
            ["a = ", "len(a)", "a[i] = ", "s = "],
        ),
        (
            TargetLanguage::Go,
            ["var a []int", "len(a)", "a[i] = ", "var s []string"],
        ),
        (
            TargetLanguage::Rust,
            [
                "Rc<RefCell<Vec<i64>>>",
                "a.borrow().len()",
                "a.borrow_mut()[",
                "Rc<RefCell<Vec<String>>>",
            ],
        ),
    ];
    for (target, expected) in expectations {
        let code = code_of(SCALARS, target);
        for needle in expected {
            assert!(
                code.contains(needle),
                "{}: {needle}\n{code}",
                target.as_str()
            );
        }
    }
}

#[test]
fn set_length_rebuilds_the_variable_instead_of_resizing_in_place() {
    let expectations = [
        (TargetLanguage::Java, "a = resizeIntegerArray(a, 3);"),
        (TargetLanguage::Node, "a = resizeIntegerArray(a, 3);"),
        (TargetLanguage::Python, "a = resize_integer_array(a, 3)"),
        (TargetLanguage::Go, "a = resizeIntegerArray(a, 3)"),
        (
            TargetLanguage::Rust,
            "Self::resize_integer_array(self.a.clone(), 3);",
        ),
    ];
    for (target, expected) in expectations {
        let code = code_of(SCALARS, target);
        assert!(
            code.contains(expected),
            "{}: {expected}\n{code}",
            target.as_str()
        );
    }
}

#[test]
fn assignment_shares_the_reference_and_copy_makes_an_independent_array() {
    let python = code_of(SCALARS, TargetLanguage::Python);
    assert!(python.contains("b = a\n"), "{python}");
    assert!(python.contains("c = copy_integer_array(a)"), "{python}");
    let java = code_of(SCALARS, TargetLanguage::Java);
    assert!(java.contains("b = a;"), "{java}");
    let rust = code_of(SCALARS, TargetLanguage::Rust);
    assert!(rust.contains("self.b = self.a.clone();"), "{rust}");
}

#[test]
fn open_array_value_parameters_receive_a_copy_and_const_ones_do_not() {
    let python = code_of(SCALARS, TargetLanguage::Python);
    assert!(python.contains("tocar(copy_integer_array(a))"), "{python}");
    assert!(python.contains("total(a)"), "{python}");
    assert!(python.contains("marcar(a)"), "{python}");
}

#[test]
fn record_elements_get_their_own_instance_when_the_array_grows() {
    let python = code_of(RECORDS, TargetLanguage::Python);
    assert!(python.contains("Punto()"), "{python}");
    assert!(python.contains("assign_from("), "{python}");
    let java = code_of(RECORDS, TargetLanguage::Java);
    assert!(java.contains("Punto::new"), "{java}");
    assert!(java.contains(".assignFrom("), "{java}");
    let rust = code_of(RECORDS, TargetLanguage::Rust);
    assert!(rust.contains("Punto::new_punto()"), "{rust}");
}

#[test]
fn var_parameters_of_dynamic_arrays_are_references_only_in_rust() {
    let rust = code_of(GROWING, TargetLanguage::Rust);
    assert!(
        rust.contains("fn anadir(a: &mut Rc<RefCell<Vec<i64>>>"),
        "{rust}"
    );
    assert!(rust.contains("*a = value;"), "{rust}");
}

#[test]
fn array_literals_passed_to_open_array_parameters_build_the_array() {
    for target in TargetLanguage::ALL {
        let translation = translate(LITERAL, target);
        let label = target.as_str();
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
    }
}

#[test]
fn comparing_a_dynamic_array_with_nil_becomes_a_length_check() {
    let forbidden = ["null", "None", "nil", "== None"];
    for target in TargetLanguage::ALL {
        let translation = translate(NIL_COMPARE, target);
        let label = target.as_str();
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{label}: {warnings:?}");
        for line in code.lines().filter(|line| {
            let line = line.trim_start();
            line.starts_with("if ") || line.starts_with("if(") || line.starts_with("elif ")
        }) {
            for word in forbidden {
                assert!(!line.contains(word), "{label}: {word} en {line}\n{code}");
            }
        }
    }
}

#[test]
fn nil_comparison_uses_the_length_of_the_array_in_each_target() {
    let expectations = [
        (TargetLanguage::Java, "a.length == 0", "a.length != 0"),
        (TargetLanguage::Node, "a.length === 0", "a.length !== 0"),
        (TargetLanguage::Python, "len(a) == 0", "len(a) != 0"),
        (TargetLanguage::Go, "len(a) == 0", "len(a) != 0"),
        (
            TargetLanguage::Rust,
            "(self.a.borrow().len() as i64) == 0",
            "(self.a.borrow().len() as i64) != 0",
        ),
    ];
    for (target, equal, different) in expectations {
        let code = code_of(NIL_COMPARE, target);
        let label = target.as_str();
        assert!(code.contains(equal), "{label}: {equal}\n{code}");
        assert!(code.contains(different), "{label}: {different}\n{code}");
    }
}

#[test]
fn comparing_two_dynamic_arrays_reports_a_clear_message_and_keeps_the_rest() {
    for source in [REFERENCE_COMPARE, REFERENCE_DIFFERENT] {
        for target in TargetLanguage::ALL {
            let translation = translate(source, target);
            let label = target.as_str();
            let warnings = messages(&translation);
            assert!(
                warnings.iter().any(|warning| warning.contains(
                    "Los arreglos dinámicos no se comparan con = ni <>; compare Length o sus elementos"
                )),
                "{label}: {warnings:?}"
            );
            let code = &translation.result.code;
            assert!(code.contains("TODO(legacy2modern)"), "{label}: {code}");
            assert!(code.contains("fin"), "{label}: {code}");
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
        "migrador-records-equiv-{}-{}",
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
fn dynamic_arrays_of_scalars_and_strings_match_fpc_in_every_target() {
    equivalent(SCALARS, "Dinamicos.pas");
}

#[test]
#[ignore]
fn dynamic_arrays_of_records_match_fpc_in_every_target() {
    equivalent(RECORDS, "DinamicosRecords.pas");
}

#[test]
#[ignore]
fn edge_shapes_of_dynamic_arrays_match_fpc_in_every_target() {
    equivalent(EDGES, "Bordes.pas");
}

#[test]
#[ignore]
fn set_length_through_var_parameters_matches_fpc_in_rust() {
    equivalent_in(GROWING, "Crecer.pas", &[TargetLanguage::Rust]);
}

#[test]
#[ignore]
fn comparing_dynamic_arrays_with_nil_matches_fpc_in_every_target() {
    equivalent(NIL_EQUIVALENCE, "Nulos.pas");
}

#[test]
#[ignore]
fn array_literals_match_fpc_in_every_target() {
    equivalent(LITERAL, "Literal.pas");
}
