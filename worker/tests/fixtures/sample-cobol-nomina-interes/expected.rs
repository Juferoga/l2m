struct NominaInteres {
    ws_employee_name: String,
    ws_base_salary: i64,
    ws_overtime_hours: i64,
    ws_hour_rate: i64,
    ws_gross_pay: i64,
    ws_deduction: i64,
    ws_net_pay: i64,
    ws_category: i64,
    ws_principal: i64,
    ws_rate: i64,
    ws_month: i64,
    ws_interest: i64,
}

impl NominaInteres {
    fn new() -> Self {
        Self {
            ws_employee_name: String::from("ANA PRUEBA                    "),
            ws_base_salary: 2500000_00,
            ws_overtime_hours: 12,
            ws_hour_rate: 15625_50,
            ws_gross_pay: 0,
            ws_deduction: 0,
            ws_net_pay: 0,
            ws_category: 2,
            ws_principal: 1000000_00,
            ws_rate: 125,
            ws_month: 0,
            ws_interest: 0,
        }
    }

    fn run(&mut self) {
        self.main_proc();
    }

    fn main_proc(&mut self) {
        self.payroll();
        self.interest();
        println!("PROCESO TERMINADO");
    }

    fn payroll(&mut self) {
        self.ws_gross_pay = narrow(dec_add(i128::from(self.ws_base_salary), dec_mul(i128::from(self.ws_overtime_hours), i128::from(self.ws_hour_rate))));
        if self.ws_category == 1 {
            self.ws_deduction = 50000_00;
        } else if self.ws_category >= 2 && self.ws_category <= 3 {
            self.ws_deduction = 120000_00;
        } else {
            self.ws_deduction = 0;
        }
        self.ws_net_pay = fit_pic(dec_sub(i128::from(self.ws_gross_pay), i128::from(self.ws_deduction)), 11, false);
        if self.ws_category == 2 || self.ws_category == 3 {
            println!("EMPLEADO SENIOR: {}", self.ws_employee_name);
        }
        println!("NETO A PAGAR: {}", fmt_pic(i128::from(self.ws_net_pay), 9, 2, false));
    }

    fn interest(&mut self) {
        self.ws_month = 1;
        while self.ws_month <= 12 {
            self.ws_interest = fit_pic(round_div(dec_mul(i128::from(self.ws_principal), i128::from(self.ws_rate)), 10000), 9, false);
            self.ws_principal = fit_pic(dec_add(i128::from(self.ws_principal), i128::from(self.ws_interest)), 11, false);
            self.ws_month += 1;
        }
        println!("SALDO FINAL: {}", fmt_pic(i128::from(self.ws_principal), 9, 2, false));
    }
}

fn main() {
    NominaInteres::new().run();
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
