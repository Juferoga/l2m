use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const BASIC: &str = "{$mode delphi}{$H+}
program Registros;

type
  TPunto = record
    X, Y: Integer;
  end;

  TLinea = record
    Desde, Hasta: TPunto;
    Nombre: string;
  end;

  TVector = record
    DX, DY: Integer;
    procedure Escalar(K: Integer);
    function Largo2: Integer;
  end;

  TPar = record
    A, B: Integer;
    constructor Create(AA, BB: Integer);
  end;

  TCaja = class
  public
    Origen: TPunto;
    Cantidad: Integer;
    procedure Mover(DX: Integer);
  end;

procedure TVector.Escalar(K: Integer);
begin
  DX := DX * K;
  DY := DY * K;
end;

function TVector.Largo2: Integer;
begin
  Result := DX * DX + DY * DY;
end;

constructor TPar.Create(AA, BB: Integer);
begin
  A := AA;
  B := BB;
end;

procedure TCaja.Mover(DX: Integer);
begin
  Origen.X := Origen.X + DX;
end;

function Sumar(P: TPunto): Integer;
begin
  P.X := P.X + 100;
  Result := P.X + P.Y;
end;

procedure Mover(var P: TPunto; DX: Integer);
begin
  P.X := P.X + DX;
end;

procedure Reemplazar(var P: TPunto; const Q: TPunto);
begin
  P := Q;
end;

function Crear(AX, AY: Integer): TPunto;
begin
  Result.X := AX;
  Result.Y := AY;
end;

function Medio(const L: TLinea): TPunto;
begin
  Result.X := (L.Desde.X + L.Hasta.X) div 2;
  Result.Y := (L.Desde.Y + L.Hasta.Y) div 2;
end;

function Elegir(Primero: Boolean; const P, Q: TPunto): TPunto;
begin
  if Primero then
    Exit(P);
  Exit(Q);
end;

var
  A, B: TPunto;
  L, M: TLinea;
  V: TVector;
  R: TPar;
  Lista: array[0..2] of TPunto;
  C: TCaja;
  I: Integer;
begin
  A.X := 1;
  A.Y := 2;
  B := A;
  B.X := 10;
  WriteLn(A.X, ' ', B.X);
  WriteLn(Sumar(A), ' ', A.X);
  Mover(A, 5);
  WriteLn(A.X);
  Reemplazar(B, A);
  A.Y := 99;
  WriteLn(B.X, ' ', B.Y);
  L.Desde := A;
  L.Hasta := Crear(20, 40);
  L.Nombre := 'linea';
  M := L;
  M.Desde.X := -1;
  M.Nombre := 'copia';
  WriteLn(L.Desde.X, ' ', M.Desde.X, ' ', L.Nombre, ' ', M.Nombre);
  B := Medio(L);
  WriteLn(B.X, ' ', B.Y);
  V.DX := 3;
  V.DY := 4;
  V.Escalar(2);
  WriteLn(V.Largo2);
  R := TPar.Create(3, 4);
  WriteLn(R.A + R.B);
  for I := 0 to 2 do
  begin
    Lista[I].X := I;
    Lista[I].Y := I * I;
  end;
  Lista[1] := Lista[2];
  Lista[2].X := 50;
  WriteLn(Lista[1].X, ' ', Lista[1].Y, ' ', Lista[2].X);
  C := TCaja.Create;
  C.Origen := A;
  A.X := 0;
  C.Mover(4);
  WriteLn(C.Origen.X, ' ', A.X);
  B := Elegir(True, A, Crear(7, 8));
  B.X := B.X + 1;
  WriteLn(B.X, ' ', A.X);
  B := Elegir(False, A, Crear(7, 8));
  WriteLn(B.X, ' ', B.Y);
  C.Free;
end.
";

const EDGES: &str = "{$mode delphi}{$H+}
program Bordes;

