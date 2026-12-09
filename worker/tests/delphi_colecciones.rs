mod rtl_clases;

use migrador_worker::model::TargetLanguage;
use rtl_clases::{code_of, equivalent, messages, translate};

const PROGRAM: &str = include_str!("fixtures/case-delphi-colecciones/input.pas");

const DELPHI_GENERICS: &str = "{$mode delphi}{$H+}
program Genericos;

uses
  Generics.Collections;

var
  L: TList<string>;
  D: TDictionary<Integer, string>;
  S: string;
begin
  L := TList<string>.Create;
  L.Add('uno');
  L.Add('dos');
  D := TDictionary<Integer, string>.Create;
  D.Add(1, L[0]);
  D.AddOrSetValue(2, L[1]);
  for S in L do
    WriteLn(S, ' ', D.ContainsKey(L.IndexOf(S) + 1));
  WriteLn(D[2]);
  D.Free;
  L.Free;
end.
";

const NESTED_GENERIC: &str = "{$mode delphi}{$H+}
program Anidado;

uses
  Generics.Collections;

type
  TCaja<T> = class
  public
    Valor: T;
  end;

var
  Cajas: TList<TCaja<Integer>>;
  Caja: TCaja<Integer>;
begin
  Cajas := TList<TCaja<Integer>>.Create;
  Caja := TCaja<Integer>.Create;
  Caja.Valor := 4;
  Cajas.Add(Caja);
  WriteLn(Cajas[0].Valor, ' ', Cajas.Count, ' ', Cajas.IndexOf(Caja));
  Caja.Free;
  Cajas.Free;
end.
";

const MUTATED_DICTIONARY: &str = "{$mode delphi}{$H+}
program Mutado;

uses
  Generics.Collections;

var
  D: TDictionary<string, Integer>;
  P: TPair<string, Integer>;
begin
  D := TDictionary<string, Integer>.Create;
  D.Add('a', 1);
  D.Add('b', 2);
  for P in D do
  begin
    if P.Key = 'a' then
    begin
      D.Remove('a');
      D.Add('c', 3);
    end;
    WriteLn(P.Key, ' ', P.Value);
  end;
  D.Free;
end.
";

const OWNERSHIP_MISMATCH: &str = "{$mode delphi}{$H+}
program Duenos;

uses
  Generics.Collections;

type
  TItem = class
  end;

var
  Propia: TObjectList<TItem>;
  Ajena: TList<TItem>;
begin
  Propia := TObjectList<TItem>.Create;
  Ajena := Propia;
  WriteLn(Ajena.Count);
  Propia.Free;
end.
";

const UNTYPED_LIST: &str = "{$mode delphi}{$H+}
program SinTipo;

uses
  Classes;

var
  L: TList;
begin
  L := TList.Create;
  WriteLn(L.Count);
  L.Free;
end.
";

const ERRORS: &str = "{$mode objfpc}{$H+}
program Errores;

uses
  SysUtils, Classes, Generics.Collections;

var
  L: TStringList;
  G: specialize TList<Integer>;
  D: specialize TDictionary<string, Integer>;
  N: Integer;
begin
  L := TStringList.Create;
  L.Add('a');
  try
    L.Insert(10, 'q');
  except
    on E: Exception do
      WriteLn('ERR ', E.Message);
  end;
  L.Sorted := True;
  try
    L.Insert(0, 'z');
  except
    on E: Exception do
      WriteLn('ERR ', E.Message);
  end;
  G := specialize TList<Integer>.Create;
  try
    WriteLn(G[3]);
  except
    on E: Exception do
      WriteLn('ERR ', E.Message);
  end;
  try
    G.Delete(0);
  except
    on E: EArgumentOutOfRangeException do
      WriteLn('RANGO ', E.Message);
  end;
  try
    WriteLn(L[5]);
  except
    on E: EArgumentException do
      WriteLn('ARG ', E.Message);
    on E: Exception do
      WriteLn('OTRA ', E.Message);
  end;
  D := specialize TDictionary<string, Integer>.Create;
  D.Add('a', 1);
  try
    N := D['x'];
    WriteLn(N);
  except
    on E: Exception do
      WriteLn('ERR ', E.Message);
  end;
  try
    D.Add('a', 2);
  except
    on E: Exception do
      WriteLn('ERR ', E.Message);
  end;
  try
    D['y'] := 3;
  except
    on E: Exception do
      WriteLn('ERR ', E.Message);
  end;
  WriteLn('fin ', D.Count, ' ', L.Count, ' ', G.Count);
  D.Free;
  G.Free;
  L.Free;
end.
";

