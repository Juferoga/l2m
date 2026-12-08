#![allow(dead_code)]

struct Archrun {
    reg_ent: String,
    s_nom: String,
    s_num: i64,
    reg_falta: String,
    ws_ruta: String,
    ws_fs: String,
    ws_n: i64,
    salida_estado: String,
    falta_estado: String,
    registro_leido: String,
}

impl Archrun {
    fn new() -> Self {
        Self {
            reg_ent: String::from("          "),
            s_nom: String::from("      "),
            s_num: 0,
            reg_falta: String::from("     "),
            ws_ruta: String::from("salida.txt          "),
            ws_fs: String::from("  "),
            ws_n: 0,
            salida_estado: String::from("00"),
            falta_estado: String::from("00"),
            registro_leido: String::from(""),
        }
    }

    fn run(&mut self) {
        self.ws_fs = file_open("ENTRADA", "entrada", "I", false, false, 0);
        self.salida_estado = file_open("SALIDA", &self.ws_ruta, "O", false, true, 0);
        println!("ESTADO {}", self.ws_fs);
        while self.ws_fs != "10" {
            self.ws_fs = file_read("ENTRADA", 10, false, false);
            if self.ws_fs.as_str() < "10" {
                self.registro_leido = file_record("ENTRADA");
                self.reg_ent = format!("{:<10.10}", self.registro_leido);
                self.ws_n = fit_pic(i128::from(self.ws_n + 1), 2, false);
                self.s_nom = format!("{:<6.6}", self.reg_ent);
                self.s_num = narrow(dec_mul(i128::from(self.ws_n), -1_5));
                self.salida_estado = file_write("SALIDA", &format!("{}{}", self.s_nom, rec_digits(i128::from(self.s_num), 4, true)), 0, 0, true);
                println!("LEIDO [{}] {}", self.reg_ent, self.ws_fs);
            }
        }
        println!("FIN {} {}", self.ws_fs, fmt_pic(i128::from(self.ws_n), 2, 0, false));
        self.ws_fs = file_close("ENTRADA", false);
        self.salida_estado = file_close("SALIDA", true);
        self.falta_estado = file_open("FALTA", "falta.txt", "I", false, true, 0);
        println!("NO LLEGA");
    }
}

fn main() {
    Archrun::new().run();
}

fn dec_mul(left: i128, right: i128) -> i128 {
    left.checked_mul(right).expect("desbordamiento decimal")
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

fn rec_num(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let mut value: i64 = 0;
    let mut negative = false;
    for (at, ch) in bytes.iter().copied().enumerate() {
        let last = at + 1 == bytes.len();
        let digit = match ch {
            b'0'..=b'9' => ch - b'0',
            b'p'..=b'y' if last => {
                negative = true;
                ch - b'p'
            }
            b'J'..=b'R' if last => {
                negative = true;
                ch - b'J' + 1
            }
            b'A'..=b'I' if last => ch - b'A' + 1,
            b'}' if last => {
                negative = true;
                0
            }
            _ => 0,
        };
        value = value.saturating_mul(10).saturating_add(i64::from(digit));
    }
    if negative { -value } else { value }
}

fn rec_digits(value: i128, width: usize, signed: bool) -> String {
    let digits = value.unsigned_abs().to_string();
    let padded = format!("{digits:0>width$}");
    let mut text = padded[padded.len() - width..].to_string();
    if signed && value < 0 {
        if let Some(last) = text.pop() {
            text.push(char::from(last as u8 - b'0' + b'p'));
        }
    }
    text
}
