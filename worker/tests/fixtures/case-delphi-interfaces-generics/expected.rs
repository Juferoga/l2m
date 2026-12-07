#![allow(dead_code, unused_braces, unused_variables)]

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum ITarifaKind {
    ITarifa,
    TarifaFija,
    TarifaPorcentual,
}

struct ITarifa {
    class_kind: ITarifaKind,
    valor: i64,
    porcentaje: i64,
}

impl ITarifa {
    fn new_tarifa_fija_create(a_valor: i64) -> Option<Rc<RefCell<ITarifa>>> {
        let this = Rc::new(RefCell::new(ITarifa {
            class_kind: ITarifaKind::TarifaFija,
            valor: 0,
            porcentaje: 0,
        }));
        ITarifa::tarifa_fija_create(&this, a_valor);
        Some(this)
    }

    fn new_tarifa_porcentual_create(a_porcentaje: i64) -> Option<Rc<RefCell<ITarifa>>> {
        let this = Rc::new(RefCell::new(ITarifa {
            class_kind: ITarifaKind::TarifaPorcentual,
            valor: 0,
            porcentaje: 0,
        }));
        ITarifa::tarifa_porcentual_create(&this, a_porcentaje);
        Some(this)
    }

    fn tarifa_fija_nombre(this: &Rc<RefCell<ITarifa>>) -> String {
        String::from("fija")
    }

    fn tarifa_fija_create(this: &Rc<RefCell<ITarifa>>, a_valor: i64) {
        this.borrow_mut().valor = a_valor;
    }

    fn tarifa_fija_calcular(this: &Rc<RefCell<ITarifa>>, monto: i64) -> i64 {
        monto + this.borrow().valor
    }

    fn tarifa_porcentual_create(this: &Rc<RefCell<ITarifa>>, a_porcentaje: i64) {
        this.borrow_mut().porcentaje = a_porcentaje;
    }

    fn tarifa_porcentual_calcular(this: &Rc<RefCell<ITarifa>>, monto: i64) -> i64 {
        monto + monto * this.borrow().porcentaje / 100
    }

    fn tarifa_porcentual_nombre(this: &Rc<RefCell<ITarifa>>) -> String {
        format!("porcentual {}%", this.borrow().porcentaje)
    }

    fn calcular(this: &Rc<RefCell<ITarifa>>, monto: i64) -> i64 {
        let kind = this.borrow().class_kind;
        match kind {
            ITarifaKind::ITarifa => panic!("llamada a un método abstracto"),
            ITarifaKind::TarifaFija => ITarifa::tarifa_fija_calcular(this, monto),
            ITarifaKind::TarifaPorcentual => ITarifa::tarifa_porcentual_calcular(this, monto),
        }
    }

    fn nombre(this: &Rc<RefCell<ITarifa>>) -> String {
        let kind = this.borrow().class_kind;
        match kind {
            ITarifaKind::ITarifa => panic!("llamada a un método abstracto"),
            ITarifaKind::TarifaFija => ITarifa::tarifa_fija_nombre(this),
            ITarifaKind::TarifaPorcentual => ITarifa::tarifa_porcentual_nombre(this),
        }
    }
}

struct ParInteger {
    primero: i64,
    segundo: i64,
}

impl ParInteger {
    fn new_par_integer_create(a_primero: i64, a_segundo: i64) -> Option<Rc<RefCell<ParInteger>>> {
        let this = Rc::new(RefCell::new(ParInteger {
            primero: 0,
            segundo: 0,
        }));
        ParInteger::par_integer_create(&this, a_primero, a_segundo);
        Some(this)
    }

    fn par_integer_create(this: &Rc<RefCell<ParInteger>>, a_primero: i64, a_segundo: i64) {
        this.borrow_mut().primero = a_primero;
        this.borrow_mut().segundo = a_segundo;
    }

    fn par_integer_primero2(this: &Rc<RefCell<ParInteger>>) -> i64 {
        this.borrow().primero
    }

    fn par_integer_segundo2(this: &Rc<RefCell<ParInteger>>) -> i64 {
        this.borrow().segundo
    }

    fn par_integer_intercambiar(this: &Rc<RefCell<ParInteger>>) {
        let temporal: i64 = this.borrow().primero;
        let value = this.borrow().segundo;
        this.borrow_mut().primero = value;
        this.borrow_mut().segundo = temporal;
    }
}

struct ParString {
    primero: String,
    segundo: String,
}

impl ParString {
    fn new_par_string_create(a_primero: String, a_segundo: String) -> Option<Rc<RefCell<ParString>>> {
        let this = Rc::new(RefCell::new(ParString {
            primero: String::new(),
            segundo: String::new(),
        }));
        ParString::par_string_create(&this, a_primero, a_segundo);
        Some(this)
    }

