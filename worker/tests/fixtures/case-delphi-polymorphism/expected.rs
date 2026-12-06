#![allow(dead_code, unused_braces, unused_variables)]

use std::cell::RefCell;
use std::rc::Rc;

const PI3: f64 = 3.14;

#[derive(Clone, Copy)]
enum FiguraKind {
    Figura,
    Rectangulo,
    Cuadrado,
    Circulo,
}

struct Figura {
    class_kind: FiguraKind,
    nombre: String,
    escala: i64,
    ancho: f64,
    alto: f64,
    radio: i64,
}

impl Figura {
    fn new_figura_create(a_nombre: String) -> Option<Rc<RefCell<Figura>>> {
        let this = Rc::new(RefCell::new(Figura {
            class_kind: FiguraKind::Figura,
            nombre: String::new(),
            escala: 0,
            ancho: 0.0,
            alto: 0.0,
            radio: 0,
        }));
        Figura::figura_create(&this, a_nombre);
        Some(this)
    }

    fn new_rectangulo_create(a_ancho: f64, a_alto: f64) -> Option<Rc<RefCell<Figura>>> {
        let this = Rc::new(RefCell::new(Figura {
            class_kind: FiguraKind::Rectangulo,
            nombre: String::new(),
            escala: 0,
            ancho: 0.0,
            alto: 0.0,
            radio: 0,
        }));
        Figura::rectangulo_create(&this, a_ancho, a_alto);
        Some(this)
    }

    fn new_cuadrado_create(a_lado: f64) -> Option<Rc<RefCell<Figura>>> {
        let this = Rc::new(RefCell::new(Figura {
            class_kind: FiguraKind::Cuadrado,
            nombre: String::new(),
            escala: 0,
            ancho: 0.0,
            alto: 0.0,
            radio: 0,
        }));
        Figura::cuadrado_create(&this, a_lado);
        Some(this)
    }

    fn new_circulo_create(a_radio: i64) -> Option<Rc<RefCell<Figura>>> {
        let this = Rc::new(RefCell::new(Figura {
            class_kind: FiguraKind::Circulo,
            nombre: String::new(),
            escala: 0,
            ancho: 0.0,
            alto: 0.0,
            radio: 0,
        }));
        Figura::circulo_create(&this, a_radio);
        Some(this)
    }

    fn figura_create(this: &Rc<RefCell<Figura>>, a_nombre: String) {
        this.borrow_mut().nombre = a_nombre.clone();
        this.borrow_mut().escala = 1;
    }

    fn figura_destroy(this: &Rc<RefCell<Figura>>) {
        println!("Destruyendo {}", this.borrow().nombre);
    }

    fn figura_area(this: &Rc<RefCell<Figura>>) -> f64 {
        0.0
    }

    fn figura_perimetro(this: &Rc<RefCell<Figura>>) -> f64 {
        0.0
    }

    fn figura_describir(this: &Rc<RefCell<Figura>>) -> String {
        format!("{} area={:.2} perimetro={:.2}", { this.borrow().nombre.clone() }, Figura::area(this), Figura::perimetro(this))
    }

    fn figura_escalar(this: &Rc<RefCell<Figura>>, factor: i64) {
        this.borrow_mut().escala *= factor;
    }

    fn figura_linea(this: &Rc<RefCell<Figura>>) -> String {
        format!("* {} (x{})", Figura::describir(this), { this.borrow().escala })
    }

    fn rectangulo_create(this: &Rc<RefCell<Figura>>, a_ancho: f64, a_alto: f64) {
        Figura::figura_create(this, String::from("Rectangulo"));
        this.borrow_mut().ancho = a_ancho;
        this.borrow_mut().alto = a_alto;
    }

    fn rectangulo_area(this: &Rc<RefCell<Figura>>) -> f64 {
        this.borrow().ancho * this.borrow().alto
    }

    fn rectangulo_perimetro(this: &Rc<RefCell<Figura>>) -> f64 {
        2.0 * (this.borrow().ancho + this.borrow().alto)
    }

