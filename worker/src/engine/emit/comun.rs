use super::code::{Assoc, Code, atom, bin, call, index, method, un};
use super::{
    Names, SqlSyntax, Writer, counted_for, indexed, quote, sql_outcome, storage_args,
    storage_digits, storage_mode, storage_name, storage_view, substr_bounds, write_sql_outcome,
    write_todo,
};
use crate::engine::ir::{
    Builtin, Expr, Picture, Place, Program, Round, Sql, Stmt, StorageView, Type, UnOp, VarId,
    negate,
};
use crate::engine::rtl::Rtl;

pub struct StorageApi {
    pub text: &'static str,
    pub number: &'static str,
    pub write_text: &'static str,
    pub write_number: &'static str,
    pub display: &'static str,
    pub numeric: &'static str,
    pub flag: fn(bool) -> Code,
    pub slice: fn(StorageView) -> Code,
}

pub fn flag_lower(value: bool) -> Code {
    atom(value.to_string())
}

pub fn flag_title(value: bool) -> Code {
    atom(if value { "True" } else { "False" })
}

pub fn storage_head(view: StorageView) -> Vec<Code> {
    vec![
        atom(storage_name(view.area)),
        atom(view.offset.to_string()),
        atom(view.width.to_string()),
    ]
}

pub fn storage_read(
    api: &StorageApi,
    view: StorageView,
    data: Code,
    convert: impl FnOnce(Code, Picture) -> Code,
) -> Code {
    let Some(picture) = view.picture else {
        return call(api.text, vec![data]);
    };
    let number = call(
        api.number,
        vec![
            data,
            atom(quote(storage_mode(view.format), false)),
            (api.flag)(picture.signed),
        ],
    );
    convert(number, picture)
}

pub fn storage_write(api: &StorageApi, head: Vec<Code>, view: StorageView, value: Code) -> Code {
    let mut args = head;
    let name = if let Some(picture) = view.picture {
        args.extend([
            atom(quote(storage_mode(view.format), false)),
            atom(storage_digits(view).to_string()),
            (api.flag)(picture.signed),
            value,
        ]);
        api.write_number
    } else {
        args.push(value);
        api.write_text
    };
    call(name, args)
}

pub fn storage_builtin(api: &StorageApi, program: &Program, builtin: Builtin, expr: &Expr) -> Code {
    let view = storage_view(program, expr);
    let name = if builtin == Builtin::StorageDisplay {
        api.display
    } else {
        api.numeric
    };
    let mut args = storage_args(view, (api.slice)(view), builtin);
    let signed = view.picture.is_some_and(|picture| picture.signed);
    *args.last_mut().unwrap() = (api.flag)(signed);
    call(name, args)
}

pub fn write_storage_source(w: &mut Writer, program: &Program, source: &str) {
    if !program.storage.is_empty() {
        w.blank();
        w.source(source);
    }
}

pub fn plain_literal(expr: &Expr) -> Code {
    match expr {
        Expr::Int(value) => atom(value.to_string()),
        Expr::Dec(text) | Expr::Real(text) => atom(text.clone()),
        Expr::Str(text) => atom(quote(text, false)),
        Expr::Bool(value) => atom(value.to_string()),
        _ => unreachable!(),
    }
}

pub fn unary(op: UnOp, inner: Code, prec: u8) -> Code {
    match op {
        UnOp::Neg => un("-", prec, inner),
        UnOp::Not => un("!", prec, inner),
        UnOp::BitNot => un("~", prec, inner),
    }
}

#[derive(Clone, Copy)]
pub enum Group {
    Raw,
    Compare,
    Overpunch,
}

pub trait Sink {
    fn writer(&mut self) -> &mut Writer;
}

pub trait Lowered: Sink {
    fn expr(&mut self, expr: &Expr) -> Code;
    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code;
    fn variable(&self, id: VarId) -> String;
    fn sql_assign(&mut self, place: &Place, value: &str, end: &str) -> String;