type
  TMedida = record
    Valor: Double;
    Unidad: string;
    Activa: Boolean;
    Cuenta: Integer;
    procedure Sumar(const Otra: TMedida);
    function Doble: TMedida;
  end;

  TCuadro = record
    Arriba, Abajo: TMedida;
    Titulo: string;
  end;

  TBase = class
  public
    Marca: TMedida;
    Total: Integer;
    constructor Create;
    procedure Fijar(const M: TMedida);
    function Leer: TMedida;
  end;

  THijo = class(TBase)
  public
    Extra: TCuadro;
    constructor Create(N: Integer);
  end;

  TDueno = class
  private
    FMedida: TMedida;
  public
    property Medida: TMedida read FMedida write FMedida;
  end;

procedure TMedida.Sumar(const Otra: TMedida);
begin
  Valor := Valor + Otra.Valor;
  Cuenta := Cuenta + Otra.Cuenta;
  if Otra.Activa then
    Activa := True;
end;

function TMedida.Doble: TMedida;
begin
  Result := Self;
  Result.Valor := Valor * 2;
  Result.Cuenta := Cuenta * 2;
end;

constructor TBase.Create;
begin
  Total := 1;
end;

procedure TBase.Fijar(const M: TMedida);
begin
  Marca := M;
  Total := Total + 1;
end;

function TBase.Leer: TMedida;
begin
  Result := Marca;
end;

constructor THijo.Create(N: Integer);
begin
  Total := N;
end;

function Nueva(V: Double; const U: string): TMedida;
begin
  Result.Valor := V;
  Result.Unidad := U;
  Result.Activa := V > 1;
  Result.Cuenta := 1;
end;

function Fusionar(A, B: TMedida): TMedida;
begin
  A.Sumar(B);
  A.Unidad := A.Unidad + '+' + B.Unidad;
  Result := A;
end;

procedure Salida(out M: TMedida; V: Double);
begin
  M := Nueva(V, 'out');
end;

procedure Local;
var
  L: TMedida;
  Todas: array[0..1] of TMedida;
  I: Integer;
begin
  L.Valor := 0.5;
  L.Unidad := 'loc';
  L.Activa := False;
  L.Cuenta := 0;
  for I := 0 to 1 do
    Todas[I] := Nueva(I + 1, 'x');
  Todas[0].Sumar(Todas[1]);
  L := Todas[0];
  Todas[0].Valor := 100;
  WriteLn(L.Valor:0:1, ' ', Todas[0].Valor:0:1, ' ', L.Cuenta);
end;

function Cadena(N: Integer; const M: TMedida): TMedida;
begin
  if N = 0 then
    Exit(M);
  Result := Cadena(N - 1, M.Doble);
end;

var
  G, H: TMedida;
  Q: TCuadro;
  T: TCuadro;
  Obj: TBase;
  Hijo: THijo;
  D: TDueno;
  Fila: array[0..2] of TCuadro;
