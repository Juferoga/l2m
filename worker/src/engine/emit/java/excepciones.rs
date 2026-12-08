use super::Java;
use crate::engine::ir::{ClassId, Expr, Handler, Stmt, Type};

pub(super) fn terminates(body: &[Stmt]) -> bool {
    body.iter().any(ends)
}

fn ends(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Return(_) | Stmt::Raise(_) | Stmt::Reraise | Stmt::Break | Stmt::Continue => true,
        Stmt::TryFinally { body, finally } => terminates(body) || terminates(finally),
        Stmt::TryExcept { body, handlers } => {
            terminates(body) && handlers.iter().all(|handler| terminates(&handler.body))
        }
        Stmt::If {
            then_body,
            else_body,
            ..
        } => !else_body.is_empty() && terminates(then_body) && terminates(else_body),
        _ => false,
    }
}

impl Java<'_> {
    pub(super) fn caught_expr(&self, class: ClassId) -> String {
        match self.caught.last() {
            Some((name, held)) if *held == class => name.clone(),
            Some((name, _)) => format!("(({}) {name})", self.names.class(class)),
            None => "null".into(),
        }
    }

    pub(super) fn guarded(&mut self, body: &[Stmt], ret: Option<&Type>) {
        for stmt in body {
            self.stmt(stmt, ret);
            if ends(stmt) {
                break;
            }
        }
    }

    pub(super) fn try_except(&mut self, body: &[Stmt], handlers: &[Handler], ret: Option<&Type>) {
        let program = self.program;
        let root = program.exception_root();
        let name = self.names.fresh("caught", self.caught.len());
        let specific = |handler: &Handler| handler.class.filter(|class| Some(*class) != root);
        self.w.open("try {");
        self.block(body, ret);
        let direct = match handlers {
            [only] => specific(only),
            _ => None,
        };
        let held = direct.or(root).unwrap_or(ClassId(0));
        let held_name = self.names.class(held).to_string();
        self.w
            .close_open(format!("}} catch ({held_name} {name}) {{"));
        self.caught.push((name.clone(), held));
        if direct.is_some() || handlers.len() == 1 && specific(&handlers[0]).is_none() {
            self.block(&handlers[0].body, ret);
        } else {
            let mut open = false;
            let mut closed = false;
            for handler in handlers {
                match specific(handler) {
                    Some(class) => {
                        let class_name = self.names.class(class).to_string();
                        let cond = format!("{name} instanceof {class_name}");
                        if open {
                            self.w.close_open(format!("}} else if ({cond}) {{"));
                        } else {
                            self.w.open(format!("if ({cond}) {{"));
                            open = true;
                        }
                        self.block(&handler.body, ret);
                    }
                    None => {
                        if open {
                            self.w.close_open("} else {");
                            self.block(&handler.body, ret);
                            self.w.close("}");
                        } else {
                            self.block(&handler.body, ret);
                        }
                        closed = true;
                        break;
                    }
                }
            }
            if !closed {
                if open {
                    self.w.close_open("} else {");
                    self.w.line(format!("throw {name};"));
                    self.w.close("}");
                } else {
                    self.w.line(format!("throw {name};"));
                }
            }
        }
        self.caught.pop();
        self.w.close("}");
    }

    pub(super) fn try_finally(&mut self, body: &[Stmt], finally: &[Stmt], ret: Option<&Type>) {
        self.w.open("try {");
        self.block(body, ret);
        self.w.close_open("} finally {");
        self.block(finally, ret);
        self.w.close("}");
    }

    pub(super) fn raise(&mut self, value: &Expr) {
        let code = self.expr(value).print();
        self.w.line(format!("throw {code};"));
    }

    pub(super) fn reraise(&mut self) {
        let name = self
            .caught
            .last()
            .map(|(name, _)| name.clone())
            .unwrap_or_default();
        self.w.line(format!("throw {name};"));
    }
}
