struct LegacyProgram {
    ws_count: i64,
    ws_total: i64,
    ws_price: i64,
    ws_qty: i64,
    ws_half: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_count: 0,
            ws_total: 0,
            ws_price: 0,
            ws_qty: 0,
            ws_half: 0,
        }
    }

    fn run(&mut self) {
        self.ws_count += 1;
        self.ws_total = self.ws_price * self.ws_qty;
        self.ws_half = self.ws_total / 2;
    }
}

fn main() {
    LegacyProgram::new().run();
}
