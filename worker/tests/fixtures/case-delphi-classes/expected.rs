#![allow(dead_code, unused_braces)]

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum CuentaKind {
    Cuenta,
    CuentaAhorro,
}

struct Cuenta {
    class_kind: CuentaKind,
    titular: String,
    saldo: i64,
    movimientos: i64,
    tasa: f64,
    meta: i64,
}

impl Cuenta {
    fn new_cuenta_create(a_titular: String, a_saldo: i64) -> Option<Rc<RefCell<Cuenta>>> {
        let this = Rc::new(RefCell::new(Cuenta {
            class_kind: CuentaKind::Cuenta,
            titular: String::new(),
            saldo: 0,
            movimientos: 0,
            tasa: 0.0,
            meta: 0,
        }));
        Cuenta::cuenta_create(&this, a_titular, a_saldo);
        Some(this)
    }

    fn new_cuenta_ahorro_create(a_titular: String, a_saldo: i64, a_meta: i64) -> Option<Rc<RefCell<Cuenta>>> {
        let this = Rc::new(RefCell::new(Cuenta {
            class_kind: CuentaKind::CuentaAhorro,
            titular: String::new(),
            saldo: 0,
            movimientos: 0,
            tasa: 0.0,
            meta: 0,
        }));
        Cuenta::cuenta_ahorro_create(&this, a_titular, a_saldo, a_meta);
        Some(this)
    }

    fn cuenta_registrar(this: &Rc<RefCell<Cuenta>>, detalle: String) {
        this.borrow_mut().movimientos += 1;
        println!("  [{}] {}", this.borrow().movimientos, detalle);
    }

    fn cuenta_set_tasa(this: &Rc<RefCell<Cuenta>>, valor: f64) {
        if valor < 0.0 {
            this.borrow_mut().tasa = 0.0;
        } else if valor > 10.0 {
            this.borrow_mut().tasa = 10.0;
        } else {
            this.borrow_mut().tasa = valor;
        }
    }

    fn cuenta_get_estado(this: &Rc<RefCell<Cuenta>>) -> String {
        let result: String;
        if i128::from(this.borrow().saldo) > 1000_0000 {
            result = String::from("holgada");
        } else if i128::from(this.borrow().saldo) > 0 {
            result = String::from("ajustada");
        } else {
            result = String::from("sin fondos");
        }
        result
    }

    fn cuenta_create(this: &Rc<RefCell<Cuenta>>, a_titular: String, a_saldo: i64) {
        this.borrow_mut().titular = a_titular.clone();
        this.borrow_mut().saldo = a_saldo;
        this.borrow_mut().movimientos = 0;
        this.borrow_mut().tasa = 0.5;
        println!("Cuenta abierta: {}", this.borrow().titular);
    }

    fn cuenta_destroy(this: &Rc<RefCell<Cuenta>>) {
        println!("Cuenta cerrada: {}", this.borrow().titular);
    }

    fn cuenta_depositar(this: &Rc<RefCell<Cuenta>>, monto: i64) {
        let value = narrow(dec_add(i128::from(this.borrow().saldo), i128::from(monto)));
        this.borrow_mut().saldo = value;
        Cuenta::cuenta_registrar(this, format!("deposito {}", format_scaled(round_div(i128::from(monto), 100), 2)));
    }

    fn cuenta_retirar(this: &Rc<RefCell<Cuenta>>, monto: i64) -> bool {
        let result: bool;
        if i128::from(monto) > i128::from(this.borrow().saldo) {
            Cuenta::cuenta_registrar(this, format!("retiro rechazado {}", format_scaled(round_div(i128::from(monto), 100), 2)));
            result = false;
            return result;
        }
        let value = narrow(dec_sub(i128::from(this.borrow().saldo), i128::from(monto)));
        this.borrow_mut().saldo = value;
        Cuenta::cuenta_registrar(this, format!("retiro {}", format_scaled(round_div(i128::from(monto), 100), 2)));
        result = true;
        result
    }

