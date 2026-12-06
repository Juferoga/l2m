struct Lc {
    localcontext: i64,
    dec_div_value: i64,
    ws_amt: i64,
    ws_t: i64,
}

impl Lc {
    fn new() -> Self {
        Self {
            localcontext: 5,
            dec_div_value: 5,
            ws_amt: 10_25,
            ws_t: 0,
        }
    }

    fn run(&mut self) {
        self.main_para();
    }

    fn main_para(&mut self) {
        self.ws_t = fit_pic(round_div(dec_div(dec_mul(i128::from(self.ws_amt), 10), 7), 10), 9, false);
        println!("{}{}{}", fmt_pic(i128::from(self.ws_t), 7, 2, false), fmt_pic(i128::from(self.localcontext), 4, 0, false), fmt_pic(i128::from(self.dec_div_value), 4, 0, false));
    }
}

fn main() {
    Lc::new().run();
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
