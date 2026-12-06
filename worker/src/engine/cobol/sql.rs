#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    pub name: String,
    pub indicator: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    Select {
        sql: String,
        into: Vec<Host>,
        params: Vec<Host>,
    },
    Modify {
        sql: String,
        params: Vec<Host>,
    },
    Commit,
    Rollback,
    Declare {
        cursor: String,
        sql: String,
        params: Vec<Host>,
    },
    Open(String),
    Fetch {
        cursor: String,
        into: Vec<Host>,
    },
    Close(String),
    IncludeSqlca,
    Ignored,
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Word(String),
    Host(Host),
    Text(String),
    Comma,
    Open,
    Close,
    Other(String),
    Space,
}

impl Tok {
    fn is(&self, word: &str) -> bool {
        matches!(self, Tok::Word(text) if text.eq_ignore_ascii_case(word))
    }

    fn render(&self) -> String {
        match self {
            Tok::Word(text) | Tok::Text(text) | Tok::Other(text) => text.clone(),
            Tok::Host(_) => "?".into(),
            Tok::Space => " ".into(),
            Tok::Comma => ",".into(),
            Tok::Open => "(".into(),
            Tok::Close => ")".into(),
        }
    }
}

fn host_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'
}

fn word_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '$' | '#' | '@')
}

fn host_name(chars: &[char], start: usize) -> Option<(String, usize)> {
    let mut end = start;
    while end < chars.len() && host_char(chars[end]) {
        end += 1;
    }
    while end > start && chars[end - 1] == '-' {
        end -= 1;
    }
    if end == start || !chars[start].is_ascii_alphanumeric() {
        return None;
    }
    let name: String = chars[start..end].iter().collect();
    Some((name.to_ascii_uppercase(), end))
}

fn quoted(chars: &[char], start: usize) -> Option<(String, usize)> {
    let quote = chars[start];
    let mut at = start + 1;
    while at < chars.len() {
        if chars[at] == quote {
            if chars.get(at + 1) == Some(&quote) {
                at += 2;
                continue;
            }
            return Some((chars[start..=at].iter().collect(), at + 1));
        }
        at += 1;
    }
    None
}

fn tokens(body: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = body.chars().collect();
    let mut out: Vec<Tok> = Vec::new();
    let mut spaced = false;
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        if ch.is_whitespace() {
            spaced = true;
            at += 1;
            continue;
        }
        if ch == '-' && chars.get(at + 1) == Some(&'-') {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
            spaced = true;
            continue;
        }
        let gap = std::mem::take(&mut spaced) && !out.is_empty();
        if gap {
            out.push(Tok::Space);
        }
        if ch == '\'' || ch == '"' {
            let Some((text, end)) = quoted(&chars, at) else {
                return Err("literal SQL sin cerrar".into());
            };
            out.push(Tok::Text(text));
            at = end;
            continue;
        }
        if ch == ':' {
            let Some((name, end)) = host_name(&chars, at + 1) else {
                return Err("variable host con un nombre que no se reconoce".into());
            };
            if matches!(chars.get(end), Some('.' | '(')) {
                return Err(format!(
                    "la variable host :{name} es calificada o tiene subíndice"
                ));
            }
            at = end;
            let marks: Vec<usize> = (0..out.len())
                .rev()
                .filter(|position| out[*position] != Tok::Space)
                .take(2)
                .collect();
            let open = |position: Option<&usize>, out: &[Tok]| {
                position.is_some_and(|position| {
                    matches!(&out[*position], Tok::Host(host) if host.indicator.is_none())
                })
            };
            let owner = if marks
                .first()
                .is_some_and(|position| out[*position].is("INDICATOR"))
                && open(marks.get(1), &out)
            {
                marks.get(1).copied()
            } else if open(marks.first(), &out) {
                marks.first().copied()
            } else {
                None
            };
            match owner {
                Some(position) => {
                    out.truncate(position + 1);
                    if let Some(Tok::Host(host)) = out.last_mut() {
                        host.indicator = Some(name);
                    }
                }
                None => out.push(Tok::Host(Host {
                    name,
                    indicator: None,
                })),
            }
            continue;
        }
        if word_char(ch) {
            let begin = at;
            while at < chars.len() && (word_char(chars[at]) || chars[at] == '.') {
                at += 1;
            }
            out.push(Tok::Word(chars[begin..at].iter().collect()));
            continue;
        }
        at += 1;
        let tok = match ch {
            ',' => Tok::Comma,
            '(' => Tok::Open,
            ')' => Tok::Close,
            ';' => continue,
            '<' | '>' | '=' | '!' | '|' => {
                let mut text = ch.to_string();
                while at < chars.len() && matches!(chars[at], '<' | '>' | '=' | '!' | '|') {
                    text.push(chars[at]);
                    at += 1;
                }
                Tok::Other(text)
            }
            other => Tok::Other(other.to_string()),
        };
        out.push(tok);
    }
    Ok(out)
}

