use super::{Helper, Rust};
use crate::engine::emit::Writer;
use crate::engine::emit::code::{atom, method};
use crate::engine::emit::excepciones::{BREAK, Closure, FlowEmit, RETURN};
use crate::engine::ir::{ClassId, Expr, Handler, Round, Stmt, Type};

impl Rust<'_> {
    pub(super) fn exception_helpers(&self) -> String {
        let root = self
            .program
            .exception_root()
            .map(|root| self.names.class(root).to_string())
            .unwrap_or_default();
        format!(
            "struct DelphiThrown(u64);

thread_local! {{
    static DELPHI_THROWN: std::cell::RefCell<(u64, std::collections::HashMap<u64, Option<std::rc::Rc<std::cell::RefCell<{root}>>>>)> = std::cell::RefCell::new((0, std::collections::HashMap::new()));
}}

fn delphi_raise(object: Option<std::rc::Rc<std::cell::RefCell<{root}>>>) -> ! {{
    let id = DELPHI_THROWN.with(|slot| {{
        let mut slot = slot.borrow_mut();
        slot.0 += 1;
        let id = slot.0;
        slot.1.insert(id, object);
        id
    }});
    std::panic::resume_unwind(Box::new(DelphiThrown(id)))
}}

fn delphi_catch(payload: Box<dyn std::any::Any + Send>) -> Option<std::rc::Rc<std::cell::RefCell<{root}>>> {{
    match payload.downcast::<DelphiThrown>() {{
        Ok(mark) => DELPHI_THROWN
            .with(|slot| slot.borrow_mut().1.remove(&mark.0))
            .flatten(),
        Err(other) => std::panic::resume_unwind(other),
    }}
}}"
        )
    }

    fn allow_flow(&mut self) {
        if self.program.exception_root().is_some() {
            self.helpers.insert(Helper::Exceptions);
        }
        self.allows.insert("unused_variables");
        self.allows.insert("unused_assignments");
        self.allows.insert("unused_mut");
        self.allows.insert("unreachable_code");
        self.allows.insert("dead_code");
    }

    fn escaping(&self) -> bool {
        self.closures
            .last()
            .is_some_and(|closure| closure.base == self.loops.len())
    }

    pub(super) fn in_closure(&self) -> bool {
        !self.closures.is_empty()
    }

    pub(super) fn leave(&mut self, value: Option<&Expr>) {
        let Some(top) = self.closures.last().cloned() else {
            return;
        };
        if let (Some(value), Some(var), Some(ty)) = (value, &top.ret, self.ret.clone()) {
            let code = self.store(value, &ty, Round::Truncate).print();
            self.w.line(format!("{var} = Some({code});"));
        }
        self.jump_out(RETURN);
    }

    pub(super) fn leave_loop(&mut self, kind: u8) -> bool {
        if self.escaping() {
            self.jump_out(kind);
            return true;
        }
        false
    }

    fn declare(&mut self, body: &[Stmt]) -> (Option<String>, Option<String>) {
        let (flow, ret) = self.plan(body);
        if let Some(flow) = &flow {
            self.w.line(format!("let mut {flow} = 0u8;"));
        }
        ret.map(|(name, ty)| {
            let type_name = self.rust_type(&ty);
            self.w
                .line(format!("let mut {name}: Option<{type_name}> = None;"));
            name
        })
        .map_or((flow.clone(), None), |name| (flow, Some(name)))
    }

    fn guarded(&mut self, body: &[Stmt], flow: &Option<String>, ret: &Option<String>) {
        let result = self.fresh("resultado");
        self.w.open(format!(
            "let {result} = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> () {{"
        ));
        self.closures.push(Closure {
            flow: flow.clone(),
            ret: ret.clone(),
            base: self.loops.len(),
        });
        self.block(body);
        self.closures.pop();
        self.w.close("}));");
        self.results.push(result);
    }

    fn condition(&self, class: ClassId, name: &str) -> Option<String> {
        let program = self.program;
        let root = program.exception_root()?;
        if class == root {
            return None;
        }
        let members = self.members_of(root);
        let tag = self.tag_name(&members);
        let kind = format!("{}Kind", self.names.class(root));
        let family: Vec<String> = program
            .exception_family(class)
            .into_iter()
            .map(|member| format!("{kind}::{}", self.names.class(member)))
            .collect();
        Some(format!(
            "{name}.as_ref().is_some_and(|object| matches!(object.borrow().{tag}, {}))",
            family.join(" | ")
        ))
    }

    pub(super) fn try_except(&mut self, body: &[Stmt], handlers: &[Handler]) {
        self.allow_flow();
        self.w.open("{");
        let (flow, ret) = self.declare(body);
        self.guarded(body, &flow, &ret);
        let result = self.results.pop().unwrap_or_default();
        let payload = self.fresh("carga");
        let name = self.fresh("capturada");
        self.w.open(format!("if let Err({payload}) = {result} {{"));
        self.w
            .line(format!("let {name} = delphi_catch({payload});"));
        self.caught.push(name.clone());
        let mut open = false;
        let mut closed = false;
        for handler in handlers {
            let cond = handler.class.and_then(|class| self.condition(class, &name));
            match cond {
                Some(cond) => {
                    if open {
                        self.w.close_open(format!("}} else if {cond} {{"));
                    } else {
                        self.w.open(format!("if {cond} {{"));
                        open = true;
                    }
                    self.block(&handler.body);
                }
                None => {
                    if open {
                        self.w.close_open("} else {");
                        self.block(&handler.body);
                        self.w.close("}");
                    } else {
                        self.w.open("{");
                        self.block(&handler.body);
                        self.w.close("}");
                    }
                    closed = true;
                    break;
                }
            }
        }
        if !closed {
            if open {
                self.w.close_open("} else {");
                self.w.line(format!("delphi_raise({name});"));
                self.w.close("}");
            } else {
                self.w.line(format!("delphi_raise({name});"));
            }
        }
        self.caught.pop();
        self.w.close("}");
        self.dispatch(body, &flow, &ret);
        self.w.close("}");
    }

    pub(super) fn try_finally(&mut self, body: &[Stmt], finally: &[Stmt]) {
        self.allow_flow();
        self.w.open("{");
        let (flow, ret) = self.declare(body);
        self.guarded(body, &flow, &ret);
        let result = self.results.pop().unwrap_or_default();
        self.block(finally);
        let payload = self.fresh("carga");
        self.w.open(format!("if let Err({payload}) = {result} {{"));
        self.w
            .line(format!("std::panic::resume_unwind({payload});"));
        self.w.close("}");
        self.dispatch(body, &flow, &ret);
        self.w.close("}");
    }

    pub(super) fn raise(&mut self, value: &Expr) {
        self.allow_flow();
        let code = self.expr(value).print();
        self.w.line(format!("delphi_raise({code});"));
    }

    pub(super) fn reraise(&mut self) {
        self.allow_flow();
        let name = self.caught.last().cloned().unwrap_or_default();
        self.w.line(format!("delphi_raise({name});"));
    }

    pub(super) fn caught_code(&self) -> crate::engine::emit::code::Code {
        let name = self.caught.last().cloned().unwrap_or_default();
        method(atom(name), "clone", Vec::new())
    }
}

impl FlowEmit for Rust<'_> {
    const END: &'static str = ";";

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
        format!("return {ret}.unwrap();")
    }

    fn exit_loop(&mut self, kind: u8) {
        self.stmt(&if kind == BREAK {
            Stmt::Break
        } else {
            Stmt::Continue
        });
    }
}
