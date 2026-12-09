#![allow(dead_code)]

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum ItemKind {
    Item,
}

struct Item {
    class_kind: ItemKind,
    n: i64,
}

impl Item {
    fn new_item_create(an: i64) -> Option<Rc<RefCell<Item>>> {
        let this = Rc::new(RefCell::new(Item {
            class_kind: ItemKind::Item,
            n: 0,
        }));
        Item::item_create(&this, an);
        Some(this)
    }

    fn item_create(this: &Rc<RefCell<Item>>, an: i64) {
        this.borrow_mut().n = an;
    }

    fn item_destroy(this: &Rc<RefCell<Item>>) {
        println!("free {}", this.borrow().n);
    }

    fn destroy(this: &Rc<RefCell<Item>>) {
        Item::item_destroy(this)
    }
}

struct Colecciones {
    li: RtlLista<i64>,
    ls: RtlLista<String>,
    lf: RtlLista<f64>,
    o: RtlLista<Option<Rc<RefCell<Item>>>>,
    d: RtlDiccionario<String, i64>,
    grupos: RtlDiccionario<i64, RtlLista<i64>>,
    l64: RtlLista<i64>,
    dd: RtlDiccionario<String, f64>,
    dk: RtlDiccionario<i64, String>,
    fila: [RtlLista<i64>; 3],
    hojas: Rc<RefCell<Vec<RtlDiccionario<String, i64>>>>,
    it: Option<Rc<RefCell<Item>>>,
    i: i64,
    v: i64,
    s: String,
    t: String,
    coleccion: RtlLista<i64>,
    posicion: i64,
    coleccion2: RtlLista<i64>,
    posicion2: i64,
    coleccion3: RtlLista<String>,
    posicion3: i64,
    posicion4: i64,
    elemento: Option<Rc<RefCell<Item>>>,
    posicion5: i64,
    posicion6: i64,
    elemento2: Option<Rc<RefCell<Item>>>,
    posicion7: i64,
    elemento3: Option<Rc<RefCell<Item>>>,
    liberados: RtlLista<Option<Rc<RefCell<Item>>>>,
    posicion8: i64,
    elemento4: Option<Rc<RefCell<Item>>>,
    coleccion4: RtlLista<Option<Rc<RefCell<Item>>>>,
    posicion9: i64,
    liberados2: RtlLista<Option<Rc<RefCell<Item>>>>,
    posicion10: i64,
    elemento5: Option<Rc<RefCell<Item>>>,
    posicion11: i64,
    elemento6: Option<Rc<RefCell<Item>>>,
    liberados3: RtlLista<Option<Rc<RefCell<Item>>>>,
    posicion12: i64,
    elemento7: Option<Rc<RefCell<Item>>>,
    liberados4: RtlLista<Option<Rc<RefCell<Item>>>>,
    posicion13: i64,
    elemento8: Option<Rc<RefCell<Item>>>,
    liberados5: RtlLista<Option<Rc<RefCell<Item>>>>,
    posicion14: i64,
    elemento9: Option<Rc<RefCell<Item>>>,
    encontrado: bool,
    encontrado2: bool,
}

impl Colecciones {
    fn new() -> Self {
        Self {
            li: None,
            ls: None,
            lf: None,
            o: None,
            d: None,
            grupos: None,
            l64: None,
            dd: None,
            dk: None,
            fila: std::array::from_fn(|_| None),
            hojas: Rc::new(RefCell::new(Vec::new())),
            it: None,
            i: 0,
            v: 0,
            s: String::new(),
            t: String::new(),
            coleccion: None,
            posicion: 0,
            coleccion2: None,
            posicion2: 0,
            coleccion3: None,
            posicion3: 0,
            posicion4: 0,
            elemento: None,
            posicion5: 0,
            posicion6: 0,
            elemento2: None,
            posicion7: 0,
            elemento3: None,
            liberados: None,
            posicion8: 0,
            elemento4: None,
            coleccion4: None,
            posicion9: 0,
            liberados2: None,
            posicion10: 0,
            elemento5: None,
            posicion11: 0,
            elemento6: None,
            liberados3: None,
            posicion12: 0,
            elemento7: None,
            liberados4: None,
            posicion13: 0,
            elemento8: None,
            liberados5: None,
            posicion14: 0,
            elemento9: None,
            encontrado: false,
            encontrado2: false,
        }
    }

