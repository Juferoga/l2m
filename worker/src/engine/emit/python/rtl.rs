use super::Python;
use crate::engine::emit::code::{Code, atom, call};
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

pub(super) fn source(op: Rtl) -> Option<(&'static str, &'static [&'static str])> {
    match op {
        Rtl::Slice => Some((SLICE, &[])),
        Rtl::Delete => Some((DELETE, &[])),
        Rtl::Insert => Some((INSERT, &[])),
        Rtl::ReplaceAll => Some((REPLACE, &[])),
        Rtl::SetLength => Some((SET_LENGTH, &[])),
        Rtl::PosEx => Some((POS_EX, &[])),
        Rtl::StrToIntDef => Some((TO_INT_DEF, &["re"])),
        Rtl::StrToFloatDef => Some((TO_FLOAT_DEF, &["re"])),
        _ => None,
    }
}

impl Python<'_> {
    pub(super) fn rtl(&mut self, op: Rtl, args: &[Expr]) -> Code {
        let key = if op == Rtl::ReplaceFirst {
            Rtl::ReplaceAll
        } else {
            op
        };
        if source(key).is_some() {
            self.rtl.insert(key);
        }
        let int = |this: &mut Self, at: usize| this.coerce(&args[at], &Type::Int, Round::Truncate);
        let float =
            |this: &mut Self, at: usize| this.coerce(&args[at], &Type::Float, Round::Truncate);
        match op {
            Rtl::Slice => {
                let text = self.expr(&args[0]);
                let codes = vec![text, int(self, 1), int(self, 2)];
                call("_rtl_slice", codes)
            }
            Rtl::SetLength => {
                let text = self.expr(&args[0]);
                let codes = vec![text, int(self, 1)];
                call("_rtl_set_length", codes)
            }
            Rtl::StringOfChar => {
                let text = self.expr(&args[0]);
                let count = call("max", vec![atom("0"), int(self, 1)]);
                atom(format!("({} * {})", text.print(), count.print()))
            }
            Rtl::Delete => {
                let text = self.expr(&args[0]);
                let codes = vec![text, int(self, 1), int(self, 2)];
                call("_rtl_delete", codes)
            }
            Rtl::Insert => {
                let codes = vec![self.expr(&args[0]), self.expr(&args[1]), int(self, 2)];
                call("_rtl_insert", codes)
            }
            Rtl::ReplaceAll | Rtl::ReplaceFirst => {
                let codes = vec![
                    self.expr(&args[0]),
                    self.expr(&args[1]),
                    self.expr(&args[2]),
                    atom(if op == Rtl::ReplaceAll {
                        "True"
                    } else {
                        "False"
                    }),
                ];
                call("_rtl_replace", codes)
            }
            Rtl::PosEx => {
                let codes = vec![self.expr(&args[0]), self.expr(&args[1]), int(self, 2)];
                call("_rtl_pos_ex", codes)
            }
            Rtl::IntToHex => {
                let width = call("max", vec![atom("1"), int(self, 1)]);
                let value = int(self, 0);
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
            Rtl::StrToIntDef => {
                let codes = vec![self.expr(&args[0]), int(self, 1)];
                call("_rtl_str_to_int_def", codes)
            }
            Rtl::StrToFloatDef => {
                let codes = vec![self.expr(&args[0]), float(self, 1)];
                call("_rtl_str_to_float_def", codes)
            }
            Rtl::IfThen => {
                let ty = self.ty(&args[1]);
                let condition = self.expr(&args[0]);
                let yes = self.coerce(&args[1], &ty, Round::Truncate);
                let no = self.coerce(&args[2], &ty, Round::Truncate);
                atom(format!(
                    "({} if {} else {})",
                    yes.print(),
                    condition.print(),
                    no.print()
                ))
            }
            Rtl::Sin => self.math("sin", args),
            Rtl::Cos => self.math("cos", args),
            Rtl::ArcTan => self.math("atan", args),
            Rtl::Ln => self.math("log", args),
            Rtl::Exp => self.math("exp", args),
            Rtl::Power => self.math("pow", args),
        }
    }

    fn math(&mut self, name: &str, args: &[Expr]) -> Code {
        self.imports.insert("math");
        let codes = args
            .iter()
            .map(|arg| self.coerce(arg, &Type::Float, Round::Truncate))
            .collect();
        call(format!("math.{name}"), codes)
    }
}
