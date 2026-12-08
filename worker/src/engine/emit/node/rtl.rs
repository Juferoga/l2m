use super::{Helper, Node};
use crate::engine::emit::code::{Code, atom, call, method};
use crate::engine::emit::comun::{
    C_MATH, RtlLowered, RtlStyle, RtlTarget, c_repeat, flag_lower, rtl_branches, rtl_source,
    ternary,
};
use crate::engine::ir::{Expr, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = r#"function _rtlSlice(text, start, count) {
    const from = Math.max(start, 1) - 1;
    if (count <= 0 || from >= text.length) {
        return "";
    }
    return text.slice(from, Math.min(text.length, from + count));
}"#;

const DELETE: &str = r#"function _rtlDelete(text, from, count) {
    if (from < 1 || from > text.length || count <= 0) {
        return text;
    }
    return text.slice(0, from - 1) + text.slice(Math.min(text.length, from - 1 + count));
}"#;

const INSERT: &str = r#"function _rtlInsert(piece, text, at) {
    const cut = Math.min(Math.max(at, 1), text.length + 1) - 1;
    return text.slice(0, cut) + piece + text.slice(cut);
}"#;

const REPLACE: &str = r#"function _rtlReplace(text, from, to, all) {
    if (from === "") {
        return text;
    }
    return all ? text.split(from).join(to) : text.replace(from, () => to);
}"#;

const SET_LENGTH: &str = r#"function _rtlSetLength(text, size) {
    if (size <= 0) {
        return "";
    }
    return size <= text.length ? text.slice(0, size) : text + "\0".repeat(size - text.length);
}"#;

const POS_EX: &str = r#"function _rtlPosEx(sub, text, start) {
    if (sub === "" || start < 1 || start > text.length) {
        return 0;
    }
    return text.indexOf(sub, start - 1) + 1;
}"#;

const TO_INT_DEF: &str = r#"function _rtlStrToIntDef(text, fallback) {
    if (!/^\s*[+-]?\d+$/.test(text)) {
        return fallback;
    }
    const value = Number.parseInt(text, 10);
    return value >= -2147483648 && value <= 2147483647 ? value : fallback;
}"#;

const TO_FLOAT_DEF: &str = r#"function _rtlStrToFloatDef(text, fallback) {
    const trimmed = text.trim();
    return /^[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?$/.test(trimmed) ? Number(trimmed) : fallback;
}"#;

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