    fn run(&mut self) {
        self.li = rtl_lista_nueva::<i64>(false);
        RtlListaApi::add(&self.li.clone(), 5);
        RtlListaApi::add(&self.li.clone(), 3);
        println!("{}", RtlListaApi::add(&self.li.clone(), 9));
        RtlListaApi::insert(&self.li.clone(), 0, 7);
        RtlListaApi::insert(&self.li.clone(), 4, 1);
        self.s = String::from("");
        self.coleccion = self.li.clone();
        self.posicion = 0;
        while self.posicion < RtlListaApi::count(&self.coleccion.clone()) {
            self.i = RtlListaApi::get(&self.coleccion.clone(), self.posicion);
            self.posicion += 1;
            self.s = format!("{}{} ", self.s, self.i);
        }
        println!("{}", self.s);
        RtlListaApi::sort(&self.li.clone());
        self.s = String::from("");
        self.coleccion2 = self.li.clone();
        self.posicion2 = 0;
        while self.posicion2 < RtlListaApi::count(&self.coleccion2.clone()) {
            self.i = RtlListaApi::get(&self.coleccion2.clone(), self.posicion2);
            self.posicion2 += 1;
            self.s = format!("{}{} ", self.s, self.i);
        }
        println!("{}{} {}", self.s, RtlListaApi::count(&self.li.clone()), Self::suma(self.li.clone()));
        println!("{} {} {} {} {}", RtlListaApi::index_of(&self.li.clone(), 9), RtlListaApi::index_of(&self.li.clone(), 4), RtlListaApi::contains(&self.li.clone(), 3).to_string().to_uppercase(), RtlListaApi::remove(&self.li.clone(), 5), RtlListaApi::remove(&self.li.clone(), 42));
        RtlListaApi::exchange(&self.li.clone(), 0, 1);
        RtlListaApi::delete(&self.li.clone(), 0);
        RtlListaApi::set(&self.li.clone(), 0, 11);
        RtlListaApi::set(&self.li.clone(), 1, RtlListaApi::get(&self.li.clone(), 1) + 100);
        println!("{} {} {}", RtlListaApi::get(&self.li.clone(), 0), RtlListaApi::get(&self.li.clone(), 1), RtlListaApi::count(&self.li.clone()));
        RtlListaApi::clear(&self.li.clone());
        println!("{}", RtlListaApi::count(&self.li.clone()));
        self.ls = rtl_lista_nueva::<String>(false);
        RtlListaApi::add(&self.ls.clone(), String::from("b"));
        RtlListaApi::add(&self.ls.clone(), String::from("B"));
        RtlListaApi::add(&self.ls.clone(), String::from("a"));
        RtlListaApi::add(&self.ls.clone(), String::from("_"));
        RtlListaApi::sort(&self.ls.clone());
        self.s = String::from("");
        self.coleccion3 = self.ls.clone();
        self.posicion3 = 0;
        while self.posicion3 < RtlListaApi::count(&self.coleccion3.clone()) {
            self.t = RtlListaApi::get(&self.coleccion3.clone(), self.posicion3);
            self.posicion3 += 1;
            self.s = format!("{}{} ", self.s, self.t);
        }
        println!("{}{} {}", self.s, RtlListaApi::index_of(&self.ls.clone(), String::from("A")), RtlListaApi::index_of(&self.ls.clone(), String::from("a")));
        self.lf = rtl_lista_nueva::<f64>(false);
        RtlListaApi::add(&self.lf.clone(), 2.5);
        RtlListaApi::add(&self.lf.clone(), -1.25);
        RtlListaApi::sort(&self.lf.clone());
        println!("{:.2} {:.2}", RtlListaApi::get(&self.lf.clone(), 0), RtlListaApi::get(&self.lf.clone(), 1));
        self.o = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(true);
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(1));
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(2));
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(3));
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(4));
        println!("delete");
        self.posicion4 = 0;
        if RtlListaApi::owns(&self.o.clone()) {
            self.elemento = RtlListaApi::get(&self.o.clone(), self.posicion4);
            RtlListaApi::delete(&self.o.clone(), self.posicion4);
            if self.elemento.is_some() {
                Item::destroy(self.elemento.as_ref().expect("objeto nil"));
            }
        } else {
            RtlListaApi::delete(&self.o.clone(), self.posicion4);
        }
        println!("remove");
        self.it = RtlListaApi::get(&self.o.clone(), 0);
        self.posicion5 = RtlListaApi::index_of(&self.o.clone(), self.it.clone());
        if self.posicion5 >= 0 {
            self.posicion6 = self.posicion5;
            if RtlListaApi::owns(&self.o.clone()) {
                self.elemento2 = RtlListaApi::get(&self.o.clone(), self.posicion6);
                RtlListaApi::delete(&self.o.clone(), self.posicion6);
                if self.elemento2.is_some() {
                    Item::destroy(self.elemento2.as_ref().expect("objeto nil"));
                }
            } else {
                RtlListaApi::delete(&self.o.clone(), self.posicion6);
            }
        }
        println!("set");
        self.posicion7 = 0;
        self.elemento3 = RtlListaApi::get(&self.o.clone(), self.posicion7);
        RtlListaApi::set(&self.o.clone(), self.posicion7, Item::new_item_create(5));
        if RtlListaApi::owns(&self.o.clone()) {
            if self.elemento3.is_some() {
                Item::destroy(self.elemento3.as_ref().expect("objeto nil"));
            }
        }
        println!("exchange");
        RtlListaApi::exchange(&self.o.clone(), 0, 1);
        println!("{}{}{}{}", RtlListaApi::get(&self.o.clone(), 0).as_ref().expect("objeto nil").borrow().n, RtlListaApi::get(&self.o.clone(), 1).as_ref().expect("objeto nil").borrow().n, RtlListaApi::count(&self.o.clone()), RtlListaApi::owns(&self.o.clone()).to_string().to_uppercase());
        println!("clear");
        if RtlListaApi::owns(&self.o.clone()) {
            self.liberados = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(false);
            self.posicion8 = 0;
            while self.posicion8 < RtlListaApi::count(&self.o.clone()) {
                RtlListaApi::add(&self.liberados.clone(), RtlListaApi::get(&self.o.clone(), self.posicion8));
                self.posicion8 += 1;
            }
            RtlListaApi::clear(&self.o.clone());
            self.posicion8 = 0;
            while self.posicion8 < RtlListaApi::count(&self.liberados.clone()) {
                self.elemento4 = RtlListaApi::get(&self.liberados.clone(), self.posicion8);
                if self.elemento4.is_some() {
                    Item::destroy(self.elemento4.as_ref().expect("objeto nil"));
                }
                self.posicion8 += 1;
            }
        } else {
            RtlListaApi::clear(&self.o.clone());
        }
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(6));
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(7));
        self.s = String::from("");
        self.coleccion4 = self.o.clone();
        self.posicion9 = 0;
        while self.posicion9 < RtlListaApi::count(&self.coleccion4.clone()) {
            self.it = RtlListaApi::get(&self.coleccion4.clone(), self.posicion9);
            self.posicion9 += 1;
            self.s = format!("{}{} ", self.s, self.it.as_ref().expect("objeto nil").borrow().n);
        }
        println!("{}", self.s);
        println!("free");
        if self.o.is_some() {
            if RtlListaApi::owns(&self.o.clone()) {
                self.liberados2 = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(false);
                self.posicion10 = 0;
                while self.posicion10 < RtlListaApi::count(&self.o.clone()) {
                    RtlListaApi::add(&self.liberados2.clone(), RtlListaApi::get(&self.o.clone(), self.posicion10));
                    self.posicion10 += 1;
                }
                RtlListaApi::clear(&self.o.clone());
                self.posicion10 = 0;
                while self.posicion10 < RtlListaApi::count(&self.liberados2.clone()) {
                    self.elemento5 = RtlListaApi::get(&self.liberados2.clone(), self.posicion10);
                    if self.elemento5.is_some() {
                        Item::destroy(self.elemento5.as_ref().expect("objeto nil"));
                    }
                    self.posicion10 += 1;
                }
            }
        }
        self.o = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(false);
        self.it = Item::new_item_create(8);
        RtlListaApi::add(&self.o.clone(), self.it.clone());
        self.posicion11 = 0;
        if RtlListaApi::owns(&self.o.clone()) {
            self.elemento6 = RtlListaApi::get(&self.o.clone(), self.posicion11);
            RtlListaApi::delete(&self.o.clone(), self.posicion11);
            if self.elemento6.is_some() {
                Item::destroy(self.elemento6.as_ref().expect("objeto nil"));
            }
        } else {
            RtlListaApi::delete(&self.o.clone(), self.posicion11);
        }
        if self.o.is_some() {
            if RtlListaApi::owns(&self.o.clone()) {
                self.liberados3 = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(false);
                self.posicion12 = 0;
                while self.posicion12 < RtlListaApi::count(&self.o.clone()) {
                    RtlListaApi::add(&self.liberados3.clone(), RtlListaApi::get(&self.o.clone(), self.posicion12));
                    self.posicion12 += 1;
                }
                RtlListaApi::clear(&self.o.clone());
                self.posicion12 = 0;
                while self.posicion12 < RtlListaApi::count(&self.liberados3.clone()) {
                    self.elemento7 = RtlListaApi::get(&self.liberados3.clone(), self.posicion12);
                    if self.elemento7.is_some() {
                        Item::destroy(self.elemento7.as_ref().expect("objeto nil"));
                    }
                    self.posicion12 += 1;
                }
            }
        }
        println!("noowns {}", self.it.as_ref().expect("objeto nil").borrow().n);
        if self.it.is_some() {
            Item::destroy(self.it.as_ref().expect("objeto nil"));
        }
        self.o = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(true);
        RtlListaApi::set_owns(&self.o.clone(), false);
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(9));
        if RtlListaApi::owns(&self.o.clone()) {
            self.liberados4 = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(false);
            self.posicion13 = 0;
            while self.posicion13 < RtlListaApi::count(&self.o.clone()) {
                RtlListaApi::add(&self.liberados4.clone(), RtlListaApi::get(&self.o.clone(), self.posicion13));
                self.posicion13 += 1;
            }
            RtlListaApi::clear(&self.o.clone());
            self.posicion13 = 0;
            while self.posicion13 < RtlListaApi::count(&self.liberados4.clone()) {
                self.elemento8 = RtlListaApi::get(&self.liberados4.clone(), self.posicion13);
                if self.elemento8.is_some() {
                    Item::destroy(self.elemento8.as_ref().expect("objeto nil"));
                }
                self.posicion13 += 1;
            }
        } else {
            RtlListaApi::clear(&self.o.clone());
        }
        RtlListaApi::set_owns(&self.o.clone(), true);
        RtlListaApi::add(&self.o.clone(), Item::new_item_create(10));
        if self.o.is_some() {
            if RtlListaApi::owns(&self.o.clone()) {
                self.liberados5 = rtl_lista_nueva::<Option<Rc<RefCell<Item>>>>(false);
                self.posicion14 = 0;
                while self.posicion14 < RtlListaApi::count(&self.o.clone()) {
                    RtlListaApi::add(&self.liberados5.clone(), RtlListaApi::get(&self.o.clone(), self.posicion14));
                    self.posicion14 += 1;
                }
                RtlListaApi::clear(&self.o.clone());
                self.posicion14 = 0;
                while self.posicion14 < RtlListaApi::count(&self.liberados5.clone()) {
                    self.elemento9 = RtlListaApi::get(&self.liberados5.clone(), self.posicion14);
                    if self.elemento9.is_some() {
                        Item::destroy(self.elemento9.as_ref().expect("objeto nil"));
                    }
                    self.posicion14 += 1;
                }
            }
        }
        self.d = rtl_diccionario_nuevo::<String, i64>();
        RtlDiccionarioApi::add(&self.d.clone(), String::from("uno"), 1);
        RtlDiccionarioApi::add(&self.d.clone(), String::from("dos"), 2);
        RtlDiccionarioApi::add_or_set(&self.d.clone(), String::from("uno"), 11);
        RtlDiccionarioApi::add_or_set(&self.d.clone(), String::from("tres"), 3);
        println!("{} {} {} {}{}", RtlDiccionarioApi::count(&self.d.clone()), RtlDiccionarioApi::get(&self.d.clone(), String::from("uno")), RtlDiccionarioApi::get(&self.d.clone(), String::from("dos")), RtlDiccionarioApi::contains_key(&self.d.clone(), String::from("dos")).to_string().to_uppercase(), RtlDiccionarioApi::contains_key(&self.d.clone(), String::from("DOS")).to_string().to_uppercase());
        RtlDiccionarioApi::set(&self.d.clone(), String::from("dos"), 22);
        RtlDiccionarioApi::set(&self.d.clone(), String::from("uno"), 12);
        println!("{}", RtlDiccionarioApi::get(&self.d.clone(), String::from("dos")));
        self.v = 99;
        self.encontrado = RtlDiccionarioApi::contains_key(&self.d.clone(), String::from("zz"));
        if self.encontrado {
            self.v = RtlDiccionarioApi::get(&self.d.clone(), String::from("zz"));
        } else {
            self.v = 0;
        }
        if self.encontrado {
            println!("zz {}", self.v);
        } else {
            println!("sin zz {}", self.v);
        }
        self.encontrado2 = RtlDiccionarioApi::contains_key(&self.d.clone(), String::from("tres"));
        if self.encontrado2 {
            self.v = RtlDiccionarioApi::get(&self.d.clone(), String::from("tres"));
        } else {
            self.v = 0;
        }
        if self.encontrado2 {
            println!("tres {}", self.v);
        }
        Self::volcar(self.d.clone());
        RtlDiccionarioApi::remove(&self.d.clone(), String::from("tres"));
        RtlDiccionarioApi::remove(&self.d.clone(), String::from("nada"));
        Self::volcar(self.d.clone());
        RtlDiccionarioApi::clear(&self.d.clone());
        println!("{}", RtlDiccionarioApi::count(&self.d.clone()));
        self.l64 = rtl_lista_nueva::<i64>(false);
        self.i = 7;
        RtlListaApi::add(&self.l64.clone(), self.i);
        RtlListaApi::add(&self.l64.clone(), 1);
        RtlListaApi::add(&self.l64.clone(), 2);
        RtlListaApi::set(&self.l64.clone(), 0, self.i + 1);
        RtlListaApi::set(&self.l64.clone(), 2, 3);
        println!("{} {} {} {} {}", RtlListaApi::get(&self.l64.clone(), 0), RtlListaApi::index_of(&self.l64.clone(), 1), RtlListaApi::contains(&self.l64.clone(), 3).to_string().to_uppercase(), RtlListaApi::remove(&self.l64.clone(), 1), RtlListaApi::count(&self.l64.clone()));
        self.lf = rtl_lista_nueva::<f64>(false);
        RtlListaApi::add(&self.lf.clone(), self.i as f64);
        RtlListaApi::add(&self.lf.clone(), 1.0);
        RtlListaApi::insert(&self.lf.clone(), 0, 2.0);
        RtlListaApi::set(&self.lf.clone(), 1, (self.i + 1) as f64);
        println!("{:.1} {:.1} {} {}", RtlListaApi::get(&self.lf.clone(), 0), RtlListaApi::get(&self.lf.clone(), 1), RtlListaApi::index_of(&self.lf.clone(), 1.0), RtlListaApi::contains(&self.lf.clone(), 2.0).to_string().to_uppercase());
        self.dd = rtl_diccionario_nuevo::<String, f64>();
        RtlDiccionarioApi::add(&self.dd.clone(), String::from("a"), 0.0);
        RtlDiccionarioApi::set(&self.dd.clone(), String::from("a"), self.i as f64);
        RtlDiccionarioApi::add_or_set(&self.dd.clone(), String::from("b"), 2.0);
        println!("{:.1} {:.1} {}", RtlDiccionarioApi::get(&self.dd.clone(), String::from("a")), RtlDiccionarioApi::get(&self.dd.clone(), String::from("b")), RtlDiccionarioApi::count(&self.dd.clone()));
        self.dk = rtl_diccionario_nuevo::<i64, String>();
        RtlDiccionarioApi::add(&self.dk.clone(), 1, String::from("uno"));
        RtlDiccionarioApi::add_or_set(&self.dk.clone(), self.i, String::from("siete"));
        RtlDiccionarioApi::set(&self.dk.clone(), 1, String::from("UNO"));
        println!("{} {} {} {}", RtlDiccionarioApi::get(&self.dk.clone(), 1), RtlDiccionarioApi::contains_key(&self.dk.clone(), self.i).to_string().to_uppercase(), RtlDiccionarioApi::contains_key(&self.dk.clone(), 2).to_string().to_uppercase(), RtlDiccionarioApi::count(&self.dk.clone()));
        RtlDiccionarioApi::remove(&self.dk.clone(), 1);
        println!("{}", RtlDiccionarioApi::count(&self.dk.clone()));
        self.i = 1;
        while self.i <= 3 {
            self.fila[(self.i - 1) as usize] = rtl_lista_nueva::<i64>(false);
            RtlListaApi::add(&self.fila[(self.i - 1) as usize].clone(), self.i * 10);
            self.i += 1;
        }
        println!("{}", RtlListaApi::get(&self.fila[0].clone(), 0) + RtlListaApi::get(&self.fila[1].clone(), 0) + RtlListaApi::get(&self.fila[2].clone(), 0));
        self.i = 1;
        while self.i <= 3 {
            self.i += 1;
        }
        let value = Self::resize_item_array(self.hojas.clone(), 2);
        self.hojas = value;
        self.hojas.borrow_mut()[0] = rtl_diccionario_nuevo::<String, i64>();
        self.hojas.borrow_mut()[1] = rtl_diccionario_nuevo::<String, i64>();
        RtlDiccionarioApi::add(&self.hojas.borrow()[0].clone(), String::from("x"), 1);
        RtlDiccionarioApi::add(&self.hojas.borrow()[1].clone(), String::from("y"), 2);
        RtlDiccionarioApi::set(&self.hojas.borrow()[1].clone(), String::from("y"), 5);
        println!("{} {}", RtlDiccionarioApi::get(&self.hojas.borrow()[0].clone(), String::from("x")) + RtlDiccionarioApi::get(&self.hojas.borrow()[1].clone(), String::from("y")), self.hojas.borrow().len() as i64);
        self.it = Item::new_item_create(50);
        println!("TItem");
        if self.it.is_some() {
            Item::destroy(self.it.as_ref().expect("objeto nil"));
        }
        self.grupos = rtl_diccionario_nuevo::<i64, RtlLista<i64>>();
        self.i = 1;
        while self.i <= 6 {
            if !RtlDiccionarioApi::contains_key(&self.grupos.clone(), self.i % 2) {
                RtlDiccionarioApi::add(&self.grupos.clone(), self.i % 2, rtl_lista_nueva::<i64>(false));
            }
            RtlListaApi::add(&RtlDiccionarioApi::get(&self.grupos.clone(), self.i % 2), self.i);
            self.i += 1;
        }
        println!("{} {} {}", Self::suma(RtlDiccionarioApi::get(&self.grupos.clone(), 0)), Self::suma(RtlDiccionarioApi::get(&self.grupos.clone(), 1)), RtlListaApi::count(&RtlDiccionarioApi::get(&self.grupos.clone(), 1)));
    }

    fn suma(lista: RtlLista<i64>) -> i64 {
        let mut v2: i64;
        let mut result: i64 = 0;
        let coleccion5: RtlLista<i64> = lista.clone();
        let mut posicion15: i64 = 0;
        while posicion15 < RtlListaApi::count(&coleccion5.clone()) {
            v2 = RtlListaApi::get(&coleccion5.clone(), posicion15);
            posicion15 += 1;
            result += v2;
        }
        result
    }

    fn volcar(tabla: RtlDiccionario<String, i64>) {
        let mut p: RtlPar<String, i64>;
        let orden: RtlCadenas = rtl_cadenas_nueva();
        let coleccion5: RtlDiccionario<String, i64> = tabla.clone();
        let mut posicion15: i64 = 0;
        while posicion15 < RtlDiccionarioApi::count(&coleccion5.clone()) {
            p = RtlDiccionarioApi::pair_at(&coleccion5.clone(), posicion15);
            posicion15 += 1;
            RtlCadenasApi::add(&orden.clone(), format!("{}={}", RtlParApi::key(&p.clone()), RtlParApi::value(&p.clone())));
        }
        RtlCadenasApi::sort(&orden.clone());
        println!("{} {}", RtlDiccionarioApi::count(&tabla.clone()), RtlCadenasApi::comma_text(&orden.clone()));
    }

    fn resize_item_array(source: Rc<RefCell<Vec<RtlDiccionario<String, i64>>>>, length: i64) -> Rc<RefCell<Vec<RtlDiccionario<String, i64>>>> {
        let mut position: i64;
        let result: Rc<RefCell<Vec<RtlDiccionario<String, i64>>>> = Rc::new(RefCell::new(vec![None; length as usize]));
        let mut count: i64 = source.borrow().len() as i64;
        if count > length {
            count = length;
        }
        position = 0;
        while position <= count - 1 {
            let value = source.borrow()[position as usize].clone();
            result.borrow_mut()[position as usize] = value;
            position += 1;
        }
        result.clone()
    }
}

