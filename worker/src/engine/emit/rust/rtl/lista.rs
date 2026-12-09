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
