#![allow(dead_code)]

// TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.
// TODO(legacy2modern): COBOL-FILE-IO (linea 9) FD CLIENTES.

struct CarteraLegado {
    reg_cliente: String,
    ws_account_id: i64,
    ws_balance: i64,
    ws_month_total: [i64; 12],
    ws_index: i64,
    ws_status: String,
    sqlcode: i64,
    sql: SqlSession,
}

impl CarteraLegado {
    fn new() -> Self {
        Self {
            reg_cliente: String::from("                                                                                "),
            ws_account_id: 12345678,
            ws_balance: 0,
            ws_month_total: [0; 12],
            ws_index: 1,
            ws_status: String::from("00"),
            sqlcode: 0,
            sql: SqlSession::new(),
        }
    }

    fn use_db(&mut self, db: Box<dyn Db>) {
        self.sql.db = Some(db);
    }

    fn run(&mut self) {
        self.main_logic();
    }

    fn main_logic(&mut self) {
        // TODO(legacy2modern): COBOL-FILE-IO (linea 22) OPEN INPUT CLIENTES
        let sql_params = [SqlValue::Int(self.ws_account_id)];
        let sql_result = self.sql.query("SELECT SALDO FROM CUENTAS WHERE ID = ?", &sql_params);
        self.sqlcode = sql_result.code;
        if sql_result.code == 0 {
            self.ws_balance = sql_scaled(&sql_result.row[0], 2);
        }
        if i128::from(self.ws_balance) < 0 {
            // TODO(legacy2modern): COBOL-GOTO (linea 28) GO TO ERROR-EXIT
            //   sin el salto, el flujo sigue de largo; revisar si corresponde return o break
        }
        self.ws_month_total[(self.ws_index - 1) as usize] = fit_pic(i128::from(self.ws_balance), 9, false);
        println!("SALDO CUENTA {}: {}", fmt_pic(i128::from(self.ws_account_id), 8, 0, false), fmt_pic(i128::from(self.ws_balance), 9, 2, true));
        // TODO(legacy2modern): COBOL-FILE-IO (linea 32) CLOSE CLIENTES
    }

    fn error_exit(&mut self) {
        println!("SALDO NEGATIVO EN CUENTA {}", fmt_pic(i128::from(self.ws_account_id), 8, 0, false));
        self.ws_status = String::from("99");
        std::process::exit(0);
    }
}

fn main() {
    CarteraLegado::new().run();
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
