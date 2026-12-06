struct LegacyProgram {
    ws_error: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_error: 0,
        }
    }

    fn run(&mut self) {
        if self.ws_error > 0 {
            println!("ERROR");
            return;
        }
        println!("OK");
    }
}

fn main() {
    LegacyProgram::new().run();
}