    fn cuenta_resumen(this: &Rc<RefCell<Cuenta>>) -> String {
        format!("{} saldo={} tasa={}", this.borrow().titular, format_scaled(round_div(i128::from(this.borrow().saldo), 100), 2), format_float(this.borrow().tasa))
    }

    fn cuenta_ahorro_create(this: &Rc<RefCell<Cuenta>>, a_titular: String, a_saldo: i64, a_meta: i64) {
        Cuenta::cuenta_create(this, a_titular.clone(), a_saldo);
        this.borrow_mut().meta = a_meta;
        Cuenta::cuenta_set_tasa(this, 2.25);
    }

    fn cuenta_ahorro_resumen2(this: &Rc<RefCell<Cuenta>>) -> String {
        format!("{} meta={}", Cuenta::cuenta_resumen(this), format_scaled(round_div(i128::from({ this.borrow().meta }), 100), 2))
    }

    fn cuenta_ahorro_faltante(this: &Rc<RefCell<Cuenta>>) -> i64 {
        let result: i64;
        if i128::from(this.borrow().saldo) >= i128::from(this.borrow().meta) {
            result = 0;
        } else {
            result = narrow(dec_sub(i128::from(this.borrow().meta), i128::from(this.borrow().saldo)));
        }
        result
    }

    fn destroy(this: &Rc<RefCell<Cuenta>>) {
        Cuenta::cuenta_destroy(this)
    }
}

struct Nodo {
    valor: i64,
    siguiente: Option<Rc<RefCell<Nodo>>>,
}

impl Nodo {
    fn new_nodo_create(a_valor: i64) -> Option<Rc<RefCell<Nodo>>> {
        let this = Rc::new(RefCell::new(Nodo {
            valor: 0,
            siguiente: None,
        }));
        Nodo::nodo_create(&this, a_valor);
        Some(this)
    }

    fn nodo_create(this: &Rc<RefCell<Nodo>>, a_valor: i64) {
        this.borrow_mut().valor = a_valor;
        this.borrow_mut().siguiente = None;
    }
}

struct Clases {
    cuenta: Option<Rc<RefCell<Cuenta>>>,
    ahorro: Option<Rc<RefCell<Cuenta>>>,
    primero: Option<Rc<RefCell<Nodo>>>,
    actual: Option<Rc<RefCell<Nodo>>>,
    nuevo: Option<Rc<RefCell<Nodo>>>,
    suma: i64,
    i: i64,
}

impl Clases {
    fn new() -> Self {
        Self {
            cuenta: None,
            ahorro: None,
            primero: None,
            actual: None,
            nuevo: None,
            suma: 0,
            i: 0,
        }
    }

