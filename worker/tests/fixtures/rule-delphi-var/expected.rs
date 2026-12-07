#![allow(dead_code)]

const MAX_ITEMS: i64 = 10;

struct LegacyProgram {
    count: i64,
    price: i64,
    name: String,
    active: bool,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            count: 0,
            price: 0,
            name: String::new(),
            active: false,
        }
    }

    fn run(&mut self) {}
}

fn main() {
    LegacyProgram::new().run();
}
