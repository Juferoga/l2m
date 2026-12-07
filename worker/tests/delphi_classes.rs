use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

const HIERARCHY: &str = "program P;
type
  TBase = class
  private
    FNombre: string;
  public
    constructor Create(const N: string);
    function Describir: string; virtual;
    function Saludo: string;
    property Nombre: string read FNombre write FNombre;
  end;
  TDerivada = class(TBase)
  public
    function Describir: string; override;
  end;

constructor TBase.Create(const N: string);
begin
  FNombre := N;
end;

function TBase.Describir: string;
begin
  Result := 'base ' + FNombre;
end;

function TBase.Saludo: string;
begin
  Result := 'hola ' + Describir;
end;

function TDerivada.Describir: string;
begin
  Result := 'derivada ' + inherited Describir;
end;

var
  O: TBase;
begin
  O := TDerivada.Create('x');
  WriteLn(O.Saludo);
  O.Free;
end.
";

fn run(code: &str, target: TargetLanguage) -> engine::Translation {
    engine::translate(
        &Request {
            source: SourceLanguage::Delphi,
            target,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .expect("translation")
}

#[test]
fn simple_hierarchy_is_fully_translated_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = run(HIERARCHY, target);
        let report = &translation.result.report;
        assert!(
            report
                .warnings
                .iter()
                .all(|warning| warning.code != "DELPHI-CLASS"),
            "{}: {:?}",
            target.as_str(),
            report.warnings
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
fn inheritance_and_override_are_native_in_java() {
    let code = run(HIERARCHY, TargetLanguage::Java).result.code;
    assert!(code.contains("class Derivada extends Base"), "{code}");
    assert!(code.contains("@Override"), "{code}");
    assert!(code.contains("super.describir()"), "{code}");
}

#[test]
fn inheritance_uses_embedding_and_interface_in_go() {
    let code = run(HIERARCHY, TargetLanguage::Go).result.code;
    assert!(code.contains("type BaseVirtual interface"), "{code}");
    assert!(code.contains("Base\n"), "{code}");
}

#[test]
fn interfaces_are_native_in_java() {
    let code = "program Q;
type
  IFoo = interface
    procedure Hacer;
  end;
  TFoo = class(TInterfacedObject, IFoo)
  public
    procedure Hacer;
  end;
procedure TFoo.Hacer;
begin
  WriteLn(1);
end;
var
  F: IFoo;
begin
  F := TFoo.Create;
  F.Hacer;
end.
";
    let translation = run(code, TargetLanguage::Java);
    let code = translation.result.code;
    assert!(code.contains("interface IFoo {"), "{code}");
    assert!(code.contains("class Foo implements IFoo"), "{code}");
    assert!(translation.result.report.warnings.is_empty(), "{code}");
}

#[test]
fn generic_classes_are_instantiated() {
    let code = "program Q;
type
  TCaja<T> = class
  public
    Valor: T;
    function Leer: T;
  end;
function TCaja<T>.Leer: T;
begin
  Result := Valor;
end;
var
  C: TCaja<Integer>;
begin
  C := TCaja<Integer>.Create;
  C.Valor := 7;
  WriteLn(C.Leer);
end.
";
    let translation = run(code, TargetLanguage::Java);
    let code = translation.result.code;
    assert!(code.contains("class CajaInteger"), "{code}");
    assert!(code.contains("int leer()"), "{code}");
    assert!(translation.result.report.warnings.is_empty(), "{code}");
}

#[test]
fn unsupported_class_features_are_reported() {
    let code = "program Q;
type
  IFoo = interface
    procedure Hacer;
  end;
  IBar = interface
    procedure Otro;
  end;
  TFoo = class(TInterfacedObject, IFoo, IBar)
  public
    procedure Hacer;
    procedure Otro;
  end;
procedure TFoo.Hacer;
begin
end;
procedure TFoo.Otro;
begin
end;
begin
  WriteLn(1);
end.
";
    let translation = run(code, TargetLanguage::Java);
    assert!(
        translation
            .result
            .report
            .warnings
            .iter()
            .any(|warning| warning.code == "DELPHI-CLASS")
    );
}

#[test]
fn routines_exchanging_objects_across_units_do_not_panic() {
    use migrador_worker::engine::project::{ProjectRequest, translate_project};
    use migrador_worker::model::ProjectFile;

    let unit_a = "unit UA;\ninterface\ntype\n  TFoo = class\n  public\n    V: Integer;\n  end;\nfunction Crear: TFoo;\nprocedure Usar(F: TFoo);\nimplementation\nfunction Crear: TFoo;\nbegin\n  Result := TFoo.Create;\nend;\nprocedure Usar(F: TFoo);\nbegin\n  WriteLn(F.V);\nend;\nend.\n";
    let main = "program Main;\nuses UA;\nvar X: Integer;\nbegin\n  X := 1;\n  Usar(Crear);\n  WriteLn(X);\nend.\n";
    for target in TargetLanguage::ALL {
        let request = ProjectRequest {
            source: SourceLanguage::Delphi,
            target,
            name: "cruce".into(),
            files: vec![
                ProjectFile {
                    path: "UA.pas".into(),
                    content: unit_a.into(),
                },
                ProjectFile {
                    path: "Main.dpr".into(),
                    content: main.into(),
                },
            ],
            ignored: Vec::new(),
        };
        translate_project(&request, None).expect("no debe fallar");
    }
}
