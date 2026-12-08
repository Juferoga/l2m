use super::ast::Mode;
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
    ":=", "+=", "-=", "*=", "/=", "**", "<>", "<=", ">=", "><", "..", "(", ")", "[", "]", ",", ";",
    ":", ".", "=", "<", ">", "+", "-", "*", "/", "^", "@",
];

struct Frame {
    parent: bool,
    active: bool,
    taken: bool,
    transparent: bool,
}

struct State {
    frames: Vec<Frame>,
    notes: Notes,
    defines: Vec<String>,
    mode: Mode,
}

impl State {
    fn defined(&self, name: &str) -> bool {
        self.defines
            .iter()
            .any(|symbol| symbol.eq_ignore_ascii_case(name))
    }

    fn define(&mut self, name: &str) {
        if !name.is_empty() && !self.defined(name) {
            self.defines.push(name.to_string());
        }
    }

    fn undef(&mut self, name: &str) {
        self.defines
            .retain(|symbol| !symbol.eq_ignore_ascii_case(name));
    }

    fn live(&self) -> bool {
        self.frames.last().is_none_or(|frame| frame.active)
    }
}

fn condition(expr: &str, defines: &[String]) -> Option<bool> {
    let expr = expr.trim();
    let lower = expr.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("not ") {
        return condition(rest, defines).map(|value| !value);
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
    Some(
        defines
            .iter()
            .any(|symbol| symbol.eq_ignore_ascii_case(inner)),
    )
}

fn directive(body: &str, line: usize, state: &mut State) {
    let body = body.trim();
    let split = body
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(body.len());
    let name = body[..split].to_ascii_uppercase();
    let arg = body[split..].trim();
    let live = state.live();
    let symbol = arg.split_whitespace().next().unwrap_or("");
    let evaluated = match name.as_str() {
        "MODE" => {
            if live {
                match symbol.to_ascii_lowercase().as_str() {
                    "objfpc" => {
                        state.mode = Mode::ObjFpc;
                        state.define("FPC");
                        state.define("FPC_OBJFPC");
                        state.undef("FPC_DELPHI");
                    }
                    "delphi" | "delphiunicode" => {
                        state.mode = Mode::Delphi;
                        state.define("FPC");
                        state.define("FPC_DELPHI");
                        state.undef("FPC_OBJFPC");
                    }
                    "fpc" | "tp" | "macpas" | "iso" | "extendedpascal" => {
                        state.define("FPC");
                    }
                    _ => {}
                }
            }
            return;
        }
        "DEFINE" => {
            if live {
                state.define(symbol);
            }
            return;
        }
        "UNDEF" => {
            if live {
                state.undef(symbol);
            }
            return;
        }
        "IFDEF" => Some(state.defined(symbol)),
        "IFNDEF" => Some(!state.defined(symbol)),
        "IF" => condition(arg, &state.defines),
        "IFOPT" => None,
        "ELSE" | "ELSEIF" => {
            match state.frames.last_mut() {
                Some(frame) if !frame.transparent => {
                    frame.active = frame.parent && !frame.taken;
                    frame.taken = true;
                    if name == "ELSEIF" && frame.parent {
                        state.notes.push((
                            line,
                            format!(
                                "Directiva {{${body}}} no evaluada; se tomó como rama alternativa"
                            ),
                        ));
                    }
                }
                Some(_) => {}
                None => state
                    .notes
                    .push((line, format!("Directiva {{${body}}} sin {{$IF}} abierto"))),
            }
            return;
        }
        "ENDIF" | "IFEND" => {
            if state.frames.pop().is_none() {
                state
                    .notes
                    .push((line, format!("Directiva {{${body}}} sin {{$IF}} abierto")));
            }
            return;
        }
        _ => return,
    };
    match evaluated {
        Some(value) => state.frames.push(Frame {
            parent: live,
            active: live && value,
            taken: value,
            transparent: false,
        }),
        None => {
            if live {
                state.notes.push((
                    line,
                    format!("Directiva {{${body}}} no evaluada; se conservaron todas sus ramas"),
                ));
            }
            state.frames.push(Frame {
                parent: live,
                active: live,
                taken: true,
                transparent: true,
            });
        }
    }
}

pub type Notes = Vec<(usize, String)>;

pub struct Lexed {
    pub tokens: Vec<Token>,
    pub notes: Notes,
    pub mode: Mode,
}

pub fn lex(code: &str, budget: &Budget) -> Result<Vec<Token>, EngineError> {
    lex_full(code, budget).map(|lexed| lexed.tokens)
}

pub fn lex_notes(code: &str, budget: &Budget) -> Result<(Vec<Token>, Notes), EngineError> {
    lex_full(code, budget).map(|lexed| (lexed.tokens, lexed.notes))
}

pub fn lex_full(code: &str, budget: &Budget) -> Result<Lexed, EngineError> {
    let mut state = State {
        frames: Vec::new(),
        notes: Vec::new(),
        defines: Vec::new(),
        mode: Mode::Delphi,
    };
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
            if chars.get(i + 1) == Some(&'$') {
                match chars[i..].iter().position(|c| *c == '}') {
                    Some(offset) => {
                        let body: String = chars[i + 2..i + offset].iter().collect();
                        directive(&body, line, &mut state);
                        i += offset + 1;
                        continue;
                    }
                    None => return Err(EngineError::syntax(line, col, "comentario { sin cerrar")),
                }
            }
            if state.mode == Mode::ObjFpc {
                let mut depth = 1usize;
                let mut j = i + 1;
                while j < n && depth > 0 {
                    if chars[j] == '{' {
                        depth += 1;
                    } else if chars[j] == '}' {
                        depth -= 1;
                    }
                    j += 1;
                }
                if depth > 0 {
                    return Err(EngineError::syntax(line, col, "comentario { sin cerrar"));
                }
                i = j;
                continue;
            }
            match chars[i..].iter().position(|c| *c == '}') {
                Some(offset) => {
                    i += offset + 1;
                    continue;
                }
                None => return Err(EngineError::syntax(line, col, "comentario { sin cerrar")),
            }
        }
        if ch == '(' && chars.get(i + 1) == Some(&'*') {
            if chars.get(i + 2) == Some(&'$') {
                let mut j = i + 3;
                while j + 1 < n && !(chars[j] == '*' && chars[j + 1] == ')') {
                    j += 1;
                }
                if j + 1 >= n {
                    return Err(EngineError::syntax(line, col, "comentario (* sin cerrar"));
                }
                let body: String = chars[i + 3..j].iter().collect();
                directive(&body, line, &mut state);
                i = j + 2;
                continue;
            }
            if state.mode == Mode::ObjFpc {
                let mut depth = 1usize;
                let mut j = i + 2;
                while j + 1 < n && depth > 0 {
                    if chars[j] == '(' && chars[j + 1] == '*' {
                        depth += 1;
                        j += 2;
                    } else if chars[j] == '*' && chars[j + 1] == ')' {
                        depth -= 1;
                        j += 2;
                    } else {
                        j += 1;
                    }
                }
                if depth > 0 {
                    return Err(EngineError::syntax(line, col, "comentario (* sin cerrar"));
                }
                i = j;
                continue;
            }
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
        let live = state.live();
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
            || (ch == '%' && chars.get(i + 1).is_some_and(|c| matches!(c, '0' | '1')))
            || (ch == '&' && chars.get(i + 1).is_some_and(|c| ('0'..='7').contains(c)))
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
            if ch == '%' {
                j += 1;
                while j < n && matches!(chars[j], '0' | '1') {
                    j += 1;
                }
                let digits: String = chars[i + 1..j].iter().collect();
                let value = i64::from_str_radix(&digits, 2).unwrap_or(i64::MAX);
                push(&mut tokens, Kind::Int, value.to_string(), j);
                i = j;
                continue;
            }
            if ch == '&' {
                j += 1;
                while j < n && ('0'..='7').contains(&chars[j]) {
                    j += 1;
                }
                let digits: String = chars[i + 1..j].iter().collect();
                let value = i64::from_str_radix(&digits, 8).unwrap_or(i64::MAX);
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
            || (ch == '&'
                && chars
                    .get(i + 1)
                    .is_some_and(|c| c.is_alphabetic() || *c == '_'))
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
    Ok(Lexed {
        tokens,
        notes: state.notes,
        mode: state.mode,
    })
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
