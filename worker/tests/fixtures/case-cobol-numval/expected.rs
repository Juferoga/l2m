struct NumvalExacto {
    ws_precio_txt: String,
    ws_precio: i64,
    ws_redondo: i64,
    ws_cantidad: i64,
    ws_rechazos: i64,
}

impl NumvalExacto {
    fn new() -> Self {
        Self {
            ws_precio_txt: String::from("  1234.56CR "),
            ws_precio: 0,
            ws_redondo: 0,
            ws_cantidad: 0,
            ws_rechazos: 0,
        }
    }

    fn run(&mut self) {
        if test_numval(&self.ws_precio_txt) != 0 {
            self.ws_rechazos = fit_pic(i128::from(self.ws_rechazos + 1), 4, false);
        } else {
            self.ws_precio = fit_pic(dec_div(numval(&self.ws_precio_txt, 8), 1000000), 9, true);
            self.ws_redondo = fit_pic(round_div(dec_mul(numval(&self.ws_precio_txt, 8), 2), 10000000), 8, true);
            self.ws_cantidad = fit_pic(dec_div(numval(" 42 ", 8), 100000000), 4, false);
        }
        println!("{} {} {}", fmt_pic(i128::from(self.ws_precio), 7, 2, true), fmt_pic(i128::from(self.ws_redondo), 7, 1, true), fmt_pic(i128::from(self.ws_cantidad), 4, 0, false));
        println!("RECHAZOS {}", fmt_pic(i128::from(self.ws_rechazos), 4, 0, false));
    }
}

fn main() {
    NumvalExacto::new().run();
}

fn numval(text: &str, scale: u32) -> i128 {
    let bytes = text.trim_end_matches([' ', '\0']).as_bytes();
    let mut digits = String::new();
    let mut decimals = 0u32;
    let mut point = false;
    let mut sign = 0;
    for (i, &ch) in bytes.iter().enumerate() {
        if let Some(&next) = bytes.get(i + 1) {
            let pair = [ch.to_ascii_uppercase(), next.to_ascii_uppercase()];
            if &pair == b"CR" || &pair == b"DB" {
                sign = -1;
                break;
            }
        }
        match ch {
            b'0' if digits.is_empty() && !point => {}
            b'0'..=b'9' => {
                digits.push(char::from(ch));
                decimals += u32::from(point);
            }
            b'+' | b'-' if sign == 0 => sign = if ch == b'-' { -1 } else { 1 },
            b'.' => point = true,
            _ => {}
        }
    }
    while decimals > scale {
        digits.pop();
        decimals -= 1;
    }
    let mut value: i128 = if digits.is_empty() {
        0
    } else {
        digits.parse().expect("desbordamiento decimal en NUMVAL")
    };
    for _ in decimals..scale {
        value = value.checked_mul(10).expect("desbordamiento decimal en NUMVAL");
    }
    if sign < 0 { -value } else { value }
}

fn test_numval(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let size = bytes.len();
    let at = |index: usize| i64::try_from(index).unwrap_or(i64::MAX);
    if size == 0 {
        return 1;
    }
    let mut n = 0;
    let mut sign = false;
    while n < size {
        match bytes[n] {
            b'0'..=b'9' | b'.' => break,
            b'+' | b'-' if sign => return at(n + 1),
            b'+' | b'-' => sign = true,
            b' ' => {}
            _ => return at(n + 1),
        }
        n += 1;
    }
    if n == size {
        return at(size + 1);
    }
    let mut digits = 0;
    let mut point = false;
    let mut space = false;
    while n < size {
        match bytes[n] {
            b'0'..=b'9' => {
                digits += 1;
                if digits > 38 || space {
                    return at(n + 1);
                }
            }
            b'.' => {
                if point || space {
                    return at(n + 1);
                }
                point = true;
                if digits > 0 && !bytes[n - 1].is_ascii_digit() {
                    return at(n + 1);
                }
                if digits == 0 && n + 1 < size && !bytes[n + 1].is_ascii_digit() {
                    return at(n + 2);
                }
            }
            b' ' => space = true,
            b'+' | b'-' => {
                if sign {
                    return at(n + 1);
                }
                n += 1;
                break;
            }
            ch @ (b'C' | b'D') => {
                if sign {
                    return at(n + 1);
                }
                let next = if ch == b'C' { b'R' } else { b'B' };
                if bytes.get(n + 1) == Some(&next) {
                    n += 2;
                    break;
                }
                return at(n + 2);
            }
            _ => return at(n + 1),
        }
        n += 1;
    }
    if digits == 0 {
        return at(size + 1);
    }
    match bytes[n..].iter().position(|&ch| ch != b' ') {
        Some(offset) => at(n + offset + 1),
        None => 0,
    }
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
