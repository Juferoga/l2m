use std::fs;
use std::path::Path;
use std::process::Command;

use migrador_worker::cli;
use migrador_worker::engine::delphi::ast::{Body, ClassDef, Decl, Mode, Program, TypeDef};
use migrador_worker::engine::delphi::lexer::{lex_full, lex_notes};
use migrador_worker::engine::delphi::parser::parse_mode;
use migrador_worker::engine::project::{ProjectRequest, accepts, translate_project};
use migrador_worker::engine::{self, Budget, Options, Request};
use migrador_worker::model::{ProjectFile, SourceLanguage, TargetLanguage};

const OBJFPC_EQUIV: &str = "{$mode objfpc}{$H+}{$coperators on}
program ObjFpcEquiv;

type
  TEstado = (ESTADO_OK = 10, ESTADO_SIG, ESTADO_FIN = 25);

  generic TPar<T> = class
  private
    FPrimero: T;
    FSegundo: T;
  public
    constructor Create(APrimero, ASegundo: T);
    function Primero: T;
    function Segundo: T;
    procedure Intercambiar;
  end;

  TParEntero = specialize TPar<Integer>;

  TParConSuma = class(TParEntero)
  public
    function Suma: Integer;
  end;

  generic TClaveValor<K, V> = class
  private
    FClave: K;
    FValor: V;
  public
    constructor Create(AClave: K; AValor: V);
    function Clave: K;
    function Valor: V;
  end;

constructor TPar.Create(APrimero, ASegundo: T);
begin
  inherited Create;
  FPrimero := APrimero;
  FSegundo := ASegundo;
end;

function TPar.Primero: T;
begin
  Result := FPrimero;
end;

function TPar.Segundo: T;
begin
  Result := FSegundo;
end;

procedure TPar.Intercambiar;
var
  Temporal: T;
begin
  Temporal := FPrimero;
  FPrimero := FSegundo;
  FSegundo := Temporal;
end;

function TParConSuma.Suma: Integer;
begin
  Result := Primero + Segundo;
end;

constructor TClaveValor.Create(AClave: K; AValor: V);
begin
  inherited Create;
  FClave := AClave;
  FValor := AValor;
end;

function TClaveValor.Clave: K;
begin
  Result := FClave;
end;

function TClaveValor.Valor: V;
begin
  Result := FValor;
end;

generic function Mayor<T>(A, B: T): T;
begin
  if A > B then
    Result := A
  else
    Result := B;
end;

var
  Total: Integer;
  Enteros: TParEntero;
  ConSuma: TParConSuma;
  Textos: specialize TPar<string>;
  Entrada: specialize TClaveValor<string, Integer>;
begin
  {$ifdef FPC_OBJFPC}
  WriteLn('modo:objfpc');
  {$endif}
  {$ifdef FPC_DELPHI}
  WriteLn('modo:delphi');
  {$endif}
  { bloque { anidado } valido }
  Total := %1010 + &12;
  Total += 5;
  Total -= 3;
  Total *= 2;
  WriteLn('total:', Total);
  WriteLn('estados:', Ord(ESTADO_OK), ',', Ord(ESTADO_SIG), ',', Ord(ESTADO_FIN));

  Enteros := TParEntero.Create(12, 30);
  Enteros.Intercambiar;
  WriteLn('par:', Enteros.Primero, ',', Enteros.Segundo);

  ConSuma := TParConSuma.Create(7, 8);
  WriteLn('suma:', ConSuma.Suma);

  Textos := specialize TPar<string>.Create('ana', 'luis');
  Textos.Intercambiar;
  WriteLn('textos:', Textos.Primero, '-', Textos.Segundo);

  Entrada := specialize TClaveValor<string, Integer>.Create('nivel', 4);
  WriteLn('entrada:', Entrada.Clave, '=', Entrada.Valor);

  WriteLn('mayorInt:', specialize Mayor<Integer>(14, 29));
  WriteLn('mayorStr:', specialize Mayor<string>('sol', 'luna'));

  Enteros.Free;
  ConSuma.Free;
  Textos.Free;
  Entrada.Free;
end.
";

