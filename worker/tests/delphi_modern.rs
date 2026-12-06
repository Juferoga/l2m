use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{JobResult, SourceLanguage, TargetLanguage};

fn run(code: &str) -> JobResult {
    engine::translate(
        &Request {
            source: SourceLanguage::Delphi,
            target: TargetLanguage::Python,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .result
}

fn messages(result: &JobResult) -> Vec<String> {
    result
        .report
        .warnings
        .iter()
        .map(|warning| warning.message.clone())
        .collect()
}

fn survives(code: &str) -> JobResult {
    let result = run(code);
    assert!(result.code.contains("FIN"), "{}", result.code);
    result
}

fn count(result: &JobResult, needle: &str) -> usize {
    messages(result)
        .iter()
        .filter(|message| message.contains(needle))
        .count()
}

#[test]
fn attributes_are_dropped_with_one_warning_per_file() {
    let code = "unit U;\ninterface\ntype\n  [MyAttr]\n  [Other('x', 2)]\n  TFoo = class\n    [Weak] FA: Integer;\n    [Test] procedure Run;\n  end;\n  [Attr]\n  TBar = record\n  end;\nprocedure Proc([Ref] const A: Integer; [Ref] B: string);\nimplementation\n[Attr] procedure Proc([Ref] const A: Integer; [Ref] B: string);\nbegin\n  WriteLn('FIN');\nend;\nend.\n";
    let result = survives(code);
    assert_eq!(count(&result, "Atributos"), 1, "{:?}", messages(&result));
}

#[test]
fn attributes_before_variables_and_constants() {
    let code = "program P;\nvar\n  [Attr] X: Integer;\nconst\n  [Attr('a')] C = 1;\nbegin\n  WriteLn('FIN');\nend.\n";
    let result = survives(code);
    assert_eq!(count(&result, "Atributos"), 1);
}

#[test]
fn anonymous_procedure_as_argument() {
    let code = "program P;\nbegin\n  Run(procedure begin WriteLn('dentro'); end);\n  WriteLn('FIN');\nend.\n";
    let result = survives(code);
    assert!(count(&result, "anónimo") >= 1, "{:?}", messages(&result));
}

#[test]
fn anonymous_function_with_params_and_locals() {
    let code = "program P;\nvar F: Integer;\nbegin\n  F := Apply(function(A: Integer; const B: string): Boolean\n    var T: Integer;\n    begin\n      T := A;\n      Result := T > 0;\n    end, 3);\n  WriteLn('FIN');\nend.\n";
    let result = survives(code);
    assert!(count(&result, "anónimo") >= 1, "{:?}", messages(&result));
}

#[test]
fn reference_to_types_in_declarations_and_params() {
    let code = "program P;\ntype\n  TProc1 = reference to procedure;\n  TFunc2 = reference to function(A: Integer): string;\nprocedure Call(Cb: reference to procedure(X: Integer); const N: Integer);\nbegin\n  WriteLn('FIN');\nend;\nbegin\n  WriteLn('FIN');\nend.\n";
    let result = survives(code);
    assert_eq!(count(&result, "Tipos 'reference to'"), 1);
}

#[test]
fn generic_instantiation_in_expressions() {
    let code = "program P;\nvar L, D: Integer;\nbegin\n  L := TList<Integer>.Create;\n  D := TDictionary<string, TList<Integer>>.Create(10);\n  WriteLn('FIN');\nend.\n";
    let result = survives(code);
    assert_eq!(count(&result, "genéricos"), 1);
}

#[test]
fn comparisons_are_not_generics() {
    let code = "program P;\nvar A, B, C, D: Integer;\nbegin\n  if A < B then WriteLn('FIN');\n  if (A < B) and (C > D) then WriteLn('FIN');\n  if A < B then if C > D then WriteLn('FIN');\nend.\n";
    let result = survives(code);
    assert_eq!(count(&result, "genéricos"), 0, "{:?}", messages(&result));
    assert!(result.code.matches("FIN").count() >= 3, "{}", result.code);
}

#[test]
fn generic_type_and_method_declarations() {
    let code = "unit U;\ninterface\ntype\n  TBox<T: class, constructor> = class\n    function Get: T;\n  end;\n  TPair<K, V> = record\n    Key: K;\n  end;\n  IRepo<T> = interface\n    procedure Add(const Item: T);\n  end;\nimplementation\nfunction TBox<T>.Get: T;\nbegin\n  WriteLn('FIN');\nend;\nprocedure Swap<T>(var A, B: T);\nbegin\n  WriteLn('FIN');\nend;\ninitialization\n  WriteLn('FIN');\nend.\n";
    survives(code);
}

#[test]
fn inherited_inside_expression() {
    let code = "unit U;\ninterface\ntype\n  TFoo = class\n    function Value: Integer;\n  end;\nimplementation\nfunction TFoo.Value: Integer;\nbegin\n  Result := inherited Value + 1;\n  WriteLn('FIN');\nend;\ninitialization\n  WriteLn('FIN');\nend.\n";
    survives(code);
}

#[test]
fn class_constructor_and_destructor() {
    let code = "unit U;\ninterface\ntype\n  TFoo = class\n    class constructor Create;\n    class destructor Destroy;\n  end;\nimplementation\nclass constructor TFoo.Create;\nbegin\n  WriteLn('FIN');\nend;\nclass destructor TFoo.Destroy;\nbegin\n  WriteLn('FIN');\nend;\ninitialization\n  WriteLn('FIN');\nend.\n";
    survives(code);
}

#[test]
fn inline_variables() {
    let code = "program P;\nbegin\n  var Total := 0;\n  var Name: string := 'a';\n  for var I := 1 to 3 do\n    Total := Total + I;\n  WriteLn('FIN');\nend.\n";
    survives(code);
}

#[test]
fn deprecated_with_message() {
    let code = "unit U;\ninterface\nprocedure Legacy; deprecated 'use Modern';\nprocedure Modern; platform;\nimplementation\nprocedure Legacy;\nbegin\n  WriteLn('FIN');\nend;\nprocedure Modern;\nbegin\n  WriteLn('FIN');\nend;\nend.\n";
    survives(code);
}

#[test]
fn library_exports() {
    let code = "library L;\nprocedure Hi;\nbegin\n  WriteLn('FIN');\nend;\nexports\n  Hi,\n  Hi name 'Hello';\nbegin\n  WriteLn('FIN');\nend.\n";
    survives(code);
}