begin
  WriteLn(G.Valor:0:1, '[', G.Unidad, ']', G.Cuenta, G.Activa);
  G := Nueva(2.5, 'kg');
  H := G.Doble;
  H.Sumar(G);
  WriteLn(G.Valor:0:1, ' ', H.Valor:0:1, ' ', H.Cuenta, ' ', H.Activa);
  H := H;
  WriteLn(H.Valor:0:1);
  Q.Arriba := G;
  Q.Abajo := Q.Arriba;
  Q.Abajo.Valor := 9;
  Q.Titulo := 'q';
  T := Q;
  T.Arriba.Unidad := 'mod';
  WriteLn(Q.Arriba.Unidad, ' ', T.Arriba.Unidad, ' ', Q.Abajo.Valor:0:1, ' ', T.Abajo.Valor:0:1);
  WriteLn(Fusionar(G, H).Unidad, ' ', G.Unidad, ' ', Fusionar(Nueva(1, 'a'), Nueva(2, 'b')).Valor:0:1);
  Salida(H, 4);
  WriteLn(H.Unidad, ' ', H.Valor:0:1);
  Obj := TBase.Create;
  WriteLn(Obj.Marca.Cuenta, ' ', Obj.Marca.Unidad, '|', Obj.Total);
  Obj.Fijar(G);
  G.Valor := 0;
  WriteLn(Obj.Marca.Valor:0:1, ' ', Obj.Leer.Valor:0:1, ' ', Obj.Total);
  Obj.Leer.Sumar(G);
  H := Obj.Leer;
  H.Valor := 77;
  WriteLn(Obj.Marca.Valor:0:1, ' ', H.Valor:0:1);
  Hijo := THijo.Create(5);
  Hijo.Extra.Arriba := Nueva(3, 'h');
  Hijo.Extra.Abajo.Cuenta := 8;
  Hijo.Fijar(Hijo.Extra.Arriba);
  Q := Hijo.Extra;
  WriteLn(Hijo.Total, ' ', Hijo.Marca.Unidad, ' ', Q.Abajo.Cuenta, ' ', Q.Arriba.Unidad);
  D := TDueno.Create;
  D.Medida := G;
  G.Cuenta := 50;
  WriteLn(D.Medida.Cuenta, ' ', G.Cuenta);
  H := D.Medida;
  H.Cuenta := 51;
  WriteLn(D.Medida.Cuenta, ' ', H.Cuenta);
  Fila[1].Titulo := 'f1';
  Fila[1].Arriba := G;
  Fila[2] := Fila[1];
  Fila[2].Titulo := 'f2';
  Fila[2].Arriba.Cuenta := 60;
  WriteLn(Fila[1].Titulo, ' ', Fila[2].Titulo, ' ', Fila[1].Arriba.Cuenta, ' ', Fila[2].Arriba.Cuenta);
  Local;
  WriteLn(Cadena(3, Nueva(1, 'c')).Valor:0:1, ' ', Nueva(8, 'z').Cuenta);
  Obj.Free;
  Hijo.Free;
  D.Free;
end.
";

const EXTRAS: &str = "{$mode delphi}{$H+}
program Extras;

uses
  SysUtils;

type
  TVacio = record
  end;

  TCompacto = packed record
    A: Byte;
    B: Word;
  end;

  TAlias = TCompacto;

  TFicha = record
    Etiqueta: string;
    Peso: Integer
  end;

  TEstante = class
  private
    FFicha: TFicha;
    procedure SetFicha(const Value: TFicha);
  public
    property Ficha: TFicha read FFicha write SetFicha;
    procedure Poner(F: TFicha; var Salida: TFicha);
  end;

procedure TEstante.SetFicha(const Value: TFicha);
begin
  FFicha := Value;
  FFicha.Peso := FFicha.Peso + 1;
end;

procedure TEstante.Poner(F: TFicha; var Salida: TFicha);
begin
  F.Peso := F.Peso + 10;
  Salida := F;
end;

procedure Intercambiar(var A, B: TFicha);
var
  T: TFicha;
begin
  T := A;
  A := B;
  B := T;
end;

function Mayor(const A, B: TFicha): TFicha;
begin
  if A.Peso >= B.Peso then
    Result := A
  else
    Result := B;
end;

var
  V1, V2: TVacio;
  C1: TCompacto;
  C2: TAlias;
  F1, F2, F3: TFicha;
  E: TEstante;
  Lista: array[1..3] of TFicha;
  I: Integer;
begin
  V1 := V2;
  C1.A := 200;
  C1.B := 3000;
  C2 := C1;
  C2.A := 1;
  WriteLn(C1.A, ' ', C2.A, ' ', C2.B);
  F1.Etiqueta := 'uno';
  F1.Peso := 1;
  F2.Etiqueta := 'dos';
  F2.Peso := 2;
  Intercambiar(F1, F2);
  WriteLn(F1.Etiqueta, ' ', F2.Etiqueta);
  F3 := Mayor(F1, F2);
  F3.Peso := 99;
  WriteLn(F1.Peso, ' ', F2.Peso, ' ', F3.Peso);
  E := TEstante.Create;
  E.Ficha := F1;
  F1.Peso := 5;
  E.Poner(F1, F3);
  WriteLn(E.Ficha.Peso, ' ', F1.Peso, ' ', F3.Peso);
  for I := 1 to 3 do
  begin
    Lista[I].Etiqueta := 'e' + IntToStr(I);
    Lista[I].Peso := I * 10;
  end;
  Intercambiar(Lista[1], Lista[3]);
  WriteLn(Lista[1].Etiqueta, ' ', Lista[3].Etiqueta, ' ', Lista[2].Peso);
  Intercambiar(F1, Lista[2]);
  WriteLn(F1.Etiqueta, ' ', Lista[2].Etiqueta);
  E.Free;
