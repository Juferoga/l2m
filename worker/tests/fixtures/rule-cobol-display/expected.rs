struct LegacyProgram {
    ws_name: String,
    ws_balance: String,
}

impl LegacyProgram {
    fn new() -> Self {
        Self {
            ws_name: String::new(),
            ws_balance: String::new(),
        }
    }

    fn run(&mut self) {
        println!("CLIENTE: {} SALDO: {}", self.ws_name, self.ws_balance);
    }
}

fn main() {
    LegacyProgram::new().run();
}
