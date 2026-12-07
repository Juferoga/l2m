use crate::engine::cobol::lexer::{Kind as Tok, Token, lex};
use crate::engine::{Budget, EngineError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Whole,
    Leading,
    Trailing,
}

#[derive(Debug)]
pub(super) struct Replacement {
    side: Side,
    from: Vec<Token>,
    to: Vec<Token>,
}

fn delimiter(token: &Token) -> bool {
    token.is_op("==")
}

fn closes_picture(token: &Token) -> bool {
    token.kind == Tok::Pic && token.text.ends_with("==")
}

pub(super) fn statement_end(tokens: &[Token], start: usize) -> usize {
    let mut end = start;
    let mut pseudo = false;
    while end < tokens.len() {
        let token = &tokens[end];
        if delimiter(token) || (pseudo && closes_picture(token)) {
            pseudo = !pseudo;
        } else if token.kind == Tok::Period && !pseudo {
            break;
        }
        end += 1;
    }
    end
}

fn operand(tokens: &[Token], at: &mut usize) -> Result<Vec<Token>, String> {
    let Some(first) = tokens.get(*at) else {
        return Err("falta un operando".into());
    };
    *at += 1;
    if !delimiter(first) {
        return match first.kind {
            Tok::Word | Tok::Str | Tok::Num => Ok(vec![first.clone()]),
            _ => Err(format!("operando {} no soportado", first.raw)),
        };
    }
    let mut out = Vec::new();
    while let Some(token) = tokens.get(*at) {
        *at += 1;
        if delimiter(token) {
            return Ok(out);
        }
        if closes_picture(token) {
            let mut token = token.clone();
            token.text.truncate(token.text.len() - 2);
            token.raw.truncate(token.raw.len().saturating_sub(2));
            if !token.text.is_empty() {
                out.push(token);
            }
            return Ok(out);
        }
        out.push(token.clone());
    }
    Err("pseudo-texto sin cerrar".into())
}

pub(super) fn parse(tokens: &[Token]) -> Result<Vec<Replacement>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        let side = if tokens[at].is_word("LEADING") {
            at += 1;
            Side::Leading
        } else if tokens[at].is_word("TRAILING") {
            at += 1;
            Side::Trailing
        } else {
            Side::Whole
        };
        let from = operand(tokens, &mut at)?;
        if !tokens.get(at).is_some_and(|token| token.is_word("BY")) {
            return Err("falta BY".into());
        }
        at += 1;
        let to = operand(tokens, &mut at)?;
        if from.is_empty() {
            return Err("el texto a reemplazar está vacío".into());
        }
        if side != Side::Whole
            && (from.len() != 1
                || from[0].kind != Tok::Word
                || to.len() > 1
                || to.iter().any(|token| token.kind != Tok::Word))
        {
            return Err("LEADING y TRAILING solo se aplican a una palabra".into());
        }
        out.push(Replacement { side, from, to });
    }
    if out.is_empty() {
        return Err("no hay operandos".into());
    }
    Ok(out)
}

fn same(a: &Token, b: &Token) -> bool {
    a.kind == b.kind && a.text == b.text
}

fn word(token: &Token) -> &str {
    if token.kind == Tok::Word {
        &token.text
    } else {
        &token.raw
    }
}

fn joined(tokens: &[Token]) -> String {
    tokens.iter().map(word).collect()
}

fn spoken(tokens: &[Token]) -> String {
    tokens.iter().map(word).collect::<Vec<_>>().join(" ")
}

fn tag(rule: &Replacement) -> Option<String> {
    let [open, word, close] = rule.from.as_slice() else {
        return None;
    };
    (rule.side == Side::Whole
        && open.kind == Tok::Colon
        && word.kind == Tok::Word
        && close.kind == Tok::Colon)
        .then(|| format!(":{}:", word.text))
}

fn touching(left: &Token, right: &Token) -> bool {
    left.line == right.line && right.col == left.end_col + 1
}

fn gluable(token: &Token) -> bool {
    matches!(token.kind, Tok::Word | Tok::Num | Tok::Colon) || token.is_op("-")
}

fn tagged_run(content: &[Token], at: usize, tags: &[(String, String)]) -> Option<usize> {
    let mut end = at;
    while end + 1 < content.len()
        && gluable(&content[end + 1])
        && touching(&content[end], &content[end + 1])
    {
        end += 1;
    }
    if end == at {
        return None;
    }
    let text = joined(&content[at..=end]);
    tags.iter()
        .any(|(tag, _)| text.contains(tag.as_str()))
        .then_some(end + 1)
}

fn retag(text: &str, tags: &[(String, String)]) -> String {
    let mut text = text.to_string();
    for (tag, value) in tags {
        text = text.replace(tag.as_str(), value);
    }
    text
}

fn placed(mut token: Token, at: &Token) -> Token {
    token.line = at.line;
    token
}

