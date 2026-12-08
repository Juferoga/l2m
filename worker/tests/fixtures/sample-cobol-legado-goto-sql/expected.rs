#![allow(dead_code)]

// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

struct CarteraLegado {
    reg_cliente: String,
    ws_account_id: i64,
    ws_month_total: [i64; 12],
    ws_index: i64,
    ws_status: String,
    sqlcode: i64,
    clientes_estado: String,
    _cobol_area_0: Vec<u8>,
    sql: SqlSession,
}

impl CarteraLegado {
    fn new() -> Self {
        Self {
            reg_cliente: String::from("                                                                                "),
            ws_account_id: 12345678,
            ws_month_total: [0; 12],
            ws_index: 1,
            ws_status: String::from("00"),
            sqlcode: 0,
            clientes_estado: String::from("00"),
            _cobol_area_0: _cobol_memory("3030303030303030303030"),
            sql: SqlSession::new(),
        }
    }

    fn use_db(&mut self, db: Box<dyn Db>) {
        self.sql.db = Some(db);
    }

    fn run(&mut self) {
        self.flujo();
    }

    fn main_logic(&mut self) -> i64 {
        self.clientes_estado = file_open("CLIENTES", "CLIENTES.DAT", "I", false, true, 80);
        let sql_params = [SqlValue::Int(self.ws_account_id)];
        let sql_result = self.sql.query("SELECT SALDO FROM CUENTAS WHERE ID = ?", &sql_params);
        self.sqlcode = sql_result.code;
        if sql_result.code == 0 {
            _cobol_write_number(i128::from(sql_scaled(&sql_result.row[0], 2)), &mut self._cobol_area_0[0..11], "trailing-overpunch", 11, true);
        }
        if i128::from(_cobol_number(&self._cobol_area_0[0..11], "trailing-overpunch", true)) < 0 {
            return 1;
        }
        self.ws_month_total[(self.ws_index - 1) as usize] = fit_pic(i128::from(_cobol_number(&self._cobol_area_0[0..11], "trailing-overpunch", true)), 9, false);
        _cobol_print(&format!("SALDO CUENTA {}: {}", fmt_pic(i128::from(self.ws_account_id), 8, 0, false), _cobol_display(&self._cobol_area_0[0..11], "trailing-overpunch", 11, 2, true)));
        self.clientes_estado = file_close("CLIENTES", true);
        -2
    }

    fn error_exit(&mut self) -> i64 {
        _cobol_print(&format!("SALDO NEGATIVO EN CUENTA {}", fmt_pic(i128::from(self.ws_account_id), 8, 0, false)));
        self.ws_status = String::from("99");
        -2
    }

    fn flujo(&mut self) {
        let mut actual: i64 = 0;
        let mut siguiente: i64;
        while actual >= 0 {
            siguiente = -1;
            match actual {
                0 => {
                    siguiente = self.main_logic();
                }
                1 => {
                    siguiente = self.error_exit();
                }
                _ => {}
            }
            if siguiente == -2 {
                return;
            } else if siguiente >= 0 {
                actual = siguiente;
            } else if actual >= 1 {
                return;
            } else {
                actual += 1;
            }
        }
    }
}

fn main() {
    CarteraLegado::new().run();
}

fn _cobol_memory(hex: &str) -> Vec<u8> {
    hex.as_bytes().chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn _cobol_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for ch in text.chars() {
        if ('\u{e080}'..='\u{e0ff}').contains(&ch) {
            bytes.push((u32::from(ch) - 0xe000) as u8);
        } else {
            bytes.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        }
    }
    bytes
}

fn _cobol_text(data: &[u8]) -> String {
    data.iter().map(|&byte| {
        if byte.is_ascii() { char::from(byte) } else { char::from_u32(0xe000 + u32::from(byte)).unwrap() }
    }).collect()
}

fn _cobol_write_text(text: &str, data: &mut [u8]) {
    data.fill(b' ');
    let text = _cobol_bytes(text);
    let size = text.len().min(data.len());
    data[..size].copy_from_slice(&text[..size]);
}

