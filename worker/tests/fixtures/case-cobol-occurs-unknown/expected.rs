#![allow(dead_code)]

// TODO(legacy2modern): COBOL-OCCURS (linea 8) 10 WS-CELL PIC 9(4) OCCURS 4 TIMES.

struct Tablas {
    ws_n: i64,
    ws_value: [i64; 10],
    ws_text: String,
    ws_out: String,
    l2m_texto: String,
    l2m_posicion: i64,
    l2m_largo: i64,
}

impl Tablas {
    fn new() -> Self {
        Self {
            ws_n: 3,
            ws_value: [0; 10],
            ws_text: String::from("ABC       "),
            ws_out: String::from("                    "),
            l2m_texto: String::from(""),
            l2m_posicion: 0,
            l2m_largo: 0,
        }
    }

    fn run(&mut self) {
        // TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-CELL ( 1 2 )
        self.ws_value[1] = 7;
        self.ws_text = format!("{:<10.10}", accept_line());
        self.l2m_texto = String::from("");
        self.l2m_posicion = self.ws_text.find(" ").map_or(0, |at| at as i64 + 1);
        if self.l2m_posicion > 0 {
            self.l2m_texto += &self.ws_text[0..(self.l2m_posicion - 1) as usize].to_string();
        } else {
            self.l2m_texto += &self.ws_text;
        }
        self.l2m_largo = self.l2m_texto.len() as i64;
        if self.l2m_largo > 20 {
            self.l2m_largo = 20;
        }
        self.ws_out = format!("{}{}", self.l2m_texto[0..self.l2m_largo as usize].to_string(), self.ws_out[self.l2m_largo as usize..(self.l2m_largo + (20 - self.l2m_largo)) as usize].to_string());
        self.ws_out = format!("{:<20.20}", self.ws_text[0..2].to_string());
        println!("{} {}", self.ws_text.to_uppercase(), fmt_pic(i128::from(self.ws_value[1]), 4, 0, false));
    }
}

fn main() {
    Tablas::new().run();
}

fn accept_line() -> String {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).expect("stdin");
    if line.ends_with('\n') {
        line.pop();
    }
    if line.ends_with('\r') {
        line.pop();
    }
    line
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
