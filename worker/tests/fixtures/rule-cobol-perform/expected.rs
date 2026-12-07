struct LegacyProgram {
    ws_i: i64,
    ws_sum: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_i: 0,
            ws_sum: 0,
        }
    }

    fn run(&mut self) {
        self.ws_i = 1;
        while self.ws_i <= 10 {
            self.ws_sum += self.ws_i;
            self.ws_i += 1;
        }
        for _ in 0..3 {
            self.show_sum();
        }
    }

    fn show_sum(&self) {
        println!("{}", self.ws_sum);
    }
}

fn main() {
    LegacyProgram::new().run();
}