fn main() {
    Colecciones::new().run();
}

#[allow(dead_code)]
fn rtl_fallo(clase: &str, mensaje: &str) -> ! {
    panic!("{}: {}", clase, mensaje)
}

#[allow(dead_code)]
#[derive(Default)]
struct RtlCadenasDatos {
    items: Vec<String>,
    sorted: bool,
    dups: i64,
    sep: char,
}

#[allow(dead_code)]
type RtlCadenas = Option<std::rc::Rc<std::cell::RefCell<RtlCadenasDatos>>>;

#[allow(dead_code)]
fn rtl_cadenas_nueva() -> RtlCadenas {
    Some(std::rc::Rc::new(std::cell::RefCell::new(RtlCadenasDatos {
        sep: ',',
        ..RtlCadenasDatos::default()
    })))
}

#[allow(dead_code)]
fn rtl_cadenas_fallo(message: &str) -> ! {
    rtl_fallo("EStringListError", message)
}

#[allow(dead_code)]
fn rtl_cadenas_minus(text: &str) -> String {
    text.chars().map(|c| c.to_ascii_lowercase()).collect()
}

#[allow(dead_code)]
fn rtl_cadenas_comparar(left: &str, right: &str) -> std::cmp::Ordering {
    rtl_cadenas_minus(left).cmp(&rtl_cadenas_minus(right))
}

