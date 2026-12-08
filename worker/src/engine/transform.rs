use super::ir::{
    BinOp, Expr, Label, Part, Place, Program, Round, Stmt, Type, UnOp, VarId, count_var_uses,
    negate,
};

pub fn run(program: &mut Program) {
    let mut entry = std::mem::take(&mut program.entry);
    simplify_block(program, &mut entry);
    halts_to_returns(&mut entry);
    trim_trailing_return(&mut entry);
    program.entry = entry;
    for position in 0..program.routines.len() {
        let mut body = std::mem::take(&mut program.routines[position].body);
        simplify_block(program, &mut body);
        let routine = &program.routines[position];
        if routine.ends_program
            && let Some(last) = body.last_mut()
            && *last == Stmt::Halt
        {
            *last = Stmt::Return(None);
        }
        let folded = match routine.result {
            Some(result) => finish_function(program, &mut body, result),
            None => false,
        };
        let routine = &mut program.routines[position];
        if folded {
            let result = routine.result.take();
            routine.locals.retain(|id| Some(*id) != result);
        }
        if routine.returns.is_none() {
            trim_trailing_return(&mut body);
        }
        routine.body = body;
    }
}

fn rounds(program: &Program, target: &Type, value: &Expr) -> bool {
    let value = value.ty(program);
    match target {
        Type::Decimal(scale) => match value {
            Type::Decimal(other) => other > *scale,
            Type::Float => true,
            _ => false,
        },
        target if target.is_integral() => value.is_fractional(),
        _ => false,
    }
}

fn finish_function(program: &Program, body: &mut Vec<Stmt>, result: VarId) -> bool {
    let uses = count_var_uses(body, result);
    if let Some(Stmt::Assign {
        place: Place { var, index: None },
        value,
        round,
    }) = body.last()
        && *var == result
        && uses == 1
        && !value.mentions(result)
        && (*round == Round::Truncate || !rounds(program, &program.var(result).ty, value))
    {
        let value = value.clone();
        body.pop();
        body.push(Stmt::Return(Some(value)));
        return true;
    }
    if !matches!(body.last(), Some(Stmt::Return(_))) {
        body.push(Stmt::Return(Some(Expr::Var(result))));
    }
    false
}

fn trim_trailing_return(body: &mut Vec<Stmt>) {
    while matches!(body.last(), Some(Stmt::Return(None))) {
        body.pop();
    }
}

fn halts_to_returns(body: &mut [Stmt]) {
    for stmt in body.iter_mut() {
        if *stmt == Stmt::Halt {
            *stmt = Stmt::Return(None);
        }
        for child in stmt.children_mut() {
            halts_to_returns(child);
        }
    }
}

fn simplify_block(program: &Program, body: &mut [Stmt]) {
    for stmt in body.iter_mut() {
        simplify_stmt(program, stmt);
    }
}

