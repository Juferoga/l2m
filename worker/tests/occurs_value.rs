use migrador_worker::engine::{self, Options, Request};
use migrador_worker::model::{JobResult, SourceLanguage, TargetLanguage};

fn run(target: TargetLanguage, code: &str) -> JobResult {
    engine::translate(
        &Request {
            source: SourceLanguage::Cobol,
            target,
            code,
            file_name: None,
        },
        &Options::default(),
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .result
}

fn cobol(working: &str, procedure: &str) -> String {
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n{working}\nPROCEDURE DIVISION.\n{procedure}\n    STOP RUN.\n"
    )
}

fn messages(result: &JobResult) -> Vec<String> {
    result
        .report
        .warnings
        .iter()
        .map(|warning| warning.message.clone())
        .collect()
}

const TABLE: &str = "01 WS-SEMANA.\n   05 WS-VENTA OCCURS 7 TIMES.\n      10 WS-ESTADO PIC X VALUE \"P\".\n      10 WS-CODIGO PIC X(4) VALUE \"AB\".\n      10 WS-CANT PIC 9(3) VALUE 5.\n      10 WS-PRECIO PIC S9(3)V99 VALUE -1.25.\n      10 WS-NOTA PIC 9(2).\n01 WS-TABLA.\n   05 WS-DIGITO PIC 9 OCCURS 5 TIMES VALUE 3.";

const SHOW: &str =
    "    DISPLAY WS-ESTADO(7) WS-CODIGO(1) WS-CANT(2) WS-PRECIO(3) WS-NOTA(4) WS-DIGITO(5).";

#[test]
fn value_inside_occurs_fills_every_element() {
    let code = cobol(TABLE, SHOW);
    let expected: [(TargetLanguage, &[&str]); 5] = [
        (
            TargetLanguage::Java,
            &[
                "Arrays.fill(wsEstado, \"P\");",
                "Arrays.fill(wsCodigo, \"AB  \");",
                "Arrays.fill(wsCant, 5);",
                "Arrays.fill(wsPrecio, new BigDecimal(\"-1.25\"));",
                "Arrays.fill(wsDigito, 3);",
                "private int[] wsNota = new int[7];",
            ],
        ),
        (
            TargetLanguage::Node,
            &[
                "let wsEstado = new Array(7).fill(\"P\");",
                "let wsCodigo = new Array(7).fill(\"AB  \");",
                "let wsCant = new Array(7).fill(5);",
                "let wsPrecio = new Array(7).fill(-1_25n);",
                "let wsNota = new Array(7).fill(0);",
                "let wsDigito = new Array(5).fill(3);",
            ],
        ),
        (
            TargetLanguage::Python,
            &[
                "ws_estado = [\"P\"] * 7",
                "ws_codigo = [\"AB  \"] * 7",
                "ws_cant = [5] * 7",
                "ws_precio = [Decimal(\"-1.25\")] * 7",
                "ws_nota = [0] * 7",
                "ws_digito = [3] * 5",
            ],
        ),
        (
            TargetLanguage::Go,
            &[
                "var wsEstado = func() (items [7]string) { for i := range items { items[i] = \"P\" }; return }()",
                "items[i] = \"AB  \"",
                "var wsCant = func() (items [7]int) { for i := range items { items[i] = 5 }; return }()",
                "items[i] = -1_25",
                "var wsNota [7]int",
                "var wsDigito = func() (items [5]int) { for i := range items { items[i] = 3 }; return }()",
            ],
        ),
        (
            TargetLanguage::Rust,
            &[
                "ws_estado: std::array::from_fn(|_| String::from(\"P\")),",
                "ws_codigo: std::array::from_fn(|_| String::from(\"AB  \")),",
                "ws_cant: [5; 7],",
                "ws_precio: [-1_25; 7],",
                "ws_nota: [0; 7],",
                "ws_digito: [3; 5],",
            ],
        ),
    ];
    for (target, fragments) in expected {
        let result = run(target, &code);
        for fragment in fragments {
            assert!(
                result.code.contains(fragment),
                "{target:?} sin {fragment}:\n{}",
                result.code
            );
        }
        assert!(
            messages(&result)
                .iter()
                .all(|message| !message.contains("no se replica")),
            "{target:?}: {:?}",
            messages(&result)
        );
        assert!(!result.code.contains("TODO"), "{}", result.code);
    }
}

#[test]
fn value_all_and_spaces_inside_occurs_fill_the_whole_width() {
    let code = cobol(
        "01 WS-T.\n   05 WS-RAYA PIC X(3) OCCURS 2 TIMES VALUE ALL \"-\".\n   05 WS-VACIO PIC X(2) OCCURS 2 TIMES VALUE SPACES.\n   05 WS-CERO PIC 9(2) OCCURS 2 TIMES VALUE ZERO.",
        "    DISPLAY WS-RAYA(2) WS-VACIO(1) WS-CERO(1).",
    );
    let result = run(TargetLanguage::Python, &code);
    assert!(
        result.code.contains("ws_raya = [\"---\"] * 2"),
        "{}",
        result.code
    );
    assert!(
        result.code.contains("ws_vacio = [\"  \"] * 2"),
        "{}",
        result.code
    );
    assert!(result.code.contains("ws_cero = [0] * 2"), "{}", result.code);
}

#[test]
fn initialize_of_the_table_does_not_restore_value() {
    let code = cobol(
        TABLE,
        "    INITIALIZE WS-SEMANA.\n    INITIALIZE WS-DIGITO.",
    );
    for target in TargetLanguage::ALL {
        let result = run(target, &code);
        let notes = messages(&result);
        assert!(
            notes
                .iter()
                .any(|message| message.contains("INITIALIZE del arreglo")),
            "{target:?}: {notes:?}"
        );
        assert!(result.code.contains("TODO"), "{}", result.code);
    }
}
