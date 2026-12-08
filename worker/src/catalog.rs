use serde_json::{Map, Value, json};

use crate::engine::rules::{CODES, RULES};
use crate::engine::{self, Options, Request};
use crate::model::{ENGINE_VERSION, TargetLanguage};

pub fn example(source: crate::model::SourceLanguage, code: &str, target: TargetLanguage) -> String {
    let request = Request {
        source,
        target,
        code,
        file_name: None,
    };
    let options = Options {
        fragment: true,
        deadline: None,
        ..Options::default()
    };
    match engine::translate(&request, &options) {
        Ok(translation) => translation.result.code,
        Err(error) => format!("error: {error}"),
    }
}

const PRINCIPAL_CBL: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. PRINCIPAL.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY CUENTA.\nPROCEDURE DIVISION.\n    MOVE 2500 TO SALDO\n    DISPLAY \"SALDO: \" SALDO\n    STOP RUN.\n";

const ABONO_CBL: &str = "IDENTIFICATION DIVISION.\nPROGRAM-ID. ABONO.\nDATA DIVISION.\nLINKAGE SECTION.\nCOPY CUENTA.\nPROCEDURE DIVISION USING CUENTA.\n    ADD 100 TO SALDO\n    GOBACK.\n";

const CUENTA_CPY: &str =
    "01  CUENTA.\n    05  TITULAR     PIC X(20).\n    05  SALDO       PIC 9(7)V99.\n";

const IVA_PAS: &str = "unit Iva;\n\ninterface\n\nfunction ConIva(Valor: Currency): Currency;\n\nimplementation\n\nfunction ConIva(Valor: Currency): Currency;\nbegin\n  Result := Valor * 1.19;\nend;\n\nend.\n";

pub fn project_example(
    rule: crate::engine::rules::Rule,
    code: &str,
    target: TargetLanguage,
) -> Option<String> {
    use crate::engine::project::{ProjectRequest, translate_project};
    use crate::engine::rules::Rule;
    use crate::model::{ProjectFile, SourceLanguage};
    let file = |path: &str, content: &str| ProjectFile {
        path: path.to_string(),
        content: content.to_string(),
    };
    let (source, files, main) = match rule {
        Rule::CobolCall => (
            SourceLanguage::Cobol,
            vec![
                file("PRINCIPAL.cbl", code),
                file("ABONO.cbl", ABONO_CBL),
                file("CUENTA.cpy", CUENTA_CPY),
            ],
            "PRINCIPAL.cbl",
        ),
        Rule::CobolCopybook => (
            SourceLanguage::Cobol,
            vec![
                file("PRINCIPAL.cbl", PRINCIPAL_CBL),
                file("CUENTA.cpy", code),
            ],
            "CUENTA.cpy",
        ),
        Rule::DelphiUnit => (
            SourceLanguage::Delphi,
            vec![file("ventas.pas", code), file("iva.pas", IVA_PAS)],
            "ventas.pas",
        ),
        _ => return None,
    };
    let request = ProjectRequest {
        source,
        target,
        name: "ejemplo".into(),
        files,
        ignored: Vec::new(),
    };
    let translation = translate_project(&request, None).ok()?;
    let report = &translation.result.report;
    let outputs = report.per_file.iter().find(|entry| entry.path == main)?;
    let path = outputs.output.first()?;
    translation
        .result
        .files
        .iter()
        .find(|generated| &generated.path == path)
        .map(|generated| generated.content.clone())
}

pub fn catalog() -> Value {
    let rules: Vec<Value> = RULES
        .iter()
        .map(|rule| {
            let mut example_map = Map::new();
            example_map.insert("legacy".into(), Value::String(rule.example.to_string()));
            for target in TargetLanguage::ALL {
                let rendered = if rule.rule.project_only() {
                    project_example(rule.rule, rule.example, target)
                        .unwrap_or_else(|| example(rule.source, rule.example, target))
                } else {
                    example(rule.source, rule.example, target)
                };
                example_map.insert(target.as_str().into(), Value::String(rendered));
            }
            json!({
                "id": rule.id,
                "sourceLanguage": rule.source.as_str(),
                "title": rule.title,
                "description": rule.description,
                "projectOnly": rule.rule.project_only(),
                "example": Value::Object(example_map),
            })
        })
        .collect();
    let warnings: Vec<Value> = CODES
        .iter()
        .map(|code| {
            json!({
                "code": code.id,
                "sourceLanguage": code.source.as_str(),
                "severity": code.severity,
                "message": code.message,
            })
        })
        .collect();
    json!({
        "engineVersion": ENGINE_VERSION,
        "rules": rules,
        "warnings": warnings,
    })
}

pub fn catalog_json() -> String {
    serde_json::to_string(&catalog()).unwrap_or_else(|_| "{}".to_string())
}
