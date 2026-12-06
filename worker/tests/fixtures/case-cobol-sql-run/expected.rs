#![allow(dead_code)]

struct CuentasSql {
    ws_id: i64,
    ws_nombre: String,
    ws_saldo: i64,
    ws_nota: String,
    ws_ind: i64,
    ws_filas: i64,
    sqlcode: i64,
    sql: SqlSession,
}

impl CuentasSql {
    fn new() -> Self {
        Self {
            ws_id: 1001,
            ws_nombre: String::from("            "),
            ws_saldo: 0,
            ws_nota: String::from("it's */ ${x} \\u000a \"q\" "),
            ws_ind: 0,
            ws_filas: 0,
            sqlcode: 0,
            sql: SqlSession::new(),
        }
    }

    fn use_db(&mut self, db: Box<dyn Db>) {
        self.sql.db = Some(db);
    }

    fn run(&mut self) {
        let sql_params = [SqlValue::Int(self.ws_id)];
        let sql_result = self.sql.query("SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?", &sql_params);
        self.sqlcode = sql_result.code;
        if sql_result.code == 0 {
            self.ws_nombre = sql_text(&sql_result.row[0], 12);
            if sql_result.row[1].is_none() {
                self.ws_ind = -1;
            } else {
                self.ws_ind = 0;
                self.ws_saldo = sql_scaled(&sql_result.row[1], 2);
            }
        }
        println!("SELECT {} {}|{} {}", fmt_pic(i128::from(self.sqlcode), 9, 0, true), self.ws_nombre, fmt_pic(i128::from(self.ws_saldo), 7, 2, true), fmt_pic(i128::from(self.ws_ind), 4, 0, true));
        let sql_params = [SqlValue::Int(self.ws_id)];
        let sql_result = self.sql.query("SELECT NOTA FROM CUENTAS WHERE ID = ?", &sql_params);
        self.sqlcode = sql_result.code;
        if sql_result.code == 0 {
            if sql_result.row[0].is_none() {
                self.ws_ind = -1;
            } else {
                self.ws_ind = 0;
                self.ws_nota = sql_text(&sql_result.row[0], 24);
            }
        }
        println!("NOTA {} {} {}", fmt_pic(i128::from(self.sqlcode), 9, 0, true), fmt_pic(i128::from(self.ws_ind), 4, 0, true), self.ws_nota);
        self.ws_saldo = fit_pic(dec_add(i128::from(self.ws_saldo), 100_25), 9, true);
        let sql_params = [SqlValue::Decimal(format_scaled(i128::from(self.ws_saldo), 2)), SqlValue::Text(self.ws_nota.clone()), SqlValue::Int(self.ws_id)];
        let sql_result = self.sql.update("UPDATE CUENTAS SET SALDO = ?, NOTA = ? WHERE ID = ? AND NOMBRE <> 'O''Brien */ ${y} \\u000a \"z\"'", &sql_params);
        self.sqlcode = sql_result.code;
        println!("UPDATE {}", fmt_pic(i128::from(self.sqlcode), 9, 0, true));
        let sql_params = [SqlValue::Int(self.ws_id), SqlValue::Decimal(format_scaled(i128::from(self.ws_saldo), 2))];
        let sql_result = self.sql.update("INSERT INTO MOVIMIENTOS (CUENTA, MONTO, NOTA) VALUES (?, ?, 'abono')", &sql_params);
        self.sqlcode = sql_result.code;
        println!("INSERT {}", fmt_pic(i128::from(self.sqlcode), 9, 0, true));
        let sql_params = [SqlValue::Int(self.ws_id)];
        let sql_result = self.sql.update("DELETE FROM PENDIENTES WHERE CUENTA = ?", &sql_params);
        self.sqlcode = sql_result.code;
        println!("DELETE {}", fmt_pic(i128::from(self.sqlcode), 9, 0, true));
        self.ws_id = 9999;
        let sql_params = [SqlValue::Int(self.ws_id)];
        let sql_result = self.sql.query("SELECT NOMBRE FROM CUENTAS WHERE ID = ?", &sql_params);
        self.sqlcode = sql_result.code;
        if sql_result.code == 0 {
            self.ws_nombre = sql_text(&sql_result.row[0], 12);
        }
        if self.sqlcode == 100 {
            println!("NO ENCONTRADO {} {}", fmt_pic(i128::from(self.ws_id), 6, 0, false), self.ws_nombre);
        }
        let sql_params = [SqlValue::Decimal(format_scaled(i128::from(self.ws_saldo), 2))];
        let sql_result = self.sql.open("C1", "SELECT ID, SALDO FROM CUENTAS WHERE SALDO > ? ORDER BY ID", &sql_params);
        self.sqlcode = sql_result.code;
        while self.sqlcode == 0 {
            let sql_result = self.sql.fetch("C1");
            self.sqlcode = sql_result.code;
            if sql_result.code == 0 {
                self.ws_id = sql_scaled(&sql_result.row[0], 0);
                self.ws_saldo = sql_scaled(&sql_result.row[1], 2);
            }
            if self.sqlcode == 0 {
                self.ws_filas = fit_pic(i128::from(self.ws_filas + 1), 3, false);
                println!("FILA {} {}", fmt_pic(i128::from(self.ws_id), 6, 0, false), fmt_pic(i128::from(self.ws_saldo), 7, 2, true));
            }
        }
        println!("FIN CURSOR {}", fmt_pic(i128::from(self.sqlcode), 9, 0, true));
        let sql_result = self.sql.close("C1");
        self.sqlcode = sql_result.code;
        let sql_result = self.sql.commit();
        self.sqlcode = sql_result.code;
        println!("FILAS {} {}", fmt_pic(i128::from(self.ws_filas), 3, 0, false), fmt_pic(i128::from(self.sqlcode), 9, 0, true));
    }
}

fn main() {
    CuentasSql::new().run();
}

fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect("desbordamiento decimal")
}

fn narrow(value: i128) -> i64 {
    i64::try_from(value).expect("desbordamiento decimal: el valor no cabe en i64")
}

fn fit_pic(value: i128, width: u32, signed: bool) -> i64 {
    let kept = value % 10i128.pow(width);
    narrow(if signed { kept } else { kept.abs() })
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
