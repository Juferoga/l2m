use std::time::{Duration, Instant};

use migrador_worker::engine::{
    self, EngineError, MAX_BYTES, MAX_LINES, Options, Request, translate_isolated,
};
use migrador_worker::model::{SourceLanguage, TargetLanguage};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

const PIECES: &[&str] = &[
    "IF",
    "ELSE",
    "END-IF",
    "PERFORM",
    "UNTIL",
    "VARYING",
    "END-PERFORM",
    "EVALUATE",
    "WHEN",
    "OTHER",
    "END-EVALUATE",
    "MOVE",
    "TO",
    "DISPLAY",
    "COMPUTE",
    "ADD",
    "GIVING",
    "DIVIDE",
    "BY",
    "INTO",
    "REMAINDER",
    "STOP",
    "RUN",
    "GO",
    "EXEC",
    "SQL",
    "END-EXEC",
    "COPY",
    "PIC",
    "9(5)V99",
    "X(10)",
    "VALUE",
    "OCCURS",
    "REDEFINES",
    "01",
    "05",
    "88",
    "DIVISION.",
    "SECTION.",
    "PROCEDURE",
    "DATA",
    "WORKING-STORAGE",
    "PROGRAM-ID.",
    "begin",
    "end",
    "end.",
    "if",
    "then",
    "else",
    "for",
    ":=",
    "downto",
    "do",
    "while",
    "repeat",
    "until",
    "case",
    "of",
    "var",
    "const",
    "type",
    "record",
    "class",
    "procedure",
    "function",
    "Result",
    "Exit",
    "with",
    "goto",
    "asm",
    "try",
    "except",
    "finally",
    "WriteLn",
    "Format",
    "[",
    "]",
    "(",
    ")",
    "'",
    "\"",
    ".",
    ";",
    ":",
    ",",
    "^",
    "@",
    "+",
    "-",
    "*",
    "/",
    "**",
    "=",
    "<>",
    "<",
    ">",
    "AND",
    "OR",
    "NOT",
    "0",
    "1.5",
    "42",
    "WS-A",
    "WS-B",
    "X",
    "Y",
    "{",
    "}",
    "(*",
    "*)",
    "*>",
    "\n",
    "\n      *",
    "       ",
    "\t",
    "ñ",
    "€",
    "\u{0}",
    "#13",
    "$FF",
    "1e9",
    "99999999999999999999999",
];

fn noise(rng: &mut Rng) -> String {
    let mut out = String::new();
    let count = 1 + rng.below(80);
    for _ in 0..count {
        out.push_str(PIECES[rng.below(PIECES.len())]);
        if rng.below(3) > 0 {
            out.push(' ');
        }
    }
    out
}

fn run(source: SourceLanguage, target: TargetLanguage, code: &str) -> Result<(), EngineError> {
    engine::translate(
        &Request {
            source,
            target,
            code,
            file_name: Some("fuzz.txt"),
        },
        &Options {
            fragment: false,
            deadline: Some(Instant::now() + Duration::from_secs(5)),
            ..Options::default()
        },
    )
    .map(|_| ())
}

#[test]
fn garbage_never_panics() {
    let mut rng = Rng(0x5eed_1234_abcd_9876);
    let mut ok = 0;
    let mut failed = 0;
    for _ in 0..1500 {
        let code = noise(&mut rng);
        for source in [SourceLanguage::Cobol, SourceLanguage::Delphi] {
            let target = TargetLanguage::ALL[rng.below(TargetLanguage::ALL.len())];
            let outcome = std::panic::catch_unwind(|| run(source, target, &code));
            match outcome {
                Ok(Ok(())) => ok += 1,
                Ok(Err(_)) => failed += 1,
                Err(_) => panic!("pánico con la entrada {code:?} ({source:?} a {target:?})"),
            }
        }
    }
    assert!(ok + failed == 3000);
}

#[test]
fn random_bytes_never_panic() {
    let mut rng = Rng(42);
    for _ in 0..300 {
        let length = rng.below(400);
        let bytes: Vec<u8> = (0..length).map(|_| rng.next() as u8).collect();
        let code = String::from_utf8_lossy(&bytes).to_string();
        for source in [SourceLanguage::Cobol, SourceLanguage::Delphi] {
            let outcome = std::panic::catch_unwind(|| run(source, TargetLanguage::Java, &code));
            assert!(outcome.is_ok(), "pánico con {code:?}");
        }
    }
}

#[test]
fn mutated_samples_never_panic() {
    let mut rng = Rng(7);
    for sample in migrador_worker::samples::SAMPLES {
        let chars: Vec<char> = sample.code.chars().collect();
        for _ in 0..60 {
            let mut mutated = chars.clone();
            for _ in 0..1 + rng.below(4) {
                let position = rng.below(mutated.len().max(1));
                match rng.below(3) {
                    0 if !mutated.is_empty() => {
                        mutated.remove(position.min(mutated.len() - 1));
                    }
                    1 => mutated.insert(
                        position.min(mutated.len()),
                        ['(', ')', '.', '\'', '"', ';'][rng.below(6)],
                    ),
                    _ => {
                        let cut = rng.below(mutated.len().max(1));
                        mutated.truncate(cut.max(1));
                    }
                }
            }
            let code: String = mutated.into_iter().collect();
            for target in TargetLanguage::ALL {
                let outcome =
                    std::panic::catch_unwind(|| run(sample.source_language, target, &code));
                assert!(outcome.is_ok(), "pánico con {code:?}");
            }
        }
    }
}

