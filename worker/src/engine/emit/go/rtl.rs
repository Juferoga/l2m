use super::{Go, Helper};
use crate::engine::emit::code::{Code, atom, call};
use crate::engine::emit::comun::{
    Lowered, RtlLowered, RtlStyle, RtlTarget, flag_lower, rtl_branches, rtl_source,
};
use crate::engine::ir::{Expr, Type};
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

const NOW: &str = r#"func _rtlNow() float64 {
    now := time.Now()
    _, offset := now.Zone()
    return float64(now.UnixMilli()+int64(offset)*1000)/86400000 + 25569
}"#;

const NEW_GUID: &str = r#"func _rtlNewGuid() string {
    var raw [16]byte
    _, _ = rand.Read(raw[:])
    raw[6] = raw[6]&0x0f | 0x40
    raw[8] = raw[8]&0x3f | 0x80
    return fmt.Sprintf("{%X-%X-%X-%X-%X}", raw[0:4], raw[4:6], raw[6:8], raw[8:10], raw[10:])
}"#;

type Source = (&'static str, &'static [&'static str]);

const SOURCES: &[(Rtl, Source)] = &[
    (Rtl::Slice, (SLICE, &[])),
    (Rtl::Delete, (DELETE, &[])),
    (Rtl::Insert, (INSERT, &[])),
    (Rtl::ReplaceAll, (REPLACE, &["strings"])),
    (Rtl::SetLength, (SET_LENGTH, &["strings"])),
    (Rtl::PosEx, (POS_EX, &["strings"])),
    (Rtl::StrToIntDef, (TO_INT_DEF, &["strconv", "strings"])),
    (Rtl::StrToFloatDef, (TO_FLOAT_DEF, &["strconv", "strings"])),
    (Rtl::IfThen, (IF_THEN, &[])),
    (Rtl::Now, (NOW, &["time"])),
    (Rtl::NewGuid, (NEW_GUID, &["crypto/rand", "fmt"])),
];

pub(super) const STYLE: RtlStyle = RtlStyle {
    snake: false,
    math: [
        "math.Sin",
        "math.Cos",
        "math.Atan",
        "math.Log",
        "math.Exp",
        "math.Pow",
    ],
    flag: flag_lower,
};

pub(super) fn source(op: Rtl) -> Option<Source> {
    rtl_source(SOURCES, op)
}

impl RtlLowered for Go<'_> {
    fn use_rtl(&mut self, key: Rtl) {
        self.use_helper(Helper::Rtl(key));
    }

    fn value_type(&self, expr: &Expr) -> Type {
        self.ty(expr)
    }

    fn float_value(&mut self, expr: &Expr) -> Code {
        self.as_float(expr)
    }

    fn import_math(&mut self) {
        self.imports.insert("math");
    }

    fn special(&mut self, op: Rtl, args: &[Expr]) -> Code {
        match op {
            Rtl::Now => {
                self.use_helper(Helper::Rtl(op));
                call("_rtlNow", Vec::new())
            }
            Rtl::NewGuid => {
                self.use_helper(Helper::Rtl(op));
                call("_rtlNewGuid", Vec::new())
            }
            Rtl::StringOfChar => {
                self.imports.insert("strings");
                let text = self.expr(&args[0]);
                let count = call("max", vec![atom("0"), self.rtl_int(&args[1])]);
                call("strings.Repeat", vec![text, count])
            }
            Rtl::IntToHex => {
                self.imports.insert("fmt");
                let width = call("max", vec![atom("1"), self.rtl_int(&args[1])]);
                let unsigned = if self.ty(&args[0]) == Type::Int {
                    "uint32"
                } else {
                    "uint64"
                };
                let value = match &args[0] {
                    Expr::Int(n) if unsigned == "uint32" => atom((*n as i32 as u32).to_string()),
                    Expr::Int(n) => atom((*n as u64).to_string()),
                    _ => call(unsigned, vec![self.rtl_int(&args[0])]),
                };
                call("fmt.Sprintf", vec![atom("\"%0*X\""), width, value])
            }
            _ => {
                self.use_helper(Helper::Rtl(op));
                call("_rtlIfThen", rtl_branches(self, args).into())
            }
        }
    }
}