fn _cobol_display_digits<'a>(data: &'a [u8], mode: &str) -> (std::borrow::Cow<'a, [u8]>, bool) {
    let leading = mode.starts_with("leading");
    let at = if leading { 0 } else { data.len().saturating_sub(1) };
    if mode.ends_with("separate") {
        let digits = if leading { &data[1..] } else { &data[..at] };
        return (digits.into(), data[at] == b'-');
    }
    if mode.ends_with("overpunch") && (b'p'..=b'y').contains(&data[at]) {
        let mut digits = data.to_vec();
        digits[at] -= 64;
        return (digits.into(), true);
    }
    (data.into(), false)
}

fn _cobol_number(data: &[u8], mode: &str, signed: bool) -> i128 {
    if mode == "binary" {
        let initial = if signed && data[0] >= 128 { -1 } else { 0 };
        return data.iter().fold(initial, |value, byte| value * 256 + i128::from(*byte));
    }
    if mode == "packed" {
        let (last, rest) = data.split_last().unwrap();
        let value = rest.iter().fold(0, |value, byte| {
            value * 100 + i128::from(byte >> 4) * 10 + i128::from(byte & 15)
        }) * 10 + i128::from(last >> 4);
        return if signed && last & 15 == 13 { -value } else { value };
    }
    let (text, negative) = _cobol_display_digits(data, mode);
    let value = text.iter().fold(0, |value, byte| value * 10 + i128::from(byte & 15));
    if negative { -value } else { value }
}

fn _cobol_write_number(value: i128, data: &mut [u8], mode: &str, digits: usize, signed: bool) {
    let magnitude = value.unsigned_abs() % 10u128.pow(digits as u32);
    let negative = signed && value < 0 && magnitude != 0;
    if mode == "binary" {
        let raw = if negative { -(magnitude as i128) } else { magnitude as i128 };
        data.copy_from_slice(&raw.to_be_bytes()[16 - data.len()..]);
        return;
    }
    if mode == "packed" {
        let width = data.len() * 2 - 1;
        let text = format!("{magnitude:0width$}");
        let mut nibbles = text.bytes().map(|byte| byte - b'0')
            .chain(std::iter::once(if negative { 13 } else if signed { 12 } else { 15 }));
        for byte in data {
            *byte = (nibbles.next().unwrap() << 4) | nibbles.next().unwrap();
        }
        return;
    }
    let text = format!("{magnitude:0digits$}");
    let leading = mode.starts_with("leading");
    let at = if leading { 0 } else { data.len() - 1 };
    if mode.ends_with("separate") {
        let raw = if leading { &mut data[1..] } else { &mut data[..at] };
        raw.copy_from_slice(text.as_bytes());
        data[at] = if negative { b'-' } else { b'+' };
    } else {
        data.copy_from_slice(text.as_bytes());
        if mode.ends_with("overpunch") && negative {
            data[at] += 64;
        }
    }
}

fn _cobol_display(data: &[u8], mode: &str, digits: usize, scale: usize, signed: bool) -> String {
    let (mut text, negative) = if matches!(mode, "binary" | "packed") {
        let value = _cobol_number(data, mode, signed);
        let negative = value < 0 || (mode == "packed" && signed && data[data.len() - 1] & 15 == 13);
        let magnitude = value.unsigned_abs() % 10u128.pow(digits as u32);
        (format!("{magnitude:0digits$}"), negative)
    } else {
        let (text, negative) = _cobol_display_digits(data, mode);
        (_cobol_text(&text), negative)
    };
    if scale != 0 {
        let point = text.char_indices().nth(digits - scale).unwrap().0;
        text.insert(point, '.');
    }
    if signed {
        text.insert(0, if negative { '-' } else { '+' });
    }
    text
}

fn _cobol_numeric(data: &[u8], mode: &str, digits: usize, signed: bool) -> bool {
    if mode == "binary" {
        return true;
    }
    if mode == "packed" {
        let sign = data[data.len() - 1] & 15;
        let valid_sign = if signed { matches!(sign, 12 | 13) } else { sign == 15 };
        let padding = data.len() * 2 - 1 - digits;
        return valid_sign && data.iter().flat_map(|byte| [byte >> 4, byte & 15])
            .take(data.len() * 2 - 1).enumerate()
            .all(|(index, digit)| if index < padding { digit == 0 } else { digit < 10 });
    }
    if mode.ends_with("separate") && !matches!(data[if mode.starts_with("leading") { 0 } else { data.len() - 1 }], b'+' | b'-') {
        return false;
    }
    let (text, _) = _cobol_display_digits(data, mode);
    text.iter().all(u8::is_ascii_digit)
}

