struct Hello;

impl Hello {
    fn new() -> Self {
        Self
    }

    fn run(&mut self) {
        println!("Hola");
    }
}

fn main() {
    Hello::new().run();
}
