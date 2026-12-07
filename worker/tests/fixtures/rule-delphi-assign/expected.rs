struct LegacyProgram {
    total: i64,
    price: i64,
    qty: i64,
    count: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            total: 0,
            price: 0,
            qty: 0,
            count: 0,
        }
    }

    fn run(&mut self) {
        self.total = self.price * self.qty;
        self.count += 1;
    }
}

fn main() {
    LegacyProgram::new().run();
}