#[allow(dead_code)]
impl RtlCadenasDatos {
    fn check(&self, index: i64, limit: usize) -> usize {
        if index < 0 || index as usize >= limit {
            rtl_cadenas_fallo(&format!("List index ({index}) out of bounds"));
        }
        index as usize
    }

    fn find(&self, value: &str) -> Result<usize, usize> {
        let mut low = 0_i64;
        let mut high = self.items.len() as i64 - 1;
        let mut found = false;
        while low <= high {
            let middle = low + (high - low) / 2;
            let result = rtl_cadenas_comparar(&self.items[middle as usize], value);
            if result == std::cmp::Ordering::Less {
                low = middle + 1;
            } else {
                high = middle - 1;
                if result == std::cmp::Ordering::Equal {
                    found = true;
                    if self.dups != 1 {
                        low = middle;
                    }
                }
            }
        }
        if found { Ok(low as usize) } else { Err(low as usize) }
    }

    fn add(&mut self, value: String) -> i64 {
        if !self.sorted {
            self.items.push(value);
            return self.items.len() as i64 - 1;
        }
        match self.find(&value) {
            Ok(found) if self.dups == 0 => found as i64,
            Ok(_) if self.dups == 2 => rtl_cadenas_fallo("String list does not allow duplicates"),
            Ok(at) | Err(at) => {
                self.items.insert(at, value);
                at as i64
            }
        }
    }