const DELPHI_MODE_EQUIV: &str = "{$mode delphi}{$H+}
program DelphiModeEquiv;

type
  TCaja<T> = class
  private
    FValor: T;
  public
    constructor Create(AValor: T);
    function Leer: T;
  end;

constructor TCaja<T>.Create(AValor: T);
begin
  inherited Create;
  FValor := AValor;
end;

function TCaja<T>.Leer: T;
begin
  Result := FValor;
end;

var
  CajaInt: TCaja<Integer>;
  CajaStr: TCaja<string>;
begin
  {$ifdef FPC_DELPHI}
  WriteLn('modo:delphi');
  {$endif}
  {$ifdef FPC_OBJFPC}
  WriteLn('modo:objfpc');
  {$endif}
  CajaInt := TCaja<Integer>.Create(99);
  CajaStr := TCaja<string>.Create('ok');
  WriteLn(CajaInt.Leer);
  WriteLn(CajaStr.Leer);
  CajaInt.Free;
  CajaStr.Free;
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
    assert!(
        translation.result.report.warnings.is_empty(),
        "{}: {:?}",
        target.as_str(),
        translation.result.report.warnings
    );
    assert!(
        (translation.metrics.coverage - 1.0).abs() < f64::EPSILON,
        "{} cobertura {}",
        target.as_str(),
        translation.metrics.coverage
    );
    let dir = root.join(target.as_str());
    let file = dir.join(&translation.result.file_name);
    write(&file, &translation.result.code);
    let label = target.as_str();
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
fn recognizes_mode_objfpc_and_mode_delphi_directives() {
    let budget = Budget::unlimited();

    let objfpc = "(*$mode objfpc*)\nprogram P;\nbegin\n  {$ifdef FPC_OBJFPC}WriteLn('OBJ');{$endif}\n  {$ifdef FPC_DELPHI}WriteLn('DEL');{$endif}\n  { a { b } c }\n  (* x (* y *) z *)\nend.\n";
    let lexed = lex_full(objfpc, &budget).expect("lex objfpc");
    assert_eq!(lexed.mode, Mode::ObjFpc);
    assert!(lexed.notes.is_empty(), "{:?}", lexed.notes);
    let parsed = parse_mode(&lexed.tokens, lexed.mode, &budget).expect("parse objfpc");
    assert_eq!(parsed.mode, Mode::ObjFpc);
    let out = translate(objfpc, TargetLanguage::Python).result;
    assert!(out.code.contains("OBJ"), "{}", out.code);
    assert!(!out.code.contains("DEL"), "{}", out.code);
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);

    let delphi = "{$mode delphi}\n{$define EXTRA}\nprogram Q;\nbegin\n  {$ifdef FPC_DELPHI}WriteLn('DEL');{$endif}\n  {$ifdef FPC_OBJFPC}WriteLn('OBJ');{$endif}\n  {$ifdef EXTRA}WriteLn('EXT');{$endif}\n  {$undef EXTRA}\n  {$ifdef EXTRA}WriteLn('NO');{$endif}\nend.\n";
    let lexed = lex_full(delphi, &budget).expect("lex delphi");
    assert_eq!(lexed.mode, Mode::Delphi);
    let parsed = parse_mode(&lexed.tokens, lexed.mode, &budget).expect("parse delphi");
    assert_eq!(parsed.mode, Mode::Delphi);
    let out = translate(delphi, TargetLanguage::Python).result;
    assert!(out.code.contains("DEL"), "{}", out.code);
    assert!(out.code.contains("EXT"), "{}", out.code);
    assert!(!out.code.contains("OBJ"), "{}", out.code);
    assert!(!out.code.contains("\"NO\""), "{}", out.code);
    assert!(out.report.warnings.is_empty(), "{:?}", out.report.warnings);
}

#[test]
fn monomorphizes_objfpc_generics_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(OBJFPC_EQUIV, target);
        assert!(
            translation.result.report.warnings.is_empty(),
            "{}: {:?}",
            target.as_str(),
            translation.result.report.warnings
        );
        assert!(
            (translation.metrics.coverage - 1.0).abs() < f64::EPSILON,
            "{} cobertura {}",
            target.as_str(),
            translation.metrics.coverage
        );
    }
}

