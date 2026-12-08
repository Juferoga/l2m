#![allow(dead_code, unreachable_code, unused_assignments, unused_mut, unused_variables)]

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum DelphiExceptionKind {
    DelphiException,
}

struct DelphiException {
    class_kind: DelphiExceptionKind,
    message: String,
}

impl DelphiException {
    fn delphi_exception_create(this: &Rc<RefCell<DelphiException>>, msg: String) {
        this.borrow_mut().message = msg.clone();
    }
}

struct Misc {
    s: String,
    t: String,
    n: i64,
    k: i64,
    x: f64,
    ok: bool,
    c: String,
    e: Option<Rc<RefCell<DelphiException>>>,
}

impl Misc {
    fn new() -> Self {
        Self {
            s: String::new(),
            t: String::new(),
            n: 0,
            k: 0,
            x: 0.0,
            ok: false,
            c: String::new(),
            e: None,
        }
    }

    fn run(&mut self) {
        self.s = String::from("Hola");
        self.t = format!("{} {}", self.s.to_uppercase(), self.s[1..4].to_string());
        self.n = self.t.len() as i64;
        self.k = self.t.find("LA").map_or(0, |at| at as i64 + 1);
        self.x = self.n as f64 / 4.0;
        self.ok = self.n % 2 == 0 && self.k != 0;
        self.c = self.s[0..1].to_string();
        println!("{} {} {:.3} {}", self.s, self.n, self.x, self.ok.to_string().to_uppercase());
        if self.c.as_str() >= "A" && self.c.as_str() <= "Z" || self.c == "h" {
            println!("Mayuscula");
        }
        self.n = 10;
        while self.n >= 1 {
            if self.n == 5 {
                self.n -= 1;
                continue;
            }
            if self.n == 2 {
                break;
            }
            println!("{}", self.n);
            self.n -= 1;
        }
        self.k = atoi("42") / 5;
        println!("{} {}", Self::fact(5), format_float(f64::sqrt(16.0)));
        println!("{} de {}: {:.2}", self.k, self.s, self.x);
        Self::swap(&mut self.n, &mut self.k);
        match Self::sign(-3) {
            -1 => {
                println!("neg");
            }
            0 => {
                println!("cero");
            }
            1 => {
                println!("pos");
            }
            _ => {}
        }
        {
            let resultado2 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> () {
                self.k = self.k / self.n;
            }));
            if let Err(carga3) = resultado2 {
                let capturada4 = delphi_catch(carga3);
                {
                    self.e = capturada4.clone();
                    println!("Error");
                }
            }
        }
        {
            let resultado5 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> () {
                println!("cuerpo");
            }));
            println!("fin");
            if let Err(carga6) = resultado5 {
                std::panic::resume_unwind(carga6);
            }
        }
        // TODO(legacy2modern): DELPHI-GOTO goto Fin
    }

    fn swap(a: &mut i64, b: &mut i64) {
        let tmp: i64 = *a;
        *a = *b;
        *b = tmp;
    }

    fn fact(n2: i64) -> i64 {
        let result: i64;
        if n2 <= 1 {
            result = 1;
        } else {
            result = n2 * Self::fact(n2 - 1);
        }
        result
    }

    fn sign(v: i64) -> i64 {
        let mut result: i64 = 0;
        if v > 0 {
            return 1;
        }
        if v < 0 {
            result = -1;
            return result;
        }
        result
    }
}

fn main() {
    Misc::new().run();
}

fn atoi(text: &str) -> i64 {
    text.trim().parse().unwrap_or(0)
}

fn format_float(value: f64) -> String {
    let text = format!("{value:.14e}");
    let rounded: f64 = text.parse().unwrap_or(value);
    rounded.to_string()
}

struct DelphiThrown(u64);

thread_local! {
    static DELPHI_THROWN: std::cell::RefCell<(u64, std::collections::HashMap<u64, Option<std::rc::Rc<std::cell::RefCell<DelphiException>>>>)> = std::cell::RefCell::new((0, std::collections::HashMap::new()));
}

fn delphi_raise(object: Option<std::rc::Rc<std::cell::RefCell<DelphiException>>>) -> ! {
    let id = DELPHI_THROWN.with(|slot| {
        let mut slot = slot.borrow_mut();
        slot.0 += 1;
        let id = slot.0;
        slot.1.insert(id, object);
        id
    });
    std::panic::resume_unwind(Box::new(DelphiThrown(id)))
}

fn delphi_catch(payload: Box<dyn std::any::Any + Send>) -> Option<std::rc::Rc<std::cell::RefCell<DelphiException>>> {
    match payload.downcast::<DelphiThrown>() {
        Ok(mark) => DELPHI_THROWN
            .with(|slot| slot.borrow_mut().1.remove(&mark.0))
            .flatten(),
        Err(other) => std::panic::resume_unwind(other),
    }
}
