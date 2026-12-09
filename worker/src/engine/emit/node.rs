use super::code::{Assoc, Code, atom, bin, call, index, method, prop, un};
use super::comun::{
    self, Branch, Group, Grouped, LoopStyle, Looping, Lowered, Scaling, Sink, StorageApi,
    braced_loop, entry_bindings, entry_parameters, finish_sql, flag_lower, group_builtin, jump,
    plain_literal, position, rescaled, scaled_expr, storage_builtin, storage_chr, storage_line,
    storage_ord, storage_read, substring, unary, write_storage_source,
};
use std::borrow::Cow;
use std::collections::BTreeSet;

use super::{
    DIVISION_SCALE, EXACT_DIGITS, FLOAT_SCALE, Names, Piece, SqlSyntax, Style, Writer,
    assign_names, compound_line, compound_op, concat_parts, constant_literal, division_scale,
    entry_uses_sql, exact_scale, format_pieces, global_lines, has_literal_text, holder_lines,
    is_library, literal_labels, literal_number, literal_scale, log_pieces, may_exceed,
    natural_scale, power_exponent, power_of_ten, quote, scaled_literal, sql_head, sql_routines,
    store_picture, switch_has_break, switch_to_if, write_globals, write_holders,
};
use crate::engine::ir::{
    BinOp, Builtin, ClassId, Expr, Label, MethodKind, Picture, Place, Program, ProgramKind, Round,
    RoutineId, Spec, Sql, SqlAction, Stmt, StorageView, Type, UnOp, Var, VarId, has_cursor,
    has_files, has_sql, reads_stdin,
};
use crate::engine::rtl::Rtl;
use crate::model::DisplayMode;

mod colecciones;
mod rtl;

emitter_sources!("node", &["function "], &[], '/');

mod excepciones;

const RESERVED: &str = "
    break case catch class const constructor continue debugger default delete do else export
    extends false finally for function if import in instanceof new null return super switch
    this throw true try typeof var void while with yield let static enum await implements
    package protected interface private public arguments eval undefined NaN Infinity db
    useDb sqlCursors sqlResult sqlQuery sqlUpdate sqlCommand sqlOpen sqlFetch sqlClose
    sqlFailure sqlScaled sqlInt sqlText logger console process Math Number String Array
    Object Buffer pathToFileURL main nodeFs cobFiles filePath fileStatus fileOpen fileClose fileRead
    fileRecord fileWrite recNum recDigits groupOverpunch groupRaw groupCompare
";

const P_OR: u8 = 3;
const P_AND: u8 = 4;
const P_BOR: u8 = 5;
const P_BXOR: u8 = 6;
const P_BAND: u8 = 7;
const P_EQ: u8 = 8;
const P_REL: u8 = 9;
const P_SHIFT: u8 = 10;
const P_ADD: u8 = 11;
const P_MUL: u8 = 12;
const P_POW: u8 = 13;
const P_UNARY: u8 = 14;

const ROUND_DIV: &str = "function roundDiv(value, divisor) {
    const half = divisor / 2n;
    return (value < 0n ? value - half : value + half) / divisor;
}";

const FORMAT_SCALED: &str = "function formatScaled(value, scale) {
    const sign = value < 0n ? \"-\" : \"\";
    const digits = (value < 0n ? -value : value).toString().padStart(scale + 1, \"0\");
    if (scale === 0) {
        return sign + digits;
    }
    return `${sign}${digits.slice(0, -scale)}.${digits.slice(-scale)}`;
}";

const FORMAT_PICTURE: &str = "function fmtPic(value, digits, scale, signed = false) {
    const scaled = BigInt(value);
    const width = digits + scale;
    let text = (scaled < 0n ? -scaled : scaled).toString().padStart(width, \"0\").slice(-width);
    if (scale > 0) {
        text = `${text.slice(0, digits)}.${text.slice(digits)}`;
    }
    if (!signed) {
        return text;
    }
    return (scaled < 0n ? \"-\" : \"+\") + text;
}";

const FLOOR_DIV: &str = "function floorDiv(value, divisor) {
    const quotient = value / divisor;
    return value % divisor < 0n ? quotient - 1n : quotient;
}";

const CURRENT_DATE: &str = "function currentDate() {
    const now = new Date();
    const pad = (value) => String(Math.trunc(Math.abs(value))).padStart(2, \"0\");
    const offset = -now.getTimezoneOffset();
    const date = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}`;
    const time = `${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}${pad(now.getMilliseconds() / 10)}`;
    return `${date}${time}${offset < 0 ? \"-\" : \"+\"}${pad(offset / 60)}${pad(offset % 60)}`;
}";

const SCALE_FLOAT: &str = "function scaleFloat(value, scale) {
    return BigInt(Math.round(value * 10 ** scale));
}";

const FIT_PICTURE: &str = "function fitPic(value, width, signed = false) {
    const limit = 10n ** BigInt(width);
    const kept = value % limit;
    return signed || kept >= 0n ? kept : -kept;
}";

const ROUND_HALF_EVEN: &str = "function roundHalfEven(value) {
    const floor = Math.floor(value);
    if (value - floor !== 0.5) {
        return Math.round(value);
    }
    return floor % 2 === 0 ? floor : floor + 1;
}";

const NUMVAL: &str = "function numval(text, scale) {
    let end = text.length;
    while (end > 0 && (text[end - 1] === \" \" || text[end - 1] === \"\\0\")) {
        end--;
    }
    let digits = \"\";
    let decimals = 0;
    let point = false;
    let sign = 0;
    for (let i = 0; i < end; i++) {
        const ch = text[i];
        const pair = text.slice(i, i + 2).toUpperCase();
        if (i + 1 < end && (pair === \"CR\" || pair === \"DB\")) {
            sign = -1;
            break;
        }
        if (ch >= \"0\" && ch <= \"9\") {
            if (ch === \"0\" && digits === \"\" && !point) {
                continue;
            }
            digits += ch;
            decimals += point ? 1 : 0;
        } else if (ch === \"+\" || ch === \"-\") {
            sign = sign === 0 ? (ch === \"-\" ? -1 : 1) : sign;
        } else if (ch === \".\") {
            point = true;
        }
    }
    digits = decimals > scale
        ? digits.slice(0, digits.length - (decimals - scale))
        : digits + \"0\".repeat(scale - decimals);
    const value = BigInt(digits === \"\" ? \"0\" : digits);
    return sign < 0 ? -value : value;
}";

const TEST_NUMVAL: &str = "function testNumval(text) {
    const size = text.length;
    const digit = (ch) => ch >= \"0\" && ch <= \"9\";
    if (size === 0) {
        return 1;
    }
    let n = 0;
    let sign = false;
    for (; n < size; n++) {
        const ch = text[n];
        if (digit(ch) || ch === \".\") {
            break;
        }
        if (ch === \"+\" || ch === \"-\") {
            if (sign) {
                return n + 1;
            }
            sign = true;
        } else if (ch !== \" \") {
            return n + 1;
        }
    }
    if (n === size) {
        return size + 1;
    }
    let digits = 0;
    let point = false;
    let space = false;
    for (; n < size; n++) {
        const ch = text[n];
        if (digit(ch)) {
            digits++;
            if (digits > 38 || space) {
                return n + 1;
            }
        } else if (ch === \".\") {
            if (point || space) {
                return n + 1;
            }
            point = true;
            if (digits > 0 && !digit(text[n - 1])) {
                return n + 1;
            }
            if (digits === 0 && n < size - 1 && !digit(text[n + 1])) {
                return n + 2;
            }
        } else if (ch === \" \") {
            space = true;
        } else if (ch === \"+\" || ch === \"-\") {
            if (sign) {
                return n + 1;
            }
            n++;
            break;
        } else if (ch === \"C\" || ch === \"D\") {
            if (sign) {
                return n + 1;
            }
            if (n < size - 1 && text[n + 1] === (ch === \"C\" ? \"R\" : \"B\")) {
                n += 2;
                break;
            }
            return n + 2;
        } else {
            return n + 1;
        }
    }
    if (digits === 0) {
        return size + 1;
    }
    for (; n < size; n++) {
        if (text[n] !== \" \") {
            return n + 1;
        }
    }
    return 0;
}";

const GROUP_RAW: &str = r#"function groupRaw(raw, formatted) {
    return raw || formatted;
}"#;

const GROUP_OVERPUNCH: &str = r#"function groupOverpunch(value, leading) {
    const chars = value.split("");
    const source = leading ? chars.length - 1 : 0;
    const target = leading ? 0 : chars.length - 1;
    const sign = value.charCodeAt(source);
    const digit = value.charCodeAt(target);
    if (sign >= 112 && sign <= 121 && digit >= 48 && digit <= 57) {
        chars[source] = String.fromCharCode(sign - 112 + 48);
        chars[target] = String.fromCharCode(digit - 48 + 112);
        return chars.join("");
    }
    return value;
}"#;

const GROUP_COMPARE: &str = r#"function groupCompare(left, right) {
    const a = Buffer.from(left);
    const b = Buffer.from(right);
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
        const l = a[i] ?? 32;
        const r = b[i] ?? 32;
        if (l !== r) return l - r;
    }
    return 0;
}"#;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Helper {
    ReadLine,
    FloorDiv,
    CurrentDate,
    ScaleFloat,
    FitPicture,
    RoundDiv,
    FormatScaled,
    FormatPicture,
    RoundHalfEven,
    NumVal,
    TestNumVal,
    Sql,
    SqlCursors,
    Files,
    Records,
    GroupRaw,
    GroupCompare,
    GroupOverpunch,
    Rtl(Rtl),
}

