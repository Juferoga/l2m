use super::{Helper, Node};
use crate::engine::emit::code::{Code, atom, call, method};
use crate::engine::emit::comun::{
    C_MATH, RtlLowered, RtlStyle, RtlTarget, c_repeat, flag_lower, rtl_branches, rtl_source,
    ternary,
};
use crate::engine::ir::{Expr, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = include_str!("rtl/slice.js");

const DELETE: &str = include_str!("rtl/delete.js");

const INSERT: &str = include_str!("rtl/insert.js");

const REPLACE: &str = include_str!("rtl/replace.js");

const SET_LENGTH: &str = include_str!("rtl/set_length.js");

const POS_EX: &str = include_str!("rtl/pos_ex.js");

const TO_INT_DEF: &str = include_str!("rtl/to_int_def.js");

const TO_FLOAT_DEF: &str = include_str!("rtl/to_float_def.js");

const SOURCES: &[(Rtl, &str)] = &[
    (Rtl::Slice, SLICE),
    (Rtl::Delete, DELETE),
    (Rtl::Insert, INSERT),
    (Rtl::ReplaceAll, REPLACE),
    (Rtl::SetLength, SET_LENGTH),
    (Rtl::PosEx, POS_EX),
    (Rtl::StrToIntDef, TO_INT_DEF),
    (Rtl::StrToFloatDef, TO_FLOAT_DEF),
];

pub(super) const STYLE: RtlStyle = RtlStyle {
    snake: false,
    math: C_MATH,
    flag: flag_lower,
};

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
