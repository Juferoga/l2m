use std::collections::BTreeSet;

use super::code::{Code, atom, call, method};
use crate::engine::colecciones::{
    Collection, CollectionOp, Kind, collection_of, method_name, slot_type, slots,
};
use crate::engine::ir::{
    Builtin, ClassId, Expr, MethodKind, Program, RoutineId, Stmt, Type, VarId, walk_stmts,
};

macro_rules! collection_sources {
    ($ext:literal) => {
        &[
            (
                crate::engine::colecciones::Kind::Strings,
                include_str!(concat!("rtl/cadenas.", $ext)),
            ),
            (
                crate::engine::colecciones::Kind::List,
                include_str!(concat!("rtl/lista.", $ext)),
            ),
            (
                crate::engine::colecciones::Kind::Map,
                include_str!(concat!("rtl/diccionario.", $ext)),
            ),
        ]
    };
}

pub(crate) use collection_sources;

macro_rules! collection_access {
    ($target:ident) => {
        impl crate::engine::emit::colecciones::CollectionAccess for $target<'_> {
            fn program(&self) -> &crate::engine::ir::Program {
                self.program
            }

            fn value(&mut self, expr: &crate::engine::ir::Expr) -> crate::engine::emit::code::Code {
                self.expr(expr)
            }

            fn convert(
                &mut self,
                expr: &crate::engine::ir::Expr,
                to: &crate::engine::ir::Type,
            ) -> crate::engine::emit::code::Code {
                self.coerce(expr, to, crate::engine::ir::Round::Truncate)
            }

            fn collections(
                &mut self,
            ) -> &mut std::collections::BTreeSet<crate::engine::colecciones::Kind> {
                &mut self.collections
            }
        }
    };
}

pub(crate) use collection_access;

pub trait CollectionAccess {
    fn program(&self) -> &Program;
    fn value(&mut self, expr: &Expr) -> Code;
    fn convert(&mut self, expr: &Expr, to: &Type) -> Code;
    fn collections(&mut self) -> &mut BTreeSet<Kind>;
}

pub trait CollectionTarget: CollectionAccess {
    const SNAKE: bool;
    const NEW: &'static str;
    const BRACKETS: Option<(&'static str, &'static str)>;
    const PLAIN_OBJECT: &'static str;

    fn element_name(&mut self, _ty: &Type) -> String {
        String::new()
    }

    fn use_collection(&mut self, kind: Kind) {
        self.collections().insert(helper_kind(kind));
    }

    fn type_text(&mut self, found: &Collection) -> String {
        self.use_collection(found.kind());
        let Some((open, close)) = Self::BRACKETS else {
            return names(found).to_string();
        };
        let args: Vec<String> = found
            .types()
            .into_iter()
            .map(|ty| self.element_name(ty))
            .collect();
        if args.is_empty() {
            names(found).to_string()
        } else {
            format!("{}{open}{}{close}", names(found), args.join(", "))
        }
    }

    fn create(&mut self, found: &Collection, args: Vec<Code>) -> Code {
        let name = self.type_text(found);
        call(format!("{}{name}", Self::NEW), args)
    }

    fn plain_object(&mut self) -> Code {
        atom(Self::PLAIN_OBJECT)
    }

    fn argument(&mut self, expr: &Expr, to: &Type) -> Code {
        self.convert(expr, to)
    }

    fn receiver(&mut self, expr: &Expr) -> Code {
        self.value(expr)
    }

    fn invoke(&mut self, _kind: Kind, receiver: Code, name: &'static str, args: Vec<Code>) -> Code {
        method(receiver, name, args)
    }

    fn adjust(&mut self, _ty: &Type, code: Code) -> Code {
        code
    }
}

const FAILURES: [(&str, &[&str]); 3] = [
    ("EStringListError", &["EStringListError"]),
    ("EListError", &["EListError"]),
    (
        "EArgumentOutOfRangeException",
        &["EArgumentOutOfRangeException", "EArgumentException"],
    ),
];

