use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const HIERARCHY: &str = "{$mode delphi}{$H+}
program Herencia;

uses
  SysUtils;

type
  TFigura = class
  private
    FNombre: string;
    FCuenta: Integer;
    procedure SetNombre(const Valor: string); virtual;
  public
    const Lados = 0;
    class var Creadas: Integer;
    constructor Create(const Nombre: string); overload;
    function Area: Double; virtual; abstract;
    function Describir: string; virtual;
    procedure Contar; virtual;
    function Escala(F: Integer): Integer; overload;
    function Escala(F: Integer; G: Integer): Integer; overload;
    function Escala(const S: string): string; overload;
    function Mezcla(A: Integer): string; overload;
    function Mezcla(A: Double): string; overload;
    class function Unidad: string;
    class function Doble(X: Integer): Integer; static;
    class function Prefijo(const S: string): string;
    class procedure Registrar(N: Integer);
    property Nombre: string read FNombre write SetNombre;
    property Cuenta: Integer read FCuenta;
  end;

  TRectangulo = class(TFigura)
  private
    FAncho, FAlto: Double;
    procedure SetNombre(const Valor: string); override;
  public
    const Lados = 4;
    constructor Create(Ancho, Alto: Double);
    function Area: Double; override;
    function Describir: string; override;
    procedure Contar; override;
  end;

  TCuadrado = class(TRectangulo)
  public
    constructor Create(Lado: Double);
    function Describir: string; override;
    procedure Contar; override;
    function Original: string;
    procedure Renombrar(const Valor: string);
  end;

constructor TFigura.Create(const Nombre: string);
begin
  inherited Create;
  FNombre := Nombre;
  FCuenta := 0;
end;

procedure TFigura.SetNombre(const Valor: string);
begin
  FNombre := Valor;
end;

function TFigura.Describir: string;
begin
  Result := FNombre + ' en ' + Unidad + ' lados ' + IntToStr(Lados);
end;

procedure TFigura.Contar;
begin
  FCuenta := FCuenta + 1;
  Registrar(1);
end;

function TFigura.Escala(F: Integer): Integer;
begin
  Result := F * 10;
end;

function TFigura.Escala(F: Integer; G: Integer): Integer;
begin
  Result := Escala(F) + G;
end;

function TFigura.Escala(const S: string): string;
begin
  Result := S + S;
end;

function TFigura.Mezcla(A: Integer): string;
begin
  Result := 'entero ' + IntToStr(A);
end;

function TFigura.Mezcla(A: Double): string;
begin
  if A > 2 then
    Result := 'real grande'
  else
    Result := 'real';
end;

class function TFigura.Unidad: string;
begin
  Result := Prefijo('m');
end;

class function TFigura.Doble(X: Integer): Integer;
begin
  Result := X * 2;
end;

class function TFigura.Prefijo(const S: string): string;
begin
  Result := 'c' + S;
end;

class procedure TFigura.Registrar(N: Integer);
begin
  WriteLn('registro ' + IntToStr(Doble(N)));
end;

constructor TRectangulo.Create(Ancho, Alto: Double);
begin
  inherited Create('rectangulo');
  FAncho := Ancho;
  FAlto := Alto;
end;

procedure TRectangulo.SetNombre(const Valor: string);
begin
  inherited SetNombre(Valor + '*');
end;

function TRectangulo.Area: Double;
begin
  Result := FAncho * FAlto;
end;

function TRectangulo.Describir: string;
begin
  Result := inherited Describir + ' area ' + IntToStr(Lados);
end;

procedure TRectangulo.Contar;
begin
  inherited;
  FCuenta := FCuenta + 10;
end;

constructor TCuadrado.Create(Lado: Double);
begin
  inherited Create(Lado, Lado);
  FNombre := 'cuadrado';
end;

function TCuadrado.Describir: string;
begin
  Result := inherited Describir;
  Result := Result + '!';
end;

procedure TCuadrado.Contar;
begin
  inherited Contar;
  inherited;
  FCuenta := FCuenta + 100;
