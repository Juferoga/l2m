struct LegacyProgram {
    ws_total: i64,
    ws_count: i64,
    ws_status: String,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_total: 0,
            ws_count: 0,
            ws_status: String::new(),
        }
    }

    fn run(&mut self) {
        self.ws_total = 0;
        self.ws_count = 0;
        self.ws_status = String::from("ACTIVO");
    }
}

fn main() {
    LegacyProgram::new().run();
}
