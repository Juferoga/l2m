use super::{Helper, Rust};
use crate::engine::emit::code::{Code, atom, call, method};
use crate::engine::ir::{Expr, Round, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = "fn _rtl_slice(text: &str, start: i64, count: i64) -> String {
    let bytes = text.as_bytes();
    let from = (std::cmp::max(start, 1) - 1) as usize;
    if count <= 0 || from >= bytes.len() {
        return String::new();
    }
    let end = std::cmp::min(bytes.len() as i64, from as i64 + count) as usize;
    String::from_utf8_lossy(&bytes[from..end]).into_owned()
}";

const DELETE: &str = "fn _rtl_delete(text: &str, start: i64, count: i64) -> String {
    let bytes = text.as_bytes();
    if start < 1 || start > bytes.len() as i64 || count <= 0 {
        return text.to_string();
    }
    let from = (start - 1) as usize;
    let end = std::cmp::min(bytes.len() as i64, start - 1 + count) as usize;
    let mut kept = bytes[..from].to_vec();
    kept.extend_from_slice(&bytes[end..]);
    String::from_utf8_lossy(&kept).into_owned()
}";

const INSERT: &str = "fn _rtl_insert(piece: &str, text: &str, at: i64) -> String {
    let bytes = text.as_bytes();
    let cut = (std::cmp::min(std::cmp::max(at, 1), bytes.len() as i64 + 1) - 1) as usize;
    let mut joined = bytes[..cut].to_vec();
    joined.extend_from_slice(piece.as_bytes());
    joined.extend_from_slice(&bytes[cut..]);
    String::from_utf8_lossy(&joined).into_owned()
}";

const REPLACE: &str = "fn _rtl_replace(text: &str, old: &str, new: &str, every: bool) -> String {
    if old.is_empty() {
        text.to_string()
    } else if every {
        text.replace(old, new)
    } else {
        text.replacen(old, new, 1)
    }
}";

const SET_LENGTH: &str = "fn _rtl_set_length(text: &str, size: i64) -> String {
    let size = std::cmp::max(size, 0) as usize;
    let bytes = text.as_bytes();
    if size <= bytes.len() {
        String::from_utf8_lossy(&bytes[..size]).into_owned()
    } else {
        format!(\"{}{}\", text, \"\\0\".repeat(size - bytes.len()))
    }
}";

const POS_EX: &str = "fn _rtl_pos_ex(sub: &str, text: &str, start: i64) -> i64 {
    let bytes = text.as_bytes();
    if sub.is_empty() || start < 1 || start > bytes.len() as i64 {
        return 0;
    }
    let from = (start - 1) as usize;
    let needle = sub.as_bytes();
    match bytes[from..]
        .windows(needle.len())
        .position(|window| window == needle)
    {
        Some(at) => (from + at) as i64 + 1,
        None => 0,
    }
}";

const TO_INT_DEF: &str = "fn _rtl_str_to_int_def(text: &str, fallback: i64) -> i64 {
    match text.trim_start().parse::<i32>() {
        Ok(value) => i64::from(value),
        Err(_) => fallback,
    }
}";

const TO_FLOAT_DEF: &str = "fn _rtl_str_to_float_def(text: &str, fallback: f64) -> f64 {
    let trimmed = text.trim();
    let plain = trimmed
        .chars()
        .all(|ch| ch.is_ascii_digit() || \"+-.eE\".contains(ch));
    if trimmed.is_empty() || !plain {
        return fallback;
    }
    trimmed.parse().unwrap_or(fallback)
}";

const IF_THEN: &str = "fn _rtl_if_then<T>(condition: bool, yes: T, no: T) -> T {
    if condition { yes } else { no }
}";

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
        Rtl::IfThen => Some(IF_THEN),
        _ => None,
    }
}

