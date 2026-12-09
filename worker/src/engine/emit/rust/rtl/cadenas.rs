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