pub(super) fn apply(
    content: &[Token],
    rules: &[Replacement],
    budget: &Budget,
    limit: usize,
) -> Result<Vec<Token>, EngineError> {
    let tags: Vec<(String, String)> = rules
        .iter()
        .filter_map(|rule| tag(rule).map(|tag| (tag, spoken(&rule.to))))
        .collect();
    let mut out: Vec<Token> = Vec::new();
    let mut at = 0;
    while at < content.len() {
        budget.tick()?;
        if out.len() > limit {
            return Err(EngineError::Limit(format!(
                "El programa expande más de {limit} tokens de COBOL (contando cada COPY)"
            )));
        }
        let token = &content[at];
        let starts_run = !tags.is_empty()
            && gluable(token)
            && (at == 0 || !gluable(&content[at - 1]) || !touching(&content[at - 1], token));
        if starts_run && let Some(end) = tagged_run(content, at, &tags) {
            let text = retag(&joined(&content[at..end]), &tags);
            for piece in lex(&text, budget)? {
                out.push(placed(piece, token));
            }
            at = end;
            continue;
        }
        if token.kind == Tok::Pic {
            let mut text = retag(&token.text, &tags);
            for rule in rules.iter().filter(|rule| rule.side == Side::Whole) {
                if joined(&rule.from) == text {
                    text = joined(&rule.to);
                    break;
                }
            }
            if !text.is_empty() {
                let mut token = token.clone();
                token.raw = text.clone();
                token.text = text;
                out.push(token);
            }
            at += 1;
            continue;
        }
        let mut matched = false;
        for rule in rules {
            match rule.side {
                Side::Whole => {
                    let size = rule.from.len();
                    if content.len() - at >= size
                        && content[at..at + size]
                            .iter()
                            .zip(&rule.from)
                            .all(|(a, b)| same(a, b))
                    {
                        out.extend(rule.to.iter().cloned().map(|piece| placed(piece, token)));
                        at += size;
                        matched = true;
                    }
                }
                Side::Leading | Side::Trailing if token.kind == Tok::Word => {
                    let pattern = &rule.from[0].text;
                    let value = rule.to.first().map(|to| to.text.as_str()).unwrap_or("");
                    let text = match rule.side {
                        Side::Leading => token
                            .text
                            .strip_prefix(pattern.as_str())
                            .map(|rest| format!("{value}{rest}")),
                        _ => token
                            .text
                            .strip_suffix(pattern.as_str())
                            .map(|rest| format!("{rest}{value}")),
                    };
                    if let Some(text) = text {
                        if !text.is_empty() {
                            let mut token = token.clone();
                            token.raw = text.clone();
                            token.text = text;
                            out.push(token);
                        }
                        at += 1;
                        matched = true;
                    }
                }
                _ => {}
            }
            if matched {
                break;
            }
        }
        if !matched {
            out.push(token.clone());
            at += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(code: &str) -> Vec<Token> {
        lex(code, &Budget::unlimited()).expect("lex")
    }

    fn replaced(book: &str, clause: &str) -> String {
        let clause = tokens(clause);
        let rules = parse(&clause).expect("rules");
        apply(&tokens(book), &rules, &Budget::unlimited(), 1000)
            .expect("apply")
            .iter()
            .map(|token| token.raw.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn replaces_pseudo_text_and_words() {
        assert_eq!(
            replaced(
                "01 :P:-REC.\n 05 :P:-ID PIC 9(:N:).\n 05 NOMBRE PIC X(10).",
                "==:P:== BY ==CLI== ==:N:== BY ==4== NOMBRE BY TITULAR"
            ),
            "01 CLI-REC . 05 CLI-ID PIC 9(4) . 05 TITULAR PIC X(10) ."
        );
        assert_eq!(
            replaced(
                "DISPLAY NAME\nIF COND MOVE 1 TO X END-IF",
                "==NAME== BY ==\"Caso 1\"== ==COND== BY ==A = 1 AND B > 2=="
            ),
            "DISPLAY \"CASO 1\" IF A = 1 AND B > 2 MOVE 1 TO X END-IF"
        );
    }

    #[test]
    fn leading_trailing_and_empty_replacement() {
        assert_eq!(
            replaced(
                "01 WS-REC. 05 WS-ID PIC 9. 05 ID-WS PIC 9.",
                "LEADING ==WS== BY ==CLI== TRAILING ==WS== BY ==NUM=="
            ),
            "01 CLI-REC . 05 CLI-ID PIC 9 . 05 ID-NUM PIC 9 ."
        );
        assert_eq!(replaced("MOVE 1 TO A B", "==B== BY ===="), "MOVE 1 TO A");
    }

    #[test]
    fn statement_end_skips_periods_inside_pseudo_text() {
        let clause = tokens("COPY X REPLACING ==A.== BY ==B.==. MOVE");
        let end = statement_end(&clause, 2);
        assert_eq!(clause[end].kind, Tok::Period);
        assert!(clause[end + 1].is_word("MOVE"));
        let rules = parse(&clause[3..end]).expect("rules");
        assert_eq!(rules[0].from.len(), 2);
    }

    #[test]
    fn rejects_malformed_clauses() {
        for clause in [
            "==A== CON ==B==",
            "==A==",
            "LEADING ==A B== BY ==C==",
            "==A== BY ==B",
        ] {
            assert!(parse(&tokens(clause)).is_err(), "{clause}");
        }
    }
}
