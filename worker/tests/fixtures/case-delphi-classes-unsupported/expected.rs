#![allow(dead_code)]

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum IFiguraKind {
    IFigura,
}

struct IFigura {
    class_kind: IFiguraKind,
}

impl IFigura {
    fn area(this: &Rc<RefCell<IFigura>>) -> i64 {
        let _ = this;
        panic!("llamada a un método abstracto")
    }
}

struct Contador {
    valor: i64,
}

impl Contador {
    fn new_contador_create(inicial: i64) -> Option<Rc<RefCell<Contador>>> {
        let this = Rc::new(RefCell::new(Contador {
            valor: 0,
        }));
        Contador::contador_create(&this, inicial);
        Some(this)
    }

    fn contador_create(this: &Rc<RefCell<Contador>>, inicial: i64) {
        this.borrow_mut().valor = inicial;
    }

    fn contador_sumar(this: &Rc<RefCell<Contador>>, n: i64) {
        this.borrow_mut().valor += n;
    }

    fn contador_sumar2(this: &Rc<RefCell<Contador>>, n: i64, m: i64) {
        let value = this.borrow().valor + n + m;
        this.borrow_mut().valor = value;
    }

    fn contador_valor2(this: &Rc<RefCell<Contador>>) -> i64 {
        this.borrow().valor
    }
}

struct FueraDeAlcance {
    c: Option<Rc<RefCell<Contador>>>,
}

impl FueraDeAlcance {
    fn new() -> Self {
        Self {
            c: None,
        }
    }

    fn run(&mut self) {
        self.c = Contador::new_contador_create(10);
        Contador::contador_sumar(self.c.as_ref().expect("objeto nil"), 5);
        println!("{}", Contador::contador_valor2(self.c.as_ref().expect("objeto nil")));
    }

    fn contador_nuevo() -> Option<Rc<RefCell<Contador>>> {
        Contador::new_contador_create(0)
    }
}

fn main() {
    FueraDeAlcance::new().run();
}
