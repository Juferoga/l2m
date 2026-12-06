struct Neg {
    ws_a: i64,
    ws_b: i64,
    ws_c: f64,
    ws_d: f64,
}

impl Neg {
    fn new() -> Self {
        Self {
            ws_a: 0,
            ws_b: 10,
            ws_c: 0.0,
            ws_d: 3.0,
        }
    }

    fn run(&mut self) {
        self.main_para();
    }

    fn main_para(&mut self) {
        self.ws_a = -(-self.ws_b);
        self.ws_a = -(-self.ws_b);
        self.ws_c = -(-self.ws_d);
        println!("{} {}", fmt_pic(i128::from(self.ws_a), 4, 0, true), fmt_pic(i128::from(self.ws_b), 4, 0, true));
        if self.ws_c == self.ws_d {
            println!("C OK");
        }
    }
}

fn main() {
    Neg::new().run();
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
