struct LegacyProgram {
    ws_total: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_total: 0,
        }
    }

    fn run(&mut self) {
        self.main_para();
    }

    fn main_para(&mut self) {
        self.init_para();
    }

    fn init_para(&mut self) {
        self.ws_total = 0;
    }
}

fn main() {
    LegacyProgram::new().run();
}
