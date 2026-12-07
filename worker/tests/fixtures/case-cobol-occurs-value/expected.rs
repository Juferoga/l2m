struct Semana {
    ws_i: i64,
    ws_pendientes: i64,
    ws_estado: [String; 7],
    ws_codigo: [String; 7],
    ws_cant: [i64; 7],
    ws_precio: [i64; 7],
    ws_nota: [i64; 7],
    ws_digito: [i64; 5],
}

impl Semana {
    fn new() -> Self {
        Self {
            ws_i: 0,
            ws_pendientes: 0,
            ws_estado: std::array::from_fn(|_| String::from("P")),
            ws_codigo: std::array::from_fn(|_| String::from("AB  ")),
            ws_cant: [5; 7],
            ws_precio: [-1_25; 7],
            ws_nota: [0; 7],
            ws_digito: [3; 5],
        }
    }

    fn run(&mut self) {
        self.ws_i = 1;
        while self.ws_i <= 7 {
            if (self.ws_estado[(self.ws_i - 1) as usize]) == "P" {
                self.ws_pendientes = fit_pic(i128::from(self.ws_pendientes + 1), 1, false);
            }
            self.ws_i += 1;
        }
        println!("{} {}{}", fmt_pic(i128::from(self.ws_pendientes), 1, 0, false), self.ws_codigo[0], fmt_pic(i128::from(self.ws_cant[1]), 3, 0, false));
        println!("{} {} {}", fmt_pic(i128::from(self.ws_precio[2]), 3, 2, true), fmt_pic(i128::from(self.ws_nota[3]), 2, 0, false), fmt_pic(i128::from(self.ws_digito[4]), 1, 0, false));
    }
}

fn main() {
    Semana::new().run();
}

fn narrow(value: i128) -> i64 {
    i64::try_from(value).expect("desbordamiento decimal: el valor no cabe en i64")
}

fn fit_pic(value: i128, width: u32, signed: bool) -> i64 {
    let kept = value % 10i128.pow(width);
    narrow(if signed { kept } else { kept.abs() })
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
