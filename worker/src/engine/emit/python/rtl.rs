use super::Python;
use crate::engine::emit::code::{Code, atom, call};
use crate::engine::emit::comun::{
    RtlLowered, RtlStyle, RtlTarget, flag_title, rtl_branches, rtl_source,
};
use crate::engine::ir::{Expr, Round, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = r#"def _rtl_slice(text, start, count):
    begin = max(start, 1) - 1
    return text[begin:begin + count] if count > 0 else """#;

const DELETE: &str = r#"def _rtl_delete(text, start, count):
    if start < 1 or start > len(text) or count <= 0:
        return text
    return text[:start - 1] + text[start - 1 + count:]"#;

const INSERT: &str = r#"def _rtl_insert(piece, text, at):
    cut = min(max(at, 1), len(text) + 1) - 1
    return text[:cut] + piece + text[cut:]"#;

const REPLACE: &str = r#"def _rtl_replace(text, old, new, every):
    if not old:
        return text
    return text.replace(old, new, -1 if every else 1)"#;

const SET_LENGTH: &str = r#"def _rtl_set_length(text, size):
    size = max(size, 0)
    return text[:size] if size <= len(text) else text + "\0" * (size - len(text))"#;

const POS_EX: &str = r#"def _rtl_pos_ex(sub, text, start):
    if not sub or start < 1 or start > len(text):
        return 0
    return text.find(sub, start - 1) + 1"#;

const TO_INT_DEF: &str = r#"def _rtl_str_to_int_def(text, fallback):
    if re.fullmatch(r"\s*[+-]?\d+", text):
        value = int(text)
        if -2147483648 <= value <= 2147483647:
            return value
    return fallback"#;

const TO_FLOAT_DEF: &str = r#"def _rtl_str_to_float_def(text, fallback):
    trimmed = text.strip()
    if re.fullmatch(r"[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?", trimmed):
        return float(trimmed)
    return fallback"#;

pub(super) const INT_DIV: &str = r#"def _rtl_div(left, right):
    quotient = abs(left) // abs(right)
    return quotient if (left < 0) == (right < 0) else -quotient


def _rtl_mod(left, right):
    return left - right * _rtl_div(left, right)"#;

pub(super) const BITS: &str = include_str!("rtl/bits.py");

type Source = (&'static str, &'static [&'static str]);

const SOURCES: &[(Rtl, Source)] = &[
    (Rtl::Slice, (SLICE, &[])),
    (Rtl::Delete, (DELETE, &[])),
    (Rtl::Insert, (INSERT, &[])),
    (Rtl::ReplaceAll, (REPLACE, &[])),
    (Rtl::SetLength, (SET_LENGTH, &[])),
    (Rtl::PosEx, (POS_EX, &[])),
    (Rtl::StrToIntDef, (TO_INT_DEF, &["re"])),
    (Rtl::StrToFloatDef, (TO_FLOAT_DEF, &["re"])),
];

pub(super) const STYLE: RtlStyle = RtlStyle {
    snake: true,
    math: [
        "math.sin",
        "math.cos",
        "math.atan",
        "math.log",
        "math.exp",
        "math.pow",
    ],
    flag: flag_title,
};

pub(super) fn source(op: Rtl) -> Option<Source> {
    rtl_source(SOURCES, op)
}

impl RtlLowered for Python<'_> {
    fn use_rtl(&mut self, key: Rtl) {
        self.rtl.insert(key);
    }

    fn value_type(&self, expr: &Expr) -> Type {
        self.ty(expr)
    }

    fn float_value(&mut self, expr: &Expr) -> Code {
        self.coerce(expr, &Type::Float, Round::Truncate)
    }

    fn import_math(&mut self) {
        self.imports.insert("math");
    }

    fn special(&mut self, op: Rtl, args: &[Expr]) -> Code {
        match op {
            Rtl::Now => {
                self.imports.insert("datetime");
                atom(
                    "((datetime.datetime.now() - datetime.datetime(1899, 12, 30)).total_seconds() / 86400)",
                )
            }
            Rtl::NewGuid => {
                self.imports.insert("uuid");
                atom("(\"{\" + str(uuid.uuid4()).upper() + \"}\")")
            }
            Rtl::StringOfChar => {
                let text = self.expr(&args[0]);
                let count = call("max", vec![atom("0"), self.rtl_int(&args[1])]);
                atom(format!("({} * {})", text.print(), count.print()))
            }
            Rtl::IntToHex => {
                let width = call("max", vec![atom("1"), self.rtl_int(&args[1])]);
                let value = self.rtl_int(&args[0]);
                let mask = if self.ty(&args[0]) == Type::Int {
                    "0xFFFFFFFF"
                } else {
                    "0xFFFFFFFFFFFFFFFF"
                };
                atom(format!(
                    "(\"%0*X\" % ({}, ({}) & {mask}))",
                    width.print(),
                    value.print()
                ))
            }
            _ => {
                let [condition, yes, no] = rtl_branches(self, args);
                atom(format!(
                    "({} if {} else {})",
                    yes.print(),
                    condition.print(),
                    no.print()
                ))
            }
        }
    }
}
