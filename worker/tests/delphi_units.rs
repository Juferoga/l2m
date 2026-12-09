mod rtl_clases;

use migrador_worker::model::{ProjectFile, TargetLanguage};
use rtl_clases::{project_equivalent, scenario_files, translate_scenario};

fn file(path: &str, content: &str) -> ProjectFile {
    ProjectFile {
        path: path.into(),
        content: content.into(),
    }
}

fn warnings_of(files: &[ProjectFile], target: TargetLanguage) -> Vec<String> {
    translate_scenario(files, target)
        .result
        .report
        .warnings
        .iter()
        .map(|warning| format!("{} {}:{}", warning.code, warning.path, warning.line))
        .collect()
}

fn outputs_of(files: &[ProjectFile], target: TargetLanguage, path: &str) -> Vec<String> {
    translate_scenario(files, target)
        .result
        .report
        .per_file
        .iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("{path}"))
        .output
        .clone()
}

#[test]
fn exception_root_is_created_once_for_all_units_of_a_program() {
    let files = scenario_files("excepciones");
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        for generated in translate_scenario(&files, target).result.files {
            assert!(
                !generated.content.contains("Exception2"),
                "{}: {}",
                target.as_str(),
                generated.path
            );
        }
    }
}

#[test]
#[ignore]
fn exceptions_declared_in_another_unit_match_fpc_in_every_target() {
    project_equivalent("excepciones", "banco.pas");
}

#[test]
fn several_programs_resolve_types_from_the_units_they_use() {
    let files = scenario_files("programas");
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let shared = outputs_of(&files, target, "tipos.pas");
        assert_eq!(shared.len(), 2, "{}: {shared:?}", target.as_str());
        assert_eq!(
            outputs_of(&files, target, "alfa.pas").len(),
            1,
            "{}",
            target.as_str()
        );
        assert_ne!(
            outputs_of(&files, target, "alfa.pas"),
            outputs_of(&files, target, "beta.pas"),
            "{}",
            target.as_str()
        );
    }
}

#[test]
#[ignore]
fn several_programs_sharing_a_unit_match_fpc_in_every_target() {
    project_equivalent("programas", "alfa.pas");
}

#[test]
fn units_that_share_no_class_keep_their_own_module() {
    let files = vec![
        file(
            "A.pas",
            "unit A; interface type TPublico = Integer; function Doble(N: Integer): Integer; implementation function Doble(N: Integer): Integer; begin Result := N * 2; end; end.",
        ),
        file(
            "B.pas",
            "unit B; interface function Triple(N: Integer): Integer; implementation function Triple(N: Integer): Integer; begin Result := N * 3; end; end.",
        ),
        file(
            "P.pas",
            "program P; uses A, B; begin WriteLn(Doble(2), ' ', Triple(2)); end.",
        ),
    ];
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let a = outputs_of(&files, target, "A.pas");
        let b = outputs_of(&files, target, "B.pas");
        let p = outputs_of(&files, target, "P.pas");
        assert_eq!(a.len(), 1);
        assert_ne!(a, b, "{}", target.as_str());
        assert_ne!(a, p, "{}", target.as_str());
        assert_ne!(b, p, "{}", target.as_str());
    }
}

#[test]
fn a_class_used_from_another_unit_merges_only_the_units_involved() {
    let files = vec![
        file(
            "Base.pas",
            "unit Base; interface type TBase = class end; implementation end.",
        ),
        file(
            "Uso.pas",
            "unit Uso; interface uses Base; function Crear: TBase; implementation function Crear: TBase; begin Result := TBase.Create; end; end.",
        ),
        file(
            "Aparte.pas",
            "unit Aparte; interface function Suma(A, B: Integer): Integer; implementation function Suma(A, B: Integer): Integer; begin Result := A + B; end; end.",
        ),
        file(
            "P.pas",
            "program P; uses Aparte, Uso, Base; var O: TBase; begin O := Crear; O.Free; WriteLn(Suma(1, 2)); end.",
        ),
    ];
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let p = outputs_of(&files, target, "P.pas");
        assert_eq!(outputs_of(&files, target, "Base.pas"), p);
        assert_eq!(outputs_of(&files, target, "Uso.pas"), p);
        assert_ne!(outputs_of(&files, target, "Aparte.pas"), p);
    }
}

#[test]
fn types_that_do_not_translate_stay_opaque_in_the_units_that_import_them() {
    let files = vec![
        file(
            "A.pas",
            "unit A; interface type TEvento = procedure(S: string) of object; TBase = class end; implementation end.",
        ),
        file(
            "B.pas",
            "unit B; interface uses A; type TCosa = class(TBase) private FOnEvento: TEvento; public property OnEvento: TEvento read FOnEvento write FOnEvento; end; implementation end.",
        ),
    ];
    for target in TargetLanguage::ALL {
        let translation = translate_scenario(&files, target);
        let unsupported: Vec<_> = translation
            .result
            .report
            .warnings
            .iter()
            .filter(|warning| {
                warning.path == "B.pas" && warning.message.contains("no está soportado")
            })
            .collect();
        assert!(
            unsupported.is_empty(),
            "{}: {unsupported:?}",
            target.as_str()
        );
    }
}

#[test]
fn implementation_uses_in_a_cycle_resolve_after_the_interfaces() {
    let files = scenario_files("ciclo");
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let ping = outputs_of(&files, target, "ua.pas");
        assert_eq!(ping, outputs_of(&files, target, "ub.pas"));
    }
}

