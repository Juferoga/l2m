#![allow(dead_code)]

const ROJO: i64 = 0;
const VERDE: i64 = 1;
const AZUL: i64 = 2;

pub struct Utilidades {
    calls: i64,
}

impl Utilidades {
    pub fn new() -> Self {
        Self {
            calls: 0,
        }
    }

    pub fn clamp(&mut self, value: i64, low: i64, high: i64) -> i64 {
        let result: i64;
        self.calls += 1;
        if value < low {
            result = low;
        } else if value > high {
            result = high;
        } else {
            result = value;
        }
        result
    }

    pub fn show(color: i64) {
        if color == ROJO {
            println!("rojo");
        } else if color == VERDE {
            println!("verde");
        } else {
            println!("otro");
        }
    }

    fn helper(&self) -> i64 {
        self.calls * 2
    }

    pub fn initialize(&mut self) {
        self.calls = 0;
    }
}
