#![allow(dead_code)]

// TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N : Integer);
// TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N, M : Integer);
// TODO(legacy2modern): DELPHI-CLASS class function TContador.Nuevo : TContador;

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
        // TODO(legacy2modern): DELPHI-UNKNOWN C.Sumar(5)
        println!("{}", Contador::contador_valor2(self.c.as_ref().expect("objeto nil")));
    }
}

fn main() {
    FueraDeAlcance::new().run();
}
