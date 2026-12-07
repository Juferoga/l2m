struct LegacyProgram {
    code: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            code: 0,
        }
    }

    fn run(&mut self) {
        if self.code == 1 {
            println!("Uno");
        } else if self.code == 2 || self.code == 3 {
            println!("Dos o tres");
        } else if self.code >= 4 && self.code <= 9 {
            println!("Varios");
        } else {
            println!("Otro");
        }
    }
}

fn main() {
    LegacyProgram::new().run();
}
