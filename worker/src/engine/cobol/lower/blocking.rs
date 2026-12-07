//! Pendientes bloqueantes: los TODO que cambian el flujo de control.
//!
//! Un pendiente informativo deja una sentencia sin traducir, pero el resto del
//! programa sigue el mismo camino que el original. Uno bloqueante no: un IF de
//! guarda con EXIT PARAGRAPH que queda como TODO deja pasar datos que el
//! original descartaba, y un ciclo cuyo único avance quedó en un TODO no
//! termina. Este módulo los detecta y los marca en el reporte.

use std::collections::{BTreeSet, HashMap};

use super::Sym;
use crate::engine::cobol::ast::{self, ExitKind, StmtKind};
use crate::engine::ir::{Expr, Program, RoutineId, Stmt, VarId};
use crate::engine::rules::Tracker;

pub(super) const FLOW_REASON: &str =
    "sin traducirlo, el código generado no corta el flujo como el original";

pub(super) const UNKNOWN_REASON: &str = "una división o declaración que no se reconoce puede cambiar los datos o el flujo del programa, así que el código generado no es confiable hasta revisarla";

pub(super) const LOOP_REASON: &str = "es el único avance del ciclo que lo contiene; sin traducirlo, el ciclo no termina o no repite como el original";

/// La primera sentencia que corta el flujo dentro de `stmt` (ella incluida),
/// con el nombre COBOL que se muestra en el reporte.
pub(super) fn control_flow(stmt: &ast::Stmt) -> Option<&'static str> {
    find(stmt, false)
}

fn find(stmt: &ast::Stmt, in_perform: bool) -> Option<&'static str> {
    let own = match &stmt.kind {
        StmtKind::GoTo => Some("GO TO"),
        StmtKind::Stop => Some(if first_word(&stmt.text) == "GOBACK" {
            "GOBACK"
        } else {
            "STOP RUN"
        }),
        StmtKind::Exit(kind) => match kind {
            ExitKind::Paragraph => Some("EXIT PARAGRAPH"),
            ExitKind::Section => Some("EXIT SECTION"),
            ExitKind::Program => Some("EXIT PROGRAM"),
            // EXIT PERFORM dentro de un PERFORM en línea que también quedó en
            // el TODO solo sale de ese PERFORM.
            ExitKind::Perform | ExitKind::Cycle if !in_perform => Some("EXIT PERFORM"),
            _ => None,
        },
        StmtKind::Unsupported(_) => scan(&stmt.text),
        _ => None,
    };
    if own.is_some() {
        return own;
    }
    let in_perform = in_perform || matches!(stmt.kind, StmtKind::Perform { .. });
    stmt.nested()
        .into_iter()
        .flatten()
        .find_map(|inner| find(inner, in_perform))
}

fn first_word(text: &str) -> String {
    text.split_whitespace()
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_uppercase()
}