    fn set(&mut self, index: i64, value: String) {
        if self.sorted {
            rtl_cadenas_fallo("Operation not allowed on sorted list");
        }
        let at = self.check(index, self.items.len());
        self.items[at] = value;
    }

    fn sort(&mut self) {
        self.items.sort_by(|a, b| rtl_cadenas_comparar(a, b));
    }

    fn joined(&self, separator: char) -> String {
        if self.items.len() == 1 && self.items[0].is_empty() {
            return "\"\"".to_string();
        }
        let parts: Vec<String> = self
            .items
            .iter()
            .map(|item| {
                if item.chars().any(|c| c <= ' ' || c == '"' || c == separator) {
                    format!("\"{}\"", item.replace('"', "\"\""))
                } else {
                    item.clone()
                }
            })
            .collect();
        parts.join(&separator.to_string())
    }

    fn split(&mut self, text: &str, separator: char) {
        self.items.clear();
        let value: Vec<char> = text.chars().collect();
        let length = value.len();
        let mut at = 0;
        let mut first = true;
        while at < length {
            if !first && value[at] == separator {
                at += 1;
            }
            while at < length && value[at] <= ' ' {
                at += 1;
            }
            if at < length {
                if value[at] == '"' {
                    let mut item = String::new();
                    let mut end = at + 1;
                    while end < length
                        && (value[end] != '"' || (end + 1 < length && value[end + 1] == '"'))
                    {
                        if value[end] == '"' {
                            end += 1;
                        }
                        item.push(value[end]);
                        end += 1;
                    }
                    self.add(item);
                    at = end + 1;
                } else {
                    let mut end = at;
                    while end < length && value[end] > ' ' && value[end] != separator {
                        end += 1;
                    }
                    self.add(value[at..end].iter().collect());
                    at = end;
                }
            } else if !first {
                self.add(String::new());
            }
            while at < length && value[at] <= ' ' {
                at += 1;
            }
            first = false;
        }
    }

