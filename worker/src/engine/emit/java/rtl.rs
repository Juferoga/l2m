use super::{Helper, Java};
use crate::engine::emit::code::{Code, atom, call};
use crate::engine::emit::comun::{
    C_STYLE, RtlLowered, RtlStyle, RtlTarget, c_repeat, rtl_branches, rtl_source, ternary,
};
use crate::engine::ir::{Expr, Round, Type};
use crate::engine::rtl::Rtl;

const SOURCES: &[(Rtl, &str)] = rtl_sources!("java");

pub(super) const STYLE: RtlStyle = C_STYLE;

pub(super) fn source(op: Rtl) -> Option<&'static str> {
    rtl_source(SOURCES, op)
}

impl RtlLowered for Java<'_> {
    fn use_rtl(&mut self, key: Rtl) {
        self.helpers.insert(Helper::Rtl(key));
    }

    fn value_type(&self, expr: &Expr) -> Type {
        self.ty(expr)
    }

    fn float_value(&mut self, expr: &Expr) -> Code {
        self.coerce(expr, &Type::Float, Round::Truncate)
    }

    fn special(&mut self, op: Rtl, args: &[Expr]) -> Code {
        match op {
            Rtl::StringOfChar => c_repeat(self, args),
            Rtl::Now => atom(
                "(java.time.Duration.between(java.time.LocalDateTime.of(1899, 12, 30, 0, 0), java.time.LocalDateTime.now()).toMillis() / 86400000.0)",
            ),
            Rtl::NewGuid => {
                atom("(\"{\" + java.util.UUID.randomUUID().toString().toUpperCase() + \"}\")")
            }
            Rtl::IntToHex => {
                let digits = self.rtl_int(&args[1]);
                let value = self.rtl_int(&args[0]);
                let width = call("Math.max", vec![atom("1"), digits]);
                let pattern = atom(format!("\"%0\" + {} + \"X\"", width.print()));
                call("String.format", vec![pattern, value])
            }
            _ => ternary(rtl_branches(self, args)),
        }
    }
}
