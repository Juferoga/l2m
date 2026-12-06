struct Cadenas {
    ws_nombre: String,
    ws_apellido: String,
    ws_salida: String,
    ws_csv: String,
    ws_p1: String,
    ws_p2: String,
    l2m_texto: String,
    l2m_posicion: i64,
    l2m_largo: i64,
    l2m_desborde: bool,
    l2m_resto: String,
}

impl Cadenas {
    fn new() -> Self {
        Self {
            ws_nombre: String::from("ANA       "),
            ws_apellido: String::from("RUIZ      "),
            ws_salida: String::from("                    "),
            ws_csv: String::from("uno,dos     "),
            ws_p1: String::from("      "),
            ws_p2: String::from("      "),
            l2m_texto: String::from(""),
            l2m_posicion: 0,
            l2m_largo: 0,
            l2m_desborde: false,
            l2m_resto: String::from(""),
        }
    }

    fn run(&mut self) {
        self.l2m_texto = String::from("");
        self.l2m_desborde = false;
        self.l2m_posicion = self.ws_nombre.find(" ").map_or(0, |at| at as i64 + 1);
        if self.l2m_posicion > 0 {
            self.l2m_texto += &self.ws_nombre[0..(self.l2m_posicion - 1) as usize].to_string();
        } else {
            self.l2m_texto += &self.ws_nombre;
        }
        self.l2m_texto += "-";
        self.l2m_posicion = self.ws_apellido.find(" ").map_or(0, |at| at as i64 + 1);
        if self.l2m_posicion > 0 {
            self.l2m_texto += &self.ws_apellido[0..(self.l2m_posicion - 1) as usize].to_string();
        } else {
            self.l2m_texto += &self.ws_apellido;
        }
        self.l2m_largo = self.l2m_texto.len() as i64;
        if self.l2m_largo > 20 {
            self.l2m_largo = 20;
            self.l2m_desborde = true;
        }
        self.ws_salida = format!("{}{}", self.l2m_texto[0..self.l2m_largo as usize].to_string(), self.ws_salida[self.l2m_largo as usize..(self.l2m_largo + (20 - self.l2m_largo)) as usize].to_string());
        if self.l2m_desborde {
            println!("DESBORDE");
        }
        self.l2m_resto = self.ws_csv.clone();
        if (self.l2m_resto.len() as i64) > 0 {
            self.l2m_posicion = self.l2m_resto.find(",").map_or(0, |at| at as i64 + 1);
            if self.l2m_posicion > 0 {
                self.ws_p1 = format!("{:<6.6}", self.l2m_resto[0..(self.l2m_posicion - 1) as usize].to_string());
                self.l2m_resto = self.l2m_resto[self.l2m_posicion as usize..(self.l2m_posicion + (self.l2m_resto.len() as i64 - (self.l2m_posicion + 1) + 1)) as usize].to_string();
            } else {
                self.ws_p1 = format!("{:<6.6}", self.l2m_resto);
                self.l2m_resto = String::from("");
            }
        }
        if (self.l2m_resto.len() as i64) > 0 {
            self.l2m_posicion = self.l2m_resto.find(",").map_or(0, |at| at as i64 + 1);
            if self.l2m_posicion > 0 {
                self.ws_p2 = format!("{:<6.6}", self.l2m_resto[0..(self.l2m_posicion - 1) as usize].to_string());
                self.l2m_resto = self.l2m_resto[self.l2m_posicion as usize..(self.l2m_posicion + (self.l2m_resto.len() as i64 - (self.l2m_posicion + 1) + 1)) as usize].to_string();
            } else {
                self.ws_p2 = format!("{:<6.6}", self.l2m_resto);
                self.l2m_resto = String::from("");
            }
        }
        println!("{}|{}|{}", self.ws_salida, self.ws_p1, self.ws_p2);
    }
}

fn main() {
    Cadenas::new().run();
}
