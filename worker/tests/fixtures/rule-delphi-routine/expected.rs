#![allow(dead_code)]

struct LegacyProgram;

impl LegacyProgram {
    fn new() -> Self {
        Self
    }

    fn run(&mut self) {}

    fn square(x: i64) -> i64 {
        x * x
    }

    fn show(value: i64) {
        println!("{}", value);
    }
}

fn main() {
    LegacyProgram::new().run();
}