    fn rectangulo_escalar(this: &Rc<RefCell<Figura>>, factor: i64) {
        Figura::figura_escalar(this, factor);
        this.borrow_mut().ancho *= factor as f64;
        this.borrow_mut().alto *= factor as f64;
    }

    fn cuadrado_create(this: &Rc<RefCell<Figura>>, a_lado: f64) {
        Figura::rectangulo_create(this, a_lado, a_lado);
        this.borrow_mut().nombre = String::from("Cuadrado");
    }

    fn cuadrado_describir(this: &Rc<RefCell<Figura>>) -> String {
        format!("Cuadrado especial: {}", Figura::figura_describir(this))
    }

    fn circulo_create(this: &Rc<RefCell<Figura>>, a_radio: i64) {
        Figura::figura_create(this, String::from("Circulo"));
        this.borrow_mut().radio = a_radio;
    }

    fn circulo_area(this: &Rc<RefCell<Figura>>) -> f64 {
        PI3 * this.borrow().radio as f64 * this.borrow().radio as f64
    }

    fn circulo_perimetro(this: &Rc<RefCell<Figura>>) -> f64 {
        2.0 * PI3 * this.borrow().radio as f64
    }

    fn circulo_describir(this: &Rc<RefCell<Figura>>) -> String {
        format!("Circulo r={} {}", { this.borrow().radio }, Figura::figura_describir(this))
    }

    fn circulo_escalar(this: &Rc<RefCell<Figura>>, factor: i64) {
        Figura::figura_escalar(this, factor);
        this.borrow_mut().radio *= factor;
    }

    fn destroy(this: &Rc<RefCell<Figura>>) {
        Figura::figura_destroy(this)
    }

    fn area(this: &Rc<RefCell<Figura>>) -> f64 {
        let kind = this.borrow().class_kind;
        match kind {
            FiguraKind::Figura => Figura::figura_area(this),
            FiguraKind::Rectangulo | FiguraKind::Cuadrado => Figura::rectangulo_area(this),
            FiguraKind::Circulo => Figura::circulo_area(this),
        }
    }

    fn perimetro(this: &Rc<RefCell<Figura>>) -> f64 {
        let kind = this.borrow().class_kind;
        match kind {
            FiguraKind::Figura => Figura::figura_perimetro(this),
            FiguraKind::Rectangulo | FiguraKind::Cuadrado => Figura::rectangulo_perimetro(this),
            FiguraKind::Circulo => Figura::circulo_perimetro(this),
        }
    }

    fn describir(this: &Rc<RefCell<Figura>>) -> String {
        let kind = this.borrow().class_kind;
        match kind {
            FiguraKind::Figura | FiguraKind::Rectangulo => Figura::figura_describir(this),
            FiguraKind::Cuadrado => Figura::cuadrado_describir(this),
            FiguraKind::Circulo => Figura::circulo_describir(this),
        }
    }

    fn escalar(this: &Rc<RefCell<Figura>>, factor: i64) {
        let kind = this.borrow().class_kind;
        match kind {
            FiguraKind::Figura => Figura::figura_escalar(this, factor),
            FiguraKind::Rectangulo | FiguraKind::Cuadrado => Figura::rectangulo_escalar(this, factor),
            FiguraKind::Circulo => Figura::circulo_escalar(this, factor),
        }
    }
}

#[derive(Clone, Copy)]
enum OperacionKind {
    Operacion,
    Suma,
    Resta,
}

struct Operacion {
    class_kind: OperacionKind,
}

impl Operacion {
    fn new_suma() -> Option<Rc<RefCell<Operacion>>> {
        let this = Rc::new(RefCell::new(Operacion {
            class_kind: OperacionKind::Suma,
        }));
        Some(this)
    }

    fn new_resta() -> Option<Rc<RefCell<Operacion>>> {
        let this = Rc::new(RefCell::new(Operacion {
            class_kind: OperacionKind::Resta,
        }));
        Some(this)
    }