#[test]
fn rejects_inputs_over_the_limits() {
    let big = "DISPLAY \"A\"\n".repeat(MAX_BYTES / 10);
    assert!(matches!(
        run(SourceLanguage::Cobol, TargetLanguage::Java, &big),
        Err(EngineError::TooLarge(_))
    ));
    let lines = "\n".repeat(MAX_LINES + 1) + "X";
    assert!(matches!(
        run(SourceLanguage::Delphi, TargetLanguage::Java, &lines),
        Err(EngineError::TooManyLines(_))
    ));
    assert!(matches!(
        run(SourceLanguage::Cobol, TargetLanguage::Java, "   \n  "),
        Err(EngineError::Empty)
    ));
}

#[test]
fn rejects_deep_nesting_with_position() {
    let cobol = format!(
        "{}DISPLAY \"X\"\n{}",
        "IF A > 1\n".repeat(80),
        "END-IF\n".repeat(80)
    );
    assert!(matches!(
        run(SourceLanguage::Cobol, TargetLanguage::Java, &cobol),
        Err(EngineError::TooDeep { .. })
    ));
    let delphi = format!("{}X := 1;{}", "begin ".repeat(100), " end;".repeat(100));
    assert!(matches!(
        run(SourceLanguage::Delphi, TargetLanguage::Go, &delphi),
        Err(EngineError::TooDeep { .. })
    ));
    let parens = format!("X := {}1{};", "(".repeat(200), ")".repeat(200));
    assert!(matches!(
        run(SourceLanguage::Delphi, TargetLanguage::Python, &parens),
        Err(EngineError::TooDeep { .. })
    ));
}

#[test]
fn long_expression_chains_do_not_overflow() {
    let chain = format!("COMPUTE WS-X = {}1", "1 + ".repeat(5000));
    let outcome = translate_isolated(
        Request {
            source: SourceLanguage::Cobol,
            target: TargetLanguage::Node,
            code: &chain,
            file_name: None,
        },
        Options::default(),
    );
    assert!(matches!(outcome, Err(EngineError::Syntax { .. })));
    let ok_chain = format!("X := {}1;", "1 + ".repeat(200));
    for target in TargetLanguage::ALL {
        let outcome = translate_isolated(
            Request {
                source: SourceLanguage::Delphi,
                target,
                code: &ok_chain,
                file_name: None,
            },
            Options::default(),
        );
        assert!(outcome.is_ok());
    }
}

#[test]
fn syntax_errors_report_line_and_column() {
    let error = run(
        SourceLanguage::Cobol,
        TargetLanguage::Java,
        "IF A > 1\n   DISPLAY \"X\"\nELSE ELSE\nEND-IF",
    )
    .expect_err("debe fallar");
    assert!(
        matches!(error, EngineError::Syntax { line: 3, .. }),
        "{error:?}"
    );
    let error = run(
        SourceLanguage::Delphi,
        TargetLanguage::Java,
        "begin\n  X := ;\nend.",
    )
    .expect_err("debe fallar");
    assert_eq!(
        error,
        EngineError::Syntax {
            line: 2,
            column: 8,
            message: "se esperaba una expresión y se encontró ';'".into()
        }
    );
}

#[test]
fn expired_deadline_reports_timeout() {
    let code = migrador_worker::samples::COBOL_PAYROLL;
    let outcome = engine::translate(
        &Request {
            source: SourceLanguage::Cobol,
            target: TargetLanguage::Java,
            code,
            file_name: None,
        },
        &Options {
            fragment: false,
            deadline: Some(Instant::now() - Duration::from_secs(1)),
            ..Options::default()
        },
    );
    let error = outcome.expect_err("debe expirar");
    assert_eq!(error, EngineError::Timeout);
    assert_eq!(error.to_string(), "timeout");
}

#[test]
fn prose_is_not_recognized() {
    let outcome = run(
        SourceLanguage::Cobol,
        TargetLanguage::Java,
        "hola esto no es codigo",
    );
    assert!(outcome.is_err());
}

#[test]
fn unit_function_calling_a_sibling_translates() {
    let code = "unit Tasas;\ninterface\nfunction Base(Valor: Currency): Currency;\nfunction Total(Valor: Currency): Currency;\nimplementation\nfunction Base(Valor: Currency): Currency;\nbegin\n  Result := Valor * 0.19;\nend;\nfunction Total(Valor: Currency): Currency;\nbegin\n  Result := Valor + Base(Valor);\nend;\nend.\n";
    for target in TargetLanguage::ALL {
        run(SourceLanguage::Delphi, target, code).expect("la unidad se traduce");
    }
}

#[test]
fn every_sample_project_file_translates_without_panic() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples");
    if !root.exists() {
        return;
    }
    let mut pending = vec![root];
    let mut seen = 0;
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let source = match path.extension().and_then(|ext| ext.to_str()) {
                Some("cbl" | "cpy") => SourceLanguage::Cobol,
                Some("pas") => SourceLanguage::Delphi,
                _ => continue,
            };
            let code = std::fs::read_to_string(&path).expect("muestra");
            for target in TargetLanguage::ALL {
                let outcome = std::panic::catch_unwind(|| run(source, target, &code));
                assert!(outcome.is_ok(), "pánico en {}", path.display());
            }
            seen += 1;
        }
    }
    assert!(seen > 0, "no se encontraron muestras en ../samples");
}
