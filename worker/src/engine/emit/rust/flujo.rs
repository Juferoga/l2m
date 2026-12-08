use std::collections::BTreeSet;

use crate::engine::emit::has_break;
use crate::engine::ir::{
    Expr, Program, ProgramKind, RoutineId, Stmt, VarId, VarKind, count_var_uses, walk_stmts,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Access {
    None,
    Ref,
    Mut,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Init {
    Unset,
    Set,
    Maybe,
    Dead,
}

fn merge(a: Init, b: Init) -> Init {
    match (a, b) {
        (Init::Dead, other) | (other, Init::Dead) => other,
        (a, b) if a == b => a,
        _ => Init::Maybe,
    }
}

struct Flow<'a> {
    program: &'a Program,
    var: VarId,
    needs_init: bool,
    needs_mut: bool,
    assigned: bool,
}

impl Flow<'_> {
    fn read(&mut self, state: Init, expr: &Expr) {
        if state != Init::Set && state != Init::Dead && expr.mentions(self.var) {
            self.needs_init = true;
        }
    }

    fn assign(&mut self, state: Init, looped: bool) -> Init {
        self.assigned = true;
        if looped || matches!(state, Init::Set | Init::Maybe) {
            self.needs_mut = true;
        }
        if state == Init::Dead {
            Init::Dead
        } else {
            Init::Set
        }
    }

    fn block(&mut self, body: &[Stmt], mut state: Init, looped: bool) -> Init {
        for stmt in body {
            state = self.stmt(stmt, state, looped);
        }
        state
    }

    fn guarded(&mut self, body: &[Stmt], state: Init) -> Init {
        let touched = count_var_uses(body, self.var) > 0;
        self.block(body, state, true);
        if touched {
            if state != Init::Set && state != Init::Dead {
                self.needs_init = true;
            }
            return if state == Init::Dead {
                Init::Dead
            } else {
                Init::Set
            };
        }
        state
    }

    fn by_ref_args(&mut self, routine: RoutineId, args: &[Expr], state: Init) {
        let target = self.program.routine(routine);
        for (position, arg) in args.iter().enumerate() {
            let by_ref = target
                .params
                .get(position)
                .is_some_and(|param| self.program.by_ref.contains(param));
            if by_ref && matches!(arg, Expr::Var(id) | Expr::Index(id, _) if *id == self.var) {
                self.needs_mut = true;
                if state != Init::Set && state != Init::Dead {
                    self.needs_init = true;
                }
            }
        }
    }

    fn read_args(&mut self, routine: RoutineId, args: &[Expr], state: Init) {
        let target = self.program.routine(routine);
        for (position, arg) in args.iter().enumerate() {
            let by_ref = target
                .params
                .get(position)
                .is_some_and(|param| self.program.by_ref.contains(param));
            if !by_ref || place_var(arg) != Some(self.var) {
                self.read(state, arg);
            }
        }
        self.by_ref_args(routine, args, state);
    }

    fn calls(&mut self, expr: &Expr, state: Init) {
        expr.walk(&mut |inner| match inner {
            Expr::Call(routine, args)
            | Expr::Method { routine, args, .. }
            | Expr::Super { routine, args }
            | Expr::New {
                ctor: Some(routine),
                args,
                ..
            } => self.by_ref_args(*routine, args, state),
            _ => {}
        });
    }

    fn stmt(&mut self, stmt: &Stmt, state: Init, looped: bool) -> Init {
        for expr in stmt.exprs() {
            self.calls(expr, state);
        }
        match stmt {
            Stmt::SetField { .. } | Stmt::SetElem { .. } => {
                for expr in stmt.exprs() {
                    self.read(state, expr);
                }
                state
            }
            Stmt::CallMethod {
                object,
                routine,
                args,
            } => {
                self.read(state, object);
                self.read_args(*routine, args, state);
                state
            }
            Stmt::CallSuper { routine, args } => {
                self.read_args(*routine, args, state);
                state
            }
            Stmt::Assign { place, value, .. } => {
                self.read(state, value);
                if let Some(idx) = &place.index {
                    self.read(state, idx);
                }
                if place.var != self.var {
                    return state;
                }
                if place.index.is_some() {
                    if state != Init::Set {
                        self.needs_init = true;
                    }
                    self.needs_mut = true;
                    return state;
                }
                self.assign(state, looped)
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                self.read(state, cond);
                let a = self.block(then_body, state, looped);
                let b = self.block(else_body, state, looped);
                merge(a, b)
            }
            Stmt::Switch { arms, default, .. } => {
                for expr in stmt.exprs() {
                    self.read(state, expr);
                }
                let mut out: Option<Init> = None;
                for arm in arms {
                    let next = self.block(&arm.body, state, looped);
                    out = Some(out.map_or(next, |acc| merge(acc, next)));
                }
                let last = match default {
                    Some(default) => self.block(default, state, looped),
                    None => state,
                };
                out.map_or(last, |acc| merge(acc, last))
            }
            Stmt::While { cond, body } => {
                self.read(state, cond);
                let after = self.block(body, state, true);
                self.read(merge(state, after), cond);
                merge(state, after)
            }
            Stmt::DoUntil { body, until } => {
                let after = self.block(body, state, true);
                self.read(after, until);
                if has_break(body) {
                    merge(state, after)
                } else {
                    after
                }
            }
            Stmt::For {
                var,
                from,
                to,
                body,
                ..
            } => {
                self.read(state, from);
                let mut state = state;
                if *var == self.var {
                    state = self.assign(state, looped);
                    self.needs_mut = true;
                }
                self.read(state, to);
                let after = self.block(body, state, true);
                merge(state, after)
            }
            Stmt::Times { count, body } => {
                self.read(state, count);
                let after = self.block(body, state, true);
                merge(state, after)
            }
            Stmt::Call { routine, args } => {
                self.read_args(*routine, args, state);
                state
            }
            Stmt::Log { .. } | Stmt::Eval(_) => {
                for expr in stmt.exprs() {
                    self.read(state, expr);
                }
                state
            }
            Stmt::Return(value) => {
                if let Some(value) = value {
                    self.read(state, value);
                }
                Init::Dead
            }
            Stmt::Halt | Stmt::Break | Stmt::Continue | Stmt::Fail(_) | Stmt::Reraise => Init::Dead,
            Stmt::Raise(value) => {
                self.read(state, value);
                Init::Dead
            }
            Stmt::TryExcept { body, handlers } => {
                let inside = self.guarded(body, state);
                let mut out = inside;
                for handler in handlers {
                    let next = self.block(&handler.body, inside, true);
                    out = merge(out, next);
                }
                out
            }
            Stmt::TryFinally { body, finally } => {
                let inside = self.guarded(body, state);
                self.block(finally, inside, looped)
            }
            Stmt::Todo(_) | Stmt::TodoAt(..) => state,
            Stmt::Sql(sql) => {
                for expr in &sql.params {
                    self.read(state, expr);
                }
                state
            }
        }
    }
}

