use super::{Helper, Java};
use crate::engine::emit::code::{Code, atom, call, method};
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

impl Java<'_> {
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
        let float =
            |this: &mut Self, at: usize| this.coerce(&args[at], &Type::Float, Round::Truncate);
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
                let count = int(self, 1);
                let text = self.expr(&args[0]);
                method(
                    text,
                    "repeat",
                    vec![call("Math.max", vec![atom("0"), count])],
                )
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
                let digits = int(self, 1);
                let value = int(self, 0);
                let width = call("Math.max", vec![atom("1"), digits]);
                let pattern = atom(format!("\"%0\" + {} + \"X\"", width.print()));
                call("String.format", vec![pattern, value])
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