#[test]
fn parses_fpps4_style_objfpc_directives_operators_and_pointer_math() {
    let code = "{$mode objfpc}{$H+}{$pointermath on}{$coperators on}
unit KernelStub;
interface
type
  TFlags = bitpacked record
    A: Byte;
    B: Byte;
  end;
  TFlagSet = packed set of (fRead, fWrite);
  TErr = (ERR_OK = 0, ERR_FAIL = -1, ERR_BUSY := 2);
  TVec = record
    X, Y: Integer;
  end;
  TIntHelper = type helper for Integer
    function Zero: Boolean;
  end;
  TSysVFunc = function(P: Pointer; Size: SizeUInt): PtrInt; SysV_ABI_CDecl;
  TNestedCb = procedure(X: Integer) is nested;

var
  Tabla: array[0..2] of Integer = (1, 2, 3);
  ExternVar: Integer; cvar; external;

function Syscall(constref V: TVec; P: PByte): Integer; SysV_ABI_CDecl; export;
procedure PointerOps;
procedure AbortNow; noreturn;
procedure ExternalFn(A: Pointer); cdecl; varargs; external 'libc' name 'fn';
procedure LowLevel; SysV_ABI_Default; nostackframe; assembler;
operator + (const A, B: TVec) R: TVec; inline;
property GlobalCount: Integer read ExternVar;

implementation

function Syscall(constref V: TVec; P: PByte): Integer; SysV_ABI_CDecl; export;
var
  Raw: DWord absolute Result;
begin
  Result := V.X + V.Y;
end;

procedure PointerOps;
var
  P, Q: PByte;
  Diff: PtrInt;
begin
  Q := P + 4;
  Q += 2;
  Inc(Q, 1);
  (P + 1)^ := $FF;
  PByte(P)[2] := 1;
  (PByte(P) + 3)^ := 2;
  Diff := Q - P;
end;

procedure AbortNow; noreturn;
begin
  WriteLn('FIN');
end;

procedure LowLevel; SysV_ABI_Default; nostackframe; assembler;
asm
  nop
end ['rax'];

operator + (const A, B: TVec) R: TVec; inline;
begin
  R.X := A.X + B.X;
  R.Y := A.Y + B.Y;
end;

finalization
  WriteLn('DONE');
end.
";
    let result = translate(code, TargetLanguage::Python).result;
    assert!(result.code.contains("FIN"), "{}", result.code);
    assert!(
        result
            .report
            .warnings
            .iter()
            .any(|warning| warning.code == "DELPHI-POINTER"),
        "{:?}",
        result.report.warnings
    );

    let lib = "{$mode objfpc}\nlibrary MiniLib;\nprocedure Hi; SysV_ABI_CDecl; export;\nbegin\n  WriteLn('LIB');\nend;\nexports\n  Hi name 'hi';\nend.\n";
    let lib_result = translate(lib, TargetLanguage::Python).result;
    assert!(lib_result.code.contains("LIB"), "{}", lib_result.code);
}

#[test]
fn accepts_and_translates_pp_and_lpr_projects() {
    assert!(accepts(SourceLanguage::Delphi, "src/kernel.pp"));
    assert!(accepts(SourceLanguage::Delphi, "fpps4.lpr"));
    assert!(accepts(SourceLanguage::Delphi, "unit.pas"));
    assert!(accepts(SourceLanguage::Delphi, "app.dpr"));
    assert!(accepts(SourceLanguage::Delphi, "defs.inc"));
    assert!(!accepts(SourceLanguage::Delphi, "README.md"));

    let unit_pp = "{$mode objfpc}{$H+}\nunit Calc;\ninterface\nfunction Doble(X: Integer): Integer;\nimplementation\nfunction Doble(X: Integer): Integer;\nbegin\n  Result := X * 2;\nend;\nend.\n";
    let main_lpr =
        "{$mode objfpc}{$H+}\nprogram App;\nuses Calc;\nbegin\n  WriteLn(Doble(21));\nend.\n";

    for target in TargetLanguage::ALL {
        let request = ProjectRequest {
            source: SourceLanguage::Delphi,
            target,
            name: "demo-fpc".into(),
            files: vec![
                ProjectFile {
                    path: "Calc.pp".into(),
                    content: unit_pp.into(),
                },
                ProjectFile {
                    path: "App.lpr".into(),
                    content: main_lpr.into(),
                },
            ],
            ignored: Vec::new(),
        };
        let translation = translate_project(&request, None).expect("proyecto fpc");
        assert!(
            translation.result.report.ignored.is_empty(),
            "{}: {:?}",
            target.as_str(),
            translation.result.report.ignored
        );
        assert!(
            translation
                .result
                .report
                .graph
                .edges
                .iter()
                .any(|edge| edge.from == "App" && edge.to == "Calc" && edge.kind == "uses"),
            "{}: {:?}",
            target.as_str(),
            translation.result.report.graph.edges
        );
    }
}