    fn element(&mut self, id: VarId, idx: &Expr) -> Code {
        let base = atom(self.variable(id));
        index(base, self.coerce(idx, &Type::Int, Round::Truncate))
    }

    fn place(&mut self, place: &Place) -> Code {
        let name = atom(self.variable(place.var));
        let idx = place.index.as_ref();
        indexed(
            name,
            idx.map(|idx| self.coerce(idx, &Type::Int, Round::Truncate)),
        )
    }
}

pub trait Grouped: Lowered {
    fn group_helper(&mut self, group: Group);
}

pub trait Scaling: Lowered {
    fn ty(&self, expr: &Expr) -> Type;
    fn scale_of(&self, expr: &Expr) -> u32;
    fn scaled(&mut self, expr: &Expr) -> Code;
    fn plain(&mut self, expr: &Expr) -> Code;
    fn numval(&mut self, text: &Expr, scale: u32) -> Code;
    fn rescale(&mut self, code: Code, from: u32, to: u32, round: Round) -> Code;
}

pub trait Branch<C: Copy>: Sink {
    fn condition(&mut self, expr: &Expr, first: bool) -> String;
    fn branch(&mut self, body: &[Stmt], ctx: C);
}

pub fn if_chain<C: Copy, B: Branch<C>>(
    emitter: &mut B,
    ctx: C,
    head: fn(&str) -> String,
    cond: &Expr,
    then_body: &[Stmt],
    else_body: &[Stmt],
) {
    let cond = emitter.condition(cond, true);
    emitter.writer().open(head(&cond));
    emitter.branch(then_body, ctx);
    let mut rest = else_body;
    loop {
        if rest.is_empty() {
            emitter.writer().close("}");
            return;
        }
        if let [
            Stmt::If {
                cond,
                then_body,
                else_body,
            },
        ] = rest
        {
            let cond = emitter.condition(cond, false);
            emitter.writer().dedent();
            emitter.writer().open(format!("}} else {}", head(&cond)));
            emitter.branch(then_body, ctx);
            rest = else_body;
            continue;
        }
        emitter.writer().dedent();
        emitter.writer().open("} else {");
        emitter.branch(rest, ctx);
        emitter.writer().close("}");
        return;
    }
}

pub trait Looping<C: Copy>: Branch<C> + Lowered {
    fn counter(&mut self) -> String;
    fn repeat(&mut self, body: &[Stmt], ctx: C);
}

pub struct LoopStyle {
    pub counter_type: &'static str,
    pub relational: u8,
}

pub fn braced_loop<C: Copy, L: Looping<C>>(
    emitter: &mut L,
    program: &Program,
    stmt: &Stmt,
    ctx: C,
    style: &LoopStyle,
) {
    match stmt {
        Stmt::While { cond, body } => {
            let cond = emitter.condition(cond, true);
            emitter.writer().open(format!("while ({cond}) {{"));
            emitter.repeat(body, ctx);
            emitter.writer().close("}");
        }
        Stmt::DoUntil { body, until } => {
            emitter.writer().open("do {");
            emitter.repeat(body, ctx);
            let cond = emitter.condition(&negate(until.clone()), true);
            emitter.writer().close(format!("}} while ({cond});"));
        }
        Stmt::For {
            var,
            from,
            to,
            step,
            body,
        } => {
            let ty = program.var(*var).ty.clone();
            let name = emitter.variable(*var);
            let from = emitter.coerce(from, &ty, Round::Truncate).print();
            let to = emitter.coerce(to, &ty, Round::Truncate);
            emitter
                .writer()
                .open(counted_for(&name, &from, to, *step, style.relational));
            emitter.repeat(body, ctx);
            emitter.writer().close("}");
        }
        Stmt::Times { count, body } => {
            let counter = emitter.counter();
            let count = emitter.coerce(count, &Type::Int, Round::Truncate).print();
            let declared = style.counter_type;
            emitter.writer().open(format!(
                "for ({declared} {counter} = 0; {counter} < {count}; {counter}++) {{"
            ));
            emitter.repeat(body, ctx);
            emitter.writer().close("}");
        }
        _ => unreachable!(),
    }
}

