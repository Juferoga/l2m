struct Verbos {
    ws_a: i64,
    ws_b: i64,
    ws_q: i64,
    ws_r: i64,
    ws_avg: i64,
    ws_name: String,
    ws_flag: String,
    ws_item: [i64; 5],
    ws_i: i64,
    ws_count: i64,
    ws_code: String,
}

impl Verbos {
    fn new() -> Self {
        Self {
            ws_a: 10,
            ws_b: 3,
            ws_q: 0,
            ws_r: 0,
            ws_avg: 0,
            ws_name: String::from("                    "),
            ws_flag: String::from("N"),
            ws_item: [0; 5],
            ws_i: 0,
            ws_count: 0,
            ws_code: String::from("B1"),
        }
    }

    fn run(&mut self) {
        self.flujo(0, 2);
    }

    fn main_para(&mut self) -> i64 {
        self.ws_q = fit_pic(i128::from(self.ws_a / self.ws_b), 5, false);
        self.ws_r = fit_pic(i128::from(self.ws_a - self.ws_q * self.ws_b), 5, false);
        self.ws_avg = fit_pic(round_div(dec_div(dec_mul(i128::from(self.ws_a), 1000), i128::from(self.ws_b)), 10), 7, false);
        self.ws_a = fit_pic(i128::from(self.ws_a * 2), 5, true);
        self.ws_count = fit_pic(i128::from(self.ws_count + 3), 3, false);
        self.ws_count = fit_pic(i128::from(self.ws_count - 1), 3, false);
        self.ws_avg = fit_pic(dec_div(dec_mul(i128::from(self.ws_a + self.ws_b), 100), 2), 7, false);
        self.ws_name = String::from("ANA                 ");
        self.ws_flag = String::from("Y");
        if self.ws_flag == "Y" && self.ws_a > 5 || self.ws_b == 3 {
            println!("SI {}", self.ws_name);
        }
        if self.ws_a != 0 && self.ws_flag != "N" {
            println!("A={}", fmt_pic(i128::from(self.ws_a), 5, 0, true));
        }
        self.ws_i = 1;
        while self.ws_i <= 5 {
            self.ws_item[(self.ws_i - 1) as usize] = self.ws_i;
            self.ws_count = fit_pic(i128::from(self.ws_count + self.ws_item[(self.ws_i - 1) as usize]), 3, false);
            self.ws_i += 1;
        }
        for _ in 0..3 {
            println!("VUELTA");
        }
        while self.ws_count >= 10 {
            self.ws_count = fit_pic(i128::from(self.ws_count - 10), 3, false);
        }
        if self.ws_a > 100 {
            println!("GRANDE");
        } else if self.ws_a > 10 && self.ws_b < 5 {
            println!("MEDIO");
        } else {
            println!("PEQUENO");
        }
        match self.ws_code.as_str() {
            "A1" | "B1" => {
                println!("CODIGO AB");
            }
            _ => {}
        }
        if is_numeric(&self.ws_name) {
            println!("NUMERICO");
        }
        self.ws_name = String::from("                    ");
        self.ws_count = 0;
        self.flujo(1, 2);
        println!("FIN {}", fmt_pic(i128::from(self.ws_count), 3, 0, false));
        -2
    }

    fn sub_para(&self) -> i64 {
        if self.ws_count > 0 {
            return 2;
        }
        println!("SUB");
        -1
    }

    fn sub_exit() -> i64 {
        -1
    }

    fn flujo(&mut self, inicio: i64, fin: i64) {
        let mut siguiente: i64;
        let mut actual: i64 = inicio;
        while actual >= 0 {
            siguiente = -1;
            match actual {
                0 => {
                    siguiente = self.main_para();
                }
                1 => {
                    siguiente = self.sub_para();
                }
                2 => {
                    siguiente = Self::sub_exit();
                }
                _ => {}
            }
            if siguiente == -2 {
                return;
            } else if siguiente >= 0 {
                actual = siguiente;
            } else if actual == fin || actual >= 2 {
                return;
            } else {
                actual += 1;
            }
        }
    }
}

fn main() {
    Verbos::new().run();
}

fn is_numeric(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit())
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
