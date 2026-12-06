struct Funciones {
    ws_nombre: String,
    ws_texto: String,
    ws_a: i64,
    ws_resto: i64,
    ws_fecha: String,
}

impl Funciones {
    fn new() -> Self {
        Self {
            ws_nombre: String::from("  ana ruiz  "),
            ws_texto: String::from("            "),
            ws_a: -17,
            ws_resto: 0,
            ws_fecha: String::from("        "),
        }
    }

    fn run(&mut self) {
        self.ws_texto = format!("{:<12.12}", self.ws_nombre.trim().to_string().to_uppercase());
        self.ws_resto = fit_pic(i128::from((self.ws_a % 5 + 5) % 5), 4, true);
        self.ws_fecha = format!("{:<8.8}", current_date()[0..8].to_string());
        println!("{} {}", self.ws_texto, fmt_pic(i128::from(self.ws_resto), 4, 0, true));
    }
}

fn main() {
    Funciones::new().run();
}

fn current_date() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0);
    let days = millis.div_euclid(86_400_000);
    let rest = millis.rem_euclid(86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}{:02}{:02}{:02}{:02}+0000",
        rest / 3_600_000,
        rest / 60_000 % 60,
        rest / 1_000 % 60,
        rest % 1_000 / 10
    )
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