    fn name(&self, index: i64) -> String {
        let item = &self.items[self.check(index, self.items.len())];
        item.find('=').map(|at| item[..at].to_string()).unwrap_or_default()
    }

    fn index_of_name(&self, key: &str) -> Option<usize> {
        self.items.iter().position(|item| {
            item.find('=')
                .is_some_and(|at| rtl_cadenas_comparar(&item[..at], key).is_eq())
        })
    }
}

#[allow(dead_code)]
trait RtlCadenasApi {
    fn datos(&self) -> &std::rc::Rc<std::cell::RefCell<RtlCadenasDatos>>;

    fn count(&self) -> i64 {
        self.datos().borrow().items.len() as i64
    }

    fn get(&self, index: i64) -> String {
        let datos = self.datos().borrow();
        datos.items[datos.check(index, datos.items.len())].clone()
    }

    fn set(&self, index: i64, value: String) {
        self.datos().borrow_mut().set(index, value);
    }

    fn add(&self, value: String) -> i64 {
        self.datos().borrow_mut().add(value)
    }

    fn insert(&self, index: i64, value: String) {
        let mut datos = self.datos().borrow_mut();
        if datos.sorted {
            rtl_cadenas_fallo("Operation not allowed on sorted list");
        }
        let at = datos.check(index, datos.items.len() + 1);
        datos.items.insert(at, value);
    }

    fn delete(&self, index: i64) {
        let mut datos = self.datos().borrow_mut();
        let at = datos.check(index, datos.items.len());
        datos.items.remove(at);
    }

    fn clear(&self) {
        self.datos().borrow_mut().items.clear();
    }

    fn index_of(&self, value: String) -> i64 {
        let datos = self.datos().borrow();
        if datos.sorted {
            return datos.find(&value).map(|at| at as i64).unwrap_or(-1);
        }
        datos
            .items
            .iter()
            .position(|item| rtl_cadenas_comparar(item, &value).is_eq())
            .map(|at| at as i64)
            .unwrap_or(-1)
    }

    fn exchange(&self, first: i64, second: i64) {
        let mut datos = self.datos().borrow_mut();
        let a = datos.check(first, datos.items.len());
        let b = datos.check(second, datos.items.len());
        datos.items.swap(a, b);
    }