#[test]
fn cli_read_project_dir_includes_pp_and_lpr() {
    let dir = std::env::temp_dir().join(format!("migrador-fpc-ext-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write(
        &dir.join("Calc.pp"),
        "unit Calc;\ninterface\nimplementation\nend.\n",
    );
    write(
        &dir.join("App.lpr"),
        "program App;\nbegin\n  WriteLn(1);\nend.\n",
    );
    write(&dir.join("defs.inc"), "{$mode objfpc}\n");
    write(&dir.join("README.md"), "# demo\n");

    let (files, ignored) =
        cli::read_project_dir(&dir, SourceLanguage::Delphi).expect("read project dir");
    let _ = fs::remove_dir_all(&dir);
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    assert!(paths.contains(&"Calc.pp"), "{paths:?}");
    assert!(paths.contains(&"App.lpr"), "{paths:?}");
    assert!(paths.contains(&"defs.inc"), "{paths:?}");
    assert_eq!(ignored, vec!["README.md".to_string()]);
}

fn parse_program(code: &str) -> Program {
    let budget = Budget::unlimited();
    let lexed = lex_full(code, &budget).expect("lex");
    parse_mode(&lexed.tokens, lexed.mode, &budget)
        .unwrap_or_else(|error| panic!("parse: {error:?}"))
}

fn class_named<'a>(program: &'a Program, name: &str) -> &'a ClassDef {
    program
        .decls
        .iter()
        .find_map(|decl| match decl {
            Decl::Type {
                name: found,
                def: TypeDef::Class(def),
                ..
            } if found == name => Some(def),
            _ => None,
        })
        .unwrap_or_else(|| panic!("clase {name} ausente"))
}

#[test]
fn parses_linking_directives_on_class_methods() {
    let program = parse_program(
        "{$mode objfpc}
unit Dir;
interface
type
  TLink = class
  public
    procedure Pub; public name 'pub_sym';
    procedure Ali; public alias: 'ali_sym';
    procedure Als; alias: 'als_sym';
    procedure Msg; message 12;
    procedure Dsp; dispid 3;
    procedure Old; deprecated 'usar otro';
    procedure Plt; platform;
  end;
implementation
end.
",
    );
    assert_eq!(class_named(&program, "TLink").members.len(), 7);
}

#[test]
fn parses_routine_linking_directives_and_library_hints() {
    let program = parse_program(
        "{$mode objfpc}
unit Rt;
interface
procedure F1; forward;
procedure F2; public name 'f2';
procedure F3; public alias: 'f3';
procedure F4; alias: 'f4';
procedure F5; section '.text';
procedure F6; message 7;
procedure F7; dispid 9;
procedure F8; internproc 11;
procedure F9; internconst: 12;
procedure F10; library;
procedure F11; library 'dll';
procedure F12; weakexternal;
procedure F13; deprecated 'x';
procedure F14; deprecated;
procedure F15 library;
implementation
end.
",
    );
    assert_eq!(program.interface.len(), 15, "{:?}", program.interface);
}

