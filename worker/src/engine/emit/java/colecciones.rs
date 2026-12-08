use super::Java;
use crate::engine::colecciones::{Collection, Kind};
use crate::engine::emit::code::{Code, atom};
use crate::engine::emit::colecciones::{
    CollectionAccess, CollectionTarget, collection_access, collection_sources, failures, source,
};
use crate::engine::ir::{Expr, Type};

const SOURCES: &[(Kind, &str)] = collection_sources!("java");

const HOOK: &str = "static java.util.function.BiFunction<String, String, RuntimeException> crear";

pub(super) fn text(kind: Kind) -> &'static str {
    source(SOURCES, kind)
}

fn primitive(ty: &Type) -> Option<&'static str> {
    match ty {
        Type::Int => Some("int"),
        Type::Long => Some("long"),
        Type::Float => Some("double"),
        Type::Bool => Some("boolean"),
        _ => None,
    }
}

fn erased(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in name.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

impl Java<'_> {
    pub(super) fn collection_type(&mut self, found: &Collection) -> String {
        self.type_text(found)
    }

    pub(super) fn array_creation(&mut self, elem: &Type, len: &str) -> String {
        let name = self.type_name(elem);
        if !name.contains('<') {
            return format!("new {name}[{len}]");
        }
        let raw = erased(&name);
        let (base, dims) = raw.split_at(raw.find('[').unwrap_or(raw.len()));
        format!("(({name}[]) new {base}[{len}]{dims})")
    }

    pub(super) fn failure_hook(&mut self) -> String {
        let Some(failures) = failures(self.program) else {
            return format!(
                "static final class RtlFallo {{\n    {HOOK} =\n            (clase, mensaje) -> new IllegalStateException(clase + \": \" + mensaje);\n}}"
            );
        };
        let chain = failures.branches(
            &mut |class| self.expr(&failures.creation(class)).print(),
            &|fpc, code| format!("\"{fpc}\".equals(clase) ? {code} : "),
            &|code| code.to_string(),
        );
        let message = self.names.var(failures.message);
        format!(
            "static final class RtlFallo {{\n    {HOOK};\n}}\n\n{{\n    RtlFallo.crear = (clase, {message}) -> {chain};\n}}"
        )
    }
}

collection_access!(Java);

impl CollectionTarget for Java<'_> {
    const SNAKE: bool = false;
    const NEW: &'static str = "new ";
    const BRACKETS: Option<(&'static str, &'static str)> = Some(("<", ">"));
    const PLAIN_OBJECT: &'static str = "new Object()";

    fn element_name(&mut self, ty: &Type) -> String {
        match ty {
            Type::Int => "Integer".into(),
            Type::Long => "Long".into(),
            Type::Float => "Double".into(),
            Type::Bool => "Boolean".into(),
            other => self.type_name(other),
        }
    }

    fn argument(&mut self, expr: &Expr, to: &Type) -> Code {
        let from = expr.ty(self.program);
        let code = self.convert(expr, to);
        let widened = match (to, &from) {
            (Type::Long, Type::Int) => "long",
            (Type::Float, Type::Int | Type::Long) => "double",
            _ => return code,
        };
        atom(format!("(({widened}) {})", code.print()))
    }

    fn adjust(&mut self, ty: &Type, code: Code) -> Code {
        match primitive(ty) {
            Some(name) => atom(format!("(({name}) {})", code.print())),
            None => code,
        }
    }
}