pub struct Failures {
    pub root: ClassId,
    pub create: RoutineId,
    pub message: VarId,
    pub special: Vec<(&'static str, ClassId)>,
}

fn exception_named(program: &Program, name: &str) -> Option<ClassId> {
    (0..program.classes.len()).map(ClassId).find(|id| {
        program.class(*id).display.eq_ignore_ascii_case(name) && program.is_exception(*id)
    })
}

pub fn failures(program: &Program) -> Option<Failures> {
    let root = program.exception_root()?;
    let create = program.class(root).methods.iter().copied().find(|id| {
        program.routine(*id).display.eq_ignore_ascii_case("create")
            && program
                .method(*id)
                .is_some_and(|method| method.kind == MethodKind::Constructor)
    })?;
    let [message] = program.routine(create).params[..] else {
        return None;
    };
    let special = FAILURES
        .iter()
        .filter_map(|(fpc, chain)| {
            let class = chain
                .iter()
                .find_map(|name| exception_named(program, name))?;
            (class != root).then_some((*fpc, class))
        })
        .collect();
    Some(Failures {
        root,
        create,
        message,
        special,
    })
}

impl Failures {
    pub fn raised(&self) -> Vec<(Option<&'static str>, ClassId)> {
        let mut out: Vec<(Option<&'static str>, ClassId)> = self
            .special
            .iter()
            .map(|(fpc, class)| (Some(*fpc), *class))
            .collect();
        out.push((None, self.root));
        out
    }

    pub fn branches(
        &self,
        created: &mut dyn FnMut(ClassId) -> String,
        branch: &dyn Fn(&str, &str) -> String,
        last: &dyn Fn(&str) -> String,
    ) -> String {
        self.raised()
            .into_iter()
            .map(|(fpc, class)| {
                let code = created(class);
                match fpc {
                    Some(fpc) => branch(fpc, &code),
                    None => last(&code),
                }
            })
            .collect()
    }

    pub fn creation(&self, class: ClassId) -> Expr {
        Expr::New {
            class,
            ctor: Some(self.create),
            args: vec![Expr::Var(self.message)],
        }
    }
}

pub fn uses_collections(program: &Program) -> bool {
    if !declared_kinds(program).is_empty() {
        return true;
    }
    let mut found = false;
    let mut visit = |stmt: &Stmt| {
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| {
                found |= matches!(
                    inner,
                    Expr::NewCollection(..) | Expr::Builtin(Builtin::Collection(_), _)
                );
            });
        }
    };
    walk_stmts(&program.entry, &mut visit);
    for routine in &program.routines {
        walk_stmts(&routine.body, &mut visit);
    }
    found
}

pub fn helper_kind(kind: Kind) -> Kind {
    if kind == Kind::Pair { Kind::Map } else { kind }
}

pub fn source(table: &[(Kind, &'static str)], kind: Kind) -> &'static str {
    let kind = helper_kind(kind);
    table
        .iter()
        .find(|(key, _)| *key == kind)
        .map(|(_, text)| *text)
        .unwrap_or("")
}

fn collect(ty: &Type, out: &mut BTreeSet<Kind>) {
    match ty {
        Type::Collection(found) => {
            out.insert(helper_kind(found.kind()));
            for inner in found.types() {
                collect(inner, out);
            }
        }
        Type::Array(inner, _) | Type::Dynamic(inner) => collect(inner, out),
        _ => {}
    }
}

pub fn declared_kinds(program: &Program) -> BTreeSet<Kind> {
    let mut out = BTreeSet::new();
    for var in &program.vars {
        collect(&var.ty, &mut out);
    }
    for routine in &program.routines {
        if let Some(returns) = &routine.returns {
            collect(returns, &mut out);
        }
    }
    out
}

pub fn collection_call<E: CollectionTarget>(
    emitter: &mut E,
    op: CollectionOp,
    args: &[Expr],
) -> Code {
    if op == CollectionOp::NewObject {
        return emitter.plain_object();
    }
    let program = emitter.program();
    let found = collection_of(program, &args[0]).unwrap_or(Collection::Strings);
    let result = match op {
        CollectionOp::PairKey => found.key(),
        _ => found.elem(),
    };
    emitter.use_collection(found.kind());
    let receiver = emitter.receiver(&args[0]);
    let codes = slots(op, &found)
        .into_iter()
        .zip(&args[1..])
        .map(|(slot, arg)| emitter.argument(arg, &slot_type(slot, &found)))
        .collect();
    let code = emitter.invoke(found.kind(), receiver, method_name(op, E::SNAKE), codes);
    if matches!(
        op,
        CollectionOp::Get | CollectionOp::PairKey | CollectionOp::PairValue
    ) {
        emitter.adjust(&result, code)
    } else {
        code
    }
}

pub fn collection_new<E: CollectionTarget>(
    emitter: &mut E,
    found: &Collection,
    args: &[Expr],
) -> Code {
    let codes = args
        .iter()
        .map(|arg| emitter.convert(arg, &Type::Bool))
        .collect();
    emitter.create(found, codes)
}

pub fn names(found: &Collection) -> &'static str {
    match found.kind() {
        Kind::Strings => "RtlCadenas",
        Kind::List => "RtlLista",
        Kind::Map => "RtlDiccionario",
        Kind::Pair => "RtlPar",
    }
}

pub fn generic_name(
    found: &Collection,
    brackets: (&str, &str),
    render: &mut dyn FnMut(&Type) -> String,
) -> String {
    let base = names(found);
    let args: Vec<String> = found.types().into_iter().map(render).collect();
    if args.is_empty() {
        base.to_string()
    } else {
        format!("{base}{}{}{}", brackets.0, args.join(", "), brackets.1)
    }
}