pub fn jump<E: Lowered>(emitter: &mut E, stmt: &Stmt, end: &str, comment: &str) {
    match stmt {
        Stmt::Break => emitter.writer().line(format!("break{end}")),
        Stmt::Continue => emitter.writer().line(format!("continue{end}")),
        Stmt::Todo(todo) => write_todo(emitter.writer(), comment, todo, None),
        Stmt::TodoAt(todo, line) => write_todo(emitter.writer(), comment, todo, Some(*line)),
        _ => unreachable!(),
    }
}

pub fn finish_sql<E: Lowered>(emitter: &mut E, program: &Program, sql: &Sql, syntax: &SqlSyntax) {
    let outcome = sql_outcome(sql, program, syntax, |place, value| {
        emitter.sql_assign(place, value, syntax.end)
    });
    write_sql_outcome(emitter.writer(), outcome, syntax);
}

pub fn storage_line(api: &StorageApi, view: StorageView, value: Code, end: &str) -> String {
    let call = storage_write(api, storage_head(view), view, value);
    format!("{}{end}", call.print())
}

pub fn position<E: Lowered>(
    emitter: &mut E,
    args: &[Expr],
    prec: u8,
    find: impl FnOnce(Code, Code) -> Code,
) -> Code {
    let haystack = args
        .get(1)
        .map(|arg| emitter.expr(arg))
        .unwrap_or(atom("\"\""));
    let needle = emitter.expr(&args[0]);
    let found = find(haystack, needle);
    bin("+", prec, Assoc::Left, found, atom("1"))
}

pub fn substring<E: Lowered>(
    emitter: &mut E,
    program: &Program,
    args: &[Expr],
    cut: impl FnOnce(Code, Code, Code) -> Code,
) -> Code {
    let (begin, end) = substr_bounds(program, args);
    let begin = emitter.expr(&begin);
    let end = emitter.expr(&end);
    let text = emitter.expr(&args[0]);
    cut(text, begin, end)
}

pub fn entry_parameters(
    program: &Program,
    render: impl Fn(&str, Option<&str>) -> String,
) -> Vec<String> {
    let link = &program.link;
    link.entry_params
        .iter()
        .map(|param| {
            let holder = link.holder(param.holder);
            render(&param.name, holder.map(|holder| holder.type_name.as_str()))
        })
        .collect()
}

pub fn entry_bindings(w: &mut Writer, program: &Program, names: &Names, target: &str, end: &str) {
    for param in &program.link.entry_params {
        let name = names.var(param.holder);
        w.line(format!("{target}{name} = {}{end}", param.name));
    }
}

pub fn group_builtin<E: Grouped>(emitter: &mut E, builtin: Builtin, args: &[Expr]) -> Code {
    let (group, name) = match builtin {
        Builtin::GroupRaw => (Group::Raw, "groupRaw"),
        Builtin::GroupCompare => (Group::Compare, "groupCompare"),
        _ => (Group::Overpunch, "groupOverpunch"),
    };
    emitter.group_helper(group);
    let first = emitter.expr(&args[0]);
    let second = match builtin {
        Builtin::GroupOverpunch(leading) => atom(leading.to_string()),
        _ => emitter.expr(&args[1]),
    };
    call(name, vec![first, second])
}

pub fn scaled_expr<E: Scaling>(emitter: &mut E, expr: &Expr) -> Code {
    if matches!(emitter.ty(expr), Type::Decimal(_)) {
        return emitter.scaled(expr);
    }
    emitter.plain(expr)
}

