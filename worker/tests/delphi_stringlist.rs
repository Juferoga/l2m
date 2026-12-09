mod rtl_clases;

use migrador_worker::model::TargetLanguage;
use rtl_clases::{code_of, equivalent, messages, translate};

const PROGRAM: &str = include_str!("fixtures/case-delphi-stringlist/input.pas");

const NO_LIST: &str = "{$mode delphi}{$H+}
program SinListas;

var
  S: string;
begin
  S := 'hola';
  WriteLn(S);
end.
";

const OUT_OF_SCOPE: &str = "{$mode delphi}{$H+}
program Fuera;

uses
  Classes;

var
  L: TStringList;
  O: TObject;
begin
  L := TStringList.Create;
  L.Add('a');
  L.LoadFromFile('datos.txt');
  O := L.Objects[0];
  WriteLn(L.Count);
  L.Free;
end.
";

const STRINGS_PARAMETER: &str = "{$mode delphi}{$H+}
program Parametro;

uses
  Classes;

procedure Llenar(Destino: TStrings);
begin
  Destino.Add('uno');
  Destino.Add('dos');
end;

var
  L: TStringList;
  S: string;
begin
  L := TStringList.Create;
  Llenar(L);
  for S in L do
    WriteLn(S);
  L.Free;
end.
";

const LINE_ENDING: &str = "{$mode objfpc}{$H+}
program Saltos;

uses
  Classes;

var
  L: TStringList;
begin
  L := TStringList.Create;
  L.Text := 'uno' + LineEnding + 'dos' + sLineBreak + 'tres';
  WriteLn(L.Count, ' ', L[2], ' ', Length(L.Text));
  L.Free;
end.
";

#[test]
fn string_lists_translate_without_warnings_in_every_target() {
    for target in TargetLanguage::ALL {
        let translation = translate(PROGRAM, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        assert!(
            !translation.result.code.contains("TODO(legacy2modern)"),
            "{}: {}",
            target.as_str(),
            translation.result.code
        );
        assert!(
            translation.result.code.contains("RtlCadenas"),
            "{}",
            target.as_str()
        );
    }
}

#[test]
fn string_list_helpers_are_only_emitted_when_used() {
    for target in TargetLanguage::ALL {
        let code = code_of(NO_LIST, target);
        assert!(!code.contains("RtlCadenas"), "{}: {code}", target.as_str());
        let code = code_of(STRINGS_PARAMETER, target);
        assert!(code.contains("RtlCadenas"), "{}: {code}", target.as_str());
        assert!(!code.contains("RtlLista"), "{}: {code}", target.as_str());
        assert!(
            !code.contains("RtlDiccionario"),
            "{}: {code}",
            target.as_str()
        );
    }
}

#[test]
fn string_list_errors_carry_the_free_pascal_message() {
    for target in TargetLanguage::ALL {
        let code = code_of(PROGRAM, target);
        for text in [
            "EStringListError",
            "out of bounds",
            "Operation not allowed on sorted list",
            "String list does not allow duplicates",
        ] {
            assert!(code.contains(text), "{}: {text}", target.as_str());
        }
    }
}

#[test]
fn members_outside_the_scope_become_clear_todos() {
    for target in TargetLanguage::ALL {
        let translation = translate(OUT_OF_SCOPE, target);
        let warnings = messages(&translation).join("\n");
        assert!(
            warnings.contains("LoadFromFile"),
            "{}: {warnings}",
            target.as_str()
        );
        assert!(
            warnings.contains("Objects"),
            "{}: {warnings}",
            target.as_str()
        );
        let code = &translation.result.code;
        assert!(code.contains("RtlCadenas"), "{}: {code}", target.as_str());
    }
}

#[test]
fn go_plain_objects_have_their_own_identity() {
    let code = code_of(PROGRAM, TargetLanguage::Go);
    assert!(code.contains("new(struct{ _ byte })"), "{code}");
    assert!(!code.contains("new(struct{})"), "{code}");
}

#[test]
#[ignore]
fn string_lists_match_fpc_in_every_target() {
    equivalent(PROGRAM, "Cadenas.pas");
}

#[test]
#[ignore]
fn strings_parameters_match_fpc_in_every_target() {
    equivalent(STRINGS_PARAMETER, "Parametro.pas");
}

#[test]
fn line_ending_is_the_free_pascal_line_feed() {
    for target in TargetLanguage::ALL {
        let translation = translate(LINE_ENDING, target);
        let warnings = messages(&translation);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let code = &translation.result.code;
        assert!(code.contains("\\n"), "{}: {code}", target.as_str());
    }
}

#[test]
#[ignore]
fn line_ending_matches_fpc_in_every_target() {
    equivalent(LINE_ENDING, "Saltos.pas");
}
