struct LegacyProgram {
    total: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            total: 0,
        }
    }

    fn run(&mut self) {
        if self.total > 100 {
            println!("Alto");
        } else {
            println!("Bajo");
            self.total = 0;
        }
    }
}

fn main() {
    LegacyProgram::new().run();
}
