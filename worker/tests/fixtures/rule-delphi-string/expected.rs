struct LegacyProgram {
    msg: String,
    total: i64,
    line: String,
    name: String,
    age: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            msg: String::new(),
            total: 0,
            line: String::new(),
            name: String::new(),
            age: 0,
        }
    }

    fn run(&mut self) {
        self.msg = format!("Total: {} items", self.total);
        self.line = format!("{} tiene {} años", self.name, self.age);
    }
}

fn main() {
    LegacyProgram::new().run();
}
