use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::engine::cobol::ast::{self, Expr, Literal, Section, Stmt, StmtKind};

fn statements(program: &ast::Program) -> Vec<&Stmt> {
    fn walk<'a>(stmts: &'a [Stmt], out: &mut Vec<&'a Stmt>) {
        for stmt in stmts {
            out.push(stmt);
            for nested in stmt.nested() {
                walk(nested, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(&program.leading, &mut out);
    for unit in &program.units {
        walk(&unit.body, &mut out);
    }
    out
}

fn words(text: &str) -> HashSet<String> {
    text.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'))
        .filter(|word| !word.is_empty())
        .map(|word| word.to_ascii_uppercase())
        .collect()
}

fn names(program: &ast::Program, name: &str) -> Option<HashSet<String>> {
    let position = program
        .items
        .iter()
        .position(|item| item.name.as_deref() == Some(name))?;
    let item = &program.items[position];
    if item.section != Section::Working
        || item.occurs.is_some()
        || item.redefines.is_some()
        || item.picture.is_none()
    {
        return None;
    }
    let mut out = HashSet::from([name.to_string()]);
    let mut level = item.level;
    for parent in program.items[..position].iter().rev() {
        if level == 1 || level == 77 {
            break;
        }
        if parent.level < level {
            if parent.occurs.is_some() || parent.redefines.is_some() {
                return None;
            }
            if let Some(parent) = &parent.name {
                out.insert(parent.clone());
            }
            level = parent.level;
        }
    }
    let redefined = program.items.iter().any(|other| {
        other
            .redefines
            .as_ref()
            .is_some_and(|target| out.contains(target))
    });
    (!redefined).then_some(out)
}

fn literal(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Lit(Literal::Str(text) | Literal::Hex(text)) => Some(text),
        _ => None,
    }
}

fn resolve(program: &ast::Program, all: &[&Stmt], name: &str) -> Option<BTreeSet<String>> {
    let watched = names(program, name)?;
    let mut values = BTreeSet::new();
    if let Some(item) = program
        .items
        .iter()
        .find(|item| item.name.as_deref() == Some(name))
    {
        match &item.value {
            Some(Literal::Str(text) | Literal::Hex(text)) => {
                values.insert(text.trim_end().to_string());
            }
            Some(_) => return None,
            None => {}
        }
    }
    for stmt in all {
        match &stmt.kind {
            StmtKind::Move {
                from,
                to,
                corresponding,
            } => {
                if !to.iter().any(|target| watched.contains(&target.name)) {
                    continue;
                }
                let value = literal(from)?;
                if *corresponding
                    || to.iter().any(|target| {
                        watched.contains(&target.name)
                            && (target.name != name || target.slice.is_some() || target.refmod)
                    })
                {
                    return None;
                }
                values.insert(value.trim_end().to_string());
            }
            StmtKind::Call(call) if call.dynamic.as_deref() == Some(name) => {
                if call.args.iter().any(|arg| {
                    matches!(arg, ast::CallArg::Name { name: arg, .. } if watched.contains(arg))
                }) {
                    return None;
                }
            }
            StmtKind::If { .. } | StmtKind::Evaluate { .. } | StmtKind::Display { .. } => {}
            _ => {
                if !words(&stmt.text).is_disjoint(&watched) {
                    return None;
                }
            }
        }
    }
    values.retain(|value| !value.is_empty());
    Some(values)
}

pub(crate) fn targets(program: &ast::Program) -> BTreeMap<String, Option<BTreeSet<String>>> {
    let all = statements(program);
    let mut out = BTreeMap::new();
    for stmt in &all {
        if let StmtKind::Call(call) = &stmt.kind
            && let Some(name) = &call.dynamic
            && !out.contains_key(name)
        {
            out.insert(name.clone(), resolve(program, &all, name));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Budget;
    use crate::engine::cobol::lexer::lex;
    use crate::engine::cobol::parser::parse;

    fn found(code: &str) -> BTreeMap<String, Option<BTreeSet<String>>> {
        let budget = Budget::unlimited();
        let tokens = lex(code, &budget).expect("lex");
        targets(&parse(&tokens, &budget).expect("parse"))
    }

    const HEAD: &str =
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. P.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n";

    #[test]
    fn literals_of_the_same_program_are_resolved() {
        let code = format!(
            "{HEAD}01 WS-P PIC X(8) VALUE \"UNO\".\n01 WS-X PIC X(8).\nPROCEDURE DIVISION.\n    CALL WS-P\n    DISPLAY WS-P\n    MOVE WS-P TO WS-X\n    IF WS-X = \"UNO\"\n        MOVE \"DOS\" TO WS-P\n    END-IF\n    CALL WS-P\n    STOP RUN.\n"
        );
        let targets = found(&code);
        let values: Vec<&str> = targets["WS-P"]
            .as_ref()
            .expect("resuelto")
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(values, ["DOS", "UNO"]);
    }

    #[test]
    fn other_writes_leave_it_unresolved() {
        for body in [
            "MOVE WS-X TO WS-P",
            "MOVE SPACES TO WS-P",
            "MOVE \"A\" TO WS-G",
            "ACCEPT WS-P",
            "STRING \"A\" DELIMITED BY SIZE INTO WS-P",
            "CALL \"OTRO\" USING WS-G",
        ] {
            let code = format!(
                "{HEAD}01 WS-G.\n   05 WS-P PIC X(8) VALUE \"UNO\".\n01 WS-X PIC X(8).\nPROCEDURE DIVISION.\n    {body}\n    CALL WS-P\n    STOP RUN.\n"
            );
            assert_eq!(found(&code)["WS-P"], None, "{body}");
        }
        let code = format!(
            "{HEAD}01 WS-P PIC X(8) VALUE \"UNO\".\n01 WS-Q REDEFINES WS-P PIC X(8).\nPROCEDURE DIVISION.\n    CALL WS-P\n    STOP RUN.\n"
        );
        assert_eq!(found(&code)["WS-P"], None);
    }
}