pub fn rescaled<E: Scaling>(emitter: &mut E, expr: &Expr, target: u32, round: Round) -> Code {
    if let Expr::Builtin(Builtin::NumVal, args) = expr
        && let [text] = args.as_slice()
    {
        let extra = u32::from(round == Round::HalfUp);
        let code = emitter.numval(text, target + extra);
        return emitter.rescale(code, target + extra, target, round);
    }
    let scale = emitter.scale_of(expr);
    let code = emitter.scaled(expr);
    emitter.rescale(code, scale, target, round)
}

pub fn successor(prec: u8, code: Code) -> Code {
    bin("+", prec, Assoc::Left, code, atom("1"))
}

pub fn storage_ord<E: Lowered>(
    emitter: &mut E,
    first: &Expr,
    prec: u8,
    bytes: &str,
    fetch: impl FnOnce(Code) -> Code,
) -> Code {
    let bytes = call(bytes, vec![emitter.expr(first)]);
    successor(prec, fetch(index(bytes, atom("0"))))
}

pub fn storage_chr<E: Lowered>(
    emitter: &mut E,
    api: &StorageApi,
    first: &Expr,
    prec: u8,
    build: impl FnOnce(String) -> Code,
) -> Code {
    let code = emitter.coerce(first, &Type::Int, Round::Truncate);
    let code = bin("-", prec, Assoc::Left, code, atom("1"));
    call(api.text, vec![build(code.print())])
}

#[derive(Clone, Copy)]
enum RtlArg {
    Text,
    Int,
    Float,
}

const RTL_HELPERS: [(Rtl, &str, &str, &[RtlArg]); 8] = {
    use RtlArg::{Float, Int, Text};
    [
        (Rtl::Slice, "_rtlSlice", "_rtl_slice", &[Text, Int, Int]),
        (
            Rtl::SetLength,
            "_rtlSetLength",
            "_rtl_set_length",
            &[Text, Int],
        ),
        (Rtl::Delete, "_rtlDelete", "_rtl_delete", &[Text, Int, Int]),
        (Rtl::Insert, "_rtlInsert", "_rtl_insert", &[Text, Text, Int]),
        (
            Rtl::ReplaceAll,
            "_rtlReplace",
            "_rtl_replace",
            &[Text, Text, Text],
        ),
        (Rtl::PosEx, "_rtlPosEx", "_rtl_pos_ex", &[Text, Text, Int]),
        (
            Rtl::StrToIntDef,
            "_rtlStrToIntDef",
            "_rtl_str_to_int_def",
            &[Text, Int],
        ),
        (
            Rtl::StrToFloatDef,
            "_rtlStrToFloatDef",
            "_rtl_str_to_float_def",
            &[Text, Float],
        ),
    ]
};

const RTL_MATH: [Rtl; 6] = [
    Rtl::Sin,
    Rtl::Cos,
    Rtl::ArcTan,
    Rtl::Ln,
    Rtl::Exp,
    Rtl::Power,
];

pub const C_STYLE: RtlStyle = RtlStyle {
    snake: false,
    math: C_MATH,
    flag: flag_lower,
};

pub const C_MATH: [&str; 6] = [
    "Math.sin",
    "Math.cos",
    "Math.atan",
    "Math.log",
    "Math.exp",
    "Math.pow",
];

pub struct RtlStyle {
    pub snake: bool,
    pub math: [&'static str; 6],
    pub flag: fn(bool) -> Code,
}

pub fn rtl_key(op: Rtl) -> Rtl {
    if op == Rtl::ReplaceFirst {
        Rtl::ReplaceAll
    } else {
        op
    }
}

pub fn rtl_source<T: Copy>(table: &[(Rtl, T)], op: Rtl) -> Option<T> {
    table
        .iter()
        .find(|(key, _)| *key == op)
        .map(|(_, value)| *value)
}

pub trait RtlTarget {
    fn rtl_type(&self, expr: &Expr) -> Type;
    fn rtl_expr(&mut self, expr: &Expr) -> Code;
    fn rtl_value(&mut self, expr: &Expr, ty: &Type) -> Code;
    fn rtl_float(&mut self, expr: &Expr) -> Code;
    fn rtl_helper(&mut self, key: Rtl, name: &'static str, args: Vec<Code>) -> Code;
    fn rtl_special(&mut self, op: Rtl, args: &[Expr]) -> Code;

    fn rtl_text(&mut self, expr: &Expr) -> Code {
        self.rtl_expr(expr)
    }

    fn rtl_int(&mut self, expr: &Expr) -> Code {
        self.rtl_value(expr, &Type::Int)
    }

    fn rtl_math(&mut self, name: &'static str, args: Vec<Code>) -> Code {
        call(name, args)
    }
}

pub trait RtlLowered: Lowered {
    fn value_type(&self, expr: &Expr) -> Type;
    fn float_value(&mut self, expr: &Expr) -> Code;
    fn use_rtl(&mut self, key: Rtl);
    fn special(&mut self, op: Rtl, args: &[Expr]) -> Code;

