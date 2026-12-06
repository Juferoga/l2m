#![allow(dead_code)]

struct Coll {
    round_div_value: i64,
    fmt_pic_value: i64,
    fit_pic_value: i64,
    format_scaled_value: i64,
    round_half_even: i64,
    scale_float: i64,
    dec_add_value: i64,
    pow10: i64,
    big: i64,
    strconv: i64,
    strings: i64,
    self_value: i64,
    locale: i64,
    decimal: i64,
    round_half_even_x: i64,
    ws_amt: i64,
    ws_ed: String,
    ws_t: i64,
}

impl Coll {
    fn new() -> Self {
        Self {
            round_div_value: 5,
            fmt_pic_value: 6,
            fit_pic_value: 6,
            format_scaled_value: 6,
            round_half_even: 6,
            scale_float: 6,
            dec_add_value: 6,
            pow10: 6,
            big: 6,
            strconv: 6,
            strings: 6,
            self_value: 6,
            locale: 6,
            decimal: 6,
            round_half_even_x: 6,
            ws_amt: 10_25,
            ws_ed: String::new(),
            ws_t: 0,
        }
    }

    fn run(&mut self) {
        self.main_para();
    }

    fn editar_ws_ed(valor: i64) -> String {
        let digitos: String = fmt_pic(i128::from(valor), 4, 2, false);
        let mut result: String = String::from("");
        if digitos[0..1].to_string() == "0" {
            result += " ";
        } else {
            result += &digitos[0..1].to_string();
        }
        if digitos[0..1].to_string() == "0" {
            result += " ";
        } else {
            result += ",";
        }
        if digitos[0..2].to_string() == "00" {
            result += " ";
        } else {
            result += &digitos[1..2].to_string();
        }
        if digitos[0..3].to_string() == "000" {
            result += " ";
        } else {
            result += &digitos[2..3].to_string();
        }
        result += &digitos[3..4].to_string();
        result += ".";
        result += &digitos[5..6].to_string();
        result += &digitos[6..7].to_string();
        result
    }

    fn main_para(&mut self) {
        self.ws_t = fit_pic(round_div(dec_div(dec_mul(i128::from(self.ws_amt), 10), 3), 10), 9, false);
        self.ws_t = fit_pic(round_div(dec_div(dec_mul(i128::from(self.ws_amt), 10), 7), 10), 9, false);
        self.ws_ed = Self::editar_ws_ed(self.ws_amt);
        self.round_div_value = fit_pic(i128::from(self.round_div_value + self.fmt_pic_value + self.fit_pic_value + self.big + self.format_scaled_value + self.scale_float + self.dec_add_value + self.pow10 + self.strconv + self.strings + self.self_value + self.locale + self.decimal + self.round_half_even), 4, false);
        println!("{} {} {}", self.ws_ed, fmt_pic(i128::from(self.ws_t), 7, 2, false), fmt_pic(i128::from(self.round_div_value), 4, 0, false));
        Self::round_div_p();
        Self::fmt_pic_p();
    }

    fn round_div_p() {
        println!("P1");
    }

    fn fmt_pic_p() {
        println!("P2");
    }
}

fn main() {
    Coll::new().run();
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
