use super::Go;
use crate::engine::emit::Writer;
use crate::engine::emit::code::{atom, call};
use crate::engine::emit::comun::Lowered;
use crate::engine::emit::excepciones::{BREAK, CONTINUE, Closure, FlowEmit, RETURN};
use crate::engine::ir::{ClassId, Expr, Handler, Round, Stmt, Type};

impl Go<'_> {
    pub(super) fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::TryExcept { body, handlers } => self.try_except(body, handlers),
            Stmt::TryFinally { body, finally } => self.try_finally(body, finally),
            Stmt::Raise(value) => {
                let code = self.expr(value).print_go();
                self.w.line(format!("panic({code})"));
            }
            Stmt::Reraise => {
                let name = self.caught.last().cloned().unwrap_or_default();
                self.w.line(format!("panic({name})"));
            }
            Stmt::Return(value) if !self.closures.is_empty() => self.leave(value.as_ref()),
            Stmt::Break if self.escaping() => self.jump_out(BREAK),
            Stmt::Continue if self.escaping() => self.jump_out(CONTINUE),
            Stmt::While { .. } | Stmt::DoUntil { .. } | Stmt::For { .. } | Stmt::Times { .. } => {
                self.loops += 1;
                self.stmt_inner(stmt);
                self.loops -= 1;
            }
            _ => self.stmt_inner(stmt),
        }
    }

    fn escaping(&self) -> bool {
        self.closures
            .last()
            .is_some_and(|closure| closure.base == self.loops)
    }

    fn leave(&mut self, value: Option<&Expr>) {
        let top = self.closures.last().cloned();
        let Some(top) = top else {
            return;
        };
        if let (Some(value), Some(var), Some(ty)) = (value, &top.ret, self.ret.clone()) {
            let code = self.coerce(value, &ty, Round::Truncate).print_go();
            self.w.line(format!("{var} = {code}"));
        }
        self.jump_out(RETURN);
    }

    fn closure(&mut self, body: &[Stmt], flow: &Option<String>, ret: &Option<String>) {
        self.closures.push(Closure {
            flow: flow.clone(),
            ret: ret.clone(),
            base: self.loops,
        });
        self.block(body);
        self.closures.pop();
    }

    fn declare(&mut self, body: &[Stmt]) -> (Option<String>, Option<String>) {
        let (flow, ret) = self.plan(body);
        if let Some(flow) = &flow {
            self.w.line(format!("var {flow} int"));
        }
        let ret = ret.map(|(name, ty)| {
            let type_name = self.type_name(&ty);
            self.w.line(format!("var {name} {type_name}"));
            name
        });
        (flow, ret)
    }

    fn try_except(&mut self, body: &[Stmt], handlers: &[Handler]) {
        let program = self.program;
        let root = program.exception_root();
        self.w.open("{");
        let (flow, ret) = self.declare(body);
        let name = self.fresh("capturada");
        self.w.line(format!("var {name} any"));
        self.w.open("func() {");
        self.w.open("defer func() {");
        self.w.open("if recovered := recover(); recovered != nil {");
        self.w.line(format!("{name} = recovered"));
        self.w.close("}");
        self.w.close("}()");
        self.closure(body, &flow, &ret);
        self.w.close("}()");
        self.w.open(format!("if {name} != nil {{"));
        self.caught.push(name.clone());
        let mut open = false;
        let mut closed = false;
        for handler in handlers {
            let class = handler.class.or(root);
            let Some(class) = class else {
                continue;
            };
            let helper = self.catcher(class);
            let cond = format!("{helper}({name}) != nil");
            if open {
                self.w.close_open(format!("}} else if {cond} {{"));
            } else {
                self.w.open(format!("if {cond} {{"));
                open = true;
            }
            self.block(&handler.body);
            if Some(class) == root {
                closed = true;
                break;
            }
        }
        if open {
            if !closed {
                self.w.close_open("} else {");
                self.w.line(format!("panic({name})"));
            }
            self.w.close("}");
        } else {
            self.w.line(format!("panic({name})"));
        }
        self.caught.pop();
        self.w.close("}");
        self.dispatch(body, &flow, &ret);
        self.w.close("}");
    }

    fn try_finally(&mut self, body: &[Stmt], finally: &[Stmt]) {
        self.w.open("{");
        let (flow, ret) = self.declare(body);
        let pending = self.fresh("pendiente");
        self.w.line(format!("var {pending} any"));
        self.w.open("func() {");
        self.w
            .line(format!("defer func() {{ {pending} = recover() }}()"));
        self.closure(body, &flow, &ret);
        self.w.close("}()");
        self.block(finally);
        self.w.open(format!("if {pending} != nil {{"));
        self.w.line(format!("panic({pending})"));
        self.w.close("}");
        self.dispatch(body, &flow, &ret);
        self.w.close("}");
    }

    pub(super) fn catcher(&mut self, class: ClassId) -> String {
        self.catchers.insert(class.0);
        self.names
            .fresh(&format!("as{}Caught", self.names.class(class)), 0)
    }

    pub(super) fn caught_expr(&mut self, class: ClassId) -> crate::engine::emit::code::Code {
        let helper = self.catcher(class);
        let name = self.caught.last().cloned().unwrap_or_default();
        call(helper, vec![atom(name)])
    }

    pub(super) fn exception_support(&mut self) {
        let program = self.program;
        let classes: Vec<usize> = self.catchers.iter().copied().collect();
        for target in classes {
            let class = ClassId(target);
            let helper = self.catcher(class);
            let type_name = self.names.class(class).to_string();
            self.w.blank();
            self.w
                .open(format!("func {helper}(thrown any) *{type_name} {{"));
            self.w.line("switch value := thrown.(type) {");
            for member in program.exception_family(class) {
                let member_name = self.names.class(member).to_string();
                self.w.line(format!("case *{member_name}:"));
                self.w.indent();
                if member == class {
                    self.w.line("return value");
                } else {
                    self.w.line(format!("return &value.{type_name}"));
                }
                self.w.dedent();
            }
            self.w.line("}");
            self.w.line("return nil");
            self.w.close("}");
        }
    }
}

impl FlowEmit for Go<'_> {
    const END: &'static str = "";

    fn writer(&mut self) -> &mut Writer {
        &mut self.w
    }

    fn closures(&self) -> &[Closure] {
        &self.closures
    }

    fn fresh(&mut self, base: &str) -> String {
        self.tries += 1;
        self.names.fresh(base, self.tries)
    }

    fn result_type(&self) -> Option<Type> {
        self.ret.clone()
    }

    fn return_of(ret: &str) -> String {
        format!("return {ret}")
    }

    fn exit_loop(&mut self, kind: u8) {
        if self.escaping() {
            self.jump_out(kind);
        } else {
            self.w
                .line(if kind == BREAK { "break" } else { "continue" });
        }
    }
}