end;

function TCuadrado.Original: string;
begin
  Result := inherited Nombre + '/' + inherited Describir;
end;

procedure TCuadrado.Renombrar(const Valor: string);
begin
  inherited Nombre := Valor;
end;

var
  F: TFigura;
  C: TCuadrado;
begin
  TFigura.Registrar(5);
  F := TRectangulo.Create(2, 3);
  WriteLn(F.Describir);
  WriteLn(F.Area:0:2);
  F.Contar;
  WriteLn(F.Cuenta);
  C := TCuadrado.Create(4);
  WriteLn(C.Describir);
  WriteLn(C.Original);
  WriteLn(C.Area:0:2);
  C.Contar;
  WriteLn(C.Cuenta);
  WriteLn(C.Escala(3));
  WriteLn(C.Escala(3, 4));
  WriteLn(C.Escala('ab'));
  WriteLn(C.Mezcla(7));
  WriteLn(C.Mezcla(2.5));
  WriteLn(TFigura.Unidad);
  WriteLn(TFigura.Doble(21));
  WriteLn(C.Doble(5));
  WriteLn(TCuadrado.Lados);
  C.Renombrar('nuevo');
  WriteLn(C.Nombre);
  F.Nombre := 'otro';
  WriteLn(F.Nombre);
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

fn java(code: &str) -> String {
    translate(code, TargetLanguage::Java).result.code
}

#[test]
fn a_three_level_hierarchy_translates_with_only_the_class_var_pending() {
    for target in TargetLanguage::ALL {
        let translation = translate(HIERARCHY, target);
        let warnings = messages(&translation);
        assert_eq!(
            warnings,
            vec![
                "DELPHI-CLASS Creadas: las variables de clase (class var) no se traducen"
                    .to_string()
            ],
            "{}",
            target.as_str()
        );
    }
}

#[test]
fn class_sections_no_longer_drop_the_whole_class() {
    let code = "program P;
type
  TBase = class
  public
    const Limite = 3;
    type TModo = (mAlto, mBajo);
    class var Total: Integer;
    class property Cuenta: Integer read Total;
  var
    FValor: Integer;
  public
    function Doble: Integer;
  end;

function TBase.Doble: Integer;
begin
  Result := FValor * 2 + Limite;
end;

var
  B: TBase;
begin
  B := TBase.Create;
  WriteLn(B.Doble);
  WriteLn(TBase.Limite);
end.
";
    let translation = translate(code, TargetLanguage::Java);
    let warnings = messages(&translation);
    assert!(
        !warnings.iter().any(|warning| warning
            .contains("es un método de una clase que no se traduce")
            || warning.contains("La declaración class")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("TModo: los tipos anidados")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("Cuenta: las propiedades de clase no se traducen")),
        "{warnings:?}"
    );
    let code = translation.result.code;
    assert!(code.contains("valor * 2 + LIMITE"), "{code}");
}

#[test]
fn class_methods_become_plain_routines_in_every_target() {
    let expected = [
        (TargetLanguage::Java, "figuraDoble(21)"),
        (TargetLanguage::Node, "figuraDoble(21)"),
        (TargetLanguage::Python, "figura_doble(21)"),
        (TargetLanguage::Go, "figuraDoble(21)"),
        (TargetLanguage::Rust, "figura_doble(21)"),
    ];
    for (target, call) in expected {
        let code = translate(HIERARCHY, target).result.code;
        assert!(code.contains(call), "{}: {code}", target.as_str());
    }
}

