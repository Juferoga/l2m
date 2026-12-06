struct LegacyProgram {
    i: i64,
    sum: i64,
    n: i64,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            i: 0,
            sum: 0,
            n: 0,
        }
    }

    fn run(&mut self) {
        self.i = 1;
        while self.i <= 10 {
            self.sum += self.i;
            self.i += 1;
        }
        while self.sum > 0 {
            self.sum -= 1;
        }
        loop {
            self.n += 1;
            if self.n >= 5 {
                break;
            }
        }
    }
}

fn main() {
    LegacyProgram::new().run();
}