fn render(toks: &[Tok]) -> String {
    let mut out = String::new();
    for tok in toks {
        match tok {
            Tok::Space if out.is_empty() || out.ends_with(' ') => {}
            Tok::Space => out.push(' '),
            other => out.push_str(&other.render()),
        }
    }
    out.trim_end().to_string()
}

fn significant(toks: &[Tok]) -> Vec<Tok> {
    toks.iter()
        .filter(|tok| **tok != Tok::Space)
        .cloned()
        .collect()
}

fn hosts(toks: &[Tok]) -> Vec<Host> {
    toks.iter()
        .filter_map(|tok| match tok {
            Tok::Host(host) => Some(host.clone()),
            _ => None,
        })
        .collect()
}

fn host_list(toks: &[Tok]) -> Result<Vec<Host>, String> {
    let mut out = Vec::new();
    let mut expect_host = true;
    for tok in toks.iter().filter(|tok| **tok != Tok::Space) {
        match (tok, expect_host) {
            (Tok::Host(host), true) => {
                out.push(host.clone());
                expect_host = false;
            }
            (Tok::Comma, false) => expect_host = true,
            _ => {
                return Err("la lista INTO solo admite variables host separadas por comas".into());
            }
        }
    }
    if out.is_empty() || expect_host {
        return Err("la lista INTO está vacía o incompleta".into());
    }
    Ok(out)
}

fn top_level(toks: &[Tok], word: &str, from: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (position, tok) in toks.iter().enumerate() {
        match tok {
            Tok::Open => depth += 1,
            Tok::Close => depth -= 1,
            _ if position >= from && depth == 0 && tok.is(word) => return Some(position),
            _ => {}
        }
    }
    None
}

fn without_indicators(params: Vec<Host>) -> Result<Vec<Host>, String> {
    if let Some(host) = params.iter().find(|host| host.indicator.is_some()) {
        return Err(format!(
            "la variable host :{} lleva indicador de nulo en un parámetro de entrada",
            host.name
        ));
    }
    Ok(params)
}

fn select(toks: &[Tok]) -> Result<Parsed, String> {
    let Some(into) = top_level(toks, "INTO", 1) else {
        return Err("SELECT sin INTO no tiene destino en el programa".into());
    };
    let Some(from) = top_level(toks, "FROM", into + 1) else {
        return Err("SELECT INTO sin FROM".into());
    };
    let targets = host_list(&toks[into + 1..from])?;
    let mut rest: Vec<Tok> = toks[..into].to_vec();
    rest.extend_from_slice(&toks[from..]);
    let params = without_indicators(hosts(&rest))?;
    Ok(Parsed::Select {
        sql: render(&rest),
        into: targets,
        params,
    })
}

fn cursor_name(tok: Option<&Tok>) -> Result<String, String> {
    match tok {
        Some(Tok::Word(name)) if !name.contains('.') => Ok(name.to_ascii_uppercase()),
        _ => Err("falta el nombre del cursor".into()),
    }
}

