use super::{Helper, Java};
use crate::engine::emit::code::{Code, atom, call};
use crate::engine::emit::comun::{
    C_MATH, RtlLowered, RtlStyle, RtlTarget, c_repeat, flag_lower, rtl_branches, rtl_source,
    ternary,
};
use crate::engine::ir::{Expr, Round, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = include_str!("rtl/slice.java");

const DELETE: &str = include_str!("rtl/delete.java");

const INSERT: &str = include_str!("rtl/insert.java");

const REPLACE: &str = include_str!("rtl/replace.java");

const SET_LENGTH: &str = include_str!("rtl/set_length.java");

const POS_EX: &str = include_str!("rtl/pos_ex.java");

const TO_INT_DEF: &str = include_str!("rtl/to_int_def.java");

const TO_FLOAT_DEF: &str = include_str!("rtl/to_float_def.java");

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