fn _cobol_print(text: &str) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    out.write_all(&_cobol_bytes(text)).unwrap();
    out.write_all(b"\n").unwrap();
}

fn narrow(value: i128) -> i64 {
    i64::try_from(value).expect("desbordamiento decimal: el valor no cabe en i64")
}

fn fit_pic(value: i128, width: u32, signed: bool) -> i64 {
    let kept = value % 10i128.pow(width);
    narrow(if signed { kept } else { kept.abs() })
}

fn fmt_pic(value: i128, digits: usize, scale: usize, signed: bool) -> String {
    let width = digits + scale;
    let text = format!("{:0width$}", value.unsigned_abs());
    let text = &text[text.len() - width..];
    let body = if scale > 0 {
        format!("{}.{}", &text[..digits], &text[digits..])
    } else {
        text.to_string()
    };
    match (signed, value < 0) {
        (false, _) => body,
        (true, true) => format!("-{body}"),
        (true, false) => format!("+{body}"),
    }
}

pub enum SqlValue {
    Int(i64),
    Decimal(String),
    Text(String),
}

pub trait Db {
    fn query(&mut self, sql: &str, params: &[SqlValue]) -> Result<Vec<Vec<Option<String>>>, String>;
    fn execute(&mut self, sql: &str, params: &[SqlValue]) -> Result<u64, String>;
    fn commit(&mut self) -> Result<(), String>;
    fn rollback(&mut self) -> Result<(), String>;
}

struct SqlResult {
    code: i64,
    state: String,
    row: Vec<Option<String>>,
}

impl SqlResult {
    fn status(code: i64, state: &str) -> Self {
        Self {
            code,
            state: state.to_string(),
            row: Vec::new(),
        }
    }
}

struct SqlSession {
    db: Option<Box<dyn Db>>,
    cursors: std::collections::HashMap<String, std::collections::VecDeque<Vec<Option<String>>>>,
}

impl SqlSession {
    fn new() -> Self {
        Self {
            db: None,
            cursors: std::collections::HashMap::new(),
        }
    }

    fn connection(&mut self) -> Result<&mut Box<dyn Db>, String> {
        self.db
            .as_mut()
            .ok_or_else(|| "sin conexión: llame a use_db".to_string())
    }

    fn query(&mut self, sql: &str, params: &[SqlValue]) -> SqlResult {
        match self.connection().and_then(|db| db.query(sql, params)) {
            Ok(rows) if rows.is_empty() => SqlResult::status(100, "02000"),
            Ok(rows) if rows.len() > 1 => SqlResult::status(-811, "21000"),
            Ok(mut rows) => SqlResult {
                code: 0,
                state: "00000".to_string(),
                row: rows.remove(0),
            },
            Err(error) => sql_failure(error),
        }
    }

    fn update(&mut self, sql: &str, params: &[SqlValue]) -> SqlResult {
        match self.connection().and_then(|db| db.execute(sql, params)) {
            Ok(0) => SqlResult::status(100, "02000"),
            Ok(_) => SqlResult::status(0, "00000"),
            Err(error) => sql_failure(error),
        }
    }

    fn commit(&mut self) -> SqlResult {
        match self.connection().and_then(|db| db.commit()) {
            Ok(()) => SqlResult::status(0, "00000"),
            Err(error) => sql_failure(error),
        }
    }

    fn rollback(&mut self) -> SqlResult {
        match self.connection().and_then(|db| db.rollback()) {
            Ok(()) => SqlResult::status(0, "00000"),
            Err(error) => sql_failure(error),
        }
    }

    fn open(&mut self, cursor: &str, sql: &str, params: &[SqlValue]) -> SqlResult {
        match self.connection().and_then(|db| db.query(sql, params)) {
            Ok(rows) => {
                self.cursors.insert(cursor.to_string(), rows.into());
                SqlResult::status(0, "00000")
            }
            Err(error) => sql_failure(error),
        }
    }

    fn fetch(&mut self, cursor: &str) -> SqlResult {
        match self.cursors.get_mut(cursor).map(|rows| rows.pop_front()) {
            None => SqlResult::status(-501, "24501"),
            Some(None) => SqlResult::status(100, "02000"),
            Some(Some(row)) => SqlResult {
                code: 0,
                state: "00000".to_string(),
                row,
            },
        }
    }