/// Busca un salto en el texto de una sentencia que no se pudo analizar,
/// sin mirar dentro de los literales.
fn scan(text: &str) -> Option<&'static str> {
    let mut plain = String::with_capacity(text.len());
    let mut quote = None;
    for ch in text.chars() {
        match quote {
            Some(open) if ch == open => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => {
                quote = Some(ch);
                plain.push(' ');
            }
            None => plain.push(ch.to_ascii_uppercase()),
        }
    }
    let words: Vec<&str> = plain
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '-'))
        .filter(|word| !word.is_empty())
        .collect();
    for (position, word) in words.iter().enumerate() {
        let next = words.get(position + 1).copied().unwrap_or("");
        let found = match (*word, next) {
            ("GO", _) => Some("GO TO"),
            ("GOBACK", _) => Some("GOBACK"),
            ("STOP", "RUN") => Some("STOP RUN"),
            ("EXIT", "PARAGRAPH") => Some("EXIT PARAGRAPH"),
            ("EXIT", "SECTION") => Some("EXIT SECTION"),
            ("EXIT", "PROGRAM") => Some("EXIT PROGRAM"),
            ("EXIT", "PERFORM") => Some("EXIT PERFORM"),
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Marca como bloqueantes los TODO que eran el único avance de un ciclo
/// `PERFORM UNTIL`: dentro del ciclo (o de los párrafos que invoca) nada
/// traducido cambia las variables de la condición ni sale de él.
pub(super) fn loops(program: &Program, syms: &HashMap<String, Sym>, tracker: &mut Tracker) {
    let mut bodies: Vec<&[Stmt]> = vec![&program.entry];
    bodies.extend(
        program
            .routines
            .iter()
            .map(|routine| routine.body.as_slice()),
    );
    let mut marks = BTreeSet::new();
    for body in bodies {
        visit(program, syms, body, &mut marks);
    }
    for (code, line) in marks {
        tracker.escalate(code, line, LOOP_REASON);
    }
}

fn visit(
    program: &Program,
    syms: &HashMap<String, Sym>,
    stmts: &[Stmt],
    marks: &mut BTreeSet<(&'static str, usize)>,
) {
    for stmt in stmts {
        match stmt {
            Stmt::While { cond, body } | Stmt::DoUntil { body, until: cond } => {
                check(program, syms, cond, body, marks);
            }
            _ => {}
        }
        for child in stmt.children() {
            visit(program, syms, child, marks);
        }
    }
}

fn check(
    program: &Program,
    syms: &HashMap<String, Sym>,
    cond: &Expr,
    body: &[Stmt],
    marks: &mut BTreeSet<(&'static str, usize)>,
) {
    let mut vars = BTreeSet::new();
    cond.walk(&mut |expr| match expr {
        Expr::Var(var) | Expr::Index(var, _) | Expr::Field(_, var) => {
            vars.insert(*var);
        }
        _ => {}
    });
    if vars.is_empty() {
        return;
    }
    let mut walk = Walk {
        program,
        vars: &vars,
        seen: BTreeSet::new(),
        advances: false,
        todos: Vec::new(),
    };
    walk.block(body, 0, true);
    if walk.advances || walk.todos.is_empty() {
        return;
    }
    let mut names: Vec<String> = vars
        .iter()
        .map(|var| program.var(*var).display.to_ascii_uppercase())
        .collect();
    for (name, sym) in syms {
        if let Sym::Cond { parent, .. } = sym
            && names.contains(&parent.to_ascii_uppercase())
        {
            names.push(name.to_ascii_uppercase());
        }
    }
    let named: Vec<(&'static str, usize)> = walk
        .todos
        .iter()
        .filter(|(_, _, text)| {
            let text = text.to_ascii_uppercase();
            names.iter().any(|name| mentions(&text, name))
        })
        .map(|(code, line, _)| (*code, *line))
        .collect();
    if named.is_empty() {
        marks.extend(walk.todos.iter().map(|(code, line, _)| (*code, *line)));
    } else {
        marks.extend(named);
    }
}

/// `name` aparece como palabra COBOL completa en `text`.
fn mentions(text: &str, name: &str) -> bool {
    let word = |ch: char| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_';
    text.match_indices(name).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + name.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

struct Walk<'a> {
    program: &'a Program,
    vars: &'a BTreeSet<VarId>,
    seen: BTreeSet<RoutineId>,
    /// Algo traducido cambia la condición o sale del ciclo.
    advances: bool,
    todos: Vec<(&'static str, usize, &'a str)>,
}

impl<'a> Walk<'a> {
    fn touches(&self, args: &[Expr]) -> bool {
        args.iter()
            .any(|arg| self.vars.iter().any(|var| arg.mentions(*var)))
    }

    /// `depth` cuenta los ciclos anidados (un `break` solo sale del más
    /// interno); `direct` es falso dentro de un párrafo invocado, donde un
    /// `return` vuelve al ciclo en vez de salir de él.
    fn block(&mut self, stmts: &'a [Stmt], depth: usize, direct: bool) {
        for stmt in stmts {
            if self.advances {
                return;
            }
            match stmt {
                Stmt::Assign { place, value, .. } => {
                    if self.vars.contains(&place.var) {
                        self.advances = true;
                    }
                    let mut calls = Vec::new();
                    value.walk(&mut |expr| match expr {
                        Expr::Call(routine, args) => calls.push((Some(*routine), args)),
                        Expr::Method { args, .. } | Expr::Super { args, .. } => {
                            calls.push((None, args))
                        }
                        _ => {}
                    });
                    for (routine, args) in calls {
                        if self.touches(args) {
                            self.advances = true;
                        }
                        if let Some(routine) = routine {
                            self.call(routine);
                        }
                    }
                }
                Stmt::SetField { field, .. } => {
                    if self.vars.contains(field) {
                        self.advances = true;
                    }
                }
                Stmt::For { var, .. } => {
                    if self.vars.contains(var) {
                        self.advances = true;
                    }
                }
                Stmt::Sql(sql) => {
                    if sql
                        .places()
                        .iter()
                        .any(|place| self.vars.contains(&place.var))
                    {
                        self.advances = true;
                    }
                }
                Stmt::Call { routine, args } => {
                    if self.touches(args) {
                        self.advances = true;
                    }
                    self.call(*routine);
                }
                Stmt::CallMethod { args, .. } | Stmt::CallSuper { args, .. } => {
                    if self.touches(args) {
                        self.advances = true;
                    }
                }
                Stmt::Halt | Stmt::Fail(_) => self.advances = true,
                Stmt::Break if depth == 0 => self.advances = true,
                Stmt::Return(_) if direct => self.advances = true,
                Stmt::TodoAt(todo, line) => self.todos.push((todo.code, *line, todo.text.as_str())),
                _ => {}
            }
            let nested = matches!(
                stmt,
                Stmt::While { .. } | Stmt::DoUntil { .. } | Stmt::For { .. } | Stmt::Times { .. }
            );
            for child in stmt.children() {
                self.block(child, depth + usize::from(nested), direct);
            }
        }
    }

    fn call(&mut self, routine: RoutineId) {
        if routine.0 >= self.program.routines.len() || !self.seen.insert(routine) {
            return;
        }
        let program: &'a Program = self.program;
        self.block(&program.routine(routine).body, 0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_jumps_outside_literals() {
        assert_eq!(scan("IF X = 1 GO TO FIN"), Some("GO TO"));
        assert_eq!(scan("IF X = 1 EXIT PARAGRAPH"), Some("EXIT PARAGRAPH"));
        assert_eq!(scan("DISPLAY \"STOP RUN\""), None);
        assert_eq!(scan("MOVE 'GO TO' TO WS-TEXTO"), None);
        assert_eq!(scan("ACCEPT WS-GOAL"), None);
    }

    #[test]
    fn matches_whole_cobol_words() {
        assert!(mentions(
            "READ ARCHIVO AT END MOVE \"S\" TO WS-FIN",
            "WS-FIN"
        ));
        assert!(!mentions("MOVE 1 TO WS-FIN-2", "WS-FIN"));
        assert!(!mentions("MOVE 1 TO XWS-FIN", "WS-FIN"));
    }
}
