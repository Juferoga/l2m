use crate::engine::{Budget, EngineError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ident,
    Int,
    Real,
    Str,
    Sym,
    Bad,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    pub key: String,
    pub raw: String,
    pub line: usize,
    pub col: usize,
}

impl Token {
    pub fn is(&self, keyword: &str) -> bool {
        self.kind == Kind::Ident && self.key == keyword
    }

    pub fn is_sym(&self, symbol: &str) -> bool {
        self.kind == Kind::Sym && self.text == symbol
    }
}

const SYMBOLS: &[&str] = &[
    ":=", "<>", "<=", ">=", "..", "(", ")", "[", "]", ",", ";", ":", ".", "=", "<", ">", "+", "-",
    "*", "/", "^", "@",
];

const DEFINES: &[&str] = &[];

struct Frame {
    parent: bool,
    active: bool,
    taken: bool,
    transparent: bool,
}

fn defined(name: &str) -> bool {
    DEFINES
        .iter()
        .any(|symbol| symbol.eq_ignore_ascii_case(name))
}

fn condition(expr: &str) -> Option<bool> {
    let expr = expr.trim();
    let lower = expr.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("not ") {
        return condition(rest).map(|value| !value);
    }
    let inner = lower
        .strip_prefix("defined")?
        .trim_start()
        .strip_prefix('(')?
        .strip_suffix(')')?
        .trim();
    if inner.is_empty() || !inner.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    Some(defined(inner))
}

fn directive(body: &str, line: usize, frames: &mut Vec<Frame>, notes: &mut Notes) {
    let body = body.trim();
    let split = body
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(body.len());
    let name = body[..split].to_ascii_uppercase();
    let arg = body[split..].trim();
    let live = frames.last().is_none_or(|frame| frame.active);
    let symbol = arg.split_whitespace().next().unwrap_or("");
    let evaluated = match name.as_str() {
        "IFDEF" => Some(defined(symbol)),
        "IFNDEF" => Some(!defined(symbol)),
        "IF" => condition(arg),
        "IFOPT" => None,
        "ELSE" | "ELSEIF" => {
            match frames.last_mut() {
                Some(frame) if !frame.transparent => {
                    frame.active = frame.parent && !frame.taken;
                    frame.taken = true;
                    if name == "ELSEIF" && frame.parent {
                        notes.push((
                            line,
                            format!(
                                "Directiva {{${body}}} no evaluada; se tomó como rama alternativa"
                            ),
                        ));
                    }
                }
                Some(_) => {}
                None => notes.push((line, format!("Directiva {{${body}}} sin {{$IF}} abierto"))),
            }
            return;
        }
        "ENDIF" | "IFEND" => {
            if frames.pop().is_none() {
                notes.push((line, format!("Directiva {{${body}}} sin {{$IF}} abierto")));
            }
            return;
        }
        _ => return,
    };
    match evaluated {
        Some(value) => frames.push(Frame {
            parent: live,
            active: live && value,
            taken: value,
            transparent: false,
        }),
        None => {
            if live {
                notes.push((
                    line,
                    format!("Directiva {{${body}}} no evaluada; se conservaron todas sus ramas"),
                ));
            }
            frames.push(Frame {
                parent: live,
                active: live,
                taken: true,
                transparent: true,
            });
        }
    }
}

pub type Notes = Vec<(usize, String)>;

pub fn lex(code: &str, budget: &Budget) -> Result<Vec<Token>, EngineError> {
    lex_notes(code, budget).map(|(tokens, _)| tokens)
}

