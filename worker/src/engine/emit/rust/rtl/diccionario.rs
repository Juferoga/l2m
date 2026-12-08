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