#[test]
fn parses_var_directives_and_unusual_type_forms() {
    let program = parse_program(
        "{$mode objfpc}
unit Vr;
interface
var
  A: Integer = (5);
  B: Integer; external name 'b_sym';
  C: Integer; public name 'c_sym';
  D: Integer; public alias: 'd_sym';
  E: Integer; export;
  F: Integer library;
  G: Integer deprecated 'x';
  H: array[0..1] of Integer = (1, 2);
  S: string(10);
  PF: packed file of Integer;
  PR: packed record X: Integer; end;
  PO: packed object X: Integer; end;
  BA: bitpacked array[0..3] of Byte;
  DT: Foo.specialize Bar<Integer>;
  CB: procedure(X: Integer) cdecl;
implementation
end.
",
    );
    let names: Vec<&str> = program
        .decls
        .iter()
        .filter_map(|decl| match decl {
            Decl::Var { names, .. } => names.first().map(String::as_str),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        [
            "A", "B", "C", "D", "E", "F", "G", "H", "S", "PF", "PR", "PO", "BA", "DT", "CB"
        ]
    );
    let initial = program.decls.iter().find_map(|decl| match decl {
        Decl::Var { names, init, .. } if names[0] == "A" => Some(init.is_some()),
        _ => None,
    });
    assert_eq!(initial, Some(true));
}

#[test]
fn parses_class_parents_and_nested_structured_fallbacks() {
    let program = parse_program(
        "{$mode objfpc}
unit Ty;
interface
type
  TBase = class
  end;
  generic TBox<T> = class
    V: T;
  end;
  TMeta = class of TBase;
  TIntBox = class(specialize TBox<Integer>)
  end;
  TQual = class(Ty.TBase)
  end;
  TQualGen = class(Ty.specialize TBox<Integer>)
  end;
  TQualArgs = class(Ty.TBox<Integer>)
  end;
  TBroken = class(TBox<3>)
  end;
  TOuter = class sealed
    1: bad;
    TInA = class sealed X: Integer; end;
    TInB = class abstract;
    TInC = class of TBase;
    TInD = class(TBase);
    TInE = class(TBase) Y: Integer; end;
    TInF = packed record Z: Integer; end;
    TInG = packed class W: Integer; end;
    TInH = bitpacked object V: Integer; end;
  end;
implementation
end.
",
    );
    assert_eq!(
        class_named(&program, "TIntBox").base.as_deref(),
        Some("TBoxInteger")
    );
    assert!(
        class_named(&program, "TQualArgs")
            .base
            .as_deref()
            .is_some_and(|base| base.starts_with("Ty.TBox"))
    );
    assert!(
        class_named(&program, "TBroken")
            .base
            .as_deref()
            .is_some_and(|base| base.starts_with("TBox") && base.contains('3'))
    );
    assert!(program.decls.iter().any(|decl| matches!(
        decl,
        Decl::Type { name, def: TypeDef::Structured(_), .. } if name == "TOuter"
    )));
}

#[test]
fn parses_operators_with_asm_external_and_class_operator_bodies() {
    let program = parse_program(
        "{$mode objfpc}
unit Ops;
interface
type
  TVec = record
    X, Y: Integer;
  end;
operator + (const A, B: TVec) R: TVec;
operator - (const A, B: TVec) R: TVec; assembler;
operator * (const A, B: TVec): TVec; external 'vec' name 'vec_mul';
operator Dec (var A: TVec);
operator Reset;
implementation
operator - (const A, B: TVec) R: TVec; assembler;
asm
  nop
end;
operator * (const A, B: TVec): TVec; external 'vec' name 'vec_mul';
class operator TVec.Add(const A, B: TVec) R: TVec;
begin
  R.X := A.X + B.X;
end;
generic class function Fab<T>(A: T): T;
begin
  Result := A;
end;
end.
",
    );
    let asm = program
        .routines
        .iter()
        .any(|routine| routine.name == "operator -" && matches!(routine.body, Body::Asm(_)));
    let external = program
        .routines
        .iter()
        .any(|routine| routine.name == "operator *" && matches!(routine.body, Body::External));
    let qualified = program
        .routines
        .iter()
        .any(|routine| routine.name == "Add" && routine.owner.as_deref() == Some("TVec"));
    assert!(asm && external && qualified);

    let budget = Budget::unlimited();
    let broken = "{$mode objfpc}\nunit Bad;\ninterface\noperator + (A, B: Integer) R: Integer junk;\nimplementation\nend.\n";
    let lexed = lex_full(broken, &budget).expect("lex");
    assert!(parse_mode(&lexed.tokens, lexed.mode, &budget).is_err());
}

#[test]
fn parses_division_assignment_shifts_and_qualified_specialize() {
    let program = parse_program(
        "{$mode objfpc}{$coperators on}
program Ex;
var X, Y: Integer;
begin
  X := 8;
  X /= 2;
  Y := X << 3;
  Y := Y >> 1;
  Y := Unit1.specialize Pick<Integer>(1, 2);
end.
",
    );
    assert_eq!(program.body.as_ref().map(Vec::len), Some(5));
}

#[test]
fn expands_generic_parents_and_interfaces() {
    let program = parse_program(
        "{$mode objfpc}
program Pa;
type
  IShow = interface
    procedure Show;
  end;
  generic TBox<T> = class
    V: T;
  end;
  generic TPair<T> = class(specialize TBox<T>, IShow)
    procedure Show;
  end;
  TIntBox = class(specialize TBox<Integer>)
  end;
  TIntPair = class(specialize TPair<Integer>)
  end;
procedure TPair.Show;
begin
end;
begin
end.
",
    );
    assert_eq!(
        class_named(&program, "TIntBox").base.as_deref(),
        Some("TBoxInteger")
    );
    assert_eq!(
        class_named(&program, "TIntPair").base.as_deref(),
        Some("TPairInteger")
    );
    let pair = class_named(&program, "TPairInteger");
    assert_eq!(pair.base.as_deref(), Some("TBoxInteger"));
    assert_eq!(pair.interfaces, vec!["IShow".to_string()]);
    assert!(
        !program
            .notes
            .iter()
            .any(|(_, note)| note.contains("genéricos"))
    );
}

#[test]
fn substitutes_generic_routine_bodies_of_every_statement_kind() {
    let program = parse_program(
        "{$mode objfpc}
program Gb;

generic function Probe<T>(A, B: T; N: Integer): T;
label Done;
const
  Step = 2;
type
  TAlias = T;
var
  Acc: T;
  Seed: Integer = 7;
  Buf: array[0..3] of T;
  Ptr: ^Integer;
  I: Integer;
  procedure Mark;
  begin
    I := I + 1;
  end;
begin
  Acc := A;
  Mark;
  Buf[1] := B;
  Ptr := @I;
  I := Ptr^ + (-N);
  if A > B then
    Acc := A
  else
    Acc := B;
  for I := 1 to N do
    Acc := Acc + Step;
  while I < 10 do
    I := I + 1;
  repeat
    I := I - 1;
  until I <= 0;
  case N of
    1, 2: Acc := A;
    3..5: Acc := B;
  else
    Acc := A;
  end;
  begin
    Seed := Length('abc');
  end;
  with Buf do
    Acc := A;
  try
    I := I div 2;
  except
    I := 0;
  end;
  try
    I := 1;
  finally
    I := 2;
  end;
Done:
  I := 3;
  WriteLn(Acc:5:2, N:3);
  if N in [1, 2..4] then
    Seed := 0;
  Result := specialize Probe<T>(A, B, N - 1);
end;

begin
  WriteLn(specialize Probe<Integer>(1, 2, 3));
  WriteLn(specialize Probe<Integer>(4, 5, 6));
  WriteLn(specialize Probe<string>('a', 'b', 1));
end.
",
    );
    let names: Vec<&str> = program
        .routines
        .iter()
        .map(|routine| routine.name.as_str())
        .collect();
    assert!(names.contains(&"ProbeInteger"), "{names:?}");
    assert!(names.contains(&"ProbeString"), "{names:?}");
    assert!(!names.contains(&"Probe"), "{names:?}");
    assert!(
        program
            .routines
            .iter()
            .all(|routine| routine.generic.is_empty())
    );
    assert!(
        !program
            .notes
            .iter()
            .any(|(_, note)| note.contains("genéricos"))
    );
}

#[test]
fn evaluates_conditional_directives_in_lexer() {
    let budget = Budget::unlimited();
    let code = "{$mode fpc}{$define A}{$define A}{$define}
{$if defined(A)}Uno{$endif}
{$if not defined(A)}Dos{$else}Tres{$endif}
{$ifndef A}Cuatro{$else}Cinco{$endif}
{$ifdef A}{$undef A}{$endif}{$ifdef A}Seis{$endif}
{$ifdef NOPE}{$define Q}{$undef A}{$mode delphi}Siete{$else}Ocho{$endif}{$ifdef Q}Nueve{$endif}
{$mode tp}{$mode macpas}{$mode iso}{$mode unknownmode}{$mode delphiunicode}
{$if defined(Z)}Diez{$elseif defined(A)}Once{$endif}
";
    let (tokens, notes) = lex_notes(code, &budget).expect("lex");
    let words: Vec<&str> = tokens.iter().map(|token| token.text.as_str()).collect();
    assert_eq!(words, ["Uno", "Tres", "Cinco", "Ocho", "Once"]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].1.contains("rama alternativa"), "{notes:?}");
    let lexed = lex_full(code, &budget).expect("lex");
    assert_eq!(lexed.mode, Mode::Delphi);
}

