use super::Writer;
use crate::engine::ir::{Stmt, Type};

#[derive(Clone)]
pub(crate) struct Closure {
    pub(crate) flow: Option<String>,
    pub(crate) ret: Option<String>,
    pub(crate) base: usize,
}

pub(crate) const RETURN: u8 = 1;
pub(crate) const BREAK: u8 = 2;
pub(crate) const CONTINUE: u8 = 3;

pub(crate) trait FlowEmit {
    const END: &'static str;
    fn writer(&mut self) -> &mut Writer;
    fn closures(&self) -> &[Closure];
    fn fresh(&mut self, base: &str) -> String;
    fn result_type(&self) -> Option<Type>;
    fn return_of(ret: &str) -> String;
    fn exit_loop(&mut self, kind: u8);

    fn jump_out(&mut self, kind: u8) {
        if let Some(flow) = self.closures().last().and_then(|top| top.flow.clone()) {
            let end = Self::END;
            self.writer().line(format!("{flow} = {kind}{end}"));
            self.writer().line(format!("return{end}"));
        }
    }

    fn plan(&mut self, body: &[Stmt]) -> (Option<String>, Option<(String, Type)>) {
        let found = escapes(body);
        let flow = found.any().then(|| self.fresh("flujo"));
        let ret = match (found.ret, self.result_type()) {
            (true, Some(ty)) => Some((self.fresh("retorno"), ty)),
            _ => None,
        };
        (flow, ret)
    }

    fn dispatch(&mut self, body: &[Stmt], flow: &Option<String>, ret: &Option<String>) {
        let Some(flow) = flow else {
            return;
        };
        let found = escapes(body);
        let end = Self::END;
        if found.ret {
            self.writer().open(format!("if {flow} == {RETURN} {{"));
            if self.closures().is_empty() {
                let line = match ret {
                    Some(ret) => Self::return_of(ret),
                    None => format!("return{end}"),
                };
                self.writer().line(line);
            } else {
                let target = self.closures().last().and_then(|top| top.ret.clone());
                if let (Some(ret), Some(target)) = (ret, target) {
                    self.writer().line(format!("{target} = {ret}{end}"));
                }
                self.jump_out(RETURN);
            }
            self.writer().close("}");
        }
        for (hit, kind) in [(found.brk, BREAK), (found.cont, CONTINUE)] {
            if hit {
                self.writer().open(format!("if {flow} == {kind} {{"));
                self.exit_loop(kind);
                self.writer().close("}");
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Escapes {
    pub ret: bool,
    pub brk: bool,
    pub cont: bool,
}

impl Escapes {
    pub fn any(self) -> bool {
        self.ret || self.brk || self.cont
    }
}

pub fn escapes(body: &[Stmt]) -> Escapes {
    let mut found = Escapes::default();
    scan(body, false, &mut found);
    found
}

fn scan(body: &[Stmt], looped: bool, found: &mut Escapes) {
    for stmt in body {
        match stmt {
            Stmt::Return(_) => found.ret = true,
            Stmt::Break if !looped => found.brk = true,
            Stmt::Continue if !looped => found.cont = true,
            Stmt::While { .. } | Stmt::DoUntil { .. } | Stmt::For { .. } | Stmt::Times { .. } => {
                for child in stmt.children() {
                    scan(child, true, found);
                }
            }
            other => {
                for child in other.children() {
                    scan(child, looped, found);
                }
            }
        }
    }
}
