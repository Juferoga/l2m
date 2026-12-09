use super::{Helper, Rust};
use crate::engine::emit::code::{Code, atom, call, method};
use crate::engine::emit::comun::{RtlStyle, RtlTarget, flag_lower, rtl_source};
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

const NOW: &str = "fn _rtl_now() -> f64 {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as f64)
        .unwrap_or(0.0);
    millis / 86_400_000.0 + 25_569.0
}";

const NEW_GUID: &str = "fn _rtl_new_guid() -> String {
    use std::hash::{BuildHasher, Hasher};
    let state = std::collections::hash_map::RandomState::new();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    let mut raw = [0u8; 16];
    for (index, chunk) in raw.chunks_mut(8).enumerate() {
        let mut hasher = state.build_hasher();
        hasher.write_usize(index);
        hasher.write_u128(nanos);
        chunk.copy_from_slice(&hasher.finish().to_le_bytes());
    }
    raw[6] = (raw[6] & 0x0f) | 0x40;
    raw[8] = (raw[8] & 0x3f) | 0x80;
    let hex: String = raw.iter().map(|byte| format!(\"{byte:02X}\")).collect();
    format!(
        \"{{{}-{}-{}-{}-{}}}\",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}";

const SOURCES: &[(Rtl, &str)] = &[
    (Rtl::Slice, SLICE),
    (Rtl::Delete, DELETE),
    (Rtl::Insert, INSERT),
    (Rtl::ReplaceAll, REPLACE),
    (Rtl::SetLength, SET_LENGTH),
    (Rtl::PosEx, POS_EX),
    (Rtl::StrToIntDef, TO_INT_DEF),
    (Rtl::StrToFloatDef, TO_FLOAT_DEF),
    (Rtl::IfThen, IF_THEN),
    (Rtl::Now, NOW),
    (Rtl::NewGuid, NEW_GUID),
];

pub(super) const STYLE: RtlStyle = RtlStyle {
    snake: true,
    math: [
        "f64::sin",
        "f64::cos",
        "f64::atan",
        "f64::ln",
        "f64::exp",
        "f64::powf",
    ],
    flag: flag_lower,
};

pub(super) fn source(op: Rtl) -> Option<&'static str> {
    rtl_source(SOURCES, op)
}

impl RtlTarget for Rust<'_> {
    fn rtl_type(&self, expr: &Expr) -> Type {
        self.ty(expr)
    }

    fn rtl_expr(&mut self, expr: &Expr) -> Code {
        self.expr(expr)
    }

    fn rtl_text(&mut self, expr: &Expr) -> Code {
        self.str_arg(expr)
    }

    fn rtl_value(&mut self, expr: &Expr, ty: &Type) -> Code {
        self.coerce(expr, ty, Round::Truncate)
    }

    fn rtl_float(&mut self, expr: &Expr) -> Code {
        self.as_float(expr)
    }

    fn rtl_helper(&mut self, key: Rtl, name: &'static str, args: Vec<Code>) -> Code {
        self.helper_call(Helper::Rtl(key), name, args)
    }

    fn rtl_special(&mut self, op: Rtl, args: &[Expr]) -> Code {
        match op {
            Rtl::Now => self.helper_call(Helper::Rtl(op), "_rtl_now", Vec::new()),
            Rtl::NewGuid => self.helper_call(Helper::Rtl(op), "_rtl_new_guid", Vec::new()),
            Rtl::StringOfChar => {
                let count = self.rtl_int(&args[1]);
                let count = call("std::cmp::max", vec![atom("0i64"), count]);
                let count = super::cast(count, "usize");
                method(self.str_view(&args[0]), "repeat", vec![count])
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
                    _ => super::cast(self.rtl_int(&args[0]), unsigned),
                };
                let digits = self.rtl_int(&args[1]);
                atom(format!(
                    "format!(\"{{:0>w$X}}\", {}, w = std::cmp::max(1i64, {}) as usize)",
                    value.print(),
                    digits.print()
                ))
            }
            _ => {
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
        }
    }
}
