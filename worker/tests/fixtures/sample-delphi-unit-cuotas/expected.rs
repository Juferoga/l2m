#![allow(dead_code)]

const BASE_FEE: i64 = 15000;

pub struct Cuotas;

impl Cuotas {
    pub fn new() -> Self {
        Self
    }

    pub fn monthly_payment(principal: i64, months: i64) -> i64 {
        let result: i64;
        if months <= 0 {
            return 0;
        }
        result = narrow(round_div(dec_add(dec_div(dec_mul(i128::from(principal), 10), i128::from(months)), 15000_00000), 10));
        result
    }

    pub fn is_eligible(score: i64) -> bool {
        score >= 650 && score <= 850
    }
}

fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect("desbordamiento decimal")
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