#[test]
fn self_inside_a_class_method_stays_as_a_todo() {
    let code = "program P;
type
  TBase = class
    FValor: Integer;
    class function Nombre: string;
    class function Valor: Integer;
    class function Virtual: Integer; virtual;
  end;

class function TBase.Nombre: string;
begin
  Result := Self.ClassName;
end;

class function TBase.Valor: Integer;
begin
  Result := FValor;
end;

class function TBase.Virtual: Integer;
begin
  Result := 1;
end;

begin
  WriteLn(TBase.Valor);
end.
";
    let warnings = messages(&translate(code, TargetLanguage::Java));
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("Self en un método de clase")),
        "{warnings:?}"
    );
    assert!(
        warnings.iter().any(|warning| warning
            .contains("FValor es un miembro de instancia y no existe en un método de clase")),
        "{warnings:?}"
    );
    assert!(
        !warnings.iter().any(|warning| warning.contains("Virtual")),
        "{warnings:?}"
    );
}

#[test]
fn virtual_class_methods_are_only_called_through_the_class_name() {
    let code = "program P;
type
  TBase = class
    class function Tipo: string; virtual;
    class function Molde: Integer; virtual; abstract;
    function Propio: string;
  end;

  THija = class(TBase)
    class function Tipo: string; override;
  end;

class function TBase.Tipo: string;
begin
  Result := 'base';
end;

class function THija.Tipo: string;
begin
  Result := inherited Tipo + '+hija';
end;

function TBase.Propio: string;
begin
  Result := Tipo;
end;

var
  H: THija;
begin
  WriteLn(TBase.Tipo);
  WriteLn(THija.Tipo);
  H := THija.Create;
  WriteLn(H.Tipo);
end.
";
    let translation = translate(code, TargetLanguage::Python);
    let python = translation.result.code.clone();
    assert!(python.contains("base_tipo()"), "{python}");
    assert!(python.contains("hija_tipo()"), "{python}");
    assert!(
        python.contains("return f\"{base_tipo()}+hija\""),
        "{python}"
    );
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .filter(|warning| warning.contains("Tipo es un método de clase virtual"))
            .count()
            == 2,
        "{warnings:?}"
    );
    assert!(
        warnings.iter().any(
            |warning| warning.contains("Molde: los métodos de clase abstractos no se traducen")
        ),
        "{warnings:?}"
    );
}

#[test]
fn overloads_are_resolved_by_arity_and_by_type() {
    let code = java(HIERARCHY);
    assert!(code.contains("c.escala(3)"), "{code}");
    assert!(code.contains("c.escala2(3, 4)"), "{code}");
    assert!(code.contains("c.escala3(\"ab\")"), "{code}");
    assert!(code.contains("c.mezcla(7)"), "{code}");
    assert!(code.contains("c.mezcla2(2.5)"), "{code}");
}

#[test]
fn an_ambiguous_overload_call_is_a_todo() {
    let code = "program P;
type
  TBase = class
    function Uno(A: Integer; B: Double): Integer; overload;
    function Uno(A: Double; B: Integer): Integer; overload;
  end;

function TBase.Uno(A: Integer; B: Double): Integer;
begin
  Result := 1;
end;

function TBase.Uno(A: Double; B: Integer): Integer;
begin
  Result := 2;
end;

var
  X: TBase;
begin
  X := TBase.Create;
  WriteLn(X.Uno(1, 2));
  WriteLn(X.Uno(1, 2.5));
end.
";
    let translation = translate(code, TargetLanguage::Java);
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("la llamada a Uno es ambigua entre sus sobrecargas")),
        "{warnings:?}"
    );
    assert!(
        translation.result.code.contains("x.uno(1, 2.5)"),
        "{}",
        translation.result.code
    );
}

#[test]
fn overloaded_constructors_get_distinct_names() {
    let code = "program P;
type
  TBase = class
    FValor: Integer;
    constructor Create; overload;
    constructor Create(V: Integer); overload;
  end;

constructor TBase.Create;
begin
  FValor := 1;
end;

constructor TBase.Create(V: Integer);
begin
  FValor := V;
end;

var
  A, B: TBase;
begin
  A := TBase.Create;
  B := TBase.Create(5);
  WriteLn(A.FValor + B.FValor);
end.
";
    for target in TargetLanguage::ALL {
        let translation = translate(code, target);
        assert!(messages(&translation).is_empty(), "{}", target.as_str());
    }
    let python = translate(code, TargetLanguage::Python).result.code;
    assert!(python.contains("def create(self)"), "{python}");
    assert!(python.contains("def create2(self, v: int)"), "{python}");
    assert!(python.contains("Base().create2(5)"), "{python}");
}