pub(super) struct Local {
    pub(super) needs_init: bool,
    pub(super) needs_mut: bool,
}

pub(super) fn analyze_local(program: &Program, body: &[Stmt], var: VarId) -> Local {
    let mut flow = Flow {
        program,
        var,
        needs_init: false,
        needs_mut: false,
        assigned: false,
    };
    flow.block(body, Init::Unset, false);
    Local {
        needs_init: flow.needs_init,
        needs_mut: flow.needs_mut || (flow.needs_init && flow.assigned),
    }
}

fn place_var(expr: &Expr) -> Option<VarId> {
    match expr {
        Expr::Var(id) | Expr::Index(id, _) => Some(*id),
        _ => None,
    }
}

fn direct_access(program: &Program, body: &[Stmt]) -> (Access, BTreeSet<RoutineId>) {
    let mut access = Access::None;
    let mut callees = BTreeSet::new();
    let global = |id: VarId| program.var(id).kind == VarKind::Global;
    let writes_global = |routine: RoutineId, args: &[Expr]| {
        let target = program.routine(routine);
        args.iter().enumerate().any(|(position, arg)| {
            let by_ref = target
                .params
                .get(position)
                .is_some_and(|param| program.by_ref.contains(param));
            by_ref && place_var(arg).is_some_and(global)
        })
    };
    walk_stmts(body, &mut |stmt| {
        match stmt {
            Stmt::Assign { place, .. } if global(place.var) => access = Access::Mut,
            Stmt::Sql(_) => access = Access::Mut,
            Stmt::For { var, .. } if global(*var) => access = Access::Mut,
            Stmt::Call { routine, args } => {
                callees.insert(*routine);
                if writes_global(*routine, args) {
                    access = Access::Mut;
                }
            }
            Stmt::CallMethod { routine, args, .. } | Stmt::CallSuper { routine, args }
                if writes_global(*routine, args) =>
            {
                access = Access::Mut;
            }
            _ => {}
        }
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| match inner {
                Expr::Var(id) | Expr::Index(id, _) if global(*id) => {
                    access = access.max(Access::Ref);
                }
                Expr::Call(routine, args) => {
                    callees.insert(*routine);
                    if writes_global(*routine, args) {
                        access = Access::Mut;
                    }
                }
                Expr::Method { routine, args, .. }
                | Expr::Super { routine, args }
                | Expr::New {
                    ctor: Some(routine),
                    args,
                    ..
                } if writes_global(*routine, args) => access = Access::Mut,
                _ => {}
            });
        }
    });
    (access, callees)
}

