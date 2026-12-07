use crate::engine::{Budget, EngineError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Word,
    Num,
    Str,
    Pic,
    Period,
    LParen,
    RParen,
    Colon,
    Op,
    Exec,
    Bad,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    pub raw: String,
    pub line: usize,
    pub col: usize,
    pub end_col: usize,
}

impl Token {
    pub fn is_word(&self, word: &str) -> bool {
        self.kind == Kind::Word && self.text == word
    }

    pub fn is_op(&self, op: &str) -> bool {
        self.kind == Kind::Op && self.text == op
    }
}

struct Source {
    chars: Vec<char>,
    pos: Vec<(usize, usize)>,
}

fn is_fixed(lines: &[&str]) -> bool {
    let mut evidence = false;
    let mut total = 0usize;
    let mut valid = 0usize;
    for line in lines {
        let chars: Vec<char> = line.chars().collect();
        if chars.iter().all(|ch| ch.is_whitespace()) {
            continue;
        }
        total += 1;
        let area: Vec<char> = chars.iter().take(6).copied().collect();
        let indicator = chars.get(6).copied();
        if !matches!(
            indicator,
            None | Some(' ' | '*' | '/' | '-' | 'D' | 'd' | '\t')
        ) {
            continue;
        }
        valid += 1;
        if area.iter().any(|ch| ch.is_ascii_digit())
            && area.iter().all(|ch| ch.is_ascii_digit() || *ch == ' ')
        {
            evidence = true;
        }
        if area.len() == 6 && matches!(indicator, Some('*' | '/' | '-')) {
            evidence = true;
        }
    }
    evidence && valid * 10 >= total * 9
}

/// Devuelve el texto de una directiva de compilador (`>>SOURCE`, `>>SET`,
/// `>>IF`, `>>DEFINE`…) sin el `>>`, si la línea es una directiva. En formato
/// fijo la directiva también puede ir después del área de secuencia.
fn directive(line: &str, fixed: bool) -> Option<String> {
    if let Some(rest) = line.trim_start().strip_prefix(">>") {
        return Some(rest.trim().to_string());
    }
    if fixed {
        let chars: Vec<char> = line.chars().collect();
        if chars.len() > 7 && matches!(chars[6], ' ' | '\t') {
            let area: String = chars[7..].iter().collect();
            if let Some(rest) = area.trim_start().strip_prefix(">>") {
                return Some(rest.trim().to_string());
            }
        }
    }
    None
}

/// Interpreta `>>SOURCE [FORMAT] [IS] FREE|FIXED`: `Some(true)` es formato
/// fijo, `Some(false)` libre y `None` si la directiva es otra.
fn source_format(directive: &str) -> Option<bool> {
    let upper = directive.to_ascii_uppercase();
    let mut words = upper
        .split_whitespace()
        .filter(|word| !matches!(*word, "FORMAT" | "IS"));
    if words.next()? != "SOURCE" {
        return None;
    }
    match words.next()? {
        "FREE" => Some(false),
        "FIXED" => Some(true),
        _ => None,
    }
}

fn preprocess(code: &str) -> (Source, Notes) {
    let lines: Vec<&str> = code.lines().collect();
    let plain: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| directive(line, false).is_none())
        .collect();
    let guess = is_fixed(&plain);
    let declared = lines
        .iter()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| directive(line, guess))
        .and_then(|text| source_format(&text));
    let mut fixed = declared.unwrap_or(guess);
    let mut notes = Notes::new();
    let mut source = Source {
        chars: Vec::with_capacity(code.len() + lines.len()),
        pos: Vec::with_capacity(code.len() + lines.len()),
    };
    for (number, line) in lines.iter().enumerate() {
        let number = number + 1;
        let chars: Vec<char> = line.chars().collect();
        let skipped = directive(line, fixed);
        if let Some(text) = &skipped {
            match source_format(text) {
                Some(format) => fixed = format,
                None => notes.push((number, format!("Directiva de compilador >>{text} ignorada"))),
            }
        }
        let (start, end) = if skipped.is_some() {
            (chars.len(), chars.len())
        } else if fixed {
            if chars.len() <= 6 {
                (chars.len(), chars.len())
            } else {
                match chars[6] {
                    '*' | '/' | 'D' | 'd' => (chars.len(), chars.len()),
                    '-' => {
                        if source.chars.last() == Some(&'\n') {
                            source.chars.pop();
                            source.pos.pop();
                        }
                        let mut begin = 7;
                        while begin < chars.len().min(72) && chars[begin] == ' ' {
                            begin += 1;
                        }
                        if begin < chars.len() && matches!(chars[begin], '"' | '\'') {
                            begin += 1;
                        }
                        (begin, chars.len().min(72))
                    }
                    _ => (7, chars.len().min(72)),
                }
            }
        } else {
            let trimmed = line.trim_start();
            if trimmed.starts_with('*') && !trimmed.starts_with("**") {
                (chars.len(), chars.len())
            } else {
                (0, chars.len())
            }
        };
        for (index, ch) in chars.iter().enumerate().take(end).skip(start) {
            source.chars.push(if *ch == '\t' { ' ' } else { *ch });
            source.pos.push((number, index + 1));
        }
        source.chars.push('\n');
        source.pos.push((number, chars.len() + 1));
    }
    (source, notes)
}

