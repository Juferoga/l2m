struct LegacyProgram {
    ws_code: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_code: 0,
        }
    }

    fn run(&mut self) {
        if self.ws_code == 1 {
            println!("ALTA");
        } else if self.ws_code >= 2 && self.ws_code <= 4 {
            println!("MEDIA");
        } else {
            println!("BAJA");
        }
    }
}

fn main() {
    LegacyProgram::new().run();
}