    fn operacion_informe(this: &Rc<RefCell<Operacion>>, a: i64, b: i64) -> String {
        format!("{}({}, {}) = {}", Operacion::nombre(this), a, b, Operacion::aplicar(this, a, b))
    }

    fn suma_aplicar(this: &Rc<RefCell<Operacion>>, a: i64, b: i64) -> i64 {
        a + b
    }

    fn suma_nombre(this: &Rc<RefCell<Operacion>>) -> String {
        String::from("suma")
    }

    fn resta_aplicar(this: &Rc<RefCell<Operacion>>, a: i64, b: i64) -> i64 {
        a - b
    }

    fn resta_nombre(this: &Rc<RefCell<Operacion>>) -> String {
        String::from("resta")
    }

    fn aplicar(this: &Rc<RefCell<Operacion>>, a: i64, b: i64) -> i64 {
        let kind = this.borrow().class_kind;
        match kind {
            OperacionKind::Operacion => panic!("llamada a un método abstracto"),
            OperacionKind::Suma => Operacion::suma_aplicar(this, a, b),
            OperacionKind::Resta => Operacion::resta_aplicar(this, a, b),
        }
    }

    fn nombre(this: &Rc<RefCell<Operacion>>) -> String {
        let kind = this.borrow().class_kind;
        match kind {
            OperacionKind::Operacion => panic!("llamada a un método abstracto"),
            OperacionKind::Suma => Operacion::suma_nombre(this),
            OperacionKind::Resta => Operacion::resta_nombre(this),
        }
    }
}

struct Polimorfismo {
    figuras: [Option<Rc<RefCell<Figura>>>; 4],
    operaciones: [Option<Rc<RefCell<Operacion>>>; 2],
    total: f64,
    i: i64,
}

impl Polimorfismo {
    fn new() -> Self {
        Self {
            figuras: std::array::from_fn(|_| None),
            operaciones: std::array::from_fn(|_| None),
            total: 0.0,
            i: 0,
        }
    }

    fn run(&mut self) {
        self.figuras[0] = Figura::new_rectangulo_create(3.0, 4.5);
        self.figuras[1] = Figura::new_cuadrado_create(2.0);
        self.figuras[2] = Figura::new_circulo_create(5);
        self.figuras[3] = Figura::new_figura_create(String::from("Generica"));
        self.total = 0.0;
        self.i = 1;
        while self.i <= 3 {
            Self::mostrar(self.figuras[(self.i - 1) as usize].clone());
            self.total += Figura::area(self.figuras[(self.i - 1) as usize].as_ref().expect("objeto nil"));
            self.i += 1;
        }
        println!("Area total: {:.2}", self.total);
        self.i = 1;
        while self.i <= 3 {
            Figura::escalar(self.figuras[(self.i - 1) as usize].as_ref().expect("objeto nil"), 2);
            self.i += 1;
        }
        println!("Despues de escalar");
        self.i = 1;
        while self.i <= 4 {
            println!("{}", Figura::describir(self.figuras[(self.i - 1) as usize].as_ref().expect("objeto nil")));
            self.i += 1;
        }
        println!("Escala del circulo: {}", self.figuras[(3 - 1) as usize].as_ref().expect("objeto nil").borrow().escala);
        self.i = 1;
        while self.i <= 4 {
            if self.figuras[(self.i - 1) as usize].is_some() {
                Figura::destroy(self.figuras[(self.i - 1) as usize].as_ref().expect("objeto nil"));
            }
            self.i += 1;
        }
        self.operaciones[0] = Operacion::new_suma();
        self.operaciones[1] = Operacion::new_resta();
        self.i = 1;
        while self.i <= 2 {
            println!("{}", Operacion::operacion_informe(self.operaciones[(self.i - 1) as usize].as_ref().expect("objeto nil"), 10, 4));
            self.i += 1;
        }
    }

    fn mostrar(f: Option<Rc<RefCell<Figura>>>) {
        println!("{}", Figura::figura_linea(f.as_ref().expect("objeto nil")));
    }
}

fn main() {
    Polimorfismo::new().run();
}
