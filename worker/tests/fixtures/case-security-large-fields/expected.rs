#![allow(unused_assignments)]

// TODO(legacy2modern): COBOL-UNKNOWN (linea 6) 01 WS-ENORME PIC X(70000).
// TODO(legacy2modern): COBOL-OCCURS (linea 8) 05 WS-FILA PIC 9(4) OCCURS 999999999.

struct Grande {
    ws_largo: String,
    ws_item: [i64; 10],
}

impl Grande {
    fn new() -> Self {
        Self {
            ws_largo: String::from("ABC                                                                                                 "),
            ws_item: [0; 10],
        }
    }

    fn run(&mut self) {
        self.main_para();
    }

    fn main_para(&mut self) {
        // TODO(legacy2modern): COBOL-UNKNOWN (linea 13) MOVE "XYZ" TO WS-ENORME
        // TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-FILA ( 1 )
        self.ws_item[0] = 2;
        println!("[{}]", self.ws_largo);
        println!("{}", fmt_pic(i128::from(self.ws_item[0]), 4, 0, false));
    }
}

fn main() {
    Grande::new().run();
}

fn fmt_pic(value: i128, digits: usize, scale: usize, signed: bool) -> String {
    let width = digits + scale;
    let text = format!("{:0width$}", value.unsigned_abs());
    let text = &text[text.len() - width..];
    let body = if scale > 0 {
        format!("{}.{}", &text[..digits], &text[digits..])
    } else {
        text.to_string()
    };
    match (signed, value < 0) {
        (false, _) => body,
        (true, true) => format!("-{body}"),
        (true, false) => format!("+{body}"),
    }
}
