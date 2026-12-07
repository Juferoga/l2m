struct Tabla88 {
    ws_total_pedidos: i64,
    ws_i: i64,
    ws_codigo: [String; 6],
    ws_canal: [String; 6],
    ws_prioridad: [i64; 6],
    ws_cantidad: [i64; 6],
    ws_precio: [i64; 6],
    ws_importe: [i64; 6],
    ws_estado: [String; 6],
    ws_aceptados: i64,
    ws_rechazados: i64,
    ws_urgentes: i64,
    ws_unidades_web: i64,
    ws_unidades_tienda: i64,
    ws_total: i64,
    ws_recargo: i64,
    ws_motivo: String,
}

impl Tabla88 {
    fn new() -> Self {
        Self {
            ws_total_pedidos: 6,
            ws_i: 0,
            ws_codigo: std::array::from_fn(|_| String::new()),
            ws_canal: std::array::from_fn(|_| String::new()),
            ws_prioridad: [0; 6],
            ws_cantidad: [0; 6],
            ws_precio: [0; 6],
            ws_importe: [0; 6],
            ws_estado: std::array::from_fn(|_| String::new()),
            ws_aceptados: 0,
            ws_rechazados: 0,
            ws_urgentes: 0,
            ws_unidades_web: 0,
            ws_unidades_tienda: 0,
            ws_total: 0,
            ws_recargo: 0,
            ws_motivo: String::from("                    "),
        }
    }

    fn run(&mut self) {
        self.principal();
    }

    fn principal(&mut self) {
        self.cargar();
        self.ws_i = 1;
        while self.ws_i <= self.ws_total_pedidos {
            self.procesar();
            self.ws_i += 1;
        }
        self.resumen();
    }

    fn cargar(&mut self) {
        self.ws_codigo[0] = String::from("P001");
        self.ws_canal[0] = String::from("W");
        self.ws_prioridad[0] = 2;
        self.ws_cantidad[0] = 3;
        self.ws_precio[0] = 1250_50;
        self.ws_codigo[1] = String::from("P002");
        self.ws_canal[1] = String::from("T");
        self.ws_prioridad[1] = 5;
        self.ws_cantidad[1] = 10;
        self.ws_precio[1] = 200_00;
        self.ws_codigo[2] = String::from("P003");
        self.ws_canal[2] = String::from("K");
        self.ws_prioridad[2] = 1;
        self.ws_cantidad[2] = 4;
        self.ws_precio[2] = 99_50;
        self.ws_codigo[3] = String::from("P004");
        self.ws_canal[3] = String::from("W");
        self.ws_prioridad[3] = 4;
        self.ws_cantidad[3] = 0;
        self.ws_precio[3] = 80_00;
        self.ws_codigo[4] = String::from("P005");
        self.ws_canal[4] = String::from("X");
        self.ws_prioridad[4] = 2;
        self.ws_cantidad[4] = 2;
        self.ws_precio[4] = 10_00;
        self.ws_codigo[5] = String::from("P006");
        self.ws_canal[5] = String::from("W");
        self.ws_prioridad[5] = 9;
        self.ws_cantidad[5] = 500;
        self.ws_precio[5] = 9999_99;
        self.ws_i = 1;
        while self.ws_i <= self.ws_total_pedidos {
            self.ws_estado[(self.ws_i - 1) as usize] = String::from("P");
            self.ws_importe[(self.ws_i - 1) as usize] = 0;
            self.ws_i += 1;
        }
    }

