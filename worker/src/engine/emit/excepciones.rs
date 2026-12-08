use crate::engine::ir::Stmt;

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
