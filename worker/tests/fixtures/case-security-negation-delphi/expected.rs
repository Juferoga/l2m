struct Neg {
    a: i64,
    b: i64,
    x: f64,
    y: f64,
}

impl Neg {
    fn new() -> Self {
        Self {
            a: 0,
            b: 0,
            x: 0.0,
            y: 0.0,
        }
    }

    fn run(&mut self) {
        self.b = 10;
        self.y = 3.0;
        self.a = -(-self.b);
        self.x = -(-self.y);
        self.a -= -self.b;
        println!("{} {}", self.a, self.b);
        if self.x == self.y {
            println!("X OK");
        }
    }
}

fn main() {
    Neg::new().run();
}
