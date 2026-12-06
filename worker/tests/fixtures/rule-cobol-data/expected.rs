#![allow(dead_code)]

struct LegacyProgram {
    ws_count: i64,
    ws_rate: i64,
    ws_name: String,
    ws_flag: String,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_count: 0,
            ws_rate: 15,
            ws_name: String::from("SIN NOMBRE                    "),
            ws_flag: String::from("N"),
        }
    }

    fn run(&mut self) {}
}

fn main() {
    LegacyProgram::new().run();
}