end.
";

const UNSUPPORTED: &str = "program NoSoportados;
type
  TConArreglo = record
    Datos: array[0..2] of Integer;
    N: Integer;
  end;
  TPar<T> = record
    A, B: T;
  end;
  TSuma = record
    X: Integer;
    class operator Add(A, B: TSuma): TSuma;
  end;
  TPunto = record
    X, Y: Integer;
  end;
var
  C: TConArreglo;
  S: TSuma;
  P: TPunto;
begin
  C.N := 3;
  C.Datos[1] := 4;
  S.X := 1;
  P.X := C.N;
  WriteLn(P.X);
end.
";

const VARIANT: &str = "program Variantes;
type
  TDato = record
    Tipo: Integer;
    case Boolean of
      True: (Entero: Integer);
      False: (Real: Double);
  end;
  TPunto = record
    X, Y: Integer;
  end;
var
  P: TPunto;
begin
  P.X := 1;
  WriteLn(P.X);
end.
";

const COMPARISON: &str = "program Comparar;
type
  TPunto = record
    X, Y: Integer;
  end;
var
  A, B: TPunto;
begin
  A.X := 1;
  B.X := 1;
  if A = B then
    WriteLn('iguales');
end.
";

const SIMPLE: &str = "program Simple;
type
  TPunto = record
    X, Y: Integer;
  end;

procedure Mover(var P: TPunto);
begin
  P.X := P.X + 1;
end;

function Doble(P: TPunto): Integer;
begin
  Result := P.X * 2;
end;

var
  A, B: TPunto;
begin
  A.X := 4;
  B := A;
  Mover(B);
  WriteLn(Doble(A), ' ', B.X);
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
fn supported_records_translate_without_todo_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(BASIC, target);
        let label = target.as_str();
        let code = &translation.result.code;
        assert!(!code.contains("TODO(legacy2modern)"), "{label}: {code}");
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("es un record")
                    && !warning.contains("no se traduce")
                    && !warning.starts_with("DELPHI-CLASS")),
            "{label}: {warnings:?}"
        );
        assert!(
            (translation.metrics.coverage - 1.0).abs() < f64::EPSILON,
            "{label} cobertura {}",
            translation.metrics.coverage
        );
    }
}

#[test]
fn var_parameters_of_record_type_are_shared_not_copied() {
    for target in TargetLanguage::ALL {
        let translation = translate(SIMPLE, target);
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.starts_with("DELPHI-VAR-PARAM")),
            "{}: {warnings:?}",
            target.as_str()
        );
    }
}