    fn sort(&self) {
        self.datos().borrow_mut().sort();
    }

    fn text(&self) -> String {
        self.datos().borrow().items.iter().map(|item| format!("{item}\n")).collect()
    }

    fn set_text(&self, value: String) {
        let mut datos = self.datos().borrow_mut();
        datos.items.clear();
        let value = value.replace("\r\n", "\n").replace('\r', "\n");
        let mut lines: Vec<&str> = value.split('\n').collect();
        if lines.last() == Some(&"") {
            lines.pop();
        }
        for line in lines {
            datos.add(line.to_string());
        }
    }

    fn comma_text(&self) -> String {
        self.datos().borrow().joined(',')
    }

    fn set_comma_text(&self, value: String) {
        self.datos().borrow_mut().split(&value, ',');
    }

    fn delimited_text(&self) -> String {
        let datos = self.datos().borrow();
        datos.joined(datos.sep)
    }

    fn set_delimited_text(&self, value: String) {
        let mut datos = self.datos().borrow_mut();
        let sep = datos.sep;
        datos.split(&value, sep);
    }

    fn delimiter(&self) -> String {
        self.datos().borrow().sep.to_string()
    }

    fn set_delimiter(&self, value: String) {
        self.datos().borrow_mut().sep = value.chars().next().unwrap_or('\0');
    }

    fn name(&self, index: i64) -> String {
        self.datos().borrow().name(index)
    }

    fn value(&self, key: String) -> String {
        let datos = self.datos().borrow();
        match datos.index_of_name(&key) {
            Some(at) => {
                let item = &datos.items[at];
                item[item.find('=').unwrap_or(0) + 1..].to_string()
            }
            None => String::new(),
        }
    }

    fn set_value(&self, key: String, value: String) {
        let mut datos = self.datos().borrow_mut();
        match datos.index_of_name(&key) {
            Some(at) => datos.set(at as i64, format!("{key}={value}")),
            None => {
                datos.add(format!("{key}={value}"));
            }
        }
    }

    fn value_from_index(&self, index: i64) -> String {
        let item = self.get(index);
        match item.find('=') {
            Some(at) => item[at + 1..].to_string(),
            None => item,
        }
    }

    fn set_value_from_index(&self, index: i64, value: String) {
        let name = self.name(index);
        self.set(index, format!("{name}={value}"));
    }

    fn sorted(&self) -> bool {
        self.datos().borrow().sorted
    }

    fn set_sorted(&self, value: bool) {
        let mut datos = self.datos().borrow_mut();
        if value && !datos.sorted {
            datos.sort();
        }
        datos.sorted = value;
    }

    fn duplicates(&self) -> i64 {
        self.datos().borrow().dups
    }

    fn set_duplicates(&self, value: i64) {
        self.datos().borrow_mut().dups = value;
    }
}

impl RtlCadenasApi for RtlCadenas {
    fn datos(&self) -> &std::rc::Rc<std::cell::RefCell<RtlCadenasDatos>> {
        self.as_ref().expect("objeto nil")
    }
}

#[allow(dead_code)]
trait RtlElem: Clone {
    fn igual(&self, other: &Self) -> bool;