const BOXED: &str = "{$mode objfpc}{$H+}
program Cajas;

uses
  Classes, Generics.Collections;

var
  D: specialize TDictionary<string, Double>;
  G: specialize TList<Int64>;
  Arr: array[1..2] of TStringList;
  I: Integer;
  S: string;
begin
  I := 1;
  D := specialize TDictionary<string, Double>.Create;
  D.Add('a', I);
  D['a'] := 2;
  WriteLn(D['a']:0:1);
  G := specialize TList<Int64>.Create;
  G.Add(5);
  G.Add(I);
  G[0] := 7;
  WriteLn(G[0] + G[1]);
  Arr[1] := TStringList.Create;
  Arr[2] := TStringList.Create;
  Arr[1].Text := 'x' + LineEnding + 'y';
  S := Arr[1].Text;
  WriteLn(Arr[1].Count, ' ', Length(S));
  Arr[1].Free;
  Arr[2].Free;
  G.Free;
  D.Free;
end.
";

const OWNED_DESTRUCTOR: &str = "{$mode objfpc}{$H+}
program Propietarios;

uses
  Generics.Collections;

type
  TItem = class;

  TItems = specialize TObjectList<TItem>;

  TItem = class
  public
    Nombre: string;
    Dueno: TItems;
    destructor Destroy; override;
  end;

destructor TItem.Destroy;
begin
  WriteLn('libera ', Nombre, ' quedan ', Dueno.Count);
  inherited Destroy;
end;

procedure Agregar(Lista: TItems; const N: string);
var
  Item: TItem;
begin
  Item := TItem.Create;
  Item.Nombre := N;
  Item.Dueno := Lista;
  Lista.Add(Item);
end;

var
  Lista: TItems;
begin
  Lista := TItems.Create;
  Agregar(Lista, 'a');
  Agregar(Lista, 'b');
  Lista.Clear;
  WriteLn('vacia ', Lista.Count);
  Agregar(Lista, 'c');
  Agregar(Lista, 'd');
  Lista.Free;
end.
";

#[test]
fn generic_collections_translate_without_warnings_in_every_target() {
    for source in [PROGRAM, DELPHI_GENERICS] {
        for target in TargetLanguage::ALL {
            let translation = translate(source, target);
            let warnings = messages(&translation);
            assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
            let code = &translation.result.code;
            assert!(code.contains("RtlLista"), "{}: {code}", target.as_str());
            assert!(
                code.contains("RtlDiccionario"),
                "{}: {code}",
                target.as_str()
            );
        }
    }
}

#[test]
fn collection_errors_carry_the_free_pascal_message() {
    for target in TargetLanguage::ALL {
        let code = code_of(PROGRAM, target);
        for text in [
            "Argument out of range",
            "Dictionary key does not exist",
            "Item not found",
            "Duplicates not allowed in dictionary",
        ] {
            assert!(code.contains(text), "{}: {text}", target.as_str());
        }
    }
}

#[test]
fn untyped_list_reports_a_clear_message() {
    for target in TargetLanguage::ALL {
        let translation = translate(UNTYPED_LIST, target);
        let warnings = messages(&translation).join("\n");
        assert!(
            warnings.contains("TList<T>"),
            "{}: {warnings}",
            target.as_str()
        );
    }
}

#[test]
fn owned_lists_free_their_elements_through_the_destructor() {
    for target in TargetLanguage::ALL {
        let code = code_of(PROGRAM, target);
        let calls = code.matches("destroy").count() + code.matches("Destroy").count();
        assert!(calls > 2, "{}: {code}", target.as_str());
    }
}

#[test]
fn owned_and_plain_lists_do_not_mix_and_say_why() {
    for target in TargetLanguage::ALL {
        let warnings = messages(&translate(OWNERSHIP_MISMATCH, target)).join("\n");
        assert!(
            warnings.contains("Un TObjectList<T> y un TList<T> no se asignan"),
            "{}: {warnings}",
            target.as_str()
        );
    }
}

#[test]
fn java_widens_integer_arguments_for_boxed_slots_and_builds_generic_arrays() {
    let code = code_of(PROGRAM, TargetLanguage::Java);
    assert!(code.contains("((long) "), "{code}");
    assert!(code.contains("((double) "), "{code}");
    assert!(
        code.contains("(RtlLista<Integer>[]) new RtlLista[3]"),
        "{code}"
    );
    assert!(!code.contains("new RtlLista<Integer>["), "{code}");
}

#[test]
fn rust_sorts_floats_with_a_total_order() {
    let code = code_of(PROGRAM, TargetLanguage::Rust);
    assert!(code.contains("total_cmp"), "{code}");
}