fn declare(toks: &[Tok], sig: &[Tok]) -> Result<Parsed, String> {
    if sig.iter().take(3).any(|tok| tok.is("TABLE")) {
        return Ok(Parsed::Ignored);
    }
    let cursor = cursor_name(sig.get(1))?;
    if !sig.get(2).is_some_and(|tok| tok.is("CURSOR")) {
        return Err(format!("DECLARE {cursor} no declara un cursor"));
    }
    let Some(position) = top_level(toks, "FOR", 1) else {
        return Err(format!("el cursor {cursor} no tiene FOR SELECT"));
    };
    let query = &toks[position + 1..];
    let first = significant(query);
    if !first
        .first()
        .is_some_and(|tok| tok.is("SELECT") || tok.is("WITH"))
    {
        return Err(format!(
            "el cursor {cursor} se declara sobre una sentencia preparada (SQL dinámico)"
        ));
    }
    if top_level(query, "INTO", 0).is_some() {
        return Err(format!("el cursor {cursor} tiene INTO en su SELECT"));
    }
    Ok(Parsed::Declare {
        cursor,
        sql: render(query),
        params: without_indicators(hosts(query))?,
    })
}

fn fetch(sig: &[Tok]) -> Result<Parsed, String> {
    let mut at = 1;
    if sig.get(at).is_some_and(|tok| tok.is("NEXT")) {
        at += 1;
    }
    if sig.get(at).is_some_and(|tok| tok.is("FROM")) {
        at += 1;
    }
    let cursor = cursor_name(sig.get(at))?;
    if !sig.get(at + 1).is_some_and(|tok| tok.is("INTO")) {
        return Err(format!(
            "FETCH {cursor} sin INTO o con una orientación no soportada"
        ));
    }
    Ok(Parsed::Fetch {
        cursor,
        into: host_list(&sig[at + 2..])?,
    })
}

fn simple(sig: &[Tok], allowed: &[&str]) -> bool {
    sig.iter()
        .skip(1)
        .all(|tok| allowed.iter().any(|word| tok.is(word)))
}

fn classify(toks: &[Tok]) -> Result<Parsed, String> {
    let sig = significant(toks);
    let Some(Tok::Word(first)) = sig.first() else {
        return Err("bloque EXEC SQL vacío".into());
    };
    let first = first.to_ascii_uppercase();
    let second = sig.get(1);
    match first.as_str() {
        "SELECT" => select(toks),
        "INSERT" | "UPDATE" | "DELETE" => {
            if let Some(position) = top_level(&sig, "CURRENT", 0)
                && sig.get(position + 1).is_some_and(|tok| tok.is("OF"))
            {
                return Err(format!(
                    "{first} posicionado (WHERE CURRENT OF) no se traduce"
                ));
            }
            Ok(Parsed::Modify {
                sql: render(toks),
                params: without_indicators(hosts(toks))?,
            })
        }
        "COMMIT" if simple(&sig, &["WORK", "RELEASE"]) => Ok(Parsed::Commit),
        "ROLLBACK" if simple(&sig, &["WORK", "RELEASE"]) => Ok(Parsed::Rollback),
        "DECLARE" => declare(toks, &sig),
        "OPEN" if sig.len() == 2 => Ok(Parsed::Open(cursor_name(second)?)),
        "CLOSE" if sig.len() == 2 => Ok(Parsed::Close(cursor_name(second)?)),
        "FETCH" => fetch(&sig),
        "INCLUDE" if sig.len() == 2 && second.is_some_and(|tok| tok.is("SQLCA")) => {
            Ok(Parsed::IncludeSqlca)
        }
        "BEGIN" | "END"
            if second.is_some_and(|tok| tok.is("DECLARE"))
                && sig.get(2).is_some_and(|tok| tok.is("SECTION")) =>
        {
            Ok(Parsed::Ignored)
        }
        "INCLUDE" => Err("INCLUDE de un miembro externo (DCLGEN) no se traduce".into()),
        "WHENEVER" => Err(
            "WHENEVER cambia el flujo ante errores SQL; revise SQLCODE después de cada sentencia"
                .into(),
        ),
        "PREPARE" | "EXECUTE" | "DESCRIBE" => {
            Err(format!("{first} es SQL dinámico y no se traduce"))
        }
        "OPEN" => Err("OPEN con USING es SQL dinámico y no se traduce".into()),
        _ => Err(format!("la sentencia SQL {first} no se traduce")),
    }
}

