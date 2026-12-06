struct Hostil {
    ws_a: String,
    ws_n: i64,
}

impl Hostil {
    fn new() -> Self {
        Self {
            ws_a: String::from("a\\\\u000a`${x}{}%s'\u{202e}\u{2066}z         "),
            ws_n: 5,
        }
    }

    fn run(&mut self) {
        println!("HOLA {{}} {}", fmt_pic(i128::from(self.ws_n), 3, 0, false));
        println!("q\\\\u000a`${{x}}{{y}}%s'\u{2028}\u{1}{} {}", fmt_pic(i128::from(self.ws_n), 3, 0, false), self.ws_a);
        println!("fin\\{}", fmt_pic(i128::from(self.ws_n), 3, 0, false));
        // TODO(legacy2modern): COBOL-EXEC-SQL (linea 11) EXEC SQL SELECT "/u000aSystem.out.println("PWNED");//" END-EXEC
        // TODO(legacy2modern): COBOL-EXEC-SQL (linea 12) EXEC SQL SELECT "* / ? /u000d PWNED" END-EXEC
    }
}

fn main() {
    Hostil::new().run();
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
