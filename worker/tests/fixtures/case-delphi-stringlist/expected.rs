#![allow(dead_code, unreachable_code, unused_assignments, unused_mut, unused_variables)]

struct Cadenas {
    l: RtlCadenas,
    m: RtlCadenas,
    s: String,
    i: i64,
    n: i64,
    ob: Option<std::rc::Rc<dyn std::any::Any>>,
    otro: Option<std::rc::Rc<dyn std::any::Any>>,
}

impl Cadenas {
    fn new() -> Self {
        Self {
            l: None,
            m: None,
            s: String::new(),
            i: 0,
            n: 0,
            ob: None,
            otro: None,
        }
    }

    fn run(&mut self) {
        self.l = rtl_cadenas_nueva();
        {
            let resultado2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> () {
                RtlCadenasApi::add(&self.l.clone(), String::from("b"));
                RtlCadenasApi::add(&self.l.clone(), String::from("A"));
                RtlCadenasApi::add(&self.l.clone(), String::from("a b"));
                RtlCadenasApi::add(&self.l.clone(), String::from(""));
                RtlCadenasApi::add(&self.l.clone(), String::from("x\"y"));
                RtlCadenasApi::add(&self.l.clone(), String::from("c,d"));
                RtlCadenasApi::add(&self.l.clone(), String::from(" lead"));
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::set_delimiter(&self.l.clone(), String::from(";"));
                println!("{}", RtlCadenasApi::delimited_text(&self.l.clone()));
                println!("{} {} {}", RtlCadenasApi::index_of(&self.l.clone(), String::from("a")), RtlCadenasApi::index_of(&self.l.clone(), String::from("B")), RtlCadenasApi::index_of(&self.l.clone(), String::from("zz")));
                RtlCadenasApi::sort(&self.l.clone());
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::clear(&self.l.clone());
                RtlCadenasApi::set_comma_text(&self.l.clone(), String::from("uno, dos \"tres cuatro\",cinco,,\"a\"\"b\" , seis"));
                Self::mostrar(String::from("comma"), self.l.clone());
                RtlCadenasApi::set_text(&self.l.clone(), String::from("l1\r\nl2\nl3\rl4\n"));
                Self::mostrar(String::from("text"), self.l.clone());
                RtlCadenasApi::set_text(&self.l.clone(), String::from("x\n\n"));
                println!("{}", RtlCadenasApi::count(&self.l.clone()));
                RtlCadenasApi::clear(&self.l.clone());
                RtlCadenasApi::add(&self.l.clone(), String::from("k=v"));
                RtlCadenasApi::add(&self.l.clone(), String::from("Nom=Val"));
                RtlCadenasApi::add(&self.l.clone(), String::from("sinigual"));
                RtlCadenasApi::add(&self.l.clone(), String::from("k2=v=2"));
                println!("{}|{}|{}|{}", RtlCadenasApi::name(&self.l.clone(), 0), RtlCadenasApi::name(&self.l.clone(), 1), RtlCadenasApi::name(&self.l.clone(), 2), RtlCadenasApi::name(&self.l.clone(), 3));
                println!("{}|{}|{}|{}", RtlCadenasApi::value(&self.l.clone(), String::from("K")), RtlCadenasApi::value(&self.l.clone(), String::from("nom")), RtlCadenasApi::value(&self.l.clone(), String::from("zz")), RtlCadenasApi::value(&self.l.clone(), String::from("k2")));
                println!("{}|{}|{}", RtlCadenasApi::value_from_index(&self.l.clone(), 0), RtlCadenasApi::value_from_index(&self.l.clone(), 2), RtlCadenasApi::value_from_index(&self.l.clone(), 3));
                RtlCadenasApi::set_value(&self.l.clone(), String::from("k"), String::from("nuevo"));
                RtlCadenasApi::set_value(&self.l.clone(), String::from("otro"), String::from("o"));
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::set_value_from_index(&self.l.clone(), 0, String::from("vfi"));
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::clear(&self.l.clone());
                RtlCadenasApi::set_sorted(&self.l.clone(), true);
                RtlCadenasApi::set_duplicates(&self.l.clone(), 0);
                RtlCadenasApi::add(&self.l.clone(), String::from("m"));
                RtlCadenasApi::add(&self.l.clone(), String::from("B"));
                RtlCadenasApi::add(&self.l.clone(), String::from("a"));
                println!("{} {}", RtlCadenasApi::add(&self.l.clone(), String::from("b")), RtlCadenasApi::add(&self.l.clone(), String::from("M")));
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::set_duplicates(&self.l.clone(), 1);
                RtlCadenasApi::add(&self.l.clone(), String::from("c"));
                println!("{} {}", RtlCadenasApi::comma_text(&self.l.clone()), RtlCadenasApi::sorted(&self.l.clone()).to_string().to_uppercase());
                RtlCadenasApi::set_sorted(&self.l.clone(), false);
                RtlCadenasApi::insert(&self.l.clone(), 0, String::from("zz"));
                RtlCadenasApi::exchange(&self.l.clone(), 0, 1);
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::set_sorted(&self.l.clone(), true);
                println!("{} {}", RtlCadenasApi::comma_text(&self.l.clone()), RtlCadenasApi::index_of(&self.l.clone(), String::from("ZZ")));
                println!("{}", Self::unir(self.l.clone()));
                RtlCadenasApi::clear(&self.l.clone());
                RtlCadenasApi::set_sorted(&self.l.clone(), true);
                RtlCadenasApi::set_duplicates(&self.l.clone(), 1);
                RtlCadenasApi::add(&self.l.clone(), String::from("b"));
                RtlCadenasApi::add(&self.l.clone(), String::from("a"));
                RtlCadenasApi::add(&self.l.clone(), String::from("B"));
                RtlCadenasApi::add(&self.l.clone(), String::from("A"));
                RtlCadenasApi::add(&self.l.clone(), String::from("a"));
                println!("{}", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::set_sorted(&self.l.clone(), false);
                RtlCadenasApi::clear(&self.l.clone());
                RtlCadenasApi::add(&self.l.clone(), String::from("x"));
                RtlCadenasApi::add(&self.l.clone(), String::from("y"));
                RtlCadenasApi::delete(&self.l.clone(), 0);
                println!("{}{}{}", RtlCadenasApi::get(&self.l.clone(), 0), RtlCadenasApi::get(&self.l.clone(), 0), RtlCadenasApi::count(&self.l.clone()));
                RtlCadenasApi::set(&self.l.clone(), 0, String::from("w"));
                RtlCadenasApi::set(&self.l.clone(), 0, format!("{}!", RtlCadenasApi::get(&self.l.clone(), 0)));
                println!("[{}]", RtlCadenasApi::text(&self.l.clone()));
                RtlCadenasApi::clear(&self.l.clone());
                RtlCadenasApi::add(&self.l.clone(), String::from(""));
                println!("[{}]", RtlCadenasApi::comma_text(&self.l.clone()));
                RtlCadenasApi::clear(&self.l.clone());
                println!("[{}][{}]", RtlCadenasApi::comma_text(&self.l.clone()), RtlCadenasApi::text(&self.l.clone()));
                RtlCadenasApi::set_comma_text(&self.l.clone(), String::from("a,"));
                println!("{}", RtlCadenasApi::count(&self.l.clone()));
                RtlCadenasApi::set_delimiter(&self.l.clone(), String::from("|"));
                RtlCadenasApi::set_delimited_text(&self.l.clone(), String::from("p|q r|\"s|t\""));
                println!("{} {} {}", RtlCadenasApi::count(&self.l.clone()), RtlCadenasApi::get(&self.l.clone(), 2), RtlCadenasApi::delimiter(&self.l.clone()));
                self.m = rtl_cadenas_nueva();
                RtlCadenasApi::set_text(&self.m.clone(), RtlCadenasApi::text(&self.l.clone()));
                RtlCadenasApi::add(&self.m.clone(), String::from("extra"));
                println!("{} {} TStringList", RtlCadenasApi::count(&self.m.clone()), RtlCadenasApi::count(&self.l.clone()));
                self.n = 0;
                self.i = 0;
                while self.i <= RtlCadenasApi::count(&self.m.clone()) - 1 {
                    if (RtlCadenasApi::get(&self.m.clone(), self.i).find("e").map_or(0, |at| at as i64 + 1)) > 0 {
                        self.n += 1;
                    }
                    self.i += 1;
                }
                println!("{}", self.n);
                self.m = None;
                println!("{}", self.m.is_some().to_string().to_uppercase());
                self.ob = Some(std::rc::Rc::new(()) as std::rc::Rc<dyn std::any::Any>);
                self.otro = Some(std::rc::Rc::new(()) as std::rc::Rc<dyn std::any::Any>);
                println!("{} {} {}", self.ob.as_ref().zip(self.otro.as_ref()).map_or(self.ob.is_none() && self.otro.is_none(), |(a, b)| std::rc::Rc::ptr_eq(a, b)).to_string().to_uppercase(), self.ob.as_ref().zip(self.ob.as_ref()).map_or(self.ob.is_none() && self.ob.is_none(), |(a, b)| std::rc::Rc::ptr_eq(a, b)).to_string().to_uppercase(), self.ob.is_some().to_string().to_uppercase());
                self.otro = None;
                println!("{}", self.otro.is_some().to_string().to_uppercase());
                Self::ver(self.l.clone().map(|value| value as std::rc::Rc<dyn std::any::Any>));
                self.ob = self.l.clone().map(|value| value as std::rc::Rc<dyn std::any::Any>);
                println!("{}", self.ob.is_some().to_string().to_uppercase());
                RtlCadenasApi::add(&self.l.clone(), String::from("u"));
                if RtlCadenasApi::duplicates(&self.l.clone()) == 1 {
                    println!("acepta");
                } else {
                    println!("no acepta");
                }
                if RtlCadenasApi::count(&self.l.clone()) != 5 {
                    panic!("Assertion failed: cuenta");
                }
                self.s = RtlCadenasApi::get(&self.l.clone(), 0);
                println!("{}", self.s);
            }));
            if let Err(carga3) = resultado2 {
                std::panic::resume_unwind(carga3);
            }
        }
    }

    fn mostrar(titulo: String, lista: RtlCadenas) {
        let mut i2: i64;
        let mut s2: String = format!("{} {}:", titulo, RtlCadenasApi::count(&lista.clone()));
        i2 = 0;
        while i2 <= RtlCadenasApi::count(&lista.clone()) - 1 {
            s2 = format!("{} [{}]", s2, RtlCadenasApi::get(&lista.clone(), i2));
            i2 += 1;
        }
        println!("{}", s2);
    }

    fn ver(sender: Option<std::rc::Rc<dyn std::any::Any>>) {
        println!("sender {}", sender.is_some().to_string().to_uppercase());
    }

    fn unir(lista: RtlCadenas) -> String {
        let mut s2: String;
        let mut result: String = String::from("");
        let coleccion: RtlCadenas = lista.clone();
        let mut posicion: i64 = 0;
        while posicion < RtlCadenasApi::count(&coleccion.clone()) {
            s2 = RtlCadenasApi::get(&coleccion.clone(), posicion);
            posicion += 1;
            result = format!("{}{};", result, s2);
        }
        result
    }
}

fn main() {
    Cadenas::new().run();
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