#[test]
fn reports_unevaluated_and_unbalanced_directives_in_lexer() {
    let budget = Budget::unlimited();
    let code = "{$if foo}A1{$else}A2{$endif}{$ifopt R+}A3{$endif}{$if defined()}A4{$endif}{$if defined(a b)}A5{$endif}{$else}{$endif}{$endif}
{$ifdef X}{$if foo}{$endif}{$endif}
";
    let (tokens, notes) = lex_notes(code, &budget).expect("lex");
    let words: Vec<&str> = tokens.iter().map(|token| token.text.as_str()).collect();
    assert_eq!(words, ["A1", "A2", "A3", "A4", "A5"]);
    let unevaluated = notes
        .iter()
        .filter(|(_, note)| note.contains("no evaluada"))
        .count();
    let unbalanced = notes
        .iter()
        .filter(|(_, note)| note.contains("sin {$IF} abierto"))
        .count();
    assert_eq!(unevaluated, 4, "{notes:?}");
    assert_eq!(unbalanced, 3, "{notes:?}");
}

#[test]
fn rejects_unterminated_block_comments() {
    let budget = Budget::unlimited();
    assert!(lex_full("program P; { sin cerrar", &budget).is_err());
    assert!(lex_full("program P; (* sin cerrar", &budget).is_err());
    assert!(lex_full("{$mode objfpc}\nprogram P; { a { b } sin cerrar", &budget).is_err());
}