    fn import_math(&mut self) {}
}

impl<T: RtlLowered> RtlTarget for T {
    fn rtl_type(&self, expr: &Expr) -> Type {
        self.value_type(expr)
    }

    fn rtl_expr(&mut self, expr: &Expr) -> Code {
        self.expr(expr)
    }

    fn rtl_value(&mut self, expr: &Expr, ty: &Type) -> Code {
        self.coerce(expr, ty, Round::Truncate)
    }

    fn rtl_float(&mut self, expr: &Expr) -> Code {
        self.float_value(expr)
    }

    fn rtl_helper(&mut self, key: Rtl, name: &'static str, args: Vec<Code>) -> Code {
        self.use_rtl(key);
        call(name, args)
    }

    fn rtl_special(&mut self, op: Rtl, args: &[Expr]) -> Code {
        self.special(op, args)
    }

    fn rtl_math(&mut self, name: &'static str, args: Vec<Code>) -> Code {
        self.import_math();
        call(name, args)
    }
}

pub fn rtl_call<E: RtlTarget>(emitter: &mut E, style: &RtlStyle, op: Rtl, args: &[Expr]) -> Code {
    if let Some(at) = RTL_MATH.iter().position(|math| *math == op) {
        let codes = args[..op.arity()]
            .iter()
            .map(|arg| emitter.rtl_float(arg))
            .collect();
        return emitter.rtl_math(style.math[at], codes);
    }
    let key = rtl_key(op);
    let Some((_, camel, snake, kinds)) = RTL_HELPERS.iter().find(|entry| entry.0 == key) else {
        return emitter.rtl_special(op, args);
    };
    let mut codes: Vec<Code> = kinds
        .iter()
        .zip(args)
        .map(|(kind, arg)| match kind {
            RtlArg::Text => emitter.rtl_text(arg),
            RtlArg::Int => emitter.rtl_int(arg),
            RtlArg::Float => emitter.rtl_float(arg),
        })
        .collect();
    if key == Rtl::ReplaceAll {
        codes.push((style.flag)(op == Rtl::ReplaceAll));
    }
    let name = if style.snake { snake } else { camel };
    emitter.rtl_helper(key, name, codes)
}

pub fn rtl_branches<E: RtlTarget>(emitter: &mut E, args: &[Expr]) -> [Code; 3] {
    let ty = emitter.rtl_type(&args[1]);
    let condition = emitter.rtl_expr(&args[0]);
    let yes = emitter.rtl_value(&args[1], &ty);
    let no = emitter.rtl_value(&args[2], &ty);
    [condition, yes, no]
}

pub fn ternary([condition, yes, no]: [Code; 3]) -> Code {
    atom(format!(
        "({} ? {} : {})",
        condition.print(),
        yes.print(),
        no.print()
    ))
}

pub fn c_repeat<E: RtlTarget>(emitter: &mut E, args: &[Expr]) -> Code {
    let count = call("Math.max", vec![atom("0"), emitter.rtl_int(&args[1])]);
    let text = emitter.rtl_expr(&args[0]);
    method(text, "repeat", vec![count])
}