#[test]
fn an_overload_that_cannot_be_declared_blocks_only_calls_of_its_arity() {
    let code = "program P;
type
  TBase = class
    function Leer(A: Integer): Integer; overload;
    function Leer(A: Integer; P: Pointer): Integer; overload;
  end;

function TBase.Leer(A: Integer): Integer;
begin
  Result := A;
end;

function TBase.Leer(A: Integer; P: Pointer): Integer;
begin
  Result := 0;
end;

var
  X: TBase;
begin
  X := TBase.Create;
  WriteLn(X.Leer(4));
  WriteLn(X.Leer(4, nil));
end.
";
    let translation = translate(code, TargetLanguage::Java);
    assert!(
        translation.result.code.contains("x.leer(4)"),
        "{}",
        translation.result.code
    );
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.starts_with("DELPHI-POINTER") && warning.contains("Leer")),
        "{warnings:?}"
    );
}

#[test]
fn inherited_assignments_and_expressions_parse() {
    let code = "unit U;
interface
type
  TBase = class
  private
    FTexto: string;
    function GetItem(I: Integer): string;
    procedure SetItem(I: Integer; const V: string);
  public
    property Texto: string read FTexto write FTexto;
    property Items[I: Integer]: string read GetItem write SetItem;
  end;

  THija = class(TBase)
  public
    procedure Poner(const V: string);
    procedure PonerItem(I: Integer; const V: string);
    function Leer: string;
  end;

implementation

function TBase.GetItem(I: Integer): string;
begin
  Result := FTexto;
end;

procedure TBase.SetItem(I: Integer; const V: string);
begin
  FTexto := V;
end;

procedure THija.Poner(const V: string);
begin
  inherited Texto := V;
end;

procedure THija.PonerItem(I: Integer; const V: string);
begin
  inherited Items[I] := V;
end;

function THija.Leer: string;
begin
  Result := inherited Texto;
end;

end.
";
    let translation = translate(code, TargetLanguage::Java);
    let java = translation.result.code.clone();
    assert!(java.contains("this.texto = v;"), "{java}");
    assert!(
        java.contains("return this.texto;") || java.contains("result = this.texto;"),
        "{java}"
    );
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("las propiedades indexadas no se traducen")),
        "{warnings:?}"
    );
}

#[test]
fn a_foreign_parent_keeps_the_previous_behaviour() {
    let code = "unit U;
interface
uses Classes;
type
  TLista = class(TStringList)
  public
    function Doble: Integer;
  end;
implementation
function TLista.Doble: Integer;
begin
  Result := Count * 2;
end;
end.
";
    let warnings = messages(&translate(code, TargetLanguage::Java));
    assert!(
        warnings.iter().any(
            |warning| warning.contains("La clase TLista se tradujo sin heredar de TStringList")
        ),
        "{warnings:?}"
    );
    assert!(
        warnings.iter().any(|warning| warning
            .contains("Count no está declarado; puede ser un miembro heredado de TStringList")),
        "{warnings:?}"
    );
}

#[test]
fn generic_methods_and_attributed_parameters_keep_the_class() {
    let code = "unit U;
interface
type
  TServicio = class
  public
    function Convertir<T>(const Valor: string): T;
    function Sumar(const [Ref] A: Integer; B: Integer): Integer;
  end;
implementation
function TServicio.Sumar(const [Ref] A: Integer; B: Integer): Integer;
begin
  Result := A + B;
end;
end.
";
    let translation = translate(code, TargetLanguage::Java);
    let warnings = messages(&translation);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("Convertir: los métodos genéricos no se traducen")),
        "{warnings:?}"
    );
    assert!(
        translation.result.code.contains("return a + b;"),
        "{}",
        translation.result.code
    );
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
    assert!(
        warnings.iter().all(|warning| warning.contains("class var")),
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
fn a_three_level_hierarchy_matches_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-herencia-equiv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(HIERARCHY, "Herencia.pas", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(HIERARCHY, target, &root);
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
fn class_methods_do_not_touch_globals() {
    let code = "program P;
type
  TBase = class
    class procedure Sumar(N: Integer);
  end;

var
  Total: Integer;

class procedure TBase.Sumar(N: Integer);
begin
  Total := Total + N;
end;

begin
  TBase.Sumar(2);
  WriteLn(Total);
end.
";
    let warnings = messages(&translate(code, TargetLanguage::Rust));
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("El método usa la variable global Total")),
        "{warnings:?}"
    );
}

