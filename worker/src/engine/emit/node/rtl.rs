use super::{Helper, Node};
use crate::engine::emit::code::{Code, atom, call, method};
use crate::engine::emit::comun::Lowered;
use crate::engine::ir::{Expr, Round, Type};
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

pub(super) fn source(op: Rtl) -> Option<&'static str> {
    match op {
        Rtl::Slice => Some(SLICE),
        Rtl::Delete => Some(DELETE),
        Rtl::Insert => Some(INSERT),
        Rtl::ReplaceAll => Some(REPLACE),
        Rtl::SetLength => Some(SET_LENGTH),
        Rtl::PosEx => Some(POS_EX),
        Rtl::StrToIntDef => Some(TO_INT_DEF),
        Rtl::StrToFloatDef => Some(TO_FLOAT_DEF),
        _ => None,
    }
}

impl Node<'_> {
    pub(super) fn rtl(&mut self, op: Rtl, args: &[Expr]) -> Code {
        let key = if op == Rtl::ReplaceFirst {
            Rtl::ReplaceAll
        } else {
            op
        };
        if source(key).is_some() {
            self.helpers.insert(Helper::Rtl(key));
        }
        let int = |this: &mut Self, at: usize| this.coerce(&args[at], &Type::Int, Round::Truncate);
        let float = |this: &mut Self, at: usize| this.as_float(&args[at]);
        match op {
            Rtl::Slice => {
                let text = self.expr(&args[0]);
                let codes = vec![text, int(self, 1), int(self, 2)];
                call("_rtlSlice", codes)
            }
            Rtl::SetLength => {
                let text = self.expr(&args[0]);
                let codes = vec![text, int(self, 1)];
                call("_rtlSetLength", codes)
            }
            Rtl::StringOfChar => {
                let count = call("Math.max", vec![atom("0"), int(self, 1)]);
                let text = self.expr(&args[0]);
                method(text, "repeat", vec![count])
            }
            Rtl::Delete => {
                let text = self.expr(&args[0]);
                let codes = vec![text, int(self, 1), int(self, 2)];
                call("_rtlDelete", codes)
            }
            Rtl::Insert => {
                let codes = vec![self.expr(&args[0]), self.expr(&args[1]), int(self, 2)];
                call("_rtlInsert", codes)
            }
            Rtl::ReplaceAll | Rtl::ReplaceFirst => {
                let codes = vec![
                    self.expr(&args[0]),
                    self.expr(&args[1]),
                    self.expr(&args[2]),
                    atom((op == Rtl::ReplaceAll).to_string()),
                ];
                call("_rtlReplace", codes)
            }
            Rtl::PosEx => {
                let codes = vec![self.expr(&args[0]), self.expr(&args[1]), int(self, 2)];
                call("_rtlPosEx", codes)
            }
            Rtl::IntToHex => {
                let raw = int(self, 0);
                let value = if self.ty(&args[0]) == Type::Int {
                    atom(format!("(({}) >>> 0)", raw.print()))
                } else {
                    Code::Paren(Box::new(raw))
                };
                let width = call("Math.max", vec![atom("1"), int(self, 1)]);
                let digits = method(
                    method(value, "toString", vec![atom("16")]),
                    "toUpperCase",
                    vec![],
                );
                method(digits, "padStart", vec![width, atom("\"0\"")])
            }
            Rtl::StrToIntDef => {
                let codes = vec![self.expr(&args[0]), int(self, 1)];
                call("_rtlStrToIntDef", codes)
            }
            Rtl::StrToFloatDef => {
                let codes = vec![self.expr(&args[0]), float(self, 1)];
                call("_rtlStrToFloatDef", codes)
            }
            Rtl::IfThen => {
                let ty = self.ty(&args[1]);
                let condition = self.expr(&args[0]);
                let yes = self.coerce(&args[1], &ty, Round::Truncate);
                let no = self.coerce(&args[2], &ty, Round::Truncate);
                atom(format!(
                    "({} ? {} : {})",
                    condition.print(),
                    yes.print(),
                    no.print()
                ))
            }
            Rtl::Sin => call("Math.sin", vec![float(self, 0)]),
            Rtl::Cos => call("Math.cos", vec![float(self, 0)]),
            Rtl::ArcTan => call("Math.atan", vec![float(self, 0)]),
            Rtl::Ln => call("Math.log", vec![float(self, 0)]),
            Rtl::Exp => call("Math.exp", vec![float(self, 0)]),
            Rtl::Power => {
                let codes = vec![float(self, 0), float(self, 1)];
                call("Math.pow", codes)
            }
        }
    }
}
