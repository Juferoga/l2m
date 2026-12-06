struct LegacyProgram {
    amount: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            amount: 0,
        }
    }

    fn run(&mut self) {
        if self.amount > 0 {
            println!("VALID");
        } else {
            println!("INVALID");
        }
    }
}

fn main() {
    LegacyProgram::new().run();
}
