struct Grandes {
    ws_capital: i64,
    ws_tasa: i64,
    ws_interes: i64,
    ws_interes_t: i64,
    ws_cuota: i64,
    ws_parte: i64,
    ws_factor: i64,
    ws_saldo: i64,
    ws_total: i64,
}

impl Grandes {
    fn new() -> Self {
        Self {
            ws_capital: 987654321012345_67,
            ws_tasa: 123457,
            ws_interes: 0,
            ws_interes_t: 0,
            ws_cuota: 0,
            ws_parte: 0,
            ws_factor: 1_07,
            ws_saldo: 0,
            ws_total: 0,
        }
    }

    fn run(&mut self) {
        self.ws_interes = fit_pic(round_div(dec_mul(i128::from(self.ws_capital), i128::from(self.ws_tasa)), 1000000), 17, false);
        println!("INTERES: {}", fmt_pic(i128::from(self.ws_interes), 15, 2, false));
        self.ws_interes_t = fit_pic(dec_div(dec_mul(i128::from(self.ws_capital), i128::from(self.ws_tasa)), 1000000), 17, false);
        println!("INTERES TRUNCADO: {}", fmt_pic(i128::from(self.ws_interes_t), 15, 2, false));
        self.ws_cuota = fit_pic(round_div(dec_div(dec_div(dec_div(dec_mul(i128::from(self.ws_capital), 1000), 7), 3), 11), 10), 17, false);
        println!("CUOTA: {}", fmt_pic(i128::from(self.ws_cuota), 13, 4, false));
        self.ws_cuota = fit_pic(dec_div(dec_div(dec_mul(i128::from(self.ws_capital), 10000), i128::from(self.ws_factor)), 12), 17, false);
        println!("CUOTA TRUNCADA: {}", fmt_pic(i128::from(self.ws_cuota), 13, 4, false));
        self.ws_parte = fit_pic(round_div(dec_div(dec_mul(dec_div(dec_mul(i128::from(self.ws_capital), 1000000), 3), 7), 11_000), 10), 17, false);
        println!("PARTE: {}", fmt_pic(i128::from(self.ws_parte), 13, 4, false));
        self.ws_parte = fit_pic(dec_div(dec_div(dec_div(dec_mul(i128::from(self.ws_interes), 10000), 9), 1_5), 360), 17, false);
        println!("PARTE DIARIA: {}", fmt_pic(i128::from(self.ws_parte), 13, 4, false));
        self.ws_saldo = narrow(dec_sub(i128::from(self.ws_interes), i128::from(self.ws_capital)));
        println!("SALDO: {}", fmt_pic(i128::from(self.ws_saldo), 15, 2, true));
        self.ws_total = fit_pic(round_div(dec_add(dec_mul(dec_mul(i128::from(self.ws_capital), i128::from(self.ws_tasa)), i128::from(self.ws_factor)), dec_mul(i128::from(self.ws_capital), 100000000)), 100000000), 18, false);
        println!("TOTAL: {}", fmt_pic(i128::from(self.ws_total), 16, 2, false));
    }
}

fn main() {
    Grandes::new().run();
}

fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect("desbordamiento decimal")
}

fn dec_sub(left: i128, right: i128) -> i128 {
    left.checked_sub(right).expect("desbordamiento decimal")
}

fn dec_mul(left: i128, right: i128) -> i128 {
    left.checked_mul(right).expect("desbordamiento decimal")
}

fn dec_div(left: i128, right: i128) -> i128 {
    left.checked_div(right).expect("desbordamiento decimal o división por cero")
}

fn round_div(value: i128, divisor: i128) -> i128 {
    let half = divisor / 2;
    let biased = if value < 0 {
        value.checked_sub(half)
    } else {
        value.checked_add(half)
    };
    biased
        .and_then(|biased| biased.checked_div(divisor))
        .expect("desbordamiento decimal o división por cero")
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
