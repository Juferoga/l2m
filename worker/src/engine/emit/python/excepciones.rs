use super::Python;
use crate::engine::ir::{Expr, Handler, Stmt};

impl Python<'_> {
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
        let class_name = |this: &Self, handler: &Handler| {
            handler
                .class
                .filter(|class| Some(*class) != root)
                .map(|class| this.names.class(class).to_string())
        };
        self.w.open("try:");
        self.block(body, true);
        self.w.dedent();
        let base = root
            .map(|root| self.names.class(root).to_string())
            .unwrap_or_else(|| "Exception".into());
        self.w.open(format!("except {base} as {name}:"));
        self.caught.push(name.clone());
        let mut open = false;
        let mut closed = false;
        for (position, handler) in handlers.iter().enumerate() {
            match class_name(self, handler) {
                Some(class) => {
                    let head = if position == 0 { "if" } else { "elif" };
                    self.w.open(format!("{head} isinstance({name}, {class}):"));
                    self.block(&handler.body, true);
                    self.w.dedent();
                    open = true;
                }
                None => {
                    if open {
                        self.w.open("else:");
                        self.block(&handler.body, true);
                        self.w.dedent();
                    } else {
                        self.block(&handler.body, true);
                    }
                    closed = true;
                    break;
                }
            }
        }
        if !closed {
            if open {
                self.w.open("else:");
                self.w.line(format!("raise {name}"));
                self.w.dedent();
            } else {
                self.w.line(format!("raise {name}"));
            }
        }
        self.caught.pop();
        self.w.dedent();
    }

    pub(super) fn try_finally(&mut self, body: &[Stmt], finally: &[Stmt]) {
        self.w.open("try:");
        self.block(body, true);
        self.w.dedent();
        self.w.open("finally:");
        self.block(finally, true);
        self.w.dedent();
    }

    pub(super) fn raise(&mut self, value: &Expr) {
        let code = self.expr(value).print();
        self.w.line(format!("raise {code}"));
    }

    pub(super) fn reraise(&mut self) {
        let name = self.caught_name();
        self.w.line(format!("raise {name}"));
    }
}