const READ_LINE: &str = r#"function acceptLine() {
    const byte = Buffer.alloc(1);
    const bytes = [];
    while (nodeFs.readSync(0, byte, 0, 1, null) !== 0 && byte[0] !== 10) {
        bytes.push(byte[0]);
    }
    if (bytes.at(-1) === 13) {
        bytes.pop();
    }
    return Buffer.from(bytes).toString("utf8");
}"#;

struct Node<'a> {
    program: &'a Program,
    names: Names,
    w: Writer,
    loops: usize,
    helpers: BTreeSet<Helper>,
    collections: BTreeSet<crate::engine::colecciones::Kind>,
    ret: Option<Type>,
    constructing: bool,
    asyncs: BTreeSet<RoutineId>,
    async_entry: bool,
    caught: Vec<String>,
}

fn exact_integers(program: &Program) -> Cow<'_, Program> {
    let wide: Vec<VarId> = program
        .pictures
        .iter()
        .filter(|(_, picture)| picture.scale == 0 && picture.digits > EXACT_DIGITS)
        .map(|(id, _)| *id)
        .filter(|id| widened(&program.var(*id).ty).is_some())
        .collect();
    if wide.is_empty() {
        return Cow::Borrowed(program);
    }
    let mut program = program.clone();
    for id in wide {
        let var = &mut program.vars[id.0];
        if let Some(ty) = widened(&var.ty) {
            var.ty = ty;
        }
    }
    Cow::Owned(program)
}

fn widened(ty: &Type) -> Option<Type> {
    match ty {
        Type::Long => Some(Type::Decimal(0)),
        Type::Array(inner, size) => Some(Type::Array(Box::new(widened(inner)?), *size)),
        _ => None,
    }
}

pub fn generate(program: &Program, fragment: bool) -> String {
    let exact = exact_integers(program);
    let program: &Program = &exact;
    let names = assign_names(
        program,
        &Style {
            snake: false,
            reserved: reserved(),
            entry: "main",
            public_pascal: false,
        },
    );
    let mut generator = Node {
        program,
        names,
        w: Writer::new("  "),
        loops: 0,
        helpers: BTreeSet::new(),
        collections: BTreeSet::new(),
        ret: None,
        constructing: false,
        asyncs: sql_routines(program),
        async_entry: false,
        caught: Vec::new(),
    };
    generator.async_entry = entry_uses_sql(program, &generator.asyncs);
    let library = is_library(program) || program.link.called();
    if !fragment {
        let mut imported = BTreeSet::new();
        for dep in &program.link.deps {
            generator.w.line(format!(
                "import * as {} from \"./{}\";",
                dep.instance, dep.import
            ));
        }
        for holder in &program.link.holders {
            if imported.insert(holder.type_name.clone()) {
                generator.w.line(format!(
                    "import {{ {} }} from \"./{}\";",
                    holder.type_name, holder.import
                ));
            }
        }
        if has_files(program) || reads_stdin(program) {
            generator.w.line("import * as nodeFs from \"node:fs\";");
        }
        if !library {
            generator
                .w
                .line("import { pathToFileURL } from \"node:url\";");
            generator.w.blank();
        }
        generator.w.line("const logger = console;");
        generator.w.blank();
    }
    generator.module(fragment);
    generator.helpers();
    if !fragment && !library {
        generator.w.blank();
        generator.w.open(
            "if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {",
        );
        if generator.async_entry {
            generator.w.line("await main();");
        } else {
            generator.w.line("main();");
        }
        generator.w.close("}");
    }
    generator.w.finish()
}

const STORAGE_API: StorageApi = StorageApi {
    text: "_cobolText",
    number: "_cobolNumber",
    write_text: "_cobolWriteText",
    write_number: "_cobolWriteNumber",
    display: "_cobolDisplay",
    numeric: "_cobolNumeric",
    flag: flag_lower,
    slice: Node::storage_slice,
};

const LOOPS: LoopStyle = LoopStyle {
    counter_type: "let",
    relational: P_REL,
};

impl Sink for Node<'_> {
    fn writer(&mut self) -> &mut Writer {
        &mut self.w
    }
}

impl Lowered for Node<'_> {
    fn expr(&mut self, expr: &Expr) -> Code {
        scaled_expr(self, expr)
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        Node::coerce(self, expr, to, round)
    }

    fn variable(&self, id: VarId) -> String {
        self.names.var(id).to_string()
    }

    fn sql_assign(&mut self, place: &Place, value: &str, end: &str) -> String {
        let Some(&view) = self.program.views.get(&place.var) else {
            let target = self.place(place).print();
            return format!("{target} = {value}{end}");
        };
        let value = if view.picture.is_some() && !matches!(place.ty(self.program), Type::Decimal(_))
        {
            call("BigInt", vec![atom(value)])
        } else {
            atom(value)
        };
        storage_line(&STORAGE_API, view, value, ";")
    }
}

impl Scaling for Node<'_> {
    fn ty(&self, expr: &Expr) -> Type {
        Node::ty(self, expr)
    }

    fn scale_of(&self, expr: &Expr) -> u32 {
        Node::scale_of(self, expr)
    }

    fn scaled(&mut self, expr: &Expr) -> Code {
        Node::scaled(self, expr)
    }

    fn plain(&mut self, expr: &Expr) -> Code {
        Node::plain(self, expr)
    }

    fn numval(&mut self, text: &Expr, scale: u32) -> Code {
        Node::numval(self, text, scale)
    }

    fn rescale(&mut self, code: Code, from: u32, to: u32, round: Round) -> Code {
        Node::rescale(self, code, from, to, round)
    }
}

impl Grouped for Node<'_> {
    fn group_helper(&mut self, group: Group) {
        self.helpers.insert(match group {
            Group::Raw => Helper::GroupRaw,
            Group::Compare => Helper::GroupCompare,
            Group::Overpunch => Helper::GroupOverpunch,
        });
    }
}

impl Branch<()> for Node<'_> {
    fn condition(&mut self, expr: &Expr, _first: bool) -> String {
        self.expr(expr).print()
    }

    fn branch(&mut self, body: &[Stmt], _ctx: ()) {
        self.block(body);
    }
}