#[test]
fn program_generics_nested_in_rtl_generics_translate_in_expressions() {
    for target in TargetLanguage::ALL {
        let translation = translate(NESTED_GENERIC, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
    }
}

#[test]
#[ignore]
fn program_generics_nested_in_rtl_generics_run_in_every_target() {
    rtl_clases::targets_agree(NESTED_GENERIC, "4 1 0\n");
}

#[test]
#[ignore]
fn dictionary_mutated_while_iterated_behaves_the_same_in_every_target() {
    rtl_clases::targets_agree(MUTATED_DICTIONARY, "a 1\nc 3\n");
}

#[test]
#[ignore]
fn generic_collections_match_fpc_in_every_target() {
    equivalent(PROGRAM, "Colecciones.pas");
}

#[test]
#[ignore]
fn delphi_generic_syntax_matches_fpc_in_every_target() {
    equivalent(DELPHI_GENERICS, "Genericos.pas");
}

#[test]
fn collection_errors_raise_the_program_exception_in_every_target() {
    for (target, native) in [
        (TargetLanguage::Java, "IllegalStateException"),
        (TargetLanguage::Node, "new Error("),
        (TargetLanguage::Python, "RuntimeError("),
        (TargetLanguage::Go, "panic(\""),
        (TargetLanguage::Rust, "panic!("),
    ] {
        let translation = translate(ERRORS, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let code = &translation.result.code;
        assert!(!code.contains(native), "{}: {code}", target.as_str());
        assert!(
            code.contains("EArgumentOutOfRangeException"),
            "{}: {code}",
            target.as_str()
        );
    }
}

#[test]
#[ignore]
fn collection_errors_are_caught_like_fpc_in_every_target() {
    equivalent(ERRORS, "Errores.pas");
}

#[test]
fn boxed_generics_and_arrays_of_collections_translate_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(BOXED, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
    }
    let java = code_of(BOXED, TargetLanguage::Java);
    assert!(java.contains("d.add(\"a\", ((double) i))"), "{java}");
    assert!(java.contains("g.add(((long) 5))"), "{java}");
    let rust = code_of(BOXED, TargetLanguage::Rust);
    assert!(rust.contains("std::array::from_fn(|_| None)"), "{rust}");
}

#[test]
#[ignore]
fn boxed_generics_and_arrays_of_collections_match_fpc_in_every_target() {
    equivalent(BOXED, "Cajas.pas");
}

#[test]
fn owned_lists_are_emptied_before_their_items_are_freed() {
    let code = code_of(OWNED_DESTRUCTOR, TargetLanguage::Python);
    let main = &code[code.find("def main").expect("main")..];
    let cleared = main.find("lista.clear()").expect("clear");
    let freed = main.find(".destroy()").expect("destroy");
    assert!(cleared < freed, "{main}");
}

#[test]
#[ignore]
fn owned_lists_free_their_items_after_emptying_like_fpc_in_every_target() {
    equivalent(OWNED_DESTRUCTOR, "Propietarios.pas");
}

#[test]
fn unsupported_collection_operations_explain_the_constraint() {
    for (declarations, statement, reason) in [
        ("L: TList<Boolean>", "L.Sort", "sin comparador"),
        ("L: TStringList", "L.Names[0] := 'x'", "solo lectura"),
        (
            "L: TStringList",
            "L := TStringList.Create(5)",
            "Create con argumentos",
        ),
        ("L: TStringList", "WriteLn(L[1, 2])", "un solo índice"),
        (
            "D: TDictionary<string, Double>; S: string",
            "D.TryGetValue('k', S)",
            "no son compatibles",
        ),
        (
            "D: TDictionary<string, Integer>; I: Integer",
            "WriteLn(D.TryGetValue('k', I))",
            "como sentencia",
        ),
        (
            "P: TPair<Integer, Integer>; I: Integer",
            "for I in P do WriteLn(I)",
            "for..in sobre un TPair",
        ),
        (
            "L: TObjectList<Integer>",
            "WriteLn(1)",
            "Las colecciones de",
        ),
        (
            "D: TDictionary<Double, Integer>",
            "WriteLn(1)",
            "con claves de tipo",
        ),
    ] {
        let source = format!(
            "{{$mode delphi}} program Caso; uses Classes, Generics.Collections; var {declarations}; begin {statement}; end."
        );
        let warnings = messages(&translate(&source, TargetLanguage::Python));
        assert!(
            warnings.iter().any(|warning| warning.contains(reason)),
            "{source}: {warnings:?}"
        );
    }
}
