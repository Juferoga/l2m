use super::{Helper, Node};
use crate::engine::emit::code::{Code, atom, call, method};
use crate::engine::emit::comun::{
    C_STYLE, RtlLowered, RtlStyle, RtlTarget, c_repeat, rtl_branches, rtl_source, ternary,
};
use crate::engine::ir::{Expr, Type};
use crate::engine::rtl::Rtl;

const SOURCES: &[(Rtl, &str)] = rtl_sources!("js");

pub(super) const STYLE: RtlStyle = C_STYLE;

pub(super) fn source(op: Rtl) -> Option<&'static str> {
    rtl_source(SOURCES, op)
}

impl RtlLowered for Node<'_> {
    fn use_rtl(&mut self, key: Rtl) {
        self.helpers.insert(Helper::Rtl(key));
    }

    fn value_type(&self, expr: &Expr) -> Type {
        self.ty(expr)
    }

    fn float_value(&mut self, expr: &Expr) -> Code {
        self.as_float(expr)
    }

    fn special(&mut self, op: Rtl, args: &[Expr]) -> Code {
        match op {
            Rtl::StringOfChar => c_repeat(self, args),
            Rtl::Now => atom(
                "((globalThis.Date.now() - new globalThis.Date().getTimezoneOffset() * 60000) / 86400000 + 25569)",
            ),
            Rtl::NewGuid => atom("(\"{\" + globalThis.crypto.randomUUID().toUpperCase() + \"}\")"),
            Rtl::IntToHex => {
                let raw = self.rtl_int(&args[0]);
                let value = if self.ty(&args[0]) == Type::Int {
                    atom(format!("(({}) >>> 0)", raw.print()))
                } else {
                    Code::Paren(Box::new(raw))
                };
                let width = call("Math.max", vec![atom("1"), self.rtl_int(&args[1])]);
                let digits = method(
                    method(value, "toString", vec![atom("16")]),
                    "toUpperCase",
                    vec![],
                );
                method(digits, "padStart", vec![width, atom("\"0\"")])
            }
            _ => ternary(rtl_branches(self, args)),
        }
    }
}