    fn procesar(&mut self) {
        if (self.ws_cantidad[(self.ws_i - 1) as usize]) == 0 {
            self.ws_motivo = String::from("SIN CANTIDAD        ");
            self.rechazar();
            return;
        }
        if !((self.ws_canal[(self.ws_i - 1) as usize]) == "W" || ((self.ws_canal[(self.ws_i - 1) as usize]) == "T" || (self.ws_canal[(self.ws_i - 1) as usize]) == "K")) {
            self.ws_motivo = String::from("CANAL INVALIDO      ");
            self.rechazar();
            return;
        }
        if (dec_mul(i128::from(self.ws_cantidad[(self.ws_i - 1) as usize]), i128::from(self.ws_precio[(self.ws_i - 1) as usize]))) < 1000000_00 && (dec_mul(i128::from(self.ws_cantidad[(self.ws_i - 1) as usize]), i128::from(self.ws_precio[(self.ws_i - 1) as usize]))) > -1000000_00 {
            self.ws_importe[(self.ws_i - 1) as usize] = fit_pic(dec_mul(i128::from(self.ws_cantidad[(self.ws_i - 1) as usize]), i128::from(self.ws_precio[(self.ws_i - 1) as usize])), 8, false);
        } else {
            self.ws_motivo = String::from("DESBORDE            ");
            self.rechazar();
            return;
        }
        if (self.ws_canal[(self.ws_i - 1) as usize]) == "W" {
            self.ws_unidades_web = fit_pic(i128::from(self.ws_unidades_web + self.ws_cantidad[(self.ws_i - 1) as usize]), 5, false);
        } else if (self.ws_canal[(self.ws_i - 1) as usize]) == "T" || (self.ws_canal[(self.ws_i - 1) as usize]) == "K" {
            self.ws_unidades_tienda = fit_pic(i128::from(self.ws_unidades_tienda + self.ws_cantidad[(self.ws_i - 1) as usize]), 5, false);
        } else {
            println!("CANAL SIN CLASIFICAR");
        }
        if (self.ws_prioridad[(self.ws_i - 1) as usize]) >= 1 && (self.ws_prioridad[(self.ws_i - 1) as usize]) <= 3 {
            self.ws_urgentes = fit_pic(i128::from(self.ws_urgentes + 1), 3, false);
            self.ws_recargo = fit_pic(dec_add(i128::from(self.ws_recargo), dec_div(dec_mul(i128::from(self.ws_importe[(self.ws_i - 1) as usize]), 2), 100)), 8, false);
        }
        self.ws_total = fit_pic(dec_add(i128::from(self.ws_total), i128::from(self.ws_importe[(self.ws_i - 1) as usize])), 10, false);
        self.ws_estado[(self.ws_i - 1) as usize] = String::from("S");
        self.ws_aceptados = fit_pic(i128::from(self.ws_aceptados + 1), 3, false);
        println!("PEDIDO {} IMPORTE {}", self.ws_codigo[(self.ws_i - 1) as usize], fmt_pic(i128::from(self.ws_importe[(self.ws_i - 1) as usize]), 6, 2, false));
    }

    fn rechazar(&mut self) {
        self.ws_estado[(self.ws_i - 1) as usize] = String::from("N");
        self.ws_rechazados = fit_pic(i128::from(self.ws_rechazados + 1), 3, false);
        println!("RECHAZADO {} {}", self.ws_codigo[(self.ws_i - 1) as usize], self.ws_motivo.trim().to_string());
    }

    fn resumen(&mut self) {
        self.ws_i = 1;
        while self.ws_i <= self.ws_total_pedidos {
            if (self.ws_estado[(self.ws_i - 1) as usize]) == "S" {
                println!("{} OK", self.ws_codigo[(self.ws_i - 1) as usize]);
            } else if (self.ws_estado[(self.ws_i - 1) as usize]) == "N" {
                println!("{} RECHAZADO", self.ws_codigo[(self.ws_i - 1) as usize]);
            } else {
                println!("{} PENDIENTE", self.ws_codigo[(self.ws_i - 1) as usize]);
            }
            self.ws_i += 1;
        }
        println!("ACEPTADOS: {}", fmt_pic(i128::from(self.ws_aceptados), 3, 0, false));
        println!("RECHAZADOS: {}", fmt_pic(i128::from(self.ws_rechazados), 3, 0, false));
        println!("URGENTES: {}", fmt_pic(i128::from(self.ws_urgentes), 3, 0, false));
        println!("UNIDADES WEB: {}", fmt_pic(i128::from(self.ws_unidades_web), 5, 0, false));
        println!("UNIDADES TIENDA: {}", fmt_pic(i128::from(self.ws_unidades_tienda), 5, 0, false));
        println!("TOTAL: {}", fmt_pic(i128::from(self.ws_total), 8, 2, false));
        println!("RECARGO: {}", fmt_pic(i128::from(self.ws_recargo), 6, 2, false));
    }
}

fn main() {
    Tabla88::new().run();
}

fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect("desbordamiento decimal")
}

fn dec_mul(left: i128, right: i128) -> i128 {
    left.checked_mul(right).expect("desbordamiento decimal")
}

fn dec_div(left: i128, right: i128) -> i128 {
    left.checked_div(right).expect("desbordamiento decimal o división por cero")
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
