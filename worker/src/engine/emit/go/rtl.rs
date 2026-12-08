use super::{Go, Helper};
use crate::engine::emit::code::{Code, atom, call};
use crate::engine::emit::comun::Lowered;
use crate::engine::ir::{Expr, Round, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = r#"func _rtlSlice(text string, start int, count int) string {
    from := max(start, 1) - 1
    if count <= 0 || from >= len(text) {
        return ""
    }
    return text[from:min(len(text), from+count)]
}"#;

const DELETE: &str = r#"func _rtlDelete(text string, from int, count int) string {
    if from < 1 || from > len(text) || count <= 0 {
        return text
    }
    end := min(len(text), from-1+count)
    return text[:from-1] + text[end:]
}"#;

const INSERT: &str = r#"func _rtlInsert(piece string, text string, at int) string {
    cut := min(max(at, 1), len(text)+1) - 1
    return text[:cut] + piece + text[cut:]
}"#;

const REPLACE: &str = r#"func _rtlReplace(text string, from string, to string, all bool) string {
    if from == "" {
        return text
    }
    if all {
        return strings.ReplaceAll(text, from, to)
    }
    return strings.Replace(text, from, to, 1)
}"#;

const SET_LENGTH: &str = r#"func _rtlSetLength(text string, size int) string {
    if size <= 0 {
        return ""
    }
    if size <= len(text) {
        return text[:size]
    }
    return text + strings.Repeat("\x00", size-len(text))
}"#;

const POS_EX: &str = r#"func _rtlPosEx(sub string, text string, start int) int {
    if sub == "" || start < 1 || start > len(text) {
        return 0
    }
    at := strings.Index(text[start-1:], sub)
    if at < 0 {
        return 0
    }
    return at + start
}"#;

const TO_INT_DEF: &str = r#"func _rtlStrToIntDef(text string, fallback int) int {
    value, err := strconv.ParseInt(strings.TrimLeft(text, " \t"), 10, 32)
    if err != nil {
        return fallback
    }
    return int(value)
}"#;

const TO_FLOAT_DEF: &str = r#"func _rtlStrToFloatDef(text string, fallback float64) float64 {
    trimmed := strings.TrimSpace(text)
    if trimmed == "" || strings.Trim(trimmed, "0123456789+-.eE") != "" {
        return fallback
    }
    value, err := strconv.ParseFloat(trimmed, 64)
    if err != nil {
        return fallback
    }
    return value
}"#;

const IF_THEN: &str = r#"func _rtlIfThen[T any](condition bool, yes T, no T) T {
    if condition {
        return yes
    }
    return no
}"#;

pub(super) fn source(op: Rtl) -> Option<(&'static str, &'static [&'static str])> {
    match op {
        Rtl::Slice => Some((SLICE, &[])),
        Rtl::Delete => Some((DELETE, &[])),
        Rtl::Insert => Some((INSERT, &[])),
        Rtl::ReplaceAll => Some((REPLACE, &["strings"])),
        Rtl::SetLength => Some((SET_LENGTH, &["strings"])),
        Rtl::PosEx => Some((POS_EX, &["strings"])),
        Rtl::StrToIntDef => Some((TO_INT_DEF, &["strconv", "strings"])),
        Rtl::StrToFloatDef => Some((TO_FLOAT_DEF, &["strconv", "strings"])),
        Rtl::IfThen => Some((IF_THEN, &[])),
        _ => None,
    }
}

impl Go<'_> {
    pub(super) fn rtl(&mut self, op: Rtl, args: &[Expr]) -> Code {
        let key = if op == Rtl::ReplaceFirst {
            Rtl::ReplaceAll
        } else {
            op
        };
        if source(key).is_some() {
            self.use_helper(Helper::Rtl(key));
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
                self.imports.insert("strings");
                let text = self.expr(&args[0]);
                let count = call("max", vec![atom("0"), int(self, 1)]);
                call("strings.Repeat", vec![text, count])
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
                self.imports.insert("fmt");
                let width = call("max", vec![atom("1"), int(self, 1)]);
                let unsigned = if self.ty(&args[0]) == Type::Int {
                    "uint32"
                } else {
                    "uint64"
                };
                let value = match &args[0] {
                    Expr::Int(n) if unsigned == "uint32" => atom((*n as i32 as u32).to_string()),
                    Expr::Int(n) => atom((*n as u64).to_string()),
                    _ => call(unsigned, vec![int(self, 0)]),
                };
                call("fmt.Sprintf", vec![atom("\"%0*X\""), width, value])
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
                call("_rtlIfThen", vec![condition, yes, no])
            }
            Rtl::Sin => {
                let codes = vec![float(self, 0)];
                self.math("math.Sin", codes)
            }
            Rtl::Cos => {
                let codes = vec![float(self, 0)];
                self.math("math.Cos", codes)
            }
            Rtl::ArcTan => {
                let codes = vec![float(self, 0)];
                self.math("math.Atan", codes)
            }
            Rtl::Ln => {
                let codes = vec![float(self, 0)];
                self.math("math.Log", codes)
            }
            Rtl::Exp => {
                let codes = vec![float(self, 0)];
                self.math("math.Exp", codes)
            }
            Rtl::Power => {
                let codes = vec![float(self, 0), float(self, 1)];
                self.math("math.Pow", codes)
            }
        }
    }

    fn math(&mut self, name: &str, args: Vec<Code>) -> Code {
        self.imports.insert("math");
        call(name, args)
    }
}
