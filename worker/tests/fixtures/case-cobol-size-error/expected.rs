struct Trunca {
    a: i64,
    b: i64,
    c: i64,
    d: i64,
    n: i64,
}

impl Trunca {
    fn new() -> Self {
        Self {
            a: 999,
            b: 0,
            c: 0,
            d: 0,
            n: 12345,
        }
    }

    fn run(&mut self) {
        self.a = fit_pic(i128::from(self.a + 1), 3, false);
        println!("A {}", fmt_pic(i128::from(self.a), 3, 0, false));
        self.a = fit_pic(1005, 3, false);
        println!("A {}", fmt_pic(i128::from(self.a), 3, 0, false));
        self.a = fit_pic(-7, 3, false);
        println!("A {}", fmt_pic(i128::from(self.a), 3, 0, false));
        self.b = fit_pic(-1234, 3, true);
        println!("B {}", fmt_pic(i128::from(self.b), 3, 0, true));
        self.c = fit_pic(12345_67, 5, false);
        println!("C {}", fmt_pic(i128::from(self.c), 3, 2, false));
        self.c = fit_pic(12345_68, 5, false);
        println!("C {}", fmt_pic(i128::from(self.c), 3, 2, false));
        self.d = fit_pic(round_div(dec_sub(0, 99999_995), 10), 5, true);
        println!("D {}", fmt_pic(i128::from(self.d), 3, 2, true));
        self.a = fit_pic(i128::from(self.n), 3, false);
        println!("A {}", fmt_pic(i128::from(self.a), 3, 0, false));
        self.a = fit_pic(-5, 3, false);
        println!("A {}", fmt_pic(i128::from(self.a), 3, 0, false));
        self.a = 7;
        if 1000 + self.a < 1000 && 1000 + self.a > -1000 {
            self.a = fit_pic(i128::from(1000 + self.a), 3, false);
            println!("OK {}", fmt_pic(i128::from(self.a), 3, 0, false));
        } else {
            println!("SIZE ERROR {}", fmt_pic(i128::from(self.a), 3, 0, false));
        }
        if 1 + self.a < 1000 && 1 + self.a > -1000 {
            self.a = fit_pic(i128::from(1 + self.a), 3, false);
            println!("OK {}", fmt_pic(i128::from(self.a), 3, 0, false));
        } else {
            println!("SIZE ERROR {}", fmt_pic(i128::from(self.a), 3, 0, false));
        }
        if self.a + 995 < 1000 && self.a + 995 > -1000 {
            self.a = fit_pic(i128::from(self.a + 995), 3, false);
        } else {
            println!("SIZE ERROR {}", fmt_pic(i128::from(self.a), 3, 0, false));
        }
        if 999_995 < 999_995 && 999_995 > -999_995 {
            self.c = fit_pic(1000_00, 5, false);
        } else {
            println!("SIZE ERROR C {}", fmt_pic(i128::from(self.c), 3, 2, false));
        }
        if 999_995 < 1000_000 && 999_995 > -1000_000 {
            self.c = fit_pic(999_99, 5, false);
            println!("OK C {}", fmt_pic(i128::from(self.c), 3, 2, false));
        } else {
            println!("SIZE ERROR C {}", fmt_pic(i128::from(self.c), 3, 2, false));
        }
        if -5 < 1000 && -5 > -1000 {
            self.a = fit_pic(-5, 3, false);
            println!("OK NEG {}", fmt_pic(i128::from(self.a), 3, 0, false));
        } else {
            println!("SIZE ERROR NEG {}", fmt_pic(i128::from(self.a), 3, 0, false));
        }
        println!("DIV0 {}", fmt_pic(i128::from(self.a), 3, 0, false));
    }
}

fn main() {
    Trunca::new().run();
}

fn dec_sub(left: i128, right: i128) -> i128 {
    left.checked_sub(right).expect("desbordamiento decimal")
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