    fn close(&mut self, cursor: &str) -> SqlResult {
        match self.cursors.remove(cursor) {
            Some(_) => SqlResult::status(0, "00000"),
            None => SqlResult::status(-501, "24501"),
        }
    }
}

fn sql_failure(error: String) -> SqlResult {
    eprintln!("Error SQL: {error}");
    SqlResult::status(-1, "HY000")
}

fn sql_scaled(value: &Option<String>, scale: usize) -> i64 {
    let text = value.as_deref().unwrap_or("0").trim();
    let negative = text.starts_with('-');
    let text = text.trim_start_matches(['+', '-']);
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let fraction: String = fraction.chars().chain(std::iter::repeat('0')).take(scale).collect();
    let digits = format!("{whole}{fraction}");
    let scaled: i64 = if digits.is_empty() {
        0
    } else {
        digits.parse().expect("valor decimal inválido")
    };
    if negative { -scaled } else { scaled }
}

fn sql_text(value: &Option<String>, width: usize) -> String {
    let text = value.clone().unwrap_or_default();
    if width == 0 {
        return text;
    }
    let mut text: String = text.chars().take(width).collect();
    while text.chars().count() < width {
        text.push(' ');
    }
    text
}

struct CobFile {
    mode: String,
    width: usize,
    reader: Option<std::io::BufReader<std::fs::File>>,
    writer: Option<std::fs::File>,
    rest: Option<String>,
    record: String,
    ended: bool,
    pending: bool,
}

