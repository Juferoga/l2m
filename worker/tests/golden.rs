mod common;

use std::fs;

use migrador_worker::engine::rules::RULES;
use migrador_worker::model::TargetLanguage;
use migrador_worker::samples::SAMPLES;
use serde_json::{Map, Value, json};

use common::{cases, extension, fixtures_dir, translate};

fn bless() -> bool {
    std::env::var("BLESS").is_ok_and(|value| value == "1")
}

fn stable_report(case: &common::Case) -> Value {
    let mut map = Map::new();
    for target in TargetLanguage::ALL {
        let translation = translate(case, target);
        let mut metrics = serde_json::to_value(&translation.metrics).expect("metrics");
        if let Some(object) = metrics.as_object_mut() {
            object.remove("totalMs");
            object.remove("phasesMs");
        }
        map.insert(
            target.as_str().into(),
            json!({
                "fileName": translation.result.file_name,
                "engineVersion": translation.result.engine_version,
                "report": translation.result.report,
                "metrics": metrics,
            }),
        );
    }
    Value::Object(map)
}

#[test]
fn golden_outputs_match() {
    let mut failures = Vec::new();
    let all = cases();
    assert!(!all.is_empty());
    for case in &all {
        for target in TargetLanguage::ALL {
            let path = case.dir.join(format!("expected.{}", extension(target)));
            let actual = translate(case, target).result.code;
            if bless() {
                fs::write(&path, &actual).expect("write expected");
                continue;
            }
            let expected = fs::read_to_string(&path).unwrap_or_default();
            if expected != actual {
                failures.push(format!("{} -> {}", case.name, path.display()));
            }
        }
        let path = case.dir.join("report.json");
        let actual = serde_json::to_string_pretty(&stable_report(case)).expect("json") + "\n";
        if bless() {
            fs::write(&path, &actual).expect("write report");
            continue;
        }
        let expected = fs::read_to_string(&path).unwrap_or_default();
        if expected != actual {
            failures.push(format!("{} -> {}", case.name, path.display()));
        }
    }
    assert!(
        failures.is_empty(),
        "salidas distintas (BLESS=1 para regenerar):\n{}",
        failures.join("\n")
    );
}

#[test]
fn every_sample_has_a_fixture() {
    for sample in SAMPLES {
        let dir = fixtures_dir().join(format!("sample-{}", sample.id));
        let ext = match sample.source_language {
            migrador_worker::model::SourceLanguage::Cobol => "cbl",
            migrador_worker::model::SourceLanguage::Delphi => "pas",
        };
        let input = fs::read_to_string(dir.join(format!("input.{ext}")))
            .unwrap_or_else(|_| panic!("falta el fixture de {}", sample.id));
        assert_eq!(input, sample.code, "fixture desactualizado: {}", sample.id);
    }
}

#[test]
fn every_rule_has_a_fixture_that_applies_it() {
    for rule in RULES {
        if rule.rule.project_only() {
            continue;
        }
        let dir = fixtures_dir().join(format!("rule-{}", rule.id.to_ascii_lowercase()));
        let ext = match rule.source {
            migrador_worker::model::SourceLanguage::Cobol => "cbl",
            migrador_worker::model::SourceLanguage::Delphi => "pas",
        };
        let input = fs::read_to_string(dir.join(format!("input.{ext}")))
            .unwrap_or_else(|_| panic!("falta el fixture de {}", rule.id));
        assert_eq!(
            input.trim_end(),
            rule.example,
            "fixture desactualizado: {}",
            rule.id
        );
        let case = common::Case {
            name: rule.id.to_string(),
            dir,
            source: rule.source,
            code: input,
        };
        let translation = translate(&case, TargetLanguage::Java);
        assert!(
            translation
                .result
                .report
                .rules_applied
                .iter()
                .any(|usage| usage.id == rule.id),
            "{} no aplica su propia regla",
            rule.id
        );
    }
}

#[test]
fn challenge_example_matches_the_contract() {
    let case = cases()
        .into_iter()
        .find(|case| case.name == "sample-cobol-desafio")
        .expect("desafio");
    let translation = translate(&case, TargetLanguage::Java);
    let compact: String = translation
        .result
        .code
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(compact.contains(
        "if (amount > 0) { logger.info(\"VALID\"); } else { logger.info(\"INVALID\"); }"
    ));
    assert_eq!(translation.metrics.statements, 3);
    assert_eq!(translation.metrics.rules_applied, 2);
    assert_eq!(translation.metrics.warnings, 0);
    assert_eq!(translation.metrics.coverage, 1.0);
    assert_eq!(
        translation.result.report.summary,
        "3 de 3 sentencias traducidas, 2 reglas, 0 advertencias"
    );
}