fn word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'
}

fn quoted(chars: &[char], start: usize) -> (String, bool, usize) {
    let quote = chars[start];
    let mut j = start + 1;
    let mut text = String::new();
    while j < chars.len() && chars[j] != '\n' {
        if chars[j] == quote {
            if chars.get(j + 1) == Some(&quote) {
                text.push(quote);
                j += 2;
                continue;
            }
            return (text, true, j + 1);
        }
        text.push(chars[j]);
        j += 1;
    }
    (text, false, j)
}

fn hex_text(digits: &str) -> Option<String> {
    let digits: Vec<char> = digits.chars().filter(|c| !c.is_whitespace()).collect();
    if !digits.len().is_multiple_of(2) {
        return None;
    }
    digits
        .chunks(2)
        .map(|pair| {
            let byte: String = pair.iter().collect();
            u8::from_str_radix(&byte, 16).ok().map(char::from)
        })
        .collect()
}

pub type Notes = Vec<(usize, String)>;

pub fn lex(code: &str, budget: &Budget) -> Result<Vec<Token>, EngineError> {
    lex_notes(code, budget).map(|(tokens, _)| tokens)
}

pub fn lex_notes(code: &str, budget: &Budget) -> Result<(Vec<Token>, Notes), EngineError> {
    let (source, mut notes) = preprocess(code);
    let chars = &source.chars;
    let n = chars.len();
    let mut tokens: Vec<Token> = Vec::new();
    let mut i = 0;
    let mut picture = false;
    while i < n {
        budget.tick()?;
        let ch = chars[i];
        if ch.is_whitespace() || ch == ',' || ch == ';' {
            i += 1;
            continue;
        }
        let (line, col) = source.pos[i];
        let start = i;
        let push = |tokens: &mut Vec<Token>, kind: Kind, text: String, end: usize| {
            let raw: String = chars[start..end].iter().collect();
            let end_col = source.pos[end.saturating_sub(1).max(start)].1;
            tokens.push(Token {
                kind,
                text,
                raw,
                line,
                col,
                end_col,
            });
        };
        if ch == '*' && chars.get(i + 1) == Some(&'>') {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if picture {
            let mut j = i;
            while j < n && !chars[j].is_whitespace() {
                j += 1;
            }
            let text: String = chars[i..j].iter().collect();
            if text.eq_ignore_ascii_case("IS") {
                i = j;
                continue;
            }
            picture = false;
            let mut body_end = j;
            while body_end > i && matches!(chars[body_end - 1], '.' | ',' | ';') {
                body_end -= 1;
            }
            let body: String = chars[i..body_end].iter().collect();
            push(
                &mut tokens,
                Kind::Pic,
                body.to_ascii_uppercase(),
                body_end.max(i + 1),
            );
            if body_end < j && chars[body_end] == '.' {
                let (line, col) = source.pos[body_end];
                tokens.push(Token {
                    kind: Kind::Period,
                    text: ".".into(),
                    raw: ".".into(),
                    line,
                    col,
                    end_col: col,
                });
            }
            i = j;
            continue;
        }
        if ch == '"' || ch == '\'' {
            let (text, closed, j) = quoted(chars, i);
            let kind = if closed { Kind::Str } else { Kind::Bad };
            push(&mut tokens, kind, text, j);
            i = j;
            continue;
        }
        let prefix = ch.to_ascii_uppercase();
        if matches!(prefix, 'X' | 'Z' | 'N') && matches!(chars.get(i + 1), Some('"' | '\'')) {
            let (body, closed, j) = quoted(chars, i + 1);
            let text = if !closed {
                body
            } else if prefix == 'X' {
                hex_text(&body).unwrap_or_else(|| {
                    notes.push((
                        line,
                        format!("Literal hexadecimal inválido X\"{body}\"; se trató como texto"),
                    ));
                    body.clone()
                })
            } else {
                notes.push((
                    line,
                    format!("Literal {prefix}\"{body}\" se trató como texto simple"),
                ));
                body
            };
            let kind = if closed { Kind::Str } else { Kind::Bad };
            push(&mut tokens, kind, text, j);
            i = j;
            continue;
        }
        let starts_number = ch == '.'
            && chars.get(i + 1).is_some_and(|next| next.is_ascii_digit())
            && tokens
                .last()
                .is_none_or(|last| last.kind != Kind::Word && last.kind != Kind::Num);
        if ch.is_ascii_alphanumeric() || starts_number {
            let mut j = i;
            if starts_number {
                j += 1;
            }
            while j < n {
                if word_char(chars[j]) {
                    j += 1;
                    continue;
                }
                if chars[j] == '.'
                    && chars.get(j + 1).is_some_and(|next| next.is_ascii_digit())
                    && chars[i..j].iter().all(|c| c.is_ascii_digit() || *c == '.')
                    && !chars[i..j].contains(&'.')
                {
                    j += 1;
                    continue;
                }
                break;
            }
            while j > i + 1 && chars[j - 1] == '-' {
                j -= 1;
            }
            let raw: String = chars[i..j].iter().collect();
            let numeric = raw.chars().all(|c| c.is_ascii_digit() || c == '.')
                && raw.chars().any(|c| c.is_ascii_digit());
            let upper = raw.to_ascii_uppercase();
            if numeric {
                let text = if raw.starts_with('.') {
                    format!("0{raw}")
                } else {
                    raw
                };
                push(&mut tokens, Kind::Num, text, j);
                i = j;
                continue;
            }
            if upper == "EXEC" || upper == "EXECUTE" {
                let mut k = j;
                let mut end = n;
                while k + 8 <= n {
                    let candidate: String = chars[k..k + 8].iter().collect();
                    if candidate.eq_ignore_ascii_case("END-EXEC")
                        && (k + 8 == n || !word_char(chars[k + 8]))
                    {
                        end = k + 8;
                        break;
                    }
                    k += 1;
                }
                let raw: String = chars[i..end].iter().collect();
                let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
                push(&mut tokens, Kind::Exec, text, end);
                i = end;
                continue;
            }
            if upper == "PIC" || upper == "PICTURE" {
                picture = true;
            }
            push(&mut tokens, Kind::Word, upper, j);
            i = j;
            continue;
        }
        match ch {
            '(' => push(&mut tokens, Kind::LParen, "(".into(), i + 1),
            ')' => push(&mut tokens, Kind::RParen, ")".into(), i + 1),
            ':' => push(&mut tokens, Kind::Colon, ":".into(), i + 1),
            '.' => push(&mut tokens, Kind::Period, ".".into(), i + 1),
            '*' if chars.get(i + 1) == Some(&'*') => {
                push(&mut tokens, Kind::Op, "**".into(), i + 2);
                i += 2;
                continue;
            }
            '>' | '<' | '=' if matches!(chars.get(i + 1), Some('=') | Some('>')) => {
                let op: String = chars[i..i + 2].iter().collect();
                if matches!(op.as_str(), ">=" | "<=" | "<>" | "==") {
                    push(&mut tokens, Kind::Op, op, i + 2);
                    i += 2;
                    continue;
                }
                push(&mut tokens, Kind::Op, ch.to_string(), i + 1);
            }
            '+' | '-' | '*' | '/' | '=' | '<' | '>' | '&' => {
                push(&mut tokens, Kind::Op, ch.to_string(), i + 1)
            }
            _ => push(&mut tokens, Kind::Bad, ch.to_string(), i + 1),
        }
        i += 1;
    }
    Ok((tokens, notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(code: &str) -> Vec<(Kind, String)> {
        lex(code, &Budget::unlimited())
            .unwrap_or_default()
            .into_iter()
            .map(|token| (token.kind, token.text))
            .collect()
    }

    #[test]
    fn lexes_free_format_snippet() {
        let tokens = kinds("IF amount > 0\n   DISPLAY \"VALID\"\nEND-IF");
        assert_eq!(tokens[0], (Kind::Word, "IF".into()));
        assert_eq!(tokens[1], (Kind::Word, "AMOUNT".into()));
        assert_eq!(tokens[2], (Kind::Op, ">".into()));
        assert_eq!(tokens[3], (Kind::Num, "0".into()));
        assert_eq!(tokens[5], (Kind::Str, "VALID".into()));
        assert_eq!(tokens[6], (Kind::Word, "END-IF".into()));
    }

    #[test]
    fn letters_in_the_sequence_area_keep_fixed_format() {
        let code = "000100 IDENTIFICATION DIVISION.\nCHG01 * COMENTARIO CON LETRAS\nAB0300 PROGRAM-ID. DEMO.\n000400 PROCEDURE DIVISION.";
        let tokens = kinds(code);
        assert_eq!(tokens[0], (Kind::Word, "IDENTIFICATION".into()));
        assert!(
            tokens
                .iter()
                .all(|(_, text)| text != "CHG01" && text != "AB0300" && text != "COMENTARIO")
        );
        assert!(tokens.contains(&(Kind::Word, "DEMO".into())));
    }

    #[test]
    fn strips_fixed_format_columns_and_comments() {
        let code = "000100 IDENTIFICATION DIVISION.                                         PROG0001\n000200*THIS IS A COMMENT\n000300 PROGRAM-ID. DEMO.";
        let tokens = kinds(code);
        assert_eq!(tokens[0], (Kind::Word, "IDENTIFICATION".into()));
        assert!(
            tokens
                .iter()
                .all(|(_, text)| text != "PROG0001" && text != "THIS")
        );
        assert!(tokens.contains(&(Kind::Word, "DEMO".into())));
    }

    #[test]
    fn lexes_pictures_numbers_and_strings() {
        let tokens =
            kinds("05 WS-RATE PIC S9(3)V99 VALUE 1.25.\n05 WS-NAME PIC X(10) VALUE 'IT''S'.");
        assert!(tokens.contains(&(Kind::Pic, "S9(3)V99".into())));
        assert!(tokens.contains(&(Kind::Num, "1.25".into())));
        assert!(tokens.contains(&(Kind::Str, "IT'S".into())));
        assert_eq!(
            tokens
                .iter()
                .filter(|(kind, _)| *kind == Kind::Period)
                .count(),
            2
        );
    }

    #[test]
    fn keeps_edited_picture_with_period() {
        let tokens = kinds("05 WS-OUT PIC ZZ,ZZ9.99.");
        assert!(tokens.contains(&(Kind::Pic, "ZZ,ZZ9.99".into())));
        assert_eq!(tokens.last().map(|t| t.0), Some(Kind::Period));
    }

    #[test]
    fn captures_exec_sql_blocks() {
        let tokens = kinds("EXEC SQL\n  SELECT NAME INTO :WS-NAME FROM T\nEND-EXEC.");
        assert_eq!(tokens[0].0, Kind::Exec);
        assert!(tokens[0].1.contains("SELECT NAME"));
        assert_eq!(tokens[1].0, Kind::Period);
    }

    #[test]
    fn skips_source_format_directive_and_keeps_line_numbers() {
        let code = ">>SOURCE FORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.";
        let (tokens, notes) = lex_notes(code, &Budget::unlimited()).expect("lex");
        assert!(notes.is_empty());
        assert_eq!(tokens[0].text, "IDENTIFICATION");
        assert_eq!(tokens[0].line, 2);
        assert!(
            tokens.iter().all(|token| token.text != "SOURCE"
                && token.text != "FREE"
                && token.kind != Kind::Op)
        );
    }

    #[test]
    fn source_directive_overrides_the_format_heuristic() {
        // Sin la directiva, los números de las columnas 1-6 harían que el
        // archivo se tomara como formato fijo y se perdiera el texto.
        let code = ">>SOURCE FREE\n000100 DISPLAY 'A'.\n000200 MOVE 1 TO B. *> comentario";
        let tokens = kinds(code);
        assert_eq!(tokens[0], (Kind::Num, "000100".into()));
        assert!(tokens.contains(&(Kind::Word, "MOVE".into())));
        assert!(tokens.iter().all(|(_, text)| text != "COMENTARIO"));
        let tokens = kinds("000100 DISPLAY 'A'.\n000200 MOVE 1 TO B.");
        assert_eq!(tokens[0], (Kind::Word, "DISPLAY".into()));
    }

    #[test]
    fn source_directive_can_switch_to_fixed_format() {
        let code = ">> SOURCE FORMAT IS FIXED\n000100 IDENTIFICATION DIVISION.                                         PROG0001\n000200*COMENTARIO";
        let tokens = kinds(code);
        assert_eq!(tokens[0], (Kind::Word, "IDENTIFICATION".into()));
        assert!(
            tokens
                .iter()
                .all(|(_, text)| text != "PROG0001" && text != "COMENTARIO")
        );
    }

    #[test]
    fn other_directives_are_ignored_with_a_note() {
        let code = "000100 IDENTIFICATION DIVISION.\n000200 >>SET CONSTANT X 1\n      >>IF X = 1\n000400 PROGRAM-ID. DEMO.\n      >>END-IF";
        let (tokens, notes) = lex_notes(code, &Budget::unlimited()).expect("lex");
        assert!(tokens.iter().all(|token| token.kind != Kind::Op));
        assert!(tokens.iter().any(|token| token.text == "DEMO"));
        let lines: Vec<usize> = notes.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, vec![2, 3, 5]);
        assert!(notes[0].1.contains(">>SET CONSTANT X 1"));
    }

    #[test]
    fn reports_unterminated_strings_as_bad_tokens() {
        let tokens = kinds("DISPLAY \"OPEN");
        assert_eq!(tokens[1].0, Kind::Bad);
    }
}