thread_local! {
    static COB_FILES: std::cell::RefCell<std::collections::HashMap<String, CobFile>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn file_path(assigned: &str) -> String {
    let path = assigned.trim();
    if !path.contains(['/', '\\']) {
        let key: String = path
            .chars()
            .map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' { ch } else { '_' })
            .collect();
        for variable in [format!("DD_{key}"), format!("dd_{key}")] {
            match std::env::var(variable) {
                Ok(value) if !value.is_empty() => return value,
                _ => {}
            }
        }
    }
    path.to_string()
}

fn file_status(name: &str, status: &str, strict: bool) -> String {
    if strict && status.as_bytes()[0] >= b'1' {
        let reason = match status {
            "10" => "end of file",
            "35" => "file does not exist",
            "37" => "permission denied",
            "41" => "file already open",
            "42" => "file not open",
            "46" => "read after end of file",
            "47" => "input denied",
            "48" => "output denied",
            _ => "permanent error",
        };
        eprintln!("libcob: error: {reason} (status = {status}) for file {name}");
        std::process::exit(1);
    }
    status.to_string()
}

fn file_failure(name: &str, error: &std::io::Error, strict: bool) -> String {
    let status = match error.kind() {
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::IsADirectory => "37",
        _ => "30",
    };
    file_status(name, status, strict)
}

fn file_open(name: &str, assigned: &str, mode: &str, optional: bool, strict: bool, fixed_width: usize) -> String {
    if COB_FILES.with(|files| files.borrow().contains_key(name)) {
        return file_status(name, "41", strict);
    }
    let path = file_path(assigned);
    let target = std::path::Path::new(&path);
    let exists = target.exists();
    let mut status = "00";
    let mut file = CobFile {
        mode: mode.to_string(),
        width: fixed_width,
        reader: None,
        writer: None,
        rest: None,
        record: String::new(),
        ended: false,
        pending: false,
    };
    if mode == "I" {
        if !exists {
            if !optional {
                return file_status(name, "35", strict);
            }
            status = "05";
        } else if target.is_dir() {
            return file_status(name, "37", strict);
        } else {
            match std::fs::File::open(target) {
                Ok(handle) => file.reader = Some(std::io::BufReader::new(handle)),
                Err(error) => return file_failure(name, &error, strict),
            }
        }
    } else {
        if mode == "E" && !exists {
            if !optional {
                return file_status(name, "35", strict);
            }
            status = "05";
        }
        if target.is_dir() {
            return file_status(name, "37", strict);
        }
        let opened = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .append(mode == "E")
            .truncate(mode != "E")
            .open(target);
        match opened {
            Ok(handle) => file.writer = Some(handle),
            Err(error) => return file_failure(name, &error, strict),
        }
    }
    COB_FILES.with(|files| files.borrow_mut().insert(name.to_string(), file));
    status.to_string()
}

fn file_close(name: &str, strict: bool) -> String {
    let Some(mut file) = COB_FILES.with(|files| files.borrow_mut().remove(name)) else {
        return file_status(name, "42", strict);
    };
    let pending = file.pending;
    let failed = file
        .writer
        .as_mut()
        .is_some_and(|writer| pending && std::io::Write::write_all(writer, b"\n").is_err());
    if failed {
        return file_status(name, "30", strict);
    }
    "00".to_string()
}

fn file_read(name: &str, width: i64, strict: bool, at_end: bool) -> String {
    let width = width.max(0) as usize;
    let outcome = COB_FILES.with(|files| {
        let mut files = files.borrow_mut();
        let Some(file) = files.get_mut(name).filter(|file| file.mode == "I") else {
            return Err("47");
        };
        if file.ended {
            return Err("46");
        }
        if file.width > 0 {
            let mut bytes = Vec::with_capacity(width);
            if let Some(reader) = file.reader.as_mut() {
                let mut input = std::io::Read::take(reader, width as u64);
                std::io::Read::read_to_end(&mut input, &mut bytes).map_err(|_| "30")?;
            }
            if bytes.is_empty() {
                file.ended = true;
                return Ok("10");
            }
            let count = bytes.len();
            file.record = bytes
                .into_iter()
                .map(char::from)
                .chain(file.record.chars().skip(count))
                .chain(std::iter::repeat('\0'))
                .take(width)
                .collect();
            return Ok("00");
        }
        let mut line = match file.rest.take() {
            Some(rest) => rest,
            None => {
                let mut bytes = Vec::new();
                let failed = file.reader.as_mut().is_some_and(|reader| {
                    std::io::BufRead::read_until(reader, b'\n', &mut bytes).is_err()
                });
                if failed {
                    return Err("30");
                }
                if bytes.is_empty() {
                    file.ended = true;
                    return Ok("10");
                }
                if bytes.last() == Some(&b'\n') {
                    bytes.pop();
                }
                if bytes.last() == Some(&b'\r') {
                    bytes.pop();
                }
                String::from_utf8_lossy(&bytes).into_owned()
            }
        };
        let mut status = "00";
        if line.chars().count() > width {
            let cut = line.char_indices().nth(width).map_or(line.len(), |(at, _)| at);
            file.rest = Some(line.split_off(cut));
            status = "06";
        }
        let padding = width - line.chars().count();
        file.record = line + &" ".repeat(padding);
        Ok(status)
    });
    match outcome {
        Ok("10") if at_end => "10".to_string(),
        Ok(status) => file_status(name, status, strict && status == "10"),
        Err(status) => file_status(name, status, strict),
    }
}

fn file_record(name: &str) -> String {
    COB_FILES.with(|files| {
        files
            .borrow()
            .get(name)
            .map(|file| file.record.clone())
            .unwrap_or_default()
    })
}

fn file_write(name: &str, text: &str, when: i64, lines: i64, strict: bool) -> String {
    let outcome = COB_FILES.with(|files| {
        let mut files = files.borrow_mut();
        let Some(file) = files.get_mut(name).filter(|file| file.writer.is_some()) else {
            return "48";
        };
        let writer = file.writer.as_mut().unwrap();
        let data = if file.width > 0 {
            let mut bytes: Vec<_> = text.chars().take(file.width)
                .map(|ch| u8::try_from(ch).unwrap_or(b'?'))
                .collect();
            bytes.resize(file.width, b' ');
            bytes
        } else {
            let advance = match lines {
                ..0 => "\x0c".to_string(),
                0 => "\r".to_string(),
                count => "\n".repeat(count as usize),
            };
            let text = text.trim_end_matches(' ');
            file.pending = when == 1;
            match when {
                1 => format!("{advance}{text}"),
                2 => format!("{text}{advance}"),
                _ => format!("{text}\n"),
            }.into_bytes()
        };
        match std::io::Write::write_all(writer, &data) {
            Ok(()) => "00",
            Err(_) => "30",
        }
    });
    file_status(name, outcome, strict)
}