impl Rust<'_> {
    pub(super) fn rtl(&mut self, op: Rtl, args: &[Expr]) -> Code {
        let int = |this: &mut Self, at: usize| this.coerce(&args[at], &Type::Int, Round::Truncate);
        let float = |this: &mut Self, at: usize| this.as_float(&args[at]);
        match op {
            Rtl::Slice => {
                let codes = vec![self.str_arg(&args[0]), int(self, 1), int(self, 2)];
                self.helper_call(Helper::Rtl(op), "_rtl_slice", codes)
            }
            Rtl::SetLength => {
                let codes = vec![self.str_arg(&args[0]), int(self, 1)];
                self.helper_call(Helper::Rtl(op), "_rtl_set_length", codes)
            }
            Rtl::StringOfChar => {
                let count = call("std::cmp::max", vec![atom("0i64"), int(self, 1)]);
                let count = super::cast(count, "usize");
                method(self.str_view(&args[0]), "repeat", vec![count])
            }
            Rtl::Delete => {
                let codes = vec![self.str_arg(&args[0]), int(self, 1), int(self, 2)];
                self.helper_call(Helper::Rtl(op), "_rtl_delete", codes)
            }
            Rtl::Insert => {
                let codes = vec![self.str_arg(&args[0]), self.str_arg(&args[1]), int(self, 2)];
                self.helper_call(Helper::Rtl(op), "_rtl_insert", codes)
            }
            Rtl::ReplaceAll | Rtl::ReplaceFirst => {
                let key = Rtl::ReplaceAll;
                let codes = vec![
                    self.str_arg(&args[0]),
                    self.str_arg(&args[1]),
                    self.str_arg(&args[2]),
                    atom((op == Rtl::ReplaceAll).to_string()),
                ];
                self.helper_call(Helper::Rtl(key), "_rtl_replace", codes)
            }
            Rtl::PosEx => {
                let codes = vec![self.str_arg(&args[0]), self.str_arg(&args[1]), int(self, 2)];
                self.helper_call(Helper::Rtl(op), "_rtl_pos_ex", codes)
            }
            Rtl::IntToHex => {
                let unsigned = if self.ty(&args[0]) == Type::Int {
                    "u32"
                } else {
                    "u64"
                };
                let value = match &args[0] {
                    Expr::Int(n) if unsigned == "u32" => atom(format!("{}u32", *n as i32 as u32)),
                    Expr::Int(n) => atom(format!("{}u64", *n as u64)),
                    _ => super::cast(int(self, 0), unsigned),
                };
                let digits = int(self, 1);
                atom(format!(
                    "format!(\"{{:0>w$X}}\", {}, w = std::cmp::max(1i64, {}) as usize)",
                    value.print(),
                    digits.print()
                ))
            }
            Rtl::StrToIntDef => {
                let codes = vec![self.str_arg(&args[0]), int(self, 1)];
                self.helper_call(Helper::Rtl(op), "_rtl_str_to_int_def", codes)
            }
            Rtl::StrToFloatDef => {
                let codes = vec![self.str_arg(&args[0]), float(self, 1)];
                self.helper_call(Helper::Rtl(op), "_rtl_str_to_float_def", codes)
            }
            Rtl::IfThen => {
                let ty = self.ty(&args[1]);
                let condition = self.expr(&args[0]);
                let (yes, no) = if ty == Type::Str {
                    (self.owned(&args[1]), self.owned(&args[2]))
                } else {
                    (
                        self.coerce(&args[1], &ty, Round::Truncate),
                        self.coerce(&args[2], &ty, Round::Truncate),
                    )
                };
                self.helper_call(Helper::Rtl(op), "_rtl_if_then", vec![condition, yes, no])
            }
            Rtl::Sin => call("f64::sin", vec![float(self, 0)]),
            Rtl::Cos => call("f64::cos", vec![float(self, 0)]),
            Rtl::ArcTan => call("f64::atan", vec![float(self, 0)]),
            Rtl::Ln => call("f64::ln", vec![float(self, 0)]),
            Rtl::Exp => call("f64::exp", vec![float(self, 0)]),
            Rtl::Power => {
                let codes = vec![float(self, 0), float(self, 1)];
                call("f64::powf", codes)
            }
        }
    }
}
