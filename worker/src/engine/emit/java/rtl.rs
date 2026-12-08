use super::{Helper, Java};
use crate::engine::emit::code::{Code, atom, call};
use crate::engine::emit::comun::{
    C_MATH, RtlLowered, RtlStyle, RtlTarget, c_repeat, flag_lower, rtl_branches, rtl_source,
    ternary,
};
use crate::engine::ir::{Expr, Round, Type};
use crate::engine::rtl::Rtl;

const SLICE: &str = r#"private static String _rtlSlice(String text, int start, int count) {
    int from = Math.max(start, 1) - 1;
    if (count <= 0 || from >= text.length()) {
        return "";
    }
    return text.substring(from, (int) Math.min((long) text.length(), (long) from + count));
}"#;

const DELETE: &str = r#"private static String _rtlDelete(String text, int from, int count) {
    if (from < 1 || from > text.length() || count <= 0) {
        return text;
    }
    int end = (int) Math.min((long) text.length(), (long) from - 1 + count);
    return text.substring(0, from - 1) + text.substring(end);
}"#;

const INSERT: &str = r#"private static String _rtlInsert(String piece, String text, int at) {
    int cut = Math.min(Math.max(at, 1), text.length() + 1) - 1;
    return text.substring(0, cut) + piece + text.substring(cut);
}"#;

const REPLACE: &str = r#"private static String _rtlReplace(String text, String from, String to, boolean all) {
    if (from.isEmpty()) {
        return text;
    }
    if (all) {
        return text.replace(from, to);
    }
    return text.replaceFirst(java.util.regex.Pattern.quote(from), java.util.regex.Matcher.quoteReplacement(to));
}"#;

const SET_LENGTH: &str = r#"private static String _rtlSetLength(String text, int size) {
    if (size <= 0) {
        return "";
    }
    return size <= text.length() ? text.substring(0, size) : text + "\0".repeat(size - text.length());
}"#;

const POS_EX: &str = r#"private static int _rtlPosEx(String sub, String text, int start) {
    if (sub.isEmpty() || start < 1 || start > text.length()) {
        return 0;
    }
    return text.indexOf(sub, start - 1) + 1;
}"#;

const TO_INT_DEF: &str = r#"private static int _rtlStrToIntDef(String text, int fallback) {
    try {
        return Integer.parseInt(text.stripLeading());
    } catch (NumberFormatException error) {
        return fallback;
    }
}"#;

const TO_FLOAT_DEF: &str = r#"private static double _rtlStrToFloatDef(String text, double fallback) {
    String trimmed = text.strip();
    if (!trimmed.matches("[+-]?(\\d+(\\.\\d*)?|\\.\\d+)([eE][+-]?\\d+)?")) {
        return fallback;
    }
    return Double.parseDouble(trimmed);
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
