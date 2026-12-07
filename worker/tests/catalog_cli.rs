use migrador_worker::{catalog, cli, samples};

#[test]
fn catalog_lists_every_rule_with_five_examples() {
    let value = catalog::catalog();
    assert_eq!(value["engineVersion"], "3.0.9");
    let rules = value["rules"].as_array().expect("rules");
    assert_eq!(rules.len(), 24);
    for rule in rules {
        let id = rule["id"].as_str().expect("id");
        let expected = matches!(id, "COBOL-CALL" | "COBOL-COPYBOOK" | "DELPHI-UNIT");
        assert_eq!(rule["projectOnly"].as_bool(), Some(expected), "{id}");
        for key in ["legacy", "java", "node", "python", "go", "rust"] {
            let example = rule["example"][key].as_str().expect("example");
            assert!(
                !example.trim().is_empty(),
                "{} sin ejemplo {key}",
                rule["id"]
            );
            assert!(
                !example.starts_with("error"),
                "{} falla en {key}",
                rule["id"]
            );
        }
    }
    let codes: Vec<&str> = value["warnings"]
        .as_array()
        .expect("warnings")
        .iter()
        .filter_map(|warning| warning["code"].as_str())
        .collect();
    for code in [
        "COBOL-GOTO",
        "COBOL-REDEFINES",
        "COBOL-COPY",
        "COBOL-EXEC-SQL",
        "COBOL-FILE-IO",
        "COBOL-OCCURS",
        "COBOL-UNKNOWN",
        "DELPHI-POINTER",
        "DELPHI-WITH",
        "DELPHI-GOTO",
        "DELPHI-ASM",
        "DELPHI-CLASS",
        "DELPHI-UNKNOWN",
        "COBOL-CALL-DYNAMIC",
    ] {
        assert!(codes.contains(&code), "falta {code}");
    }
}

#[test]
fn catalog_example_for_the_challenge_rule_is_a_fragment() {
    let value = catalog::catalog();
    let rule = value["rules"]
        .as_array()
        .expect("rules")
        .iter()
        .find(|rule| rule["id"] == "COBOL-IF")
        .expect("COBOL-IF");
    let java = rule["example"]["java"].as_str().expect("java");
    assert!(!java.contains("class "));
    assert!(java.contains("logger.info"));
}

#[test]
fn samples_are_published_as_json() {
    let parsed: serde_json::Value = serde_json::from_str(&samples::samples_json()).expect("json");
    let list = parsed.as_array().expect("array");
    assert_eq!(list.len(), samples::SAMPLES.len());
    for sample in list {
        for key in ["id", "sourceLanguage", "title", "code"] {
            assert!(sample[key].is_string(), "falta {key}");
        }
    }
}

#[test]
fn cli_translates_from_stdin_text() {
    let args = ["--from", "cobol", "--to", "java"].map(String::from);
    let (code, out, err) = cli::translate(&args, samples::CHALLENGE);
    assert_eq!(code, 0);
    assert!(out.contains("logger.info(\"VALID\");"));
    assert!(err.contains("3 de 3 sentencias traducidas"));
}

#[test]
fn cli_report_prints_json() {
    let args = ["--from", "delphi", "--to", "go", "--report"].map(String::from);
    let (code, out, _) = cli::translate(&args, samples::DELPHI_UNIT);
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).expect("json");
    assert_eq!(value["result"]["fileName"], "cuotas.go");
    assert!(value["metrics"]["coverage"].as_f64().is_some());
}

#[test]
fn cli_rejects_bad_arguments_and_reports_errors() {
    let args = ["--from", "fortran", "--to", "java"].map(String::from);
    assert_eq!(cli::translate(&args, "X").0, 2);
    let args = ["--from", "delphi", "--to", "java"].map(String::from);
    let (code, out, err) = cli::translate(&args, "begin X := ; end.");
    assert_eq!(code, 1);
    assert!(out.is_empty());
    assert!(err.contains("línea 1"));
}

#[test]
fn unknown_subcommands_never_start_the_worker() {
    let args = |items: &[&str]| {
        items
            .iter()
            .map(|item| item.to_string())
            .collect::<Vec<_>>()
    };
    assert!(!cli::is_command(&[]));
    for unknown in [&["proyecto"][..], &["--from", "cobol"], &["serve"], &["-x"]] {
        let args = args(unknown);
        assert!(cli::is_command(&args), "{unknown:?}");
        assert_eq!(cli::run(&args), 2, "{unknown:?}");
    }
    for help in ["help", "--help", "-h"] {
        let args = args(&[help]);
        assert!(cli::is_command(&args));
        assert_eq!(cli::run(&args), 0);
    }
}
