#![allow(dead_code)]

const MAX_ITEMS: i64 = 5;
const TAX_RATE: f64 = 0.19;

struct Inventario {
    prices: [i64; 5],
    stock: [i64; 5],
    i: i64,
    total: i64,
    amount: i64,
    level: String,
}

impl Inventario {
    fn new() -> Self {
        Self {
            prices: [0; 5],
            stock: [0; 5],
            i: 0,
            total: 0,
            amount: 0,
            level: String::new(),
        }
    }

    fn run(&mut self) {
        self.i = 1;
        while self.i <= MAX_ITEMS {
            self.prices[(self.i - 1) as usize] = narrow(dec_mul(dec_mul(1250_50, i128::from(self.i)), 100));
            self.stock[(self.i - 1) as usize] = self.i * 4;
            self.i += 1;
        }
        self.total = 0;
        self.amount = 0;
        self.i = 1;
        while self.i <= MAX_ITEMS {
            self.amount = narrow(dec_add(i128::from(self.amount), i128::from(Self::item_value(self.prices[(self.i - 1) as usize], self.stock[(self.i - 1) as usize]))));
            self.total += self.stock[(self.i - 1) as usize];
            self.i += 1;
        }
        loop {
            self.i -= 1;
            if self.i <= 1 {
                break;
            }
        }
        self.level = Self::classify(self.total);
        println!("Unidades: {} ({})", self.total, self.level);
        Self::report(String::from("Valor inventario"), self.amount);
        if i128::from(self.amount) > 50000_0000 {
            println!("Inventario alto con impuesto: {}", format_scaled(round_div(dec_mul(i128::from(self.amount), dec_add(1_00, 19)), 10000), 2));
        } else {
            println!("Inventario normal");
        }
    }

    fn item_value(price: i64, qty: i64) -> i64 {
        narrow(dec_mul(i128::from(price), i128::from(qty)))
    }

    fn classify(units: i64) -> String {
        let result: String;
        if units == 0 {
            result = String::from("AGOTADO");
        } else if units >= 1 && units <= 10 {
            result = String::from("BAJO");
        } else if units == 11 || units == 12 || units == 13 || units == 14 || units == 15 {
            result = String::from("MEDIO");
        } else {
            result = String::from("ALTO");
        }
        result
    }

    fn report(name: String, value: i64) {
        println!("{}: {}", name, format_scaled(round_div(i128::from(value), 100), 2));
    }
}

fn main() {
    Inventario::new().run();
}

fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect("desbordamiento decimal")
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

fn format_scaled(value: i128, scale: usize) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let text = format!("{:0width$}", value.unsigned_abs(), width = scale + 1);
    if scale == 0 {
        return format!("{sign}{text}");
    }
    let (whole, fraction) = text.split_at(text.len() - scale);
    format!("{sign}{whole}.{fraction}")
}