    fn orden(&self, _other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}

macro_rules! rtl_elem_ordenado {
    ($($tipo:ty => $orden:ident),*) => {
        $(
            impl RtlElem for $tipo {
                fn igual(&self, other: &Self) -> bool {
                    self == other
                }

                fn orden(&self, other: &Self) -> std::cmp::Ordering {
                    self.$orden(other)
                }
            }
        )*
    };
}

rtl_elem_ordenado!(i64 => cmp, f64 => total_cmp, String => cmp, bool => cmp);

impl<T: ?Sized> RtlElem for Option<std::rc::Rc<T>> {
    fn igual(&self, other: &Self) -> bool {
        match (self, other) {
            (Some(a), Some(b)) => std::rc::Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

#[allow(dead_code)]
struct RtlListaDatos<T> {
    items: Vec<T>,
    owns: bool,
}

#[allow(dead_code)]
type RtlLista<T> = Option<std::rc::Rc<std::cell::RefCell<RtlListaDatos<T>>>>;

#[allow(dead_code)]
fn rtl_lista_nueva<T>(owns: bool) -> RtlLista<T> {
    Some(std::rc::Rc::new(std::cell::RefCell::new(RtlListaDatos {
        items: Vec::new(),
        owns,
    })))
}

#[allow(dead_code)]
fn rtl_lista_indice(index: i64, limit: usize) -> usize {
    if index < 0 || index as usize >= limit {
        rtl_fallo("EArgumentOutOfRangeException", "Argument out of range");
    }
    index as usize
}

#[allow(dead_code)]
trait RtlListaApi<T: RtlElem> {
    fn datos(&self) -> &std::rc::Rc<std::cell::RefCell<RtlListaDatos<T>>>;

    fn count(&self) -> i64 {
        self.datos().borrow().items.len() as i64
    }

    fn get(&self, index: i64) -> T {
        let datos = self.datos().borrow();
        datos.items[rtl_lista_indice(index, datos.items.len())].clone()
    }

    fn set(&self, index: i64, value: T) {
        let mut datos = self.datos().borrow_mut();
        let at = rtl_lista_indice(index, datos.items.len());
        datos.items[at] = value;
    }

    fn add(&self, value: T) -> i64 {
        let mut datos = self.datos().borrow_mut();
        datos.items.push(value);
        datos.items.len() as i64 - 1
    }

    fn insert(&self, index: i64, value: T) {
        let mut datos = self.datos().borrow_mut();
        let at = rtl_lista_indice(index, datos.items.len() + 1);
        datos.items.insert(at, value);
    }

    fn delete(&self, index: i64) {
        let mut datos = self.datos().borrow_mut();
        let at = rtl_lista_indice(index, datos.items.len());
        datos.items.remove(at);
    }

    fn clear(&self) {
        self.datos().borrow_mut().items.clear();
    }

    fn index_of(&self, value: T) -> i64 {
        self.datos()
            .borrow()
            .items
            .iter()
            .position(|item| item.igual(&value))
            .map(|at| at as i64)
            .unwrap_or(-1)
    }

    fn contains(&self, value: T) -> bool {
        self.index_of(value) >= 0
    }

    fn remove(&self, value: T) -> i64 {
        let at = self.index_of(value);
        if at >= 0 {
            self.datos().borrow_mut().items.remove(at as usize);
        }
        at
    }

    fn exchange(&self, first: i64, second: i64) {
        let mut datos = self.datos().borrow_mut();
        let a = rtl_lista_indice(first, datos.items.len());
        let b = rtl_lista_indice(second, datos.items.len());
        datos.items.swap(a, b);
    }

    fn sort(&self) {
        self.datos().borrow_mut().items.sort_by(|a, b| a.orden(b));
    }

    fn owns(&self) -> bool {
        self.datos().borrow().owns
    }

    fn set_owns(&self, value: bool) {
        self.datos().borrow_mut().owns = value;
    }
}

impl<T: RtlElem> RtlListaApi<T> for RtlLista<T> {
    fn datos(&self) -> &std::rc::Rc<std::cell::RefCell<RtlListaDatos<T>>> {
        self.as_ref().expect("objeto nil")
    }
}

#[allow(dead_code)]
type RtlPar<K, V> = Option<std::rc::Rc<(K, V)>>;

#[allow(dead_code)]
trait RtlParApi<K: Clone, V: Clone> {
    fn key(&self) -> K;
    fn value(&self) -> V;
}

impl<K: Clone, V: Clone> RtlParApi<K, V> for RtlPar<K, V> {
    fn key(&self) -> K {
        self.as_ref().expect("objeto nil").0.clone()
    }

    fn value(&self) -> V {
        self.as_ref().expect("objeto nil").1.clone()
    }
}

#[allow(dead_code)]
struct RtlDiccionarioDatos<K, V> {
    values: std::collections::HashMap<K, V>,
    keys: Vec<K>,
}

#[allow(dead_code)]
type RtlDiccionario<K, V> = Option<std::rc::Rc<std::cell::RefCell<RtlDiccionarioDatos<K, V>>>>;

#[allow(dead_code)]
fn rtl_diccionario_nuevo<K, V>() -> RtlDiccionario<K, V> {
    Some(std::rc::Rc::new(std::cell::RefCell::new(RtlDiccionarioDatos {
        values: std::collections::HashMap::new(),
        keys: Vec::new(),
    })))
}

#[allow(dead_code)]
trait RtlDiccionarioApi<K: Clone + Eq + std::hash::Hash, V: Clone> {
    fn datos(&self) -> &std::rc::Rc<std::cell::RefCell<RtlDiccionarioDatos<K, V>>>;

    fn count(&self) -> i64 {
        self.datos().borrow().keys.len() as i64
    }

    fn get(&self, key: K) -> V {
        match self.datos().borrow().values.get(&key) {
            Some(value) => value.clone(),
            None => rtl_fallo("EListError", "Dictionary key does not exist"),
        }
    }

    fn set(&self, key: K, value: V) {
        match self.datos().borrow_mut().values.get_mut(&key) {
            Some(slot) => *slot = value,
            None => rtl_fallo("EListError", "Item not found"),
        }
    }

    fn add(&self, key: K, value: V) {
        let mut datos = self.datos().borrow_mut();
        if datos.values.contains_key(&key) {
            rtl_fallo("EListError", "Duplicates not allowed in dictionary");
        }
        datos.keys.push(key.clone());
        datos.values.insert(key, value);
    }

    fn add_or_set(&self, key: K, value: V) {
        let mut datos = self.datos().borrow_mut();
        if !datos.values.contains_key(&key) {
            datos.keys.push(key.clone());
        }
        datos.values.insert(key, value);
    }

    fn remove(&self, key: K) {
        let mut datos = self.datos().borrow_mut();
        if datos.values.remove(&key).is_some() {
            datos.keys.retain(|item| *item != key);
        }
    }

    fn contains_key(&self, key: K) -> bool {
        self.datos().borrow().values.contains_key(&key)
    }

    fn clear(&self) {
        let mut datos = self.datos().borrow_mut();
        datos.values.clear();
        datos.keys.clear();
    }

    fn pair_at(&self, index: i64) -> RtlPar<K, V> {
        let datos = self.datos().borrow();
        let key = datos.keys[index as usize].clone();
        let value = datos.values[&key].clone();
        Some(std::rc::Rc::new((key, value)))
    }
}

impl<K: Clone + Eq + std::hash::Hash, V: Clone> RtlDiccionarioApi<K, V>
    for RtlDiccionario<K, V>
{
    fn datos(&self) -> &std::rc::Rc<std::cell::RefCell<RtlDiccionarioDatos<K, V>>> {
        self.as_ref().expect("objeto nil")
    }
}