#[test]
fn units_in_a_cycle_without_any_program_are_still_translated() {
    let files: Vec<ProjectFile> = scenario_files("ciclo")
        .into_iter()
        .filter(|file| file.path != "ciclo.pas")
        .collect();
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        let outputs = outputs_of(&files, target, "ua.pas");
        assert_eq!(outputs.len(), 1, "{}", target.as_str());
        assert_eq!(outputs, outputs_of(&files, target, "ub.pas"));
    }
}

#[test]
#[ignore]
fn units_in_an_implementation_uses_cycle_match_fpc_in_every_target() {
    project_equivalent("ciclo", "ciclo.pas");
}

fn started(code: &str) -> Vec<String> {
    let main = &code[code.find("def main").expect("main")..];
    let mut order = Vec::new();
    for line in main.lines() {
        let call = line.trim();
        if let Some(name) = call.strip_suffix("()")
            && name.starts_with("initialize")
        {
            let body = &code[code.find(&format!("def {name}(")).expect(name)..];
            let text: String = body.lines().skip(1).take(3).collect();
            order.push(text);
        }
    }
    order
}

#[test]
fn initialization_follows_the_depth_first_traversal_of_uses() {
    let files = scenario_files("inicio");
    let python = translate_scenario(&files, TargetLanguage::Python);
    let code: String = python
        .result
        .files
        .iter()
        .map(|file| file.content.as_str())
        .collect();
    let order = started(&code);
    assert_eq!(order.len(), 3, "{order:?}");
    for (text, unit) in order.iter().zip(["UM", "UZ", "UA"]) {
        assert!(text.contains(&format!("init {unit}")), "{order:?}");
    }
}

#[test]
#[ignore]
fn initialization_order_matches_fpc_in_every_target() {
    project_equivalent("inicio", "inicio.pas");
}

const CONTADOR: &str = "unit Contador;\ninterface\nvar Total: Integer;\nprocedure Sumar(N: Integer);\nfunction Leer: Integer;\nimplementation\nprocedure Sumar(N: Integer);\nbegin\n  Total := Total + N;\nend;\nfunction Leer: Integer;\nbegin\n  Result := Total;\nend;\nend.";

const SIN_ESTADO: &str = "unit Doblar;\ninterface\nfunction Doble(N: Integer): Integer;\nimplementation\nfunction Doble(N: Integer): Integer;\nbegin\n  Result := N * 2;\nend;\nend.";

fn calling_program(unit: &str, call: &str, in_method: bool) -> String {
    let body = if in_method {
        format!(
            "type\n  TCaja = class\n    procedure Mover;\n  end;\nprocedure TCaja.Mover;\nbegin\n  {call}\nend;\nvar C: TCaja;\nbegin\n  C := TCaja.Create;\n  C.Mover;\nend."
        )
    } else {
        format!("begin\n  {call}\nend.")
    };
    format!("program P;\nuses {unit};\n{body}")
}

#[test]
fn a_method_calling_a_unit_with_globals_warns_on_the_call_line() {
    let files = vec![
        file("Contador.pas", CONTADOR),
        file(
            "P.pas",
            &calling_program("Contador", "Sumar(2);\n  WriteLn(Leer);", true),
        ),
    ];
    for target in TargetLanguage::ALL {
        let warnings = warnings_of(&files, target);
        assert_eq!(
            warnings,
            ["DELPHI-CLASS P.pas:9", "DELPHI-CLASS P.pas:10"],
            "{}",
            target.as_str()
        );
        let report = translate_scenario(&files, target).result.report;
        let message = &report.warnings[0].message;
        assert!(message.contains("Sumar"), "{message}");
        assert!(message.contains("Contador"), "{message}");
        assert!(message.contains("Total"), "{message}");
        assert!(message.contains("instancia nueva"), "{message}");
    }
}

#[test]
fn calls_from_methods_without_state_or_from_routines_do_not_warn() {
    let stateless = vec![
        file("Doblar.pas", SIN_ESTADO),
        file(
            "P.pas",
            &calling_program("Doblar", "WriteLn(Doble(2));", true),
        ),
    ];
    let outside = vec![
        file("Contador.pas", CONTADOR),
        file(
            "P.pas",
            &calling_program("Contador", "Sumar(2);\n  WriteLn(Leer);", false),
        ),
    ];
    for target in TargetLanguage::ALL {
        for files in [&stateless, &outside] {
            let warnings = warnings_of(files, target);
            assert!(warnings.is_empty(), "{}: {warnings:?}", target.as_str());
        }
    }
}

#[test]
fn a_method_calling_a_routine_with_program_globals_warns_on_the_call_line() {
    let code = "program P;\nvar Total: Integer;\nprocedure Sumar(N: Integer);\nbegin\n  Total := Total + N;\nend;\ntype TCaja = class\n  procedure Mover;\nend;\nprocedure TCaja.Mover;\nbegin\n  Sumar(2);\nend;\nvar C: TCaja;\nbegin\n  C := TCaja.Create;\n  C.Mover;\n  WriteLn(Total);\nend.";
    for target in TargetLanguage::ALL {
        let translation = rtl_clases::translate(code, target);
        let warnings = &translation.result.report.warnings;
        assert_eq!(warnings.len(), 1, "{}: {warnings:?}", target.as_str());
        assert_eq!(warnings[0].code, "DELPHI-CLASS");
        assert_eq!(warnings[0].line, 12);
        assert!(warnings[0].message.contains("Sumar"));
    }
}