pub(super) fn routine_access(program: &Program) -> Vec<Access> {
    let direct: Vec<(Access, BTreeSet<RoutineId>)> = program
        .routines
        .iter()
        .map(|routine| direct_access(program, &routine.body))
        .collect();
    let mut access: Vec<Access> = direct.iter().map(|(access, _)| *access).collect();
    for (position, routine) in program.routines.iter().enumerate() {
        let id = RoutineId(position);
        if program.link.is_extern(id)
            || (program.link.active() && program.kind == ProgramKind::Library && routine.public)
        {
            access[position] = Access::Mut;
        }
    }
    loop {
        let mut changed = false;
        for (position, (_, callees)) in direct.iter().enumerate() {
            for callee in callees {
                let inherited = access[callee.0];
                if inherited > access[position] {
                    access[position] = inherited;
                    changed = true;
                }
            }
        }
        if !changed {
            return access;
        }
    }
}

pub(super) fn uses_this(body: &[Stmt]) -> bool {
    let mut found = false;
    walk_stmts(body, &mut |stmt| {
        if matches!(stmt, Stmt::CallSuper { .. }) {
            found = true;
        }
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| {
                if matches!(inner, Expr::SelfRef(_) | Expr::Super { .. }) {
                    found = true;
                }
            });
        }
    });
    found
}

fn diverges(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Return(_)
        | Stmt::Halt
        | Stmt::Break
        | Stmt::Continue
        | Stmt::Fail(_)
        | Stmt::Raise(_)
        | Stmt::Reraise => true,
        Stmt::If {
            then_body,
            else_body,
            ..
        } => {
            !else_body.is_empty()
                && then_body.iter().any(diverges)
                && else_body.iter().any(diverges)
        }
        Stmt::Switch { arms, default, .. } => {
            default
                .as_ref()
                .is_some_and(|body| body.iter().any(diverges))
                && arms.iter().all(|arm| arm.body.iter().any(diverges))
        }
        _ => false,
    }
}

pub(super) fn unreachable(body: &[Stmt]) -> bool {
    let mut found = false;
    let mut check = |block: &[Stmt]| {
        if let Some((_, rest)) = block.split_last()
            && rest.iter().any(diverges)
        {
            found = true;
        }
    };
    check(body);
    walk_stmts(body, &mut |stmt| {
        for child in stmt.children() {
            check(child);
        }
    });
    found
}
