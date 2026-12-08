use super::Node;
use crate::engine::emit::comun::Lowered;
use crate::engine::ir::{Expr, Handler, Stmt};

impl Node<'_> {
    pub(super) fn caught_name(&self) -> String {
        self.caught
            .last()
            .cloned()
            .unwrap_or_else(|| "caught".into())
    }

    pub(super) fn try_except(&mut self, body: &[Stmt], handlers: &[Handler]) {
        let program = self.program;
        let root = program.exception_root();
        let name = self.names.fresh("caught", self.caught.len());
        self.w.open("try {");
        self.block(body);
        self.w.close_open(format!("}} catch ({name}) {{"));
        self.caught.push(name.clone());
        let mut open = false;
        for handler in handlers {
            let class = handler.class.or(root);
            let class_name = class
                .map(|class| self.names.class(class).to_string())
                .unwrap_or_else(|| "Error".into());
            let cond = format!("{name} instanceof {class_name}");
            if open {
                self.w.close_open(format!("}} else if ({cond}) {{"));
            } else {
                self.w.open(format!("if ({cond}) {{"));
                open = true;
            }
            self.block(&handler.body);
        }
        if open {
            self.w.close_open("} else {");
            self.w.line(format!("throw {name};"));
            self.w.close("}");
        } else {
            self.w.line(format!("throw {name};"));
        }
        self.caught.pop();
        self.w.close("}");
    }

    pub(super) fn try_finally(&mut self, body: &[Stmt], finally: &[Stmt]) {
        self.w.open("try {");
        self.block(body);
        self.w.close_open("} finally {");
        self.block(finally);
        self.w.close("}");
    }

    pub(super) fn raise(&mut self, value: &Expr) {
        let code = self.expr(value).print();
        self.w.line(format!("throw {code};"));
    }

    pub(super) fn reraise(&mut self) {
        let name = self.caught_name();
        self.w.line(format!("throw {name};"));
    }
}
