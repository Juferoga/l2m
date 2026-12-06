struct LegacyProgram {
    total: String,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            total: String::new(),
        }
    }

    fn run(&mut self) {
        println!("Total: {}", self.total);
        println!("Listo");
    }
}

fn main() {
    LegacyProgram::new().run();
}