    fn run(&mut self) {
        self.cuenta = Cuenta::new_cuenta_create(String::from("Ana Ruiz"), 1000_5000);
        Cuenta::cuenta_depositar(self.cuenta.as_ref().expect("objeto nil"), 250_2500);
        if Cuenta::cuenta_retirar(self.cuenta.as_ref().expect("objeto nil"), 5000_0000) {
            println!("Retiro aprobado");
        } else {
            println!("Retiro denegado");
        }
        Cuenta::cuenta_retirar(self.cuenta.as_ref().expect("objeto nil"), 100_1000);
        self.cuenta.as_ref().expect("objeto nil").borrow_mut().titular = String::from("Ana M. Ruiz");
        Cuenta::cuenta_set_tasa(self.cuenta.as_ref().expect("objeto nil"), 99.0);
        println!("{}", Cuenta::cuenta_resumen(self.cuenta.as_ref().expect("objeto nil")));
        println!("Movimientos: {}", self.cuenta.as_ref().expect("objeto nil").borrow().movimientos);
        println!("Estado: {}", Cuenta::cuenta_get_estado(self.cuenta.as_ref().expect("objeto nil")));
        self.ahorro = Cuenta::new_cuenta_ahorro_create(String::from("Luis Mora"), 300_0000, 800_7500);
        Cuenta::cuenta_depositar(self.ahorro.as_ref().expect("objeto nil"), 99_9900);
        println!("{}", Cuenta::cuenta_ahorro_resumen2(self.ahorro.as_ref().expect("objeto nil")));
        println!("Faltante: {}", format_scaled(round_div(i128::from(Cuenta::cuenta_ahorro_faltante(self.ahorro.as_ref().expect("objeto nil"))), 100), 2));
        self.ahorro.as_ref().expect("objeto nil").borrow_mut().meta = 350_0000;
        println!("Faltante: {}", format_scaled(round_div(i128::from(Cuenta::cuenta_ahorro_faltante(self.ahorro.as_ref().expect("objeto nil"))), 100), 2));
        Cuenta::cuenta_depositar(self.ahorro.as_ref().expect("objeto nil"), 20_0000);
        println!("Estado: {} / faltante {}", Cuenta::cuenta_get_estado(self.ahorro.as_ref().expect("objeto nil")), format_scaled(round_div(i128::from(Cuenta::cuenta_ahorro_faltante(self.ahorro.as_ref().expect("objeto nil"))), 100), 2));
        self.cuenta = self.ahorro.clone();
        println!("Alias: {}", self.cuenta.as_ref().expect("objeto nil").borrow().titular);
        self.primero = Nodo::new_nodo_create(10);
        self.actual = self.primero.clone();
        self.i = 2;
        while self.i <= 4 {
            self.nuevo = Nodo::new_nodo_create(self.i * 10);
            self.actual.as_ref().expect("objeto nil").borrow_mut().siguiente = self.nuevo.clone();
            self.actual = self.nuevo.clone();
            self.i += 1;
        }
        self.suma = 0;
        self.actual = self.primero.clone();
        while self.actual.is_some() {
            self.suma += self.actual.as_ref().expect("objeto nil").borrow().valor;
            let value = self.actual.as_ref().expect("objeto nil").borrow().siguiente.clone();
            self.actual = value;
        }
        println!("Suma de la lista: {}", self.suma);
        if self.primero.as_ref().expect("objeto nil").borrow().siguiente.as_ref().expect("objeto nil").borrow().siguiente.as_ref().expect("objeto nil").borrow().siguiente.as_ref().expect("objeto nil").borrow().siguiente.is_none() {
            println!("Fin de la lista");
        }
        if self.ahorro.is_some() {
            Cuenta::destroy(self.ahorro.as_ref().expect("objeto nil"));
        }
    }
}

fn main() {
    Clases::new().run();
}

fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect("desbordamiento decimal")
}

fn dec_sub(left: i128, right: i128) -> i128 {
    left.checked_sub(right).expect("desbordamiento decimal")
}

fn round_div(value: i128, divisor: i128) -> i128 {
    let half = divisor / 2;
    let biased = if value < 0 {
        value.checked_sub(half)
    } else {
        value.checked_add(half)
    };
    biased
        .and_then(|biased| biased.checked_div(divisor))
        .expect("desbordamiento decimal o división por cero")
}

fn narrow(value: i128) -> i64 {
    i64::try_from(value).expect("desbordamiento decimal: el valor no cabe en i64")
}

fn format_scaled(value: i128, scale: usize) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let text = format!("{:0width$}", value.unsigned_abs(), width = scale + 1);
    if scale == 0 {
        return format!("{sign}{text}");
    }
    let (whole, fraction) = text.split_at(text.len() - scale);
    format!("{sign}{whole}.{fraction}")
}

fn format_float(value: f64) -> String {
    let text = format!("{value:.14e}");
    let rounded: f64 = text.parse().unwrap_or(value);
    rounded.to_string()
}