#[test]
fn skips_pointer_indexing_power_and_non_integral_ord() {
    let code = "program Ptrs;
type
  TArr = array[0..3] of Integer;
  PArr = ^TArr;
var
  P: PArr;
  X: Integer;
begin
  P^[1] := 5;
  X := P^[2];
  X := 2 ** 3;
  X := Ord(2.5);
end.
";
    let result = translate(code, TargetLanguage::Python).result;
    let warnings = &result.report.warnings;
    assert!(
        warnings
            .iter()
            .any(|warning| warning.code == "DELPHI-POINTER"),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.message.contains("potencia")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|warning| warning.message.contains("Ord solo")),
        "{warnings:?}"
    );
}

#[test]
#[ignore]
fn objfpc_generics_and_directives_match_fpc_in_every_target() {
    let root = std::env::temp_dir().join(format!("migrador-objfpc-equiv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(OBJFPC_EQUIV, "ObjFpcEquiv.lpr", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(OBJFPC_EQUIV, target, &root);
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
        "difiere de fpc (objfpc):\n{}",
        failures.join("\n")
    );
}

#[test]
#[ignore]
fn mode_delphi_generics_match_fpc_in_every_target() {
    let root =
        std::env::temp_dir().join(format!("migrador-modedelphi-equiv-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let expected = run_fpc(DELPHI_MODE_EQUIV, "DelphiModeEquiv.pp", &root);
    let mut failures = Vec::new();
    for target in TargetLanguage::ALL {
        let actual = run_target(DELPHI_MODE_EQUIV, target, &root);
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
        "difiere de fpc (delphi):\n{}",
        failures.join("\n")
    );
}