pub fn lex_notes(code: &str, budget: &Budget) -> Result<(Vec<Token>, Notes), EngineError> {
    let mut frames: Vec<Frame> = Vec::new();
    let mut notes = Vec::new();
    let chars: Vec<char> = code.chars().collect();
    let mut positions = Vec::with_capacity(chars.len() + 1);
    let (mut line, mut col) = (1, 1);
    for ch in &chars {
        positions.push((line, col));
        if *ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    positions.push((line, col));
    let n = chars.len();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < n {
        budget.tick()?;
        let ch = chars[i];
        let (line, col) = positions[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '/' && chars.get(i + 1) == Some(&'/') {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '{' {
            match chars[i..].iter().position(|c| *c == '}') {
                Some(offset) => {
                    if chars.get(i + 1) == Some(&'$') {
                        let body: String = chars[i + 2..i + offset].iter().collect();
                        directive(&body, line, &mut frames, &mut notes);
                    }
                    i += offset + 1;
                    continue;
                }
                None => return Err(EngineError::syntax(line, col, "comentario { sin cerrar")),
            }
        }
        if ch == '(' && chars.get(i + 1) == Some(&'*') {
            let mut j = i + 2;
            while j + 1 < n && !(chars[j] == '*' && chars[j + 1] == ')') {
                j += 1;
            }
            if j + 1 >= n {
                return Err(EngineError::syntax(line, col, "comentario (* sin cerrar"));
            }
            i = j + 2;
            continue;
        }
        let start = i;
        let live = frames.last().is_none_or(|frame| frame.active);
        let push = |tokens: &mut Vec<Token>, kind: Kind, text: String, end: usize| {
            if !live {
                return;
            }
            let raw: String = chars[start..end].iter().collect();
            let key = if kind == Kind::Ident {
                text.to_ascii_lowercase()
            } else {
                String::new()
            };
            tokens.push(Token {
                kind,
                text,
                key,
                raw,
                line,
                col,
            });
        };
        if ch == '\'' || ch == '#' {
            let mut j = i;
            let mut text = String::new();
            let mut ok = true;
            loop {
                if j < n && chars[j] == '\'' {
                    j += 1;
                    loop {
                        if j >= n || chars[j] == '\n' {
                            ok = false;
                            break;
                        }
                        if chars[j] == '\'' {
                            if chars.get(j + 1) == Some(&'\'') {
                                text.push('\'');
                                j += 2;
                                continue;
                            }
                            j += 1;
                            break;
                        }
                        text.push(chars[j]);
                        j += 1;
                    }
                    if !ok {
                        break;
                    }
                } else if j < n && chars[j] == '#' {
                    j += 1;
                    let hex = chars.get(j) == Some(&'$');
                    if hex {
                        j += 1;
                    }
                    let begin = j;
                    while j < n && chars[j].is_ascii_alphanumeric() {
                        j += 1;
                    }
                    let digits: String = chars[begin..j].iter().collect();
                    let value = if hex {
                        u32::from_str_radix(&digits, 16).ok()
                    } else {
                        digits.parse::<u32>().ok()
                    };
                    match value.and_then(char::from_u32) {
                        Some(decoded) => text.push(decoded),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                } else {
                    break;
                }
            }
            if !ok {
                return Err(EngineError::syntax(
                    line,
                    col,
                    "literal de texto sin cerrar o inválido",
                ));
            }
            push(&mut tokens, Kind::Str, text, j);
            i = j;
            continue;
        }
        if ch.is_ascii_digit()
            || (ch == '$' && chars.get(i + 1).is_some_and(|c| c.is_ascii_hexdigit()))
        {
            let mut j = i;
            if ch == '$' {
                j += 1;
                while j < n && chars[j].is_ascii_hexdigit() {
                    j += 1;
                }
                let digits: String = chars[i + 1..j].iter().collect();
                let value = i64::from_str_radix(&digits, 16).unwrap_or(i64::MAX);
                push(&mut tokens, Kind::Int, value.to_string(), j);
                i = j;
                continue;
            }
            while j < n && chars[j].is_ascii_digit() {
                j += 1;
            }
            let mut real = false;
            if j + 1 < n && chars[j] == '.' && chars[j + 1].is_ascii_digit() {
                real = true;
                j += 1;
                while j < n && chars[j].is_ascii_digit() {
                    j += 1;
                }
            }
            if j < n && (chars[j] == 'e' || chars[j] == 'E') {
                let mut k = j + 1;
                if k < n && (chars[k] == '+' || chars[k] == '-') {
                    k += 1;
                }
                if k < n && chars[k].is_ascii_digit() {
                    real = true;
                    j = k;
                    while j < n && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                }
            }
            let text: String = chars[i..j].iter().collect();
            push(
                &mut tokens,
                if real { Kind::Real } else { Kind::Int },
                text,
                j,
            );
            i = j;
            continue;
        }
        if ch.is_alphabetic()
            || ch == '_'
            || (ch == '&' && chars.get(i + 1).is_some_and(|c| c.is_alphabetic()))
        {
            let mut j = if ch == '&' { i + 1 } else { i };
            let begin = j;
            while j < n && (chars[j].is_alphanumeric() || chars[j] == '_') {
                j += 1;
            }
            let text: String = chars[begin..j].iter().collect();
            push(&mut tokens, Kind::Ident, text, j);
            i = j;
            continue;
        }
        let two: String = chars[i..(i + 2).min(n)].iter().collect();
        if let Some(symbol) = SYMBOLS
            .iter()
            .find(|symbol| symbol.len() == 2 && **symbol == two)
        {
            push(&mut tokens, Kind::Sym, symbol.to_string(), i + 2);
            i += 2;
            continue;
        }
        let one = ch.to_string();
        if SYMBOLS.contains(&one.as_str()) {
            push(&mut tokens, Kind::Sym, one, i + 1);
        } else {
            push(&mut tokens, Kind::Bad, one, i + 1);
        }
        i += 1;
    }
    Ok((tokens, notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lexed(code: &str) -> Vec<(Kind, String)> {
        lex(code, &Budget::unlimited())
            .expect("lex")
            .into_iter()
            .map(|token| (token.kind, token.text))
            .collect()
    }

    #[test]
    fn lexes_strings_with_char_codes() {
        let tokens = lexed("s := 'it''s'#13#10'ok';");
        assert_eq!(tokens[2], (Kind::Str, "it's\r\nok".into()));
    }

    #[test]
    fn skips_all_comment_styles() {
        let tokens = lexed("{$APPTYPE CONSOLE} x (* note *) := // tail\n 1.5e2;");
        assert_eq!(tokens.len(), 4);
        assert_eq!(tokens[2], (Kind::Real, "1.5e2".into()));
    }

    #[test]
    fn distinguishes_ranges_from_reals() {
        let tokens = lexed("1..10");
        assert_eq!(tokens[0], (Kind::Int, "1".into()));
        assert_eq!(tokens[1], (Kind::Sym, "..".into()));
        assert_eq!(lexed("$FF")[0], (Kind::Int, "255".into()));
    }

    #[test]
    fn reports_unterminated_comment() {
        let error = lex("x := 1; { open", &Budget::unlimited()).expect_err("fails");
        assert_eq!(error, EngineError::syntax(1, 9, "comentario { sin cerrar"));
    }
}