fn simplify_stmt(program: &Program, stmt: &mut Stmt) {
    for child in stmt.children_mut() {
        simplify_block(program, child);
    }
    match stmt {
        Stmt::Assign { place, value, .. } => {
            if let Some(index) = place.index.take() {
                place.index = Some(Box::new(fold(program, *index)));
            }
            *value = fold(program, take(value));
        }
        Stmt::Log { parts, .. } => {
            for part in parts.iter_mut() {
                *part = fold(program, take(part));
            }
        }
        Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            *cond = fold(program, take(cond));
            if then_body.is_empty() && !else_body.is_empty() {
                *cond = negate(take(cond));
                std::mem::swap(then_body, else_body);
            }
        }
        Stmt::While { cond, .. } => *cond = fold(program, take(cond)),
        Stmt::DoUntil { until, .. } => *until = fold(program, take(until)),
        Stmt::For { from, to, .. } => {
            *from = fold(program, take(from));
            *to = fold(program, take(to));
        }
        Stmt::Times { count, .. } => *count = fold(program, take(count)),
        Stmt::Call { args, .. } => {
            for arg in args.iter_mut() {
                *arg = fold(program, take(arg));
            }
        }
        Stmt::Return(Some(value)) => *value = fold(program, take(value)),
        Stmt::Switch { subject, arms, .. } => {
            if let Some(subject) = subject {
                *subject = fold(program, take(subject));
            }
            for arm in arms.iter_mut() {
                for label in arm.labels.iter_mut() {
                    match label {
                        Label::Value(value) | Label::Cond(value) => {
                            *value = fold(program, take(value))
                        }
                        Label::Range(low, high) => {
                            *low = fold(program, take(low));
                            *high = fold(program, take(high));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn take(expr: &mut Expr) -> Expr {
    std::mem::replace(expr, Expr::Bool(false))
}

fn numeric(program: &Program, expr: &Expr) -> bool {
    !matches!(expr.ty(program), Type::Str | Type::Unknown)
}

pub fn fold(program: &Program, expr: Expr) -> Expr {
    match expr {
        Expr::Binary(op, left, right) => {
            let left = fold(program, *left);
            let right = fold(program, *right);
            fold_binary(program, op, left, right)
        }
        Expr::Unary(UnOp::Not, inner) => negate(fold(program, *inner)),
        Expr::Unary(UnOp::Neg, inner) => match fold(program, *inner) {
            Expr::Int(value) => value
                .checked_neg()
                .map(Expr::Int)
                .unwrap_or(Expr::Unary(UnOp::Neg, Box::new(Expr::Int(value)))),
            other => Expr::Unary(UnOp::Neg, Box::new(other)),
        },
        Expr::Index(id, index) => Expr::Index(id, Box::new(fold(program, *index))),
        Expr::Call(id, args) => {
            Expr::Call(id, args.into_iter().map(|arg| fold(program, arg)).collect())
        }
        Expr::Builtin(builtin, args) => Expr::Builtin(
            builtin,
            args.into_iter().map(|arg| fold(program, arg)).collect(),
        ),
        Expr::Format(parts) => Expr::Format(
            parts
                .into_iter()
                .map(|part| match part {
                    Part::Value(expr, spec) => Part::Value(fold(program, expr), spec),
                    other => other,
                })
                .collect(),
        ),
        other => other,
    }
}

fn offset(base: Expr, delta: i64) -> Expr {
    match delta.cmp(&0) {
        std::cmp::Ordering::Equal => base,
        std::cmp::Ordering::Greater => Expr::binary(BinOp::Add, base, Expr::Int(delta)),
        std::cmp::Ordering::Less => Expr::binary(BinOp::Sub, base, Expr::Int(-delta)),
    }
}

fn fold_binary(program: &Program, op: BinOp, left: Expr, right: Expr) -> Expr {
    match (op, &left, &right) {
        (BinOp::Add, Expr::Int(a), Expr::Int(b)) => {
            if let Some(sum) = a.checked_add(*b) {
                return Expr::Int(sum);
            }
        }
        (BinOp::Sub, Expr::Int(a), Expr::Int(b)) => {
            if let Some(diff) = a.checked_sub(*b) {
                return Expr::Int(diff);
            }
        }
        (BinOp::Add | BinOp::Sub, _, Expr::Int(0)) if numeric(program, &left) => return left,
        (BinOp::Add, Expr::Int(0), _) if numeric(program, &right) => return right,
        (BinOp::Add | BinOp::Sub, Expr::Binary(inner, base, step), Expr::Int(b))
            if matches!(inner, BinOp::Add | BinOp::Sub)
                && matches!(step.as_ref(), Expr::Int(_))
                && numeric(program, base) =>
        {
            let Expr::Int(a) = step.as_ref() else {
                return Expr::binary(op, left, right);
            };
            let first = if *inner == BinOp::Add { *a } else { -*a };
            let second = if op == BinOp::Add { *b } else { -*b };
            if let Some(total) = first.checked_add(second) {
                return offset((**base).clone(), total);
            }
        }
        _ => {}
    }
    Expr::binary(op, left, right)
}
