#![allow(dead_code)]

struct SqlTodo {
    ws_id: i64,
    ws_sql: String,
    sqlcode: i64,
}

impl SqlTodo {
    fn new() -> Self {
        Self {
            ws_id: 1,
            ws_sql: String::from("                                                                                "),
            sqlcode: 0,
        }
    }

    fn run(&mut self) {
        // TODO(legacy2modern): COBOL-EXEC-SQL (linea 8) EXEC SQL WHENEVER SQLERROR GO TO FALLO END-EXEC
        // TODO(legacy2modern): COBOL-EXEC-SQL (linea 9)
        //   EXEC SQL
        //       PREPARE S1 FROM :WS-SQL
        //   END-EXEC
        // TODO(legacy2modern): COBOL-EXEC-SQL (linea 12)
        //   EXEC SQL
        //       SELECT A.ID, '* / ${x} /u000a ? fin'
        //         FROM CUENTAS A
        //        WHERE A.ID = 1
        //          AND A.NOTA = 'sin INTO: queda como TODO'
        //   END-EXEC
        // TODO(legacy2modern): COBOL-EXEC-SQL (linea 18)
        //   EXEC SQL
        //       SELECT
        //           COLUMNA_01,
        //           COLUMNA_02,
        //           COLUMNA_03,
        //           COLUMNA_04,
        //           COLUMNA_05,
        //           COLUMNA_06,
        //           COLUMNA_07,
        //           COLUMNA_08,
        //           COLUMNA_09,
        //           COLUMNA_10,
        //           COLUMNA_11,
        //           COLUMNA_12,
        //           COLUMNA_13,
        //           COLUMNA_14,
        //           COLUMNA_15,
        //           COLUMNA_16,
        //           COLUMNA_17,
        //           COLUMNA_18,
        //           COLUMNA_19,
        //           COLUMNA_20,
        //           COLUMNA_21,
        //           COLUMNA_22,
        //           COLUMNA_23,
        //           COLUMNA_24,
        //           COLUMNA_25,
        //           COLUMNA_26,
        //           COLUMNA_27,
        //           COLUMNA_28,
        //           COLUMNA_29,
        //           COLUMNA_30,
        //           COLUMNA_31,
        //           COLUMNA_32,
        //           COLUMNA_33,
        //           COLUMNA_34,
        //           COLUMNA_35,
        //           COLUMNA_36,
        //           COLUMNA_37,
        //           COLUMNA_38,
        //   ... (16 lineas mas, ver fuente linea 18)
        println!("{}", fmt_pic(i128::from(self.ws_id), 6, 0, false));
    }
}

fn main() {
    SqlTodo::new().run();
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