#[test]
fn variant_record_reports_a_clear_message() {
    for target in TargetLanguage::ALL {
        let translation = translate(VARIANT, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings.iter().any(|warning| warning
                .contains("records con partes variantes (case) no se traducen")
                && warning.contains("TDato")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings.iter().all(|warning| !warning.contains("TPunto")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(code.contains("DELPHI-CLASS TDato"), "{label}: {code}");
    }
}

#[test]
fn record_comparison_is_reported_instead_of_comparing_references() {
    for target in TargetLanguage::ALL {
        let translation = translate(COMPARISON, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("no se comparan")),
            "{label}: {warnings:?}"
        );
    }
}

#[test]
fn records_are_value_types_in_the_generated_code() {
    let expectations = [
        (
            TargetLanguage::Java,
            ["class Punto", "new Punto()", ".assignFrom(", ".valueCopy()"],
        ),
        (
            TargetLanguage::Node,
            ["class Punto", "new Punto()", ".assignFrom(", ".valueCopy()"],
        ),
        (
            TargetLanguage::Python,
            ["class Punto:", "Punto()", ".assign_from(", ".value_copy()"],
        ),
        (
            TargetLanguage::Go,
            [
                "type Punto struct",
                "newPunto()",
                ".assignFrom(",
                ".valueCopy()",
            ],
        ),
        (
            TargetLanguage::Rust,
            [
                "struct Punto",
                "new_punto()",
                "punto_assign_from(",
                "punto_value_copy(",
            ],
        ),
    ];
    for (target, expected) in expectations {
        let code = translate(SIMPLE, target).result.code;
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
fn assignment_copies_the_contents_instead_of_sharing_the_reference() {
    let python = translate(SIMPLE, TargetLanguage::Python).result.code;
    assert!(!python.contains("b = a\n"), "{python}");
    assert!(python.contains("b.assign_from(a)"), "{python}");
    let java = translate(SIMPLE, TargetLanguage::Java).result.code;
    assert!(!java.contains("b = a;"), "{java}");
    assert!(java.contains("b.assignFrom(a)"), "{java}");
}

#[test]
fn by_value_arguments_are_copied_and_temporaries_are_not() {
    let java = translate(BASIC, TargetLanguage::Java).result.code;
    assert!(java.contains("sumar(a.valueCopy())"), "{java}");
    assert!(!java.contains("crear(20, 40).valueCopy()"), "{java}");
    assert!(java.contains("reemplazar(b, a)"), "{java}");
    assert!(java.contains("mover(a, 5)"), "{java}");
}

#[test]
fn unsupported_record_shapes_degrade_to_todo_without_hiding_the_rest() {
    for target in TargetLanguage::ALL {
        let translation = translate(UNSUPPORTED, target);
        let label = target.as_str();
        let warnings = messages(&translation);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("Datos: los campos de tipo arreglo no se traducen")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("La declaración record TPar no se traduce")),
            "{label}: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("La declaración record TSuma no se traduce")),
            "{label}: {warnings:?}"
        );
        let code = &translation.result.code;
        assert!(code.contains("DELPHI-CLASS TSuma"), "{label}: {code}");
        assert!(!code.contains("DELPHI-CLASS TPunto"), "{label}: {code}");
        assert!(!code.contains("DELPHI-CLASS P.X"), "{label}: {code}");
    }
}

#[test]
fn record_var_parameters_are_plain_references_in_rust() {
    let code = translate(SIMPLE, TargetLanguage::Rust).result.code;
    assert!(!code.contains("&mut Option<Rc<RefCell<Punto>>>"), "{code}");
    assert!(
        code.contains("fn mover(p: Option<Rc<RefCell<Punto>>>)"),
        "{code}"
    );
}

#[test]
fn record_defaults_create_independent_instances() {
    let expectations = [
        (TargetLanguage::Java, "Stream.generate(Punto::new).limit(3)"),
        (TargetLanguage::Python, "[Punto() for _ in range(3)]"),
        (
            TargetLanguage::Node,
            "Array.from({ length: 3 }, () => new Punto())",
        ),
        (TargetLanguage::Go, "lista[i] = newPunto()"),
        (
            TargetLanguage::Rust,
            "std::array::from_fn(|_| Punto::new_punto())",
        ),
    ];
    let code = "program Arreglos;
type
  TPunto = record
    X, Y: Integer;
  end;
var
  Lista: array[0..2] of TPunto;
begin
  Lista[1].X := 5;
  Lista[2] := Lista[1];
  WriteLn(Lista[2].X);
end.
";
    for (target, expected) in expectations {
        let generated = translate(code, target).result.code;
        assert!(
            generated.contains(expected),
            "{}: {expected}\n{generated}",
            target.as_str()
        );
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
    let root = std::env::temp_dir().join(format!(
        "migrador-records-equiv-{}-{}",
        file_name.trim_end_matches(".pas"),
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(code, file_name, &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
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
fn records_behave_as_values_like_fpc_in_every_target() {
    equivalent(BASIC, "Registros.pas");
}

#[test]
#[ignore]
fn nested_records_fields_and_results_match_fpc_in_every_target() {
    equivalent(EDGES, "Bordes.pas");
}

#[test]
#[ignore]
fn empty_packed_aliased_and_property_records_match_fpc_in_every_target() {
    equivalent(EXTRAS, "Extras.pas");
}