pub fn body(text: &str) -> Option<&str> {
    let trimmed = text.trim().trim_end_matches('.').trim_end();
    let mut words = trimmed.splitn(3, char::is_whitespace);
    let exec = words.next()?;
    if !exec.eq_ignore_ascii_case("EXEC") && !exec.eq_ignore_ascii_case("EXECUTE") {
        return None;
    }
    let sql = words.next()?;
    if !sql.eq_ignore_ascii_case("SQL") {
        return None;
    }
    let rest = words.next().unwrap_or("");
    let upper = rest.to_ascii_uppercase();
    let end = upper.rfind("END-EXEC").unwrap_or(rest.len());
    Some(&rest[..end])
}

pub fn parse(text: &str) -> Parsed {
    let Some(body) = body(text) else {
        return Parsed::Unsupported("el bloque EXEC no es SQL".into());
    };
    match tokens(body).and_then(|toks| classify(&toks)) {
        Ok(parsed) => parsed,
        Err(reason) => Parsed::Unsupported(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(name: &str) -> Host {
        Host {
            name: name.into(),
            indicator: None,
        }
    }

    #[test]
    fn select_into_becomes_positional() {
        let parsed = parse(
            "EXEC SQL\n    SELECT NOMBRE, SALDO\n      INTO :WS-NOMBRE, :WS-SALDO:WS-IND\n      FROM CLIENTES WHERE ID = :WS-ID AND NOTA <> 'a:b ''c'''\nEND-EXEC",
        );
        assert_eq!(
            parsed,
            Parsed::Select {
                sql: "SELECT NOMBRE, SALDO FROM CLIENTES WHERE ID = ? AND NOTA <> 'a:b ''c'''"
                    .into(),
                into: vec![
                    host("WS-NOMBRE"),
                    Host {
                        name: "WS-SALDO".into(),
                        indicator: Some("WS-IND".into()),
                    },
                ],
                params: vec![host("WS-ID")],
            }
        );
    }

    #[test]
    fn modifications_and_cursors() {
        assert_eq!(
            parse("EXEC SQL UPDATE T SET A = :X, B = B + 1 WHERE ID = :Y END-EXEC"),
            Parsed::Modify {
                sql: "UPDATE T SET A = ?, B = B + 1 WHERE ID = ?".into(),
                params: vec![host("X"), host("Y")],
            }
        );
        assert_eq!(
            parse("EXEC SQL INSERT INTO T (A, B) VALUES (:X, 'y') END-EXEC"),
            Parsed::Modify {
                sql: "INSERT INTO T (A, B) VALUES (?, 'y')".into(),
                params: vec![host("X")],
            }
        );
        assert_eq!(
            parse("EXEC SQL DECLARE C1 CURSOR FOR SELECT A FROM T WHERE B > :X END-EXEC"),
            Parsed::Declare {
                cursor: "C1".into(),
                sql: "SELECT A FROM T WHERE B > ?".into(),
                params: vec![host("X")],
            }
        );
        assert_eq!(
            parse("EXEC SQL FETCH C1 INTO :A, :B INDICATOR :C END-EXEC"),
            Parsed::Fetch {
                cursor: "C1".into(),
                into: vec![
                    host("A"),
                    Host {
                        name: "B".into(),
                        indicator: Some("C".into()),
                    },
                ],
            }
        );
        assert_eq!(parse("EXEC SQL COMMIT WORK END-EXEC"), Parsed::Commit);
        assert_eq!(
            parse("EXEC SQL INCLUDE SQLCA END-EXEC."),
            Parsed::IncludeSqlca
        );
        assert!(matches!(
            parse("EXEC SQL WHENEVER SQLERROR GOTO X END-EXEC"),
            Parsed::Unsupported(_)
        ));
        assert!(matches!(
            parse("EXEC SQL DELETE FROM T WHERE CURRENT OF C1 END-EXEC"),
            Parsed::Unsupported(_)
        ));
        assert!(matches!(
            parse("EXEC SQL SELECT \"\\u000a\" END-EXEC"),
            Parsed::Unsupported(_)
        ));
    }
}
