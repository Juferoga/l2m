#![allow(dead_code)]

// TODO(legacy2modern): DELPHI-POINTER PNode = ^TNode;
// TODO(legacy2modern): DELPHI-POINTER Next : PNode;
// TODO(legacy2modern): DELPHI-POINTER Head : PNode;

use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    value: i64,
}

impl Node {
}

struct Counter {
    count: i64,
}

impl Counter {
    fn new_counter() -> Option<Rc<RefCell<Counter>>> {
        let this = Rc::new(RefCell::new(Counter {
            count: 0,
        }));
        Some(this)
    }

    fn counter_increment(this: &Rc<RefCell<Counter>>) {
        this.borrow_mut().count += 1;
    }
}

struct Punteros {
    counter: Option<Rc<RefCell<Counter>>>,
    total: i64,
}

impl Punteros {
    fn new() -> Self {
        Self {
            counter: None,
            total: 0,
        }
    }

    fn run(&mut self) {
        self.total = 0;
        // TODO(legacy2modern): DELPHI-POINTER New(Head)
        // TODO(legacy2modern): DELPHI-POINTER Head^.Value := 42
        // TODO(legacy2modern): DELPHI-WITH with Head^ do Value := Value + 1
        self.counter = Counter::new_counter();
        Counter::counter_increment(self.counter.as_ref().expect("objeto nil"));
        self.total += 1;
        // TODO(legacy2modern): DELPHI-ASM asm nop end
        println!("Total: {}", self.total);
        // TODO(legacy2modern): DELPHI-POINTER Dispose(Head)
    }
}

fn main() {
    Punteros::new().run();
}
