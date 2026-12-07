struct LegacyProgram {
    ws_total_amount: i64,
    ws_price: i64,
    ws_qty: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_total_amount: 0,
            ws_price: 0,
            ws_qty: 0,
        }
    }

    fn run(&mut self) {
        self.ws_total_amount = narrow(dec_mul(dec_mul(i128::from(self.ws_price), i128::from(self.ws_qty)), 100));
        if i128::from(self.ws_total_amount) > 1000_50 {
            println!("DESCUENTO");
            self.ws_total_amount = narrow(dec_sub(i128::from(self.ws_total_amount), 50_00));
        }
        println!("TOTAL: {}", format_scaled(i128::from(self.ws_total_amount), 2));
    }
}

fn main() {
    LegacyProgram::new().run();
}

fn dec_sub(left: i128, right: i128) -> i128 {
    left.checked_sub(right).expect("desbordamiento decimal")
}

fn dec_mul(left: i128, right: i128) -> i128 {
    left.checked_mul(right).expect("desbordamiento decimal")
}

fn narrow(value: i128) -> i64 {
    i64::try_from(value).expect("desbordamiento decimal: el valor no cabe en i64")
}

fn format_scaled(value: i128, scale: usize) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let text = format!("{:0width$}", value.unsigned_abs(), width = scale + 1);
    if scale == 0 {
        return format!("{sign}{text}");
    }
    let (whole, fraction) = text.split_at(text.len() - scale);
    format!("{sign}{whole}.{fraction}")
}