#[test]
fn mixed_class_and_instance_overloads_are_a_todo() {
    let code = "program P;
const
  Published = 'p';
type
  TUtil = class
    class function Doble(X: Integer): Integer; overload;
    function Doble(const S: string): string; overload;
  end;

class function TUtil.Doble(X: Integer): Integer;
begin
  Result := X * 2;
end;

function TUtil.Doble(const S: string): string;
begin
  Result := S + S;
end;

var
  U: TUtil;
begin
  U := TUtil.Create;
  WriteLn(TUtil.Doble(2));
  WriteLn(U.Doble('ab'));
  WriteLn(Published);
end.
";
    let translation = translate(code, TargetLanguage::Python);
    let python = translation.result.code.clone();
    assert!(python.contains("util_doble(2)"), "{python}");
    let warnings = messages(&translation);
    assert!(
        warnings.iter().any(|warning| warning
            .contains("Doble mezcla sobrecargas de clase y de instancia; no se traduce")),
        "{warnings:?}"
    );
}

#[test]
fn a_derived_method_without_overload_hides_the_base_ones() {
    let code = "program P;
type
  TBase = class
    function Valor(V: Integer): string;
  end;

  THija = class(TBase)
    function Valor(V: Double): string;
  end;

function TBase.Valor(V: Integer): string;
begin
  Result := 'base';
end;

function THija.Valor(V: Double): string;
begin
  Result := 'hija';
end;

var
  H: THija;
begin
  H := THija.Create;
  WriteLn(H.Valor(5));
end.
";
    let python = translate(code, TargetLanguage::Python).result.code;
    assert!(python.contains("h.valor2(5)"), "{python}");
}

#[test]
fn overloads_that_collapse_to_the_same_type_are_a_todo() {
    let code = "program P;
type
  TBase = class
    function Tam(C: Char): Integer; overload;
    function Tam(const S: string): Integer; overload;
  end;

function TBase.Tam(C: Char): Integer;
begin
  Result := 1;
end;

function TBase.Tam(const S: string): Integer;
begin
  Result := Length(S);
end;

var
  B: TBase;
begin
  B := TBase.Create;
  WriteLn(B.Tam('hola'));
end.
";
    let warnings = messages(&translate(code, TargetLanguage::Java));
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("la llamada a Tam es ambigua")),
        "{warnings:?}"
    );
}

#[test]
fn a_base_constructor_hidden_by_a_derived_one_is_a_todo() {
    let code = "program P;
type
  TBase = class
    FValor: Integer;
    constructor Create(V: Integer); overload;
  end;

  THija = class(TBase)
    constructor Create(const S: string); overload;
  end;

constructor TBase.Create(V: Integer);
begin
  FValor := V;
end;

constructor THija.Create(const S: string);
begin
  FValor := Length(S);
end;

var
  A, B: THija;
begin
  A := THija.Create(5);
  B := THija.Create('xy');
  WriteLn(A.FValor + B.FValor);
end.
";
    for target in TargetLanguage::ALL {
        let warnings = messages(&translate(code, target));
        assert!(
            warnings.iter().any(|warning| warning.contains(
                "Create de una clase base queda oculto por un constructor homónimo de THija"
            )),
            "{}: {warnings:?}",
            target.as_str()
        );
    }
}