impl Looping<()> for Node<'_> {
    fn counter(&mut self) -> String {
        self.names.fresh("i", self.loops)
    }

    fn repeat(&mut self, body: &[Stmt], _ctx: ()) {
        self.looped(body);
    }
}

impl Node<'_> {
    fn ty(&self, expr: &Expr) -> Type {
        expr.ty(self.program)
    }

    fn helpers(&mut self) {
        write_storage_source(&mut self.w, self.program, storage::STORAGE);

        self.collections
            .extend(super::colecciones::declared_kinds(self.program));
        if !self.collections.is_empty() {
            self.w.blank();
            let hook = self.failure_hook();
            self.w.source(&hook);
        }
        for kind in self.collections.clone() {
            self.w.blank();
            self.w.source(colecciones::text(kind));
        }
        let helpers: Vec<Helper> = self.helpers.iter().copied().collect();
        for helper in helpers {
            self.w.blank();
            self.w.source(match helper {
                Helper::ReadLine => READ_LINE,
                Helper::FloorDiv => FLOOR_DIV,
                Helper::CurrentDate => CURRENT_DATE,
                Helper::ScaleFloat => SCALE_FLOAT,
                Helper::FitPicture => FIT_PICTURE,
                Helper::RoundDiv => ROUND_DIV,
                Helper::FormatScaled => FORMAT_SCALED,
                Helper::FormatPicture => FORMAT_PICTURE,
                Helper::RoundHalfEven => ROUND_HALF_EVEN,
                Helper::NumVal => NUMVAL,
                Helper::TestNumVal => TEST_NUMVAL,
                Helper::Sql => SQL_HELPERS,
                Helper::SqlCursors => SQL_CURSORS,
                Helper::Files => FILE_HELPERS,
                Helper::GroupRaw => GROUP_RAW,
                Helper::GroupCompare => GROUP_COMPARE,
                Helper::GroupOverpunch => GROUP_OVERPUNCH,
                Helper::Records => RECORD_HELPERS,
                Helper::Rtl(op) => rtl::source(op).unwrap_or(""),
            });
        }
    }

    fn big(&self, digits: &str) -> Code {
        atom(format!("{digits}n"))
    }

    fn pow10(&self, scale: u32) -> Code {
        if scale > 18 {
            return bin(
                "**",
                P_POW,
                Assoc::Right,
                atom("10n"),
                atom(format!("{scale}n")),
            );
        }
        atom(format!("{}n", power_of_ten(scale)))
    }

    fn scale_of(&self, expr: &Expr) -> u32 {
        exact_scale(self.program, expr)
    }

    fn float_scaled(&mut self, value: Code, scale: u32) -> Code {
        self.helpers.insert(Helper::ScaleFloat);
        call("scaleFloat", vec![value, atom(scale.to_string())])
    }

    fn scaled(&mut self, expr: &Expr) -> Code {
        if let Some(text) = literal_number(expr).or_else(|| constant_literal(self.program, expr))
            && let Some(digits) = scaled_literal(&text, literal_scale(&text), false)
        {
            return self.big(&digits);
        }
        if let Expr::Binary(BinOp::IntDiv, left, right) = expr
            && [left, right]
                .iter()
                .any(|side| matches!(self.ty(side), Type::Decimal(_)))
        {
            return self.quotient(left, right);
        }
        if let Expr::Builtin(Builtin::Trunc, args) = expr
            && let [inner] = args.as_slice()
            && matches!(self.ty(inner), Type::Decimal(_))
        {
            return self.at_scale(inner, 0, Round::Truncate);
        }
        let ty = self.ty(expr);
        let wide = matches!(expr, Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul, ..))
            && may_exceed(self.program, expr, 9.0e15);
        if ty.is_integral() && !wide {
            return call("BigInt", vec![self.plain(expr)]);
        }
        if ty == Type::Float && self.scale_of(expr) == FLOAT_SCALE {
            let value = self.plain(expr);
            return self.float_scaled(value, FLOAT_SCALE);
        }
        match expr {
            Expr::Unary(UnOp::Neg, inner) => un("-", P_UNARY, self.scaled(inner)),
            Expr::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mod), left, right) => {
                let scale = self.scale_of(expr);
                let l = self.at_scale(left, scale, Round::Truncate);
                let r = self.at_scale(right, scale, Round::Truncate);
                let (symbol, prec) = match op {
                    BinOp::Add => ("+", P_ADD),
                    BinOp::Sub => ("-", P_ADD),
                    _ => ("%", P_MUL),
                };
                bin(symbol, prec, Assoc::Left, l, r)
            }
            Expr::Binary(BinOp::Mul, left, right) => {
                let l = self.scaled(left);
                let r = self.scaled(right);
                bin("*", P_MUL, Assoc::Left, l, r)
            }
            Expr::Binary(BinOp::Div, left, right) => {
                let sl = self.scale_of(left);
                let sr = self.scale_of(right);
                let shift = division_scale(sl, sr) + sr - sl;
                let l = self.scaled(left);
                let l = bin("*", P_MUL, Assoc::Left, l, self.pow10(shift));
                let r = self.scaled(right);
                bin("/", P_MUL, Assoc::Left, l, r)
            }
            Expr::Binary(BinOp::Pow, left, right) => match power_exponent(right) {
                Some(exponent) => {
                    let base = self.scaled(left);
                    let mut code = base.clone();
                    for _ in 1..exponent {
                        code = bin("*", P_MUL, Assoc::Left, code, base.clone());
                    }
                    code
                }
                None => {
                    let l = self.as_float(left);
                    let r = self.as_float(right);
                    let power = bin("**", P_POW, Assoc::Right, l, r);
                    self.float_scaled(power, FLOAT_SCALE)
                }
            },
            Expr::Builtin(Builtin::NumVal, args) if args.len() == 1 => {
                let scale = self.scale_of(expr);
                self.numval(&args[0], scale)
            }
            Expr::Builtin(Builtin::Abs, args) if args.len() == 1 => {
                let value = self.scaled(&args[0]);
                let negated = un("-", P_UNARY, value.clone()).print();
                let value = value.print();
                atom(format!("({value} < 0n ? {negated} : {value})"))
            }
            _ if !matches!(ty, Type::Decimal(_)) => call("BigInt", vec![self.plain(expr)]),
            _ => self.plain(expr),
        }
    }

    fn quotient(&mut self, left: &Expr, right: &Expr) -> Code {
        let scale = self.scale_of(left).max(self.scale_of(right));
        let l = self.at_scale(left, scale, Round::Truncate);
        let r = self.at_scale(right, scale, Round::Truncate);
        bin("/", P_MUL, Assoc::Left, l, r)
    }

    fn at_scale(&mut self, expr: &Expr, target: u32, round: Round) -> Code {
        if let Some(text) = literal_number(expr).or_else(|| constant_literal(self.program, expr))
            && let Some(digits) = scaled_literal(&text, target, round == Round::HalfUp)
        {
            return self.big(&digits);
        }
        if self.ty(expr) == Type::Str {
            let parsed = call("Number.parseFloat", vec![self.plain(expr)]);
            return self.float_scaled(parsed, target);
        }
        rescaled(self, expr, target, round)
    }

    fn rescale(&mut self, code: Code, from: u32, to: u32, round: Round) -> Code {
        match from.cmp(&to) {
            std::cmp::Ordering::Equal => code,
            std::cmp::Ordering::Less => bin("*", P_MUL, Assoc::Left, code, self.pow10(to - from)),
            std::cmp::Ordering::Greater => {
                let divisor = self.pow10(from - to);
                if round == Round::HalfUp {
                    self.helpers.insert(Helper::RoundDiv);
                    call("roundDiv", vec![code, divisor])
                } else {
                    bin("/", P_MUL, Assoc::Left, code, divisor)
                }
            }
        }
    }

    fn numval(&mut self, text: &Expr, scale: u32) -> Code {
        self.helpers.insert(Helper::NumVal);
        call("numval", vec![self.expr(text), atom(scale.to_string())])
    }

    fn fitted(&mut self, value: &Expr, ty: &Type, round: Round, picture: Picture) -> Code {
        self.helpers.insert(Helper::FitPicture);
        let width = super::picture_width(&picture, ty);
        let target = match ty {
            Type::Decimal(scale) => *scale,
            _ => 0,
        };
        let code = self.at_scale(value, target, round);
        let mut args = vec![code, atom(width.to_string())];
        if picture.signed {
            args.push(atom("true"));
        }
        let code = call("fitPic", args);
        if ty.is_integral() {
            call("Number", vec![code])
        } else {
            code
        }
    }

    fn as_float(&mut self, expr: &Expr) -> Code {
        if !matches!(self.ty(expr), Type::Decimal(_)) {
            return self.expr(expr);
        }
        let scale = natural_scale(self.program, expr, DIVISION_SCALE);
        let number = call("Number", vec![self.at_scale(expr, scale, Round::Truncate)]);
        if scale == 0 {
            number
        } else {
            bin("/", P_MUL, Assoc::Left, number, atom(power_of_ten(scale)))
        }
    }

    fn decimal_text(&mut self, expr: &Expr, digits: Option<u32>) -> Code {
        self.helpers.insert(Helper::FormatScaled);
        let (code, scale) = match digits {
            Some(digits) => (self.at_scale(expr, digits, Round::HalfUp), digits),
            None => {
                let scale = natural_scale(self.program, expr, DIVISION_SCALE);
                (self.at_scale(expr, scale, Round::Truncate), scale)
            }
        };
        call("formatScaled", vec![code, atom(scale.to_string())])
    }

    fn default_value(&self, ty: &Type) -> String {
        match ty {
            Type::Object(class) if self.program.class(*class).record => {
                format!("new {}()", self.names.class(*class))
            }
            Type::Object(_) => "null".into(),
            Type::Decimal(_) => "0n".into(),
            Type::Int | Type::Long | Type::Float => "0".into(),
            Type::Str => "\"\"".into(),
            Type::Bool => "false".into(),
            Type::Array(inner, size) if self.program.is_record(inner) => {
                format!(
                    "Array.from({{ length: {size} }}, () => {})",
                    self.default_value(inner)
                )
            }
            Type::Array(inner, size) => {
                format!("new Array({size}).fill({})", self.default_value(inner))
            }
            Type::Dynamic(_) => "[]".into(),
            Type::Opaque(_) | Type::Collection(_) | Type::Unknown => "null".into(),
        }
    }

    fn new_array(&self, elem: &Type, len: &str) -> String {
        if len == "0" {
            return "[]".into();
        }
        if self.program.is_record(elem) {
            return format!(
                "Array.from({{ length: {len} }}, () => {})",
                self.default_value(elem)
            );
        }
        format!("new Array({len}).fill({})", self.default_value(elem))
    }

    fn initializer(&mut self, var: &Var) -> String {
        match (&var.init, &var.ty) {
            (Some(init), Type::Array(inner, size)) => {
                let value = self.coerce(init, inner, Round::Truncate).print();
                format!("new Array({size}).fill({value})")
            }
            (Some(init), ty) => self.coerce(init, ty, Round::Truncate).print(),
            (None, ty) => self.default_value(ty),
        }
    }

    fn module(&mut self, fragment: bool) {
        let program = self.program;
        let mut late = Vec::new();
        let globals = global_lines(program, |id, var, constant| {
            let value = self.initializer(var);
            let keyword = if constant { "const" } else { "let" };
            let line = format!("{keyword} {} = {value};", self.names.var(id));
            if program.is_record(&var.ty) || program.record_elements(&var.ty).is_some() {
                late.push(line);
                return String::new();
            }
            line
        })
        .map(|group| group.into_iter().filter(|line| !line.is_empty()).collect());
        write_globals(&mut self.w, "//", program, globals);
        for (area, bytes) in program.storage.iter().enumerate() {
            let name = super::storage_name(area);
            self.w.line(format!(
                r#"const {name} = Buffer.from("{}", "hex");"#,
                hex::encode(bytes)
            ));
        }
        let holders = holder_lines(program, &self.names, |name, holder| {
            if holder.linkage {
                format!("let {name} = null;")
            } else {
                format!("let {name} = new {}();", holder.type_name)
            }
        });
        write_holders(&mut self.w, holders);
        if has_sql(program) {
            self.helpers.insert(Helper::Sql);
            self.w.blank();
            self.w.line("let db = null;");
            self.w.line("let sqlResult = null;");
            if has_cursor(program) {
                self.helpers.insert(Helper::SqlCursors);
                self.w.line("const sqlCursors = new Map();");
            }
            self.w.blank();
            let export = if fragment { "" } else { "export " };
            self.w
                .open(format!("{export}function useDb(connection) {{"));
            self.w.line("db = connection;");
            self.w.close("}");
        }
        for position in 0..program.classes.len() {
            self.class(ClassId(position));
        }
        if !late.is_empty() {
            self.w.blank();
            for line in late {
                self.w.line(line);
            }
        }
        if fragment && program.kind == ProgramKind::Program {
            self.w.blank();
            self.block(&program.entry);
        }
        for (position, routine) in program.routines.iter().enumerate() {
            if program.link.is_extern(RoutineId(position)) || program.is_method(RoutineId(position))
            {
                continue;
            }
            self.w.blank();
            let params: Vec<&str> = routine
                .params
                .iter()
                .map(|id| self.names.var(*id))
                .collect();
            let export = if routine.public && !fragment {
                "export "
            } else {
                ""
            };
            let asynchronous = if self.asyncs.contains(&RoutineId(position)) {
                "async "
            } else {
                ""
            };
            self.w.open(format!(
                "{export}{asynchronous}function {}({}) {{",
                self.names.routines[position],
                params.join(", ")
            ));
            for id in &routine.locals {
                let var = program.var(*id);
                let value = self.initializer(var);
                self.w
                    .line(format!("let {} = {value};", self.names.var(*id)));
            }
            self.ret = routine.returns.clone();
            self.block(&routine.body);
            self.ret = None;
            self.w.close("}");
        }
        if !fragment && program.link.called() {
            self.w.blank();
            let module = program.link.module.clone().unwrap_or_default();
            let params = entry_parameters(program, |name, _| name.to_string());
            let asynchronous = if self.async_entry { "async " } else { "" };
            self.w.open(format!(
                "export {asynchronous}function {}({}) {{",
                module.entry_name,
                params.join(", ")
            ));
            entry_bindings(&mut self.w, program, &self.names, "", ";");
            self.block(&program.entry);
            self.w.close("}");
        } else if !fragment && program.kind == ProgramKind::Program {
            self.w.blank();
            if self.async_entry {
                self.w.open("export async function main() {");
            } else {
                self.w.open("export function main() {");
            }
            self.block(&program.entry);
            self.w.close("}");
        }
    }

    fn class(&mut self, id: ClassId) {
        let program = self.program;
        let class = program.class(id);
        self.w.blank();
        let name = self.names.class(id).to_string();
        match class.base {
            Some(base) => self.w.open(format!(
                "class {name} extends {} {{",
                self.names.class(base)
            )),
            None if class.exception => self.w.open(format!("class {name} extends Error {{")),
            None => self.w.open(format!("class {name} {{")),
        }
        if !class.fields.is_empty() {
            self.w.open("constructor() {");
            if class.base.is_some() || class.exception {
                self.w.line("super();");
            }
            for field in &class.fields {
                let var = program.var(*field);
                let value = self.default_value(&var.ty);
                self.w
                    .line(format!("this.{} = {value};", self.names.var(*field)));
            }
            self.w.close("}");
        }
        for routine in &class.methods {
            self.w.blank();
            self.method(*routine);
        }
        self.w.close("}");
    }

    fn method(&mut self, id: RoutineId) {
        let program = self.program;
        let routine = program.routine(id);
        let Some(info) = program.method(id) else {
            return;
        };
        let params: Vec<&str> = routine
            .params
            .iter()
            .map(|id| self.names.var(*id))
            .collect();
        self.w.open(format!(
            "{}({}) {{",
            self.names.routine(id),
            params.join(", ")
        ));
        if info.is_abstract {
            self.w
                .line("throw new Error(\"método abstracto sin implementación\");");
        } else {
            for local in &routine.locals {
                let var = program.var(*local);
                let value = self.initializer(var);
                self.w
                    .line(format!("let {} = {value};", self.names.var(*local)));
            }
            self.ret = routine.returns.clone();
            self.constructing = info.kind == MethodKind::Constructor;
            self.block(&routine.body);
            if self.constructing && !matches!(routine.body.last(), Some(Stmt::Return(_))) {
                self.w.line("return this;");
            }
            self.constructing = false;
            self.ret = None;
        }
        self.w.close("}");
    }

    fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmt(stmt);
        }
    }

    fn looped(&mut self, body: &[Stmt]) {
        self.loops += 1;
        self.block(body);
        self.loops -= 1;
    }

    fn stmt(&mut self, stmt: &Stmt) {
        let program = self.program;
        match stmt {
            Stmt::SetElem {
                array,
                index: position,
                value,
                round,
            } => {
                let elem = self
                    .ty(array)
                    .dynamic_element()
                    .cloned()
                    .unwrap_or(Type::Unknown);
                let position = self.coerce(position, &Type::Int, Round::Truncate);
                let target = index(self.expr(array), position).print();
                let value = self.coerce(value, &elem, *round).print();
                self.w.line(format!("{target} = {value};"));
            }
            Stmt::SetField {
                object,
                field,
                value,
                round,
            } => {
                let target = prop(self.expr(object), self.names.var(*field)).print();
                let ty = program.var(*field).ty.clone();
                let current = Expr::Field(Box::new(object.clone()), *field);
                let step = match value {
                    Expr::Binary(op @ (BinOp::Add | BinOp::Sub), left, right)
                        if ty.is_integral() && **left == current && **right == Expr::Int(1) =>
                    {
                        Some(if *op == BinOp::Add { "++" } else { "--" })
                    }
                    _ => None,
                };
                match step {
                    Some(suffix) => self.w.line(format!("{target}{suffix};")),
                    None => {
                        let value = self.coerce(value, &ty, *round).print();
                        self.w.line(format!("{target} = {value};"));
                    }
                }
            }
            Stmt::CallMethod {
                object,
                routine,
                args,
            } => {
                let receiver = self.expr(object);
                let args = self.args(*routine, args);
                let code = method(receiver, self.names.routine(*routine), args).print();
                self.w.line(format!("{code};"));
            }
            Stmt::CallSuper { routine, args } => {
                let args = self.args(*routine, args);
                let code = method(atom("super"), self.names.routine(*routine), args).print();
                self.w.line(format!("{code};"));
            }
            Stmt::Assign {
                place,
                value,
                round,
            } => {
                if let Some(view) = program.views.get(&place.var) {
                    self.write_storage(*view, value, *round);
                    return;
                }
                let target = self.place(place).print();
                let ty = place.ty(program);
                let decimal = matches!(ty, Type::Decimal(_));
                if let Some(picture) = store_picture(program, place, value) {
                    let code = self.fitted(value, &ty, *round, picture).print();
                    self.w.line(format!("{target} = {code};"));
                    return;
                }
                let compound = compound_op(program, place, value, true)
                    .filter(|_| *round == Round::Truncate || ty.is_integral())
                    .filter(|(op, _)| !decimal || *op != BinOp::Mul);
                if let Some((op, rhs)) = compound {
                    let rhs = if decimal {
                        Some(self.coerce(rhs, &ty, Round::Truncate).print())
                    } else if *rhs == Expr::Int(1) && op != BinOp::Mul {
                        None
                    } else {
                        Some(self.expr(rhs).print())
                    };
                    self.w.line(compound_line(&target, op, rhs, ";"));
                } else {
                    let value = self.coerce(value, &ty, *round).print();
                    self.w.line(format!("{target} = {value};"));
                }
            }
            Stmt::Log { parts, newline } => {
                let program = self.program;
                let pieces = log_pieces(program, parts);
                let message = self.template(&pieces);
                let line = if !program.storage.is_empty() {
                    let tail = if *newline { r#" + "\n""# } else { "" };
                    format!("process.stdout.write(_cobolBytes(String({message}){tail}));")
                } else if program.display == DisplayMode::Stdout {
                    if *newline {
                        format!("console.log({message});")
                    } else {
                        format!("process.stdout.write(String({message}));")
                    }
                } else {
                    format!("logger.info({message});")
                };
                self.w.line(line);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => comun::if_chain(
                self,
                (),
                |head| format!("if ({head}) {{"),
                cond,
                then_body,
                else_body,
            ),
            Stmt::Switch {
                subject,
                arms,
                default,
            } => {
                let eligible = subject.as_ref().is_some_and(|subject| {
                    literal_labels(program, subject, arms, true) && !switch_has_break(arms, default)
                });
                match subject {
                    Some(subject) if eligible => {
                        let subject = self.expr(subject).print();
                        self.w.open(format!("switch ({subject}) {{"));
                        for arm in arms {
                            for label in &arm.labels {
                                if let Label::Value(value) = label {
                                    let value = self.expr(value).print();
                                    self.w.line(format!("case {value}:"));
                                }
                            }
                            self.case_body(&arm.body);
                        }
                        if let Some(default) = default
                            && !default.is_empty()
                        {
                            self.w.line("default:");
                            self.case_body(default);
                        }
                        self.w.close("}");
                    }
                    _ => {
                        let chain = switch_to_if(subject.as_ref(), arms, default);
                        self.stmt(&chain);
                    }
                }
            }
            Stmt::For {
                var,
                from,
                to,
                step,
                body,
            } if matches!(program.var(*var).ty, Type::Decimal(_)) => {
                let ty = program.var(*var).ty.clone();
                let name = self.names.var(*var).to_string();
                let from = self.coerce(from, &ty, Round::Truncate).print();
                let to = self.coerce(to, &ty, Round::Truncate);
                let (compare, sign) = if *step > 0 { ("<=", "+") } else { (">=", "-") };
                let compare = bin(compare, P_REL, Assoc::None, atom(name.clone()), to).print();
                self.w.open(format!(
                    "for ({name} = {from}; {compare}; {name} {sign}= {}n) {{",
                    step.unsigned_abs()
                ));
                self.looped(body);
                self.w.close("}");
            }
            Stmt::While { .. } | Stmt::DoUntil { .. } | Stmt::For { .. } | Stmt::Times { .. } => {
                braced_loop(self, program, stmt, (), &LOOPS);
            }
            Stmt::Call { routine, args } => {
                let code = self.call(*routine, args).print();
                self.w.line(format!("{code};"));
            }
            Stmt::Return(None) if self.constructing => self.w.line("return this;"),
            Stmt::Return(None) => self.w.line("return;"),
            Stmt::Return(Some(value)) => {
                let code = match self.ret.clone() {
                    Some(ty) => self.coerce(value, &ty, Round::Truncate),
                    None => self.expr(value),
                };
                self.w.line(format!("return {};", code.print()));
            }
            Stmt::Halt => self.w.line("process.exit(0);"),
            Stmt::Break | Stmt::Continue | Stmt::Todo(_) | Stmt::TodoAt(..) => {
                jump(self, stmt, ";", "//");
            }
            Stmt::Sql(sql) => self.sql(sql),
            Stmt::TryExcept { body, handlers } => self.try_except(body, handlers),
            Stmt::TryFinally { body, finally } => self.try_finally(body, finally),
            Stmt::Raise(value) => self.raise(value),
            Stmt::Reraise => self.reraise(),
            Stmt::Fail(text) => self
                .w
                .line(format!("throw new Error({});", quote(text, false))),
            Stmt::Eval(value) => {
                let code = self.expr(value).print();
                self.w.line(format!("{code};"));
            }
        }
    }

    fn case_body(&mut self, body: &[Stmt]) {
        self.w.indent();
        self.block(body);
        if !matches!(body.last(), Some(Stmt::Return(_) | Stmt::Halt)) {
            self.w.line("break;");
        }
        self.w.dedent();
    }

    fn template(&mut self, pieces: &[Piece<'_>]) -> String {
        if pieces.is_empty() {
            return "\"\"".into();
        }
        if let [Piece::Text(text)] = pieces {
            return quote(text, false);
        }
        if let [Piece::Value(expr, spec @ (Spec::Plain | Spec::Int))] = pieces {
            return self.piece(expr, *spec).print();
        }
        let mut out = String::from("`");
        for piece in pieces {
            match piece {
                Piece::Text(text) => out.push_str(&escape_template(text)),
                Piece::Value(expr, spec) => {
                    let code = self.piece(expr, *spec);
                    out.push_str(&format!("${{{}}}", code.print()));
                }
            }
        }
        out.push('`');
        out
    }

    fn piece(&mut self, expr: &Expr, spec: Spec) -> Code {
        let decimal = matches!(self.ty(expr), Type::Decimal(_));
        match spec {
            Spec::Fixed(digits) if decimal => self.decimal_text(expr, Some(digits)),
            Spec::Fixed(digits) => {
                method(self.expr(expr), "toFixed", vec![atom(digits.to_string())])
            }
            _ if decimal => self.decimal_text(expr, None),
            _ => self.expr(expr),
        }
    }

    fn call(&mut self, routine: RoutineId, args: &[Expr]) -> Code {
        let codes = self.args(routine, args);
        let code = call(self.names.routine(routine).to_string(), codes);
        if self.asyncs.contains(&routine) {
            un("await ", P_UNARY, code)
        } else {
            code
        }
    }

    fn storage_slice(view: StorageView) -> Code {
        method(
            atom(super::storage_name(view.area)),
            "subarray",
            vec![
                atom(view.offset.to_string()),
                atom((view.offset + view.width).to_string()),
            ],
        )
    }

    fn read_storage(&mut self, id: VarId) -> Code {
        let view = self.program.views[&id];
        let decimal = matches!(self.program.var(id).ty, Type::Decimal(_));
        storage_read(
            &STORAGE_API,
            view,
            Self::storage_slice(view),
            |number, _| {
                if decimal {
                    number
                } else {
                    call("Number", vec![number])
                }
            },
        )
    }

    fn write_storage(&mut self, view: StorageView, value: &Expr, round: Round) {
        let value = if let Some(picture) = view.picture {
            self.at_scale(value, picture.scale, round)
        } else {
            self.coerce(value, &Type::Str, round)
        };
        self.w.line(storage_line(&STORAGE_API, view, value, ";"));
    }

    fn sql(&mut self, sql: &Sql) {
        let (name, mut args) = sql_head(sql, false);
        if matches!(
            sql.action,
            SqlAction::Query | SqlAction::Update | SqlAction::Open(_)
        ) {
            let mut params = Vec::new();
            for param in &sql.params {
                let code = match self.ty(param) {
                    Type::Decimal(_) => self.decimal_text(param, None),
                    _ => self.expr(param),
                };
                params.push(code.print());
            }
            args.push(format!("[{}]", params.join(", ")));
        }
        let wait = if matches!(sql.action, SqlAction::Fetch(_) | SqlAction::Close(_)) {
            ""
        } else {
            "await "
        };
        self.w
            .line(format!("sqlResult = {wait}{name}({});", args.join(", ")));
        let program = self.program;
        finish_sql(self, program, sql, &SqlSyntax::new(SQL_SYNTAX));
    }

    fn args(&mut self, routine: RoutineId, args: &[Expr]) -> Vec<Code> {
        lowered_args!(self, routine, args, code => method(code, "clone", vec![]))
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        let from = self.ty(expr);
        let decimal = matches!(from, Type::Decimal(_));
        match to {
            Type::Decimal(scale) => self.at_scale(expr, *scale, round),
            Type::Int | Type::Long if decimal => {
                let whole = self.at_scale(expr, 0, round);
                call("Number", vec![whole])
            }
            Type::Float if decimal => self.as_float(expr),
            Type::Str if decimal => self.decimal_text(expr, None),
            Type::Int | Type::Long if from.is_fractional() => {
                let name = if round == Round::HalfUp {
                    "Math.round"
                } else {
                    "Math.trunc"
                };
                call(name, vec![self.expr(expr)])
            }
            Type::Int | Type::Long if from == Type::Str => {
                call("Number.parseInt", vec![self.expr(expr), atom("10")])
            }
            Type::Float if from == Type::Str => call("Number.parseFloat", vec![self.expr(expr)]),
            Type::Str if from == Type::Float => {
                let precise = method(self.expr(expr), "toPrecision", vec![atom("15")]);
                call("String", vec![call("Number", vec![precise])])
            }
            Type::Str if from != Type::Str => call("String", vec![self.expr(expr)]),
            _ => self.expr(expr),
        }
    }

    fn plain(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::SelfRef(_) => atom("this"),
            Expr::Caught(_) => atom(self.caught_name()),
            Expr::Nil => atom("null"),
            Expr::Field(object, field) => prop(self.expr(object), self.names.var(*field)),
            Expr::Index(id, idx) => self.element(*id, idx),
            Expr::Elem(array, position) => {
                let position = self.coerce(position, &Type::Int, Round::Truncate);
                index(self.expr(array), position)
            }
            Expr::NewArray { elem, len } => {
                let len = self.coerce(len, &Type::Int, Round::Truncate).print();
                atom(self.new_array(elem, &len))
            }
            Expr::NewCollection(found, args) => {
                super::colecciones::collection_new(self, found, args)
            }
            Expr::New { class, ctor, args } => {
                let created = call(format!("new {}", self.names.class(*class)), vec![]);
                match ctor {
                    Some(ctor) => {
                        let args = self.args(*ctor, args);
                        method(created, self.names.routine(*ctor), args)
                    }
                    None => created,
                }
            }
            Expr::Method {
                object,
                routine,
                args,
            } => {
                let receiver = self.expr(object);
                let args = self.args(*routine, args);
                method(receiver, self.names.routine(*routine), args)
            }
            Expr::Super { routine, args } => {
                let args = self.args(*routine, args);
                method(atom("super"), self.names.routine(*routine), args)
            }
            Expr::Int(_) | Expr::Dec(_) | Expr::Real(_) | Expr::Str(_) | Expr::Bool(_) => {
                plain_literal(expr)
            }
            Expr::Var(id) if self.program.views.contains_key(id) => self.read_storage(*id),
            Expr::Var(id) => atom(self.names.var(*id)),
            Expr::Unary(UnOp::BitNot, inner) if self.ty(inner) != Type::Int => {
                call("Number", vec![self.big_int(expr)])
            }
            Expr::Unary(op, inner) => unary(*op, self.expr(inner), P_UNARY),
            Expr::Binary(op, left, right) => self.binary(*op, left, right, expr),
            Expr::Call(id, args) => self.call(*id, args),
            Expr::Builtin(builtin, args) => self.builtin(*builtin, args),
            Expr::Format(parts) => atom(self.template(&format_pieces(parts))),
        }
    }

    fn binary(&mut self, op: BinOp, left: &Expr, right: &Expr, whole: &Expr) -> Code {
        let program = self.program;
        if op == BinOp::Add && self.ty(whole) == Type::Str {
            let mut pieces = Vec::new();
            concat_parts(program, whole, &mut pieces);
            if has_literal_text(&pieces) {
                return atom(self.template(&pieces));
            }
        }
        let lt = self.ty(left);
        let rt = self.ty(right);
        let decimal = matches!(lt, Type::Decimal(_)) || matches!(rt, Type::Decimal(_));
        if decimal && op == BinOp::IntDiv {
            return call("Number", vec![self.quotient(left, right)]);
        }
        if decimal && op.is_comparison() {
            let scale = self.scale_of(left).max(self.scale_of(right));
            let l = self.at_scale(left, scale, Round::Truncate);
            let r = self.at_scale(right, scale, Round::Truncate);
            let (symbol, prec) = match op {
                BinOp::Eq => ("===", P_EQ),
                BinOp::Ne => ("!==", P_EQ),
                BinOp::Lt => ("<", P_REL),
                BinOp::Le => ("<=", P_REL),
                BinOp::Gt => (">", P_REL),
                _ => (">=", P_REL),
            };
            return bin(symbol, prec, Assoc::None, l, r);
        }
        let (symbol, prec, assoc) = match op {
            BinOp::Eq => ("===", P_EQ, Assoc::None),
            BinOp::Ne => ("!==", P_EQ, Assoc::None),
            BinOp::Lt => ("<", P_REL, Assoc::None),
            BinOp::Le => ("<=", P_REL, Assoc::None),
            BinOp::Gt => (">", P_REL, Assoc::None),
            BinOp::Ge => (">=", P_REL, Assoc::None),
            BinOp::And => ("&&", P_AND, Assoc::Left),
            BinOp::Or => ("||", P_OR, Assoc::Left),
            BinOp::Add => ("+", P_ADD, Assoc::Left),
            BinOp::Sub => ("-", P_ADD, Assoc::Left),
            BinOp::Mul => ("*", P_MUL, Assoc::Left),
            BinOp::Div => ("/", P_MUL, Assoc::Left),
            BinOp::Mod => ("%", P_MUL, Assoc::Left),
            BinOp::Pow => ("**", P_POW, Assoc::Right),
            BinOp::IntDiv => {
                let division = bin("/", P_MUL, Assoc::Left, self.expr(left), self.expr(right));
                return call("Math.trunc", vec![division]);
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => {
                return self.bitwise(op, left, right, whole);
            }
        };
        let mut l = self.as_float(left);
        let r = self.as_float(right);
        if op == BinOp::Pow && matches!(l, Code::Un { .. }) {
            l = Code::Paren(Box::new(l));
        }
        if op.is_comparison() && (lt == Type::Str) != (rt == Type::Str) {
            let l = if lt == Type::Str {
                l
            } else {
                call("String", vec![l])
            };
            let r = if rt == Type::Str {
                r
            } else {
                call("String", vec![r])
            };
            return bin(symbol, prec, assoc, l, r);
        }
        bin(symbol, prec, assoc, l, r)
    }

    fn bitwise(&mut self, op: BinOp, left: &Expr, right: &Expr, whole: &Expr) -> Code {
        if self.ty(whole) != Type::Int {
            return call("Number", vec![self.wide_bits(op, left, right)]);
        }
        let (symbol, prec) = bit_symbol(op);
        let code = bin(symbol, prec, Assoc::Left, self.expr(left), self.expr(right));
        if op == BinOp::Shr {
            bin("|", P_BOR, Assoc::Left, code, atom("0"))
        } else {
            code
        }
    }

    fn big_int(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::Int(value) => atom(format!("{value}n")),
            Expr::Binary(
                op @ (BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr),
                left,
                right,
            ) if self.ty(expr) != Type::Int => self.wide_bits(*op, left, right),
            Expr::Unary(UnOp::BitNot, inner) if self.ty(inner) != Type::Int => {
                un("~", P_UNARY, self.big_int(inner))
            }
            _ => call("BigInt", vec![self.expr(expr)]),
        }
    }

    fn wide_bits(&mut self, op: BinOp, left: &Expr, right: &Expr) -> Code {
        let l = self.big_int(left);
        if !matches!(op, BinOp::Shl | BinOp::Shr) {
            let (symbol, prec) = bit_symbol(op);
            return bin(symbol, prec, Assoc::Left, l, self.big_int(right));
        }
        let count = match right {
            Expr::Int(value) => atom(format!("{}n", value & 63)),
            _ => call(
                "BigInt",
                vec![bin("&", P_BAND, Assoc::Left, self.expr(right), atom("63"))],
            ),
        };
        let shifted = if op == BinOp::Shl {
            bin("<<", P_SHIFT, Assoc::Left, l, count)
        } else {
            let unsigned = call("BigInt.asUintN", vec![atom("64"), l]);
            bin(">>", P_SHIFT, Assoc::Left, unsigned, count)
        };
        call("BigInt.asIntN", vec![atom("64"), shifted])
    }

    fn builtin(&mut self, builtin: Builtin, args: &[Expr]) -> Code {
        if let Builtin::Collection(op) = builtin {
            return super::colecciones::collection_call(self, op, args);
        }
        if builtin == Builtin::ReadLine {
            self.helpers.insert(Helper::ReadLine);
            return call("acceptLine", vec![]);
        }
        if builtin == Builtin::CurrentDate {
            self.helpers.insert(Helper::CurrentDate);
            return call("currentDate", vec![]);
        }
        if let Builtin::Rtl(op) = builtin {
            return super::comun::rtl_call(self, &rtl::STYLE, op, args);
        }
        let Some(first) = args.first() else {
            return atom("undefined");
        };
        match builtin {
            Builtin::CurrentDate | Builtin::ReadLine | Builtin::Rtl(_) | Builtin::Collection(_) => {
                atom("undefined")
            }
            Builtin::Max | Builtin::Min => {
                let ty = Expr::Builtin(builtin, args.to_vec()).ty(self.program);
                let max = builtin == Builtin::Max;
                if let Type::Decimal(scale) = ty {
                    let codes: Vec<String> = args
                        .iter()
                        .map(|arg| self.at_scale(arg, scale, Round::Truncate).print())
                        .collect();
                    let pick = if max { "x > y" } else { "x < y" };
                    atom(format!(
                        "[{}].reduce((x, y) => ({pick} ? x : y))",
                        codes.join(", ")
                    ))
                } else {
                    let codes = args
                        .iter()
                        .map(|arg| self.coerce(arg, &ty, Round::Truncate))
                        .collect();
                    call(if max { "Math.max" } else { "Math.min" }, codes)
                }
            }
            Builtin::TrimStart => method(self.expr(first), "trimStart", vec![]),
            Builtin::TrimEnd => method(self.expr(first), "trimEnd", vec![]),
            Builtin::Reverse => {
                let spread = atom(format!("[...{}]", self.expr(first).print()));
                method(
                    method(spread, "reverse", vec![]),
                    "join",
                    vec![atom("\"\"")],
                )
            }
            Builtin::Ord if !self.program.storage.is_empty() => {
                storage_ord(self, first, P_ADD, "_cobolBytes", |byte| byte)
            }
            Builtin::Char if !self.program.storage.is_empty() => {
                storage_chr(self, &STORAGE_API, first, P_ADD, |code| {
                    call("Buffer.from", vec![atom(format!("[{code}]"))])
                })
            }
            Builtin::Ord => {
                let code = method(self.expr(first), "charCodeAt", vec![atom("0")]);
                bin("+", P_ADD, Assoc::Left, code, atom("1"))
            }
            Builtin::Char => {
                let code = self.coerce(first, &Type::Int, Round::Truncate);
                call(
                    "String.fromCharCode",
                    vec![bin("-", P_ADD, Assoc::Left, code, atom("1"))],
                )
            }
            Builtin::Floor => match self.ty(first) {
                Type::Decimal(_) => {
                    let scale = self.scale_of(first);
                    let value = self.scaled(first);
                    let divisor = self.pow10(scale);
                    self.helpers.insert(Helper::FloorDiv);
                    call("Number", vec![call("floorDiv", vec![value, divisor])])
                }
                Type::Float => call("Math.floor", vec![self.expr(first)]),
                _ => self.expr(first),
            },
            Builtin::ToStr => self.coerce(first, &Type::Str, Round::Truncate),
            Builtin::ToInt => match self.ty(first) {
                Type::Str => call("Number.parseInt", vec![self.expr(first), atom("10")]),
                _ => self.coerce(first, &Type::Int, Round::Truncate),
            },
            Builtin::ToFloat => match self.ty(first) {
                Type::Str => call("Number.parseFloat", vec![self.expr(first)]),
                _ => self.as_float(first),
            },
            Builtin::NumVal => self.numval(first, super::NUMVAL_SCALE),
            Builtin::TestNumVal => {
                self.helpers.insert(Helper::TestNumVal);
                call("testNumval", vec![self.expr(first)])
            }
            Builtin::Fixed(digits) => self.piece(first, Spec::Fixed(digits)),
            Builtin::Length | Builtin::ArrayLength => prop(self.expr(first), "length"),
            Builtin::Upper => method(self.expr(first), "toUpperCase", vec![]),
            Builtin::Lower => method(self.expr(first), "toLowerCase", vec![]),
            Builtin::Trim => method(self.expr(first), "trim", vec![]),
            Builtin::Abs => call("Math.abs", vec![self.expr(first)]),
            Builtin::Round => {
                if self.ty(first).is_integral() {
                    self.expr(first)
                } else {
                    self.helpers.insert(Helper::RoundHalfEven);
                    call("roundHalfEven", vec![self.as_float(first)])
                }
            }
            Builtin::Trunc => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::Sqrt => call("Math.sqrt", vec![self.as_float(first)]),
            Builtin::Substr | Builtin::RecordSlice => {
                let program = self.program;
                substring(self, program, args, |text, begin, end| {
                    method(text, "slice", vec![begin, end])
                })
            }
            Builtin::Pos => position(self, args, P_ADD, |haystack, needle| {
                method(haystack, "indexOf", vec![needle])
            }),
            Builtin::IsNumeric => method(
                atom("/^\\d+$/"),
                "test",
                vec![self.coerce(first, &Type::Str, Round::Truncate)],
            ),
            Builtin::Picture(picture) => {
                self.helpers.insert(Helper::FormatPicture);
                let value = if matches!(self.ty(first), Type::Decimal(_)) {
                    self.at_scale(first, picture.scale, Round::Truncate)
                } else {
                    self.expr(first)
                };
                let mut args = vec![
                    value,
                    atom(picture.digits.to_string()),
                    atom(picture.scale.to_string()),
                ];
                if picture.signed {
                    args.push(atom("true"));
                }
                call("fmtPic", args)
            }
            Builtin::FileOpen(mode, format) => {
                self.helpers.insert(Helper::Files);
                let codes = vec![
                    self.plain(first),
                    self.coerce(&args[1], &Type::Str, Round::Truncate),
                    atom(quote(mode.letter(), false)),
                    self.plain(&args[2]),
                    self.plain(&args[3]),
                    atom(format.fixed_width().to_string()),
                ];
                call("fileOpen", codes)
            }
            Builtin::FileClose | Builtin::FileRecord | Builtin::FileRead => {
                self.helpers.insert(Helper::Files);
                let codes = args.iter().map(|arg| self.plain(arg)).collect();
                let name = match builtin {
                    Builtin::FileClose => "fileClose",
                    Builtin::FileRead => "fileRead",
                    _ => "fileRecord",
                };
                call(name, codes)
            }
            Builtin::FileWrite => {
                self.helpers.insert(Helper::Files);
                let codes = vec![
                    self.plain(first),
                    self.coerce(&args[1], &Type::Str, Round::Truncate),
                    self.coerce(&args[2], &Type::Int, Round::Truncate),
                    self.coerce(&args[3], &Type::Int, Round::Truncate),
                    self.plain(&args[4]),
                ];
                call("fileWrite", codes)
            }
            Builtin::GroupRaw | Builtin::GroupCompare | Builtin::GroupOverpunch(_) => {
                group_builtin(self, builtin, args)
            }
            Builtin::RecordNum(_) => {
                self.helpers.insert(Helper::Records);
                call("recNum", vec![self.plain(first)])
            }
            Builtin::StorageDisplay | Builtin::StorageNumeric => {
                storage_builtin(&STORAGE_API, self.program, builtin, first)
            }
            Builtin::RecordDigits(picture) => {
                self.helpers.insert(Helper::Records);
                let value = self.at_scale(first, picture.scale, Round::Truncate);
                call(
                    "recDigits",
                    vec![
                        value,
                        atom((picture.digits + picture.scale).to_string()),
                        atom(picture.signed.to_string()),
                    ],
                )
            }
            Builtin::Pad(width) => {
                let cut = method(
                    self.expr(first),
                    "slice",
                    vec![atom("0"), atom(width.to_string())],
                );
                method(cut, "padEnd", vec![atom(width.to_string())])
            }
        }
    }
}

fn escape_template(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '`' => out.push_str("\\`"),
            '\\' => out.push_str("\\\\"),
            '$' if chars.peek() == Some(&'{') => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if super::invisible(ch) => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out
}

pub fn records(program: &Program, defs: &[crate::engine::ir::RecordDef]) -> String {
    let exact = exact_integers(program);
    let program: &Program = &exact;
    let names = assign_names(
        program,
        &Style {
            snake: false,
            reserved: reserved(),
            entry: "main",
            public_pascal: false,
        },
    );
    let mut generator = Node {
        program,
        names,
        w: Writer::new("  "),
        loops: 0,
        helpers: BTreeSet::new(),
        collections: BTreeSet::new(),
        ret: None,
        constructing: false,
        asyncs: BTreeSet::new(),
        async_entry: false,
        caught: Vec::new(),
    };
    for def in defs {
        let class = &def.type_name;
        generator.w.blank();
        generator.w.open(format!("export class {class} {{"));
        generator.w.open("constructor() {");
        let mut copies = Vec::new();
        for id in &def.fields {
            let var = program.var(*id);
            let name = generator.names.var(*id).to_string();
            let value = generator.initializer(var);
            generator.w.line(format!("this.{name} = {value};"));
            if matches!(var.ty, Type::Array(..)) {
                copies.push(format!("copy.{name} = [...this.{name}];"));
            } else {
                copies.push(format!("copy.{name} = this.{name};"));
            }
        }
        generator.w.close("}");
        generator.w.blank();
        generator.w.open("clone() {");
        generator.w.line(format!("const copy = new {class}();"));
        for line in copies {
            generator.w.line(line);
        }
        generator.w.line("return copy;");
        generator.w.close("}");
        generator.w.close("}");
    }
    generator.helpers();
    generator.w.finish().trim_start_matches('\n').to_string()
}

const SQL_SYNTAX: [&str; 12] = [
    "sqlResult.row",
    "sqlResult.code",
    "sqlResult.state",
    "if (sqlResult.code === 0) {",
    "if ({value} === null) {",
    "} else {",
    ";",
    "}",
    "sqlScaled({value}, {scale})",
    "sqlInt({value})",
    "sqlInt({value})",
    "sqlText({value}, {width})",
];

fn bit_symbol(op: BinOp) -> (&'static str, u8) {
    match op {
        BinOp::BitAnd => ("&", P_BAND),
        BinOp::BitOr => ("|", P_BOR),
        BinOp::BitXor => ("^", P_BXOR),
        BinOp::Shl => ("<<", P_SHIFT),
        _ => (">>>", P_SHIFT),
    }
}