    fn par_string_create(this: &Rc<RefCell<ParString>>, a_primero: String, a_segundo: String) {
        this.borrow_mut().primero = a_primero.clone();
        this.borrow_mut().segundo = a_segundo.clone();
    }

    fn par_string_primero2(this: &Rc<RefCell<ParString>>) -> String {
        this.borrow().primero.clone()
    }

    fn par_string_segundo2(this: &Rc<RefCell<ParString>>) -> String {
        this.borrow().segundo.clone()
    }

    fn par_string_intercambiar(this: &Rc<RefCell<ParString>>) {
        let temporal: String = this.borrow().primero.clone();
        let value = this.borrow().segundo.clone();
        this.borrow_mut().primero = value;
        this.borrow_mut().segundo = temporal.clone();
    }
}

struct CajaDouble {
    valor: f64,
    usos: i64,
}

impl CajaDouble {
    fn new_caja_double() -> Option<Rc<RefCell<CajaDouble>>> {
        let this = Rc::new(RefCell::new(CajaDouble {
            valor: 0.0,
            usos: 0,
        }));
        Some(this)
    }

    fn caja_double_guardar(this: &Rc<RefCell<CajaDouble>>, a_valor: f64) {
        this.borrow_mut().valor = a_valor;
        this.borrow_mut().usos += 1;
    }

    fn caja_double_sacar(this: &Rc<RefCell<CajaDouble>>) -> f64 {
        this.borrow().valor
    }
}

struct Interfaces {
    tarifa: Option<Rc<RefCell<ITarifa>>>,
    montos: Option<Rc<RefCell<ParInteger>>>,
    nombres: Option<Rc<RefCell<ParString>>>,
    caja: Option<Rc<RefCell<CajaDouble>>>,
}

impl Interfaces {
    fn new() -> Self {
        Self {
            tarifa: None,
            montos: None,
            nombres: None,
            caja: None,
        }
    }

    fn run(&mut self) {
        self.tarifa = ITarifa::new_tarifa_fija_create(1500);
        println!("{}", Self::aplicar(self.tarifa.clone(), 20000));
        self.tarifa = ITarifa::new_tarifa_porcentual_create(19);
        println!("{}", Self::aplicar(self.tarifa.clone(), 20000));
        println!("{}", ITarifa::nombre(self.tarifa.as_ref().expect("objeto nil")));
        self.montos = ParInteger::new_par_integer_create(120, 45);
        println!("Par: {} y {}", ParInteger::par_integer_primero2(self.montos.as_ref().expect("objeto nil")), ParInteger::par_integer_segundo2(self.montos.as_ref().expect("objeto nil")));
        ParInteger::par_integer_intercambiar(self.montos.as_ref().expect("objeto nil"));
        println!("Intercambiado: {} y {}", ParInteger::par_integer_primero2(self.montos.as_ref().expect("objeto nil")), ParInteger::par_integer_segundo2(self.montos.as_ref().expect("objeto nil")));
        println!("Suma: {}", ParInteger::par_integer_primero2(self.montos.as_ref().expect("objeto nil")) + ParInteger::par_integer_segundo2(self.montos.as_ref().expect("objeto nil")));
        self.nombres = ParString::new_par_string_create(String::from("ana"), String::from("luis"));
        ParString::par_string_intercambiar(self.nombres.as_ref().expect("objeto nil"));
        println!("{} antes que {}", ParString::par_string_primero2(self.nombres.as_ref().expect("objeto nil")), ParString::par_string_segundo2(self.nombres.as_ref().expect("objeto nil")));
        self.caja = CajaDouble::new_caja_double();
        CajaDouble::caja_double_guardar(self.caja.as_ref().expect("objeto nil"), 12.5);
        CajaDouble::caja_double_guardar(self.caja.as_ref().expect("objeto nil"), CajaDouble::caja_double_sacar(self.caja.as_ref().expect("objeto nil")) * 2.0);
        println!("Caja: {} en {} usos", format_float(CajaDouble::caja_double_sacar(self.caja.as_ref().expect("objeto nil"))), { self.caja.as_ref().expect("objeto nil").borrow().usos });
    }

    fn aplicar(tarifa2: Option<Rc<RefCell<ITarifa>>>, monto: i64) -> String {
        format!("{}: {}", ITarifa::nombre(tarifa2.as_ref().expect("objeto nil")), ITarifa::calcular(tarifa2.as_ref().expect("objeto nil"), monto))
    }
}

fn main() {
    Interfaces::new().run();
}

fn format_float(value: f64) -> String {
    let text = format!("{value:.14e}");
    let rounded: f64 = text.parse().unwrap_or(value);
    rounded.to_string()
}
