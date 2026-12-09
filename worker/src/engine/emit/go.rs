use std::collections::BTreeSet;

use super::code::{Assoc, Code, atom, bin, call, index, method, prop, slice, un};
use super::comun::{
    self, Branch, Group, Grouped, Lowered, Scaling, Sink, StorageApi, entry_bindings,
    entry_parameters, finish_sql, flag_lower, group_builtin, jump, plain_literal, position,
    rescaled, scaled_expr, storage_builtin, storage_read, storage_write, substring, unary,
};
use super::{
    DIVISION_SCALE, Names, Piece, SqlSyntax, Style, Writer, arm_condition, assign_names,
    compound_line, compound_op, concat_parts, constant_literal, division_scale, exact_scale,
    format_pieces, global_lines, holder_lines, is_library, literal_labels, literal_number,
    literal_scale, log_pieces, may_exceed, natural_scale, picture_width, power_exponent,
    power_of_ten, quote, read_vars, scaled_literal, sql_head, store_picture, switch_has_break,
    switch_to_if, write_globals, write_holders,
};
use crate::engine::ir::{
    BinOp, Builtin, ClassId, Expr, Label, MethodKind, Picture, Place, Program, ProgramKind, Round,
    RoutineId, Spec, Sql, SqlAction, Stmt, StorageView, Type, UnOp, Var, VarId, has_cursor,
    has_sql, walk_stmts,
};
use crate::engine::names::snake;
use crate::engine::rtl::Rtl;
use crate::model::DisplayMode;

mod colecciones;
mod rtl;

emitter_sources!(
    "go",
    &["\"func ", "open(\"func "],
    &["imports.insert(\""],
    '/'
);

mod excepciones;

const RESERVED: &str = "
    db UseDB sql sqlOutcome sqlResult sqlCursors sqlQuery sqlUpdate sqlCommand sqlOpen
    sqlFetch sqlClose sqlFailure sqlString sqlScaled sqlInt sqlText break case chan const
    continue default defer else fallthrough for func go goto if import interface map package
    range return select struct switch type var bool byte complex64 complex128 error float32
    float64 int int8 int16 int32 int64 rune string uint uint8 uint16 uint32 uint64 uintptr
    true false iota nil append cap clear close complex copy delete imag len make max min new
    panic print println real recover any fmt log math os rand strconv strings time main atoi atof
    isNumeric init bufio errors io cobFile cobFiles filePath fileStatus fileFailure fileOpen
    fileClose fileRead fileRecord fileWrite recNum recDigits groupOverpunch groupRaw groupCompare big
";

const P_OR: u8 = 1;
const P_AND: u8 = 2;
const P_CMP: u8 = 3;
const P_ADD: u8 = 4;
const P_MUL: u8 = 5;
const P_UNARY: u8 = 6;

const GROUP_RAW: &str = r#"func groupRaw(raw, formatted string) string {
    if raw != "" {
        return raw
    }
    return formatted
}"#;

const GROUP_OVERPUNCH: &str = r#"func groupOverpunch(value string, leading bool) string {
    source, target := 0, len(value)-1
    if leading {
        source, target = target, source
    }
    sign, digit := value[source], value[target]
    if sign >= 'p' && sign <= 'y' && digit >= '0' && digit <= '9' {
        chars := []byte(value)
        chars[source] = sign - 'p' + '0'
        chars[target] = digit - '0' + 'p'
        return string(chars)
    }
    return value
}"#;

const GROUP_COMPARE: &str = r#"func groupCompare(left, right string) int {
    for i := 0; i < len(left) || i < len(right); i++ {
        l, r := byte(' '), byte(' ')
        if i < len(left) {
            l = left[i]
        }
        if i < len(right) {
            r = right[i]
        }
        if l != r {
            return int(l) - int(r)
        }
    }
    return 0
}"#;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Helper {
    ReadLine,
    CurrentDate,
    Reverse,
    DecMax,
    DecMin,
    Atoi,
    Atof,
    IsNumeric,
    DecAdd,
    DecSub,
    DecMul,
    DecDiv,
    DecQuo,
    DecRem,
    RoundDiv,
    Pow10,
    DecLiteral,
    Narrow,
    FitPicture,
    FitInt,
    ScaleFloat,
    ScaledFloat,
    FormatScaled,
    FormatPicture,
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
    AsObject,
    Shift(usize),
}

const SHIFTS: [(&str, &str); 4] = [
    ("rtlShl32", "int(int32(value) << (count & 31))"),
    ("rtlShr32", "int(int32(uint32(value) >> (count & 31)))"),
    ("rtlShl64", "value << (count & 63)"),
    ("rtlShr64", "int(uint64(value) >> (count & 63))"),
];

const AS_OBJECT: &str = "func rtlObjeto[T any](value *T) any {
	if value == nil {
		return nil
	}
	return value
}";

const READ_LINE: &str = r#"func acceptLine() string {
    var line strings.Builder
    var byteBuf [1]byte
    for {
        n, _ := os.Stdin.Read(byteBuf[:])
        if n == 0 || byteBuf[0] == '\n' {
            return strings.TrimSuffix(line.String(), "\r")
        }
        line.WriteByte(byteBuf[0])
    }
}"#;

const NUMVAL: &str = "func numval(text string, scale int) *big.Int {
    text = strings.TrimRight(text, \" \\x00\")
    digits := \"\"
    decimals := 0
    point := false
    sign := 0
    for i := 0; i < len(text); i++ {
        ch := text[i]
        if i+1 < len(text) {
            pair := strings.ToUpper(text[i : i+2])
            if pair == \"CR\" || pair == \"DB\" {
                sign = -1
                break
            }
        }
        switch {
        case ch >= '0' && ch <= '9':
            if ch == '0' && digits == \"\" && !point {
                continue
            }
            digits += string(ch)
            if point {
                decimals++
            }
        case ch == '+' || ch == '-':
            if sign == 0 {
                sign = 1
                if ch == '-' {
                    sign = -1
                }
            }
        case ch == '.':
            point = true
        }
    }
    if decimals > scale {
        digits = digits[:len(digits)-(decimals-scale)]
    } else {
        digits += strings.Repeat(\"0\", scale-decimals)
    }
    value, ok := new(big.Int).SetString(digits, 10)
    if !ok {
        return new(big.Int)
    }
    if sign < 0 {
        value.Neg(value)
    }
    return value
}";

const TEST_NUMVAL: &str = "func testNumval(text string) int {
    size := len(text)
    digit := func(ch byte) bool { return ch >= '0' && ch <= '9' }
    if size == 0 {
        return 1
    }
    n := 0
    sign := false
leading:
    for ; n < size; n++ {
        switch ch := text[n]; {
        case digit(ch) || ch == '.':
            break leading
        case ch == '+' || ch == '-':
            if sign {
                return n + 1
            }
            sign = true
        case ch != ' ':
            return n + 1
        }
    }
    if n == size {
        return size + 1
    }
    digits := 0
    point := false
    space := false
body:
    for ; n < size; n++ {
        ch := text[n]
        switch {
        case digit(ch):
            digits++
            if digits > 38 || space {
                return n + 1
            }
        case ch == '.':
            if point || space {
                return n + 1
            }
            point = true
            if digits > 0 && !digit(text[n-1]) {
                return n + 1
            }
            if digits == 0 && n < size-1 && !digit(text[n+1]) {
                return n + 2
            }
        case ch == ' ':
            space = true
        case ch == '+' || ch == '-':
            if sign {
                return n + 1
            }
            n++
            break body
        case ch == 'C' || ch == 'D':
            if sign {
                return n + 1
            }
            next := byte('R')
            if ch == 'D' {
                next = 'B'
            }
            if n < size-1 && text[n+1] == next {
                n += 2
                break body
            }
            return n + 2
        default:
            return n + 1
        }
    }
    if digits == 0 {
        return size + 1
    }
    for ; n < size; n++ {
        if text[n] != ' ' {
            return n + 1
        }
    }
    return 0
}";

const DEC_ADD: &str = "func decAdd(left, right *big.Int) *big.Int {
    return new(big.Int).Add(left, right)
}";

const DEC_SUB: &str = "func decSub(left, right *big.Int) *big.Int {
    return new(big.Int).Sub(left, right)
}";

const DEC_MUL: &str = "func decMul(left, right *big.Int) *big.Int {
    return new(big.Int).Mul(left, right)
}";

const DEC_DIV: &str = "func decDiv(left, right *big.Int) *big.Int {
    if right.Sign() == 0 {
        panic(\"división decimal por cero\")
    }
    return new(big.Int).Quo(left, right)
}";

const DEC_QUO: &str = "func decQuo(left, right *big.Int, shift int64) *big.Int {
    return decDiv(new(big.Int).Mul(left, pow10(shift)), right)
}";

const DEC_REM: &str = "func decRem(left, right *big.Int) *big.Int {
    if right.Sign() == 0 {
        panic(\"división decimal por cero\")
    }
    return new(big.Int).Rem(left, right)
}";

const ROUND_DIV: &str = "func roundDiv(value, divisor *big.Int) *big.Int {
    half := new(big.Int).Quo(divisor, big.NewInt(2))
    if value.Sign() < 0 {
        half.Neg(half)
    }
    return decDiv(new(big.Int).Add(value, half), divisor)
}";

const POW10: &str = "func pow10(exponent int64) *big.Int {
    return new(big.Int).Exp(big.NewInt(10), big.NewInt(exponent), nil)
}";

const DEC_LITERAL: &str = "func decLiteral(text string) *big.Int {
    value, _ := new(big.Int).SetString(text, 10)
    return value
}";

const NARROW: &str = "func narrow(value *big.Int) int64 {
    if !value.IsInt64() {
        panic(\"desbordamiento decimal: el valor no cabe en int64\")
    }
    return value.Int64()
}";

const FIT_PICTURE: &str = "func fitPic(value *big.Int, width int64, signed bool) int64 {
    kept := new(big.Int).Rem(new(big.Int).Abs(value), pow10(width))
    if signed && value.Sign() < 0 {
        kept.Neg(kept)
    }
    return narrow(kept)
}";

const FIT_INT: &str = "func fitInt(value, width int, signed bool) int {
    limit := 1
    for range width {
        limit *= 10
    }
    kept := value % limit
    if kept < 0 && !signed {
        kept = -kept
    }
    return kept
}";

const SCALE_FLOAT: &str = "func scaleFloat(value float64, scale int) *big.Int {
    scaled, _ := new(big.Float).SetFloat64(math.Round(value * math.Pow10(scale))).Int(nil)
    return scaled
}";

const SCALED_FLOAT: &str = "func scaledFloat(value *big.Int, scale int) float64 {
    number, _ := new(big.Float).SetInt(value).Float64()
    return number / math.Pow10(scale)
}";

const FORMAT_SCALED: &str = "func formatScaled(value *big.Int, scale int) string {
    sign := \"\"
    if value.Sign() < 0 {
        sign = \"-\"
    }
    text := new(big.Int).Abs(value).String()
    if len(text) < scale+1 {
        text = strings.Repeat(\"0\", scale+1-len(text)) + text
    }
    if scale == 0 {
        return sign + text
    }
    return sign + text[:len(text)-scale] + \".\" + text[len(text)-scale:]
}";

const FORMAT_PICTURE: &str = "func fmtPic(value *big.Int, digits, scale int, signed bool) string {
    sign := \"+\"
    if value.Sign() < 0 {
        sign = \"-\"
    }
    width := digits + scale
    text := new(big.Int).Abs(value).String()
    if len(text) < width {
        text = strings.Repeat(\"0\", width-len(text)) + text
    }
    text = text[len(text)-width:]
    if scale > 0 {
        text = text[:digits] + \".\" + text[digits:]
    }
    if signed {
        return sign + text
    }
    return text
}";

struct Go<'a> {
    program: &'a Program,
    names: Names,
    w: Writer,
    imports: BTreeSet<&'static str>,
    helpers: BTreeSet<Helper>,
    collections: BTreeSet<crate::engine::colecciones::Kind>,
    ret: Option<Type>,
    upcasts: BTreeSet<(usize, usize)>,
    factories: BTreeSet<(usize, Option<usize>)>,
    members: BTreeSet<String>,
    closures: Vec<crate::engine::emit::excepciones::Closure>,
    caught: Vec<String>,
    catchers: BTreeSet<usize>,
    loops: usize,
    tries: usize,
}

pub fn generate(program: &Program, fragment: bool) -> String {
    let library = is_library(program);
    let names = assign_names(
        program,
        &Style {
            snake: false,
            reserved: reserved(),
            entry: "main",
            public_pascal: library,
        },
    );
    let mut generator = Go {
        program,
        names,
        w: Writer::new("\t"),
        imports: BTreeSet::new(),
        helpers: BTreeSet::new(),
        collections: BTreeSet::new(),
        ret: None,
        upcasts: BTreeSet::new(),
        factories: BTreeSet::new(),
        members: BTreeSet::new(),
        closures: Vec::new(),
        caught: Vec::new(),
        catchers: BTreeSet::new(),
        loops: 0,
        tries: 0,
    };
    generator.collect_members();
    generator.module(fragment);
    generator.failure_factories();
    generator.class_support();
    generator.exception_support();
    generator.helpers();
    let Go { w, imports, .. } = generator;
    let body = w.finish();
    if fragment {
        return body;
    }
    let package = if let Some(module) = &program.link.module {
        module.package.clone()
    } else if library {
        snake(&program.name).replace('_', "")
    } else {
        "main".to_string()
    };
    let mut imports: BTreeSet<String> = imports
        .iter()
        .filter(|item| **item != "math/big" || body.contains("big."))
        .map(|item| item.to_string())
        .collect();
    for dep in &program.link.deps {
        imports.insert(dep.import.clone());
    }
    for holder in &program.link.holders {
        imports.insert(holder.import.clone());
    }
    go_file(&package, &imports, &body)
}

fn go_file<T: std::fmt::Display>(package: &str, imports: &BTreeSet<T>, body: &str) -> String {
    let mut out = format!("package {package}\n\n");
    match imports.len() {
        0 => {}
        1 => {
            if let Some(import) = imports.iter().next() {
                out.push_str(&format!("import \"{import}\"\n\n"));
            }
        }
        _ => {
            out.push_str("import (\n");
            for import in imports {
                out.push_str(&format!("\t\"{import}\"\n"));
            }
            out.push_str(")\n\n");
        }
    }
    out.push_str(body.trim_start_matches('\n'));
    out
}

const STORAGE_API: StorageApi = StorageApi {
    text: "_cobolText",
    number: "_cobolNumber",
    write_text: "_cobolWriteText",
    write_number: "_cobolWriteNumber",
    display: "_cobolDisplay",
    numeric: "_cobolNumeric",
    flag: flag_lower,
    slice: Go::storage_slice,
};

impl Sink for Go<'_> {
    fn writer(&mut self) -> &mut Writer {
        &mut self.w
    }
}

impl Lowered for Go<'_> {
    fn expr(&mut self, expr: &Expr) -> Code {
        scaled_expr(self, expr)
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        Go::coerce(self, expr, to, round)
    }

    fn variable(&self, id: VarId) -> String {
        self.names.var(id).to_string()
    }

    fn sql_assign(&mut self, place: &Place, value: &str, end: &str) -> String {
        let Some(&view) = self.program.views.get(&place.var) else {
            let target = self.place(place).print_go();
            return format!("{target} = {value}{end}");
        };
        let value = if view.picture.is_some() {
            self.widen(atom(value), &place.ty(self.program))
        } else {
            atom(value)
        };
        Self::storage_write_line(view, value)
    }
}

impl Scaling for Go<'_> {
    fn ty(&self, expr: &Expr) -> Type {
        Go::ty(self, expr)
    }

    fn scale_of(&self, expr: &Expr) -> u32 {
        Go::scale_of(self, expr)
    }

    fn scaled(&mut self, expr: &Expr) -> Code {
        Go::scaled(self, expr)
    }

    fn plain(&mut self, expr: &Expr) -> Code {
        Go::plain(self, expr)
    }

    fn numval(&mut self, text: &Expr, scale: u32) -> Code {
        Go::numval(self, text, scale)
    }

    fn rescale(&mut self, code: Code, from: u32, to: u32, round: Round) -> Code {
        Go::rescale(self, code, from, to, round)
    }
}

impl Grouped for Go<'_> {
    fn group_helper(&mut self, group: Group) {
        self.use_helper(match group {
            Group::Raw => Helper::GroupRaw,
            Group::Compare => Helper::GroupCompare,
            Group::Overpunch => Helper::GroupOverpunch,
        });
    }
}

impl Branch<()> for Go<'_> {
    fn condition(&mut self, expr: &Expr, _first: bool) -> String {
        self.expr(expr).print_go()
    }

    fn branch(&mut self, body: &[Stmt], _ctx: ()) {
        self.block(body);
    }
}

impl Go<'_> {
    fn ty(&self, expr: &Expr) -> Type {
        expr.ty(self.program)
    }

    fn type_name(&self, ty: &Type) -> String {
        match ty {
            Type::Object(class) => format!("*{}", self.names.class(*class)),
            Type::Int | Type::Long => "int".into(),
            Type::Decimal(_) => "int64".into(),
            Type::Float => "float64".into(),
            Type::Str => "string".into(),
            Type::Bool => "bool".into(),
            Type::Array(inner, size) => format!("[{size}]{}", self.type_name(inner)),
            Type::Dynamic(inner) => format!("[]{}", self.type_name(inner)),
            Type::Collection(found) => self.collection_type(found),
            Type::Opaque(_) | Type::Unknown => "any".into(),
        }
    }

    fn new_array(&mut self, elem: &Type, len: &str) -> String {
        let name = self.type_name(elem);
        match self.program.record_class(elem) {
            Some(class) if len != "0" => {
                let value = self.record_instance(class);
                format!(
                    "func() []{name} {{ items := make([]{name}, {len}); for at := range items {{ items[at] = {value} }}; return items }}()"
                )
            }
            _ => format!("make([]{name}, {len})"),
        }
    }

    fn record_instance(&mut self, class: ClassId) -> String {
        self.instance(class, None, &[]).print_go()
    }

    fn fill(&mut self, target: &str, var: &Var) {
        if let Some(class) = self.program.record_elements(&var.ty) {
            let value = self.record_instance(class);
            self.w.open(format!("for i := range {target} {{"));
            self.w.line(format!("{target}[i] = {value}"));
            self.w.close("}");
            return;
        }
        let (Some(init), Type::Array(inner, _)) = (&var.init, &var.ty) else {
            return;
        };
        let value = self.coerce(init, inner, Round::Truncate).print_go();
        self.w.open(format!("for i := range {target} {{"));
        self.w.line(format!("{target}[i] = {value}"));
        self.w.close("}");
    }

    fn declaration(&mut self, keyword: &str, name: &str, var: &Var) -> String {
        let ty = self.type_name(&var.ty);
        if let Some(class) = self.program.record_class(&var.ty) {
            let value = self.record_instance(class);
            return format!("{keyword} {name} {ty} = {value}");
        }
        let init = match (&var.init, &var.ty) {
            (Some(_), Type::Array(..)) | (None, _) => return format!("{keyword} {name} {ty}"),
            (Some(init), _) => init,
        };
        let natural = matches!(
            (&var.ty, init),
            (Type::Int | Type::Long, Expr::Int(_))
                | (Type::Str, Expr::Str(_))
                | (Type::Bool, Expr::Bool(_))
                | (Type::Float, Expr::Dec(_) | Expr::Real(_))
        ) && !matches!(init, Expr::Dec(text) | Expr::Real(text) if !text.contains('.'));
        let value = self.coerce(init, &var.ty, Round::Truncate).print_go();
        if natural || keyword == "const" {
            format!("{keyword} {name} = {value}")
        } else {
            format!("{keyword} {name} {ty} = {value}")
        }
    }

    fn module(&mut self, fragment: bool) {
        let program = self.program;
        let globals = global_lines(program, |id, var, constant| {
            let name = self.names.var(id).to_string();
            self.declaration(if constant { "const" } else { "var" }, &name, var)
        });
        write_globals(&mut self.w, "//", program, globals);
        for (area, bytes) in program.storage.iter().enumerate() {
            let name = super::storage_name(area);
            self.w.line(format!(
                r#"var {name} = _cobolMemory("{}")"#,
                hex::encode(bytes)
            ));
        }
        let filled: Vec<VarId> = program
            .globals
            .iter()
            .copied()
            .filter(|id| {
                let var = program.var(*id);
                (var.init.is_some() && matches!(var.ty, Type::Array(..)))
                    || program.record_elements(&var.ty).is_some()
            })
            .collect();
        if !filled.is_empty() {
            self.w.blank();
            self.w.open("func init() {");
            for id in filled {
                let name = self.names.var(id).to_string();
                self.fill(&name, program.var(id));
            }
            self.w.close("}");
        }
        if has_sql(program) {
            self.helpers.insert(Helper::Sql);
            self.w.blank();
            self.w.line("var db *sql.DB");
            self.w.line("var sqlResult sqlOutcome");
            if has_cursor(program) {
                self.helpers.insert(Helper::SqlCursors);
                self.w.line("var sqlCursors = map[string]*sql.Rows{}");
            }
            self.w.blank();
            self.w.open("func UseDB(conn *sql.DB) {");
            self.w.line("db = conn");
            self.w.close("}");
        }
        self.class_types();
        let holders = holder_lines(program, &self.names, |name, holder| {
            if holder.linkage {
                format!("var {name} *{}", holder.type_name)
            } else {
                format!("var {name} = {}()", go_constructor(&holder.type_name))
            }
        });
        write_holders(&mut self.w, holders);
        if fragment && program.kind == ProgramKind::Program {
            self.w.blank();
            self.block(&program.entry);
        }
        for (position, routine) in program.routines.iter().enumerate() {
            let id = RoutineId(position);
            if program.link.is_extern(id) {
                continue;
            }
            self.w.blank();
            let params: Vec<String> = routine
                .params
                .iter()
                .map(|id| {
                    format!(
                        "{} {}",
                        self.names.var(*id),
                        self.type_name(&program.var(*id).ty)
                    )
                })
                .collect();
            let returns = match &routine.returns {
                Some(ty) => format!(" {}", self.type_name(ty)),
                None => String::new(),
            };
            let receiver = match program.method(id) {
                Some(info) => format!("(self *{}) ", self.names.class(info.class)),
                None => String::new(),
            };
            self.w.open(format!(
                "func {receiver}{}({}){returns} {{",
                self.names.routines[position],
                params.join(", ")
            ));
            if program.method(id).is_some_and(|info| info.is_abstract) {
                self.w.line("panic(\"método abstracto invocado\")");
                self.w.close("}");
                continue;
            }
            let read = read_vars(&routine.body);
            let mut unused = Vec::new();
            for id in &routine.locals {
                let var = program.var(*id);
                let name = self.names.var(*id).to_string();
                let line = self.declaration("var", &name, var);
                self.w.line(line);
                self.fill(&name, var);
                if !read.contains(id) {
                    unused.push(name);
                }
            }
            for name in unused {
                self.w.line(format!("_ = {name}"));
            }
            self.ret = routine.returns.clone();
            self.block(&routine.body);
            self.ret = None;
            self.w.close("}");
        }
        if !fragment && program.link.called() {
            self.w.blank();
            let module = program.link.module.clone().unwrap_or_default();
            let params = entry_parameters(program, |name, ty| {
                let ty = ty.map_or_else(|| "any".into(), |ty| format!("*{ty}"));
                format!("{name} {ty}")
            });
            self.w.open(format!(
                "func {}({}) {{",
                module.entry_name,
                params.join(", ")
            ));
            entry_bindings(&mut self.w, program, &self.names, "", "");
            self.block(&program.entry);
            self.w.close("}");
        } else if !fragment && program.kind == ProgramKind::Program {
            self.w.blank();
            self.w.open("func main() {");
            let mut logs = false;
            let mut visit = |stmt: &Stmt| logs |= matches!(stmt, Stmt::Log { .. });
            walk_stmts(&program.entry, &mut visit);
            for routine in &program.routines {
                walk_stmts(&routine.body, &mut visit);
            }
            if logs && program.storage.is_empty() && program.display == DisplayMode::Logger {
                self.w.line("log.SetFlags(0)");
            }
            self.block(&program.entry);
            self.w.close("}");
        }
    }

    fn collect_members(&mut self) {
        let program = self.program;
        for class in &program.classes {
            for field in &class.fields {
                self.members.insert(self.names.var(*field).to_string());
            }
            for routine in &class.methods {
                self.members
                    .insert(self.names.routine(*routine).to_string());
            }
        }
    }

    fn member_free(&self, base: String) -> String {
        let mut name = base;
        while self.members.contains(&name) {
            name.push('_');
        }
        name
    }

    fn dispatches(&self, routine: RoutineId) -> bool {
        self.program.is_virtual(routine)
            && self
                .program
                .method(routine)
                .is_some_and(|info| info.kind != MethodKind::Constructor)
    }

    fn visible_virtuals(&self, class: ClassId) -> Vec<RoutineId> {
        let program = self.program;
        let mut out: Vec<RoutineId> = Vec::new();
        for ancestor in program.ancestors(class) {
            for routine in &program.class(ancestor).methods {
                if !self.dispatches(*routine) {
                    continue;
                }
                let root = program.root_method(*routine);
                match out
                    .iter_mut()
                    .find(|known| program.root_method(**known) == root)
                {
                    Some(slot) => *slot = *routine,
                    None => out.push(*routine),
                }
            }
        }
        out
    }

    fn interface_name(&self, class: ClassId) -> String {
        self.names
            .fresh(&format!("{}Virtual", self.names.class(class)), 0)
    }

    fn table_field(&self, class: ClassId) -> String {
        self.member_free(format!("vt{}", self.names.class(class)))
    }

    fn signature(&self, routine: RoutineId) -> String {
        let program = self.program;
        let target = program.routine(routine);
        let params: Vec<String> = target
            .params
            .iter()
            .map(|id| self.type_name(&program.var(*id).ty))
            .collect();
        let returns = match &target.returns {
            Some(ty) => format!(" {}", self.type_name(ty)),
            None => String::new(),
        };
        format!(
            "{}({}){returns}",
            self.names.routine(routine),
            params.join(", ")
        )
    }

    fn class_types(&mut self) {
        let program = self.program;
        for (position, class) in program.classes.iter().enumerate() {
            let id = ClassId(position);
            let name = self.names.class(id).to_string();
            let virtuals = self.visible_virtuals(id);
            self.w.blank();
            if !virtuals.is_empty() {
                let interface = self.interface_name(id);
                self.w.open(format!("type {interface} interface {{"));
                for routine in &virtuals {
                    let line = self.signature(*routine);
                    self.w.line(line);
                }
                self.w.close("}");
                self.w.blank();
            }
            self.w.open(format!("type {name} struct {{"));
            if let Some(base) = class.base {
                let base = self.names.class(base).to_string();
                self.w.line(base);
            }
            let mut rows = Vec::new();
            if !virtuals.is_empty() {
                rows.push((self.table_field(id), self.interface_name(id)));
            }
            for field in &class.fields {
                let var = program.var(*field);
                rows.push((self.names.var(*field).to_string(), self.type_name(&var.ty)));
            }
            for line in aligned(rows) {
                self.w.line(line);
            }
            self.w.close("}");
        }
    }

    fn upcast(&mut self, expr: &Expr, from: &Type, dest: ClassId) -> Code {
        let code = self.expr(expr);
        if let Type::Object(source) = from
            && *source != dest
            && self.program.is_subclass(*source, dest)
        {
            self.upcasts.insert((source.0, dest.0));
            return method(code, self.upcast_name(dest), vec![]);
        }
        code
    }

    fn upcast_name(&self, dest: ClassId) -> String {
        self.member_free(format!("as{}", self.names.class(dest)))
    }

    fn object_pair(&mut self, left: &Expr, right: &Expr, lt: &Type, rt: &Type) -> (Code, Code) {
        if let (Type::Object(a), Type::Object(b)) = (lt, rt) {
            if a != b && self.program.is_subclass(*a, *b) {
                return (self.upcast(left, lt, *b), self.expr(right));
            }
            if a != b && self.program.is_subclass(*b, *a) {
                return (self.expr(left), self.upcast(right, rt, *a));
            }
        }
        (self.expr(left), self.expr(right))
    }

    fn method_call(&mut self, object: &Expr, routine: RoutineId, args: &[Expr]) -> Code {
        let codes = self.arguments(routine, args);
        let name = self.names.routine(routine).to_string();
        let mut receiver = self.expr(object);
        if self.dispatches(routine)
            && let Type::Object(class) = self.ty(object)
        {
            receiver = prop(receiver, self.table_field(class));
        }
        method(receiver, name, codes)
    }

    fn super_call(&mut self, routine: RoutineId, args: &[Expr]) -> Code {
        let codes = self.arguments(routine, args);
        let name = self.names.routine(routine).to_string();
        let receiver = match self.program.method(routine) {
            Some(info) => prop(atom("self"), self.names.class(info.class)),
            None => atom("self"),
        };
        method(receiver, name, codes)
    }

    fn set_field(
        &mut self,
        object: &Expr,
        field: crate::engine::ir::VarId,
        value: &Expr,
        round: Round,
    ) {
        let program = self.program;
        let ty = program.var(field).ty.clone();
        let target = prop(self.expr(object), self.names.var(field)).print_go();
        if ty.is_integral()
            && let Expr::Binary(op @ (BinOp::Add | BinOp::Sub), left, right) = value
            && **left == Expr::Field(Box::new(object.clone()), field)
            && self.ty(right).is_integral()
        {
            if **right == Expr::Int(1) {
                let suffix = if *op == BinOp::Add { "++" } else { "--" };
                self.w.line(format!("{target}{suffix}"));
            } else {
                let symbol = if *op == BinOp::Add { "+=" } else { "-=" };
                let rhs = self.coerce(right, &ty, Round::Truncate).print_go();
                self.w.line(format!("{target} {symbol} {rhs}"));
            }
            return;
        }
        let code = self.coerce(value, &ty, round).print_go();
        self.w.line(format!("{target} = {code}"));
    }

    fn factory_name(&self, class: ClassId, ctor: Option<RoutineId>) -> String {
        let mut base = format!("new{}", self.names.class(class));
        if let Some(ctor) = ctor {
            let mut chars = self.names.routine(ctor).chars();
            if let Some(first) = chars.next() {
                base.push(first.to_ascii_uppercase());
                base.push_str(chars.as_str());
            }
        }
        self.names.fresh(&base, 0)
    }

    fn instance(&mut self, class: ClassId, ctor: Option<RoutineId>, args: &[Expr]) -> Code {
        self.factories.insert((class.0, ctor.map(|id| id.0)));
        let codes = match ctor {
            Some(ctor) => self.arguments(ctor, args),
            None => Vec::new(),
        };
        call(self.factory_name(class, ctor), codes)
    }

    fn class_support(&mut self) {
        let program = self.program;
        let mut done: BTreeSet<(usize, Option<usize>)> = BTreeSet::new();
        loop {
            let pending: Vec<(usize, Option<usize>)> = self
                .factories
                .iter()
                .filter(|key| !done.contains(*key))
                .copied()
                .collect();
            if pending.is_empty() {
                break;
            }
            for (class, ctor) in pending {
                done.insert((class, ctor));
                let id = ClassId(class);
                let ctor = ctor.map(RoutineId);
                let name = self.factory_name(id, ctor);
                let type_name = self.names.class(id).to_string();
                let (params, passed) = match ctor {
                    Some(ctor) => {
                        let target = program.routine(ctor);
                        let list: Vec<String> = target
                            .params
                            .iter()
                            .map(|param| {
                                format!(
                                    "{} {}",
                                    self.names.var(*param),
                                    self.type_name(&program.var(*param).ty)
                                )
                            })
                            .collect();
                        let passed: Vec<String> = target
                            .params
                            .iter()
                            .map(|param| self.names.var(*param).to_string())
                            .collect();
                        (list, passed)
                    }
                    None => (Vec::new(), Vec::new()),
                };
                let mut object = "created".to_string();
                while passed.contains(&object) {
                    object.push('_');
                }
                self.w.blank();
                self.w.open(format!(
                    "func {name}({}) *{type_name} {{",
                    params.join(", ")
                ));
                self.w.line(format!("{object} := &{type_name}{{}}"));
                for ancestor in program.ancestors(id) {
                    if !self.visible_virtuals(ancestor).is_empty() {
                        let field = self.table_field(ancestor);
                        self.w.line(format!("{object}.{field} = {object}"));
                    }
                }
                for field in program.all_fields(id) {
                    let var = program.var(field);
                    let target = format!("{object}.{}", self.names.var(field));
                    match &var.init {
                        Some(_) if matches!(var.ty, Type::Array(..)) => self.fill(&target, var),
                        Some(init) => {
                            let value = self.coerce(init, &var.ty, Round::Truncate).print_go();
                            self.w.line(format!("{target} = {value}"));
                        }
                        None => {
                            if let Some(class) = program.record_class(&var.ty) {
                                let value = self.record_instance(class);
                                self.w.line(format!("{target} = {value}"));
                            } else if program.record_elements(&var.ty).is_some() {
                                self.fill(&target, var);
                            }
                        }
                    }
                }
                if let Some(ctor) = ctor {
                    let owner = program.method(ctor).map(|info| info.class).unwrap_or(id);
                    let method_name = self.names.routine(ctor).to_string();
                    let path = if owner == id {
                        object.clone()
                    } else {
                        format!("{object}.{}", self.names.class(owner))
                    };
                    self.w
                        .line(format!("{path}.{method_name}({})", passed.join(", ")));
                }
                self.w.line(format!("return {object}"));
                self.w.close("}");
            }
        }
        let casts: Vec<(usize, usize)> = self.upcasts.iter().copied().collect();
        for (source, dest) in casts {
            let source = self.names.class(ClassId(source)).to_string();
            let target = self.names.class(ClassId(dest)).to_string();
            let name = self.upcast_name(ClassId(dest));
            self.w.blank();
            self.w
                .open(format!("func (self *{source}) {name}() *{target} {{"));
            self.w.open("if self == nil {");
            self.w.line("return nil");
            self.w.close("}");
            self.w.line(format!("return &self.{target}"));
            self.w.close("}");
        }
    }

    fn big_source(&mut self, source: &str) {
        self.imports.insert("math/big");
        self.w.source(source);
    }

    fn use_helper(&mut self, helper: Helper) {
        self.helpers.insert(helper);
        let needs: &[Helper] = match helper {
            Helper::RoundDiv => &[Helper::DecDiv],
            Helper::DecQuo => &[Helper::DecDiv, Helper::Pow10],
            Helper::FitPicture => &[Helper::Pow10, Helper::Narrow],
            _ => &[],
        };
        for need in needs {
            self.helpers.insert(*need);
        }
    }

    fn helpers(&mut self) {
        if !self.program.storage.is_empty() {
            self.imports
                .extend(["encoding/hex", "fmt", "math/big", "strings"]);
            self.w.blank();
            self.w.source(storage::STORAGE);
        }

        self.collections
            .extend(super::colecciones::declared_kinds(self.program));
        if !self.collections.is_empty() {
            self.w.blank();
            let hook = self.failure_hook();
            self.w.source(&hook);
        }
        for kind in self.collections.clone() {
            self.w.blank();
            self.imports.extend(colecciones::imports(kind));
            self.w.source(colecciones::text(kind));
        }
        let helpers: Vec<Helper> = self.helpers.iter().copied().collect();
        for helper in helpers {
            self.w.blank();
            match helper {
                Helper::ReadLine => {
                    self.imports.insert("os");
                    self.imports.insert("strings");
                    self.w.source(READ_LINE);
                }
                Helper::Sql => {
                    for import in ["database/sql", "errors", "fmt", "log", "strconv", "strings"] {
                        self.imports.insert(import);
                    }
                    self.w.source(SQL_HELPERS);
                }
                Helper::SqlCursors => self.w.source(SQL_CURSORS),
                Helper::Files => {
                    for import in ["bufio", "errors", "fmt", "io", "os", "strings"] {
                        self.imports.insert(import);
                    }
                    self.w.source(FILE_HELPERS);
                }
                Helper::GroupRaw => self.w.source(GROUP_RAW),
                Helper::AsObject => self.w.source(AS_OBJECT),
                Helper::Shift(index) => {
                    let (name, body) = SHIFTS[index];
                    self.w.source(&format!(
                        "func {name}(value int, count int) int {{\n    return {body}\n}}"
                    ));
                }
                Helper::GroupCompare => self.w.source(GROUP_COMPARE),
                Helper::GroupOverpunch => self.w.source(GROUP_OVERPUNCH),
                Helper::Rtl(op) => {
                    if let Some((text, imports)) = rtl::source(op) {
                        self.imports.extend(imports.iter().copied());
                        self.w.source(text);
                    }
                }
                Helper::Records => {
                    self.imports.insert("math/big");
                    self.imports.insert("strings");
                    self.w.source(RECORD_HELPERS);
                }
                Helper::CurrentDate => {
                    self.imports.insert("time");
                    self.imports.insert("fmt");
                    self.w.open("func currentDate() string {");
                    self.w.line("now := time.Now()");
                    self.w
                        .line("hundredths := fmt.Sprintf(\"%02d\", now.Nanosecond()/10000000)");
                    self.w.line(
                        "return now.Format(\"20060102150405\") + hundredths + now.Format(\"-0700\")",
                    );
                    self.w.close("}");
                }
                Helper::Reverse => {
                    self.w.open("func reverseText(text string) string {");
                    self.w.line("runes := []rune(text)");
                    self.w
                        .open("for left, right := 0, len(runes)-1; left < right; left, right = left+1, right-1 {");
                    self.w
                        .line("runes[left], runes[right] = runes[right], runes[left]");
                    self.w.close("}");
                    self.w.line("return string(runes)");
                    self.w.close("}");
                }
                Helper::DecMax | Helper::DecMin => {
                    self.imports.insert("math/big");
                    let (name, sign) = if helper == Helper::DecMax {
                        ("decMax", ">=")
                    } else {
                        ("decMin", "<=")
                    };
                    self.w.open(format!(
                        "func {name}(first *big.Int, rest ...*big.Int) *big.Int {{"
                    ));
                    self.w.line("best := first");
                    self.w.open("for _, value := range rest {");
                    self.w.open(format!("if !(best.Cmp(value) {sign} 0) {{"));
                    self.w.line("best = value");
                    self.w.close("}");
                    self.w.close("}");
                    self.w.line("return best");
                    self.w.close("}");
                }
                Helper::Atoi => {
                    self.imports.insert("strconv");
                    self.imports.insert("strings");
                    self.w.open("func atoi(text string) int {");
                    self.w
                        .line("value, err := strconv.Atoi(strings.TrimSpace(text))");
                    self.w.open("if err != nil {");
                    self.w.line("return 0");
                    self.w.close("}");
                    self.w.line("return value");
                    self.w.close("}");
                }
                Helper::Atof => {
                    self.imports.insert("strconv");
                    self.imports.insert("strings");
                    self.w.open("func atof(text string) float64 {");
                    self.w
                        .line("value, err := strconv.ParseFloat(strings.TrimSpace(text), 64)");
                    self.w.open("if err != nil {");
                    self.w.line("return 0");
                    self.w.close("}");
                    self.w.line("return value");
                    self.w.close("}");
                }
                Helper::DecAdd => self.big_source(DEC_ADD),
                Helper::DecSub => self.big_source(DEC_SUB),
                Helper::DecMul => self.big_source(DEC_MUL),
                Helper::DecDiv => self.big_source(DEC_DIV),
                Helper::DecQuo => self.big_source(DEC_QUO),
                Helper::DecRem => self.big_source(DEC_REM),
                Helper::RoundDiv => self.big_source(ROUND_DIV),
                Helper::Pow10 => self.big_source(POW10),
                Helper::DecLiteral => self.big_source(DEC_LITERAL),
                Helper::Narrow => self.big_source(NARROW),
                Helper::FitPicture => self.big_source(FIT_PICTURE),
                Helper::FitInt => self.w.source(FIT_INT),
                Helper::ScaleFloat | Helper::ScaledFloat => {
                    self.imports.insert("math");
                    self.big_source(if helper == Helper::ScaleFloat {
                        SCALE_FLOAT
                    } else {
                        SCALED_FLOAT
                    });
                }
                Helper::FormatScaled | Helper::FormatPicture => {
                    self.imports.insert("strings");
                    self.big_source(if helper == Helper::FormatScaled {
                        FORMAT_SCALED
                    } else {
                        FORMAT_PICTURE
                    });
                }
                Helper::NumVal => {
                    self.imports.insert("strings");
                    self.big_source(NUMVAL);
                }
                Helper::TestNumVal => self.w.source(TEST_NUMVAL),
                Helper::IsNumeric => {
                    self.w.open("func isNumeric(text string) bool {");
                    self.w.open("if text == \"\" {");
                    self.w.line("return false");
                    self.w.close("}");
                    self.w.open("for _, ch := range text {");
                    self.w.open("if ch < '0' || ch > '9' {");
                    self.w.line("return false");
                    self.w.close("}");
                    self.w.close("}");
                    self.w.line("return true");
                    self.w.close("}");
                }
            }
        }
    }

    fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmt(stmt);
        }
    }

    fn storage_slice(view: StorageView) -> Code {
        atom(format!(
            "{}[{}:{}]",
            super::storage_name(view.area),
            view.offset,
            view.offset + view.width
        ))
    }

    fn read_storage(&self, id: VarId) -> Code {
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
                    call("int", vec![method(number, "Int64", vec![])])
                }
            },
        )
    }

    fn write_storage(&mut self, view: StorageView, value: &Expr, round: Round) {
        let value = if let Some(picture) = view.picture {
            self.at_scale(value, picture.scale, round)
        } else {
            self.as_text(value)
        };
        self.w.line(Self::storage_write_line(view, value));
    }

    fn storage_write_line(view: StorageView, value: Code) -> String {
        let head = vec![Self::storage_slice(view)];
        storage_write(&STORAGE_API, head, view, value).print_go()
    }

    fn sql(&mut self, sql: &Sql) {
        let (name, mut args) = sql_head(sql, false);
        if matches!(sql.action, SqlAction::Query | SqlAction::Fetch(_)) {
            args.push(sql.into.len().to_string());
        }
        for param in &sql.params {
            let code = match self.ty(param) {
                Type::Decimal(_) => self.decimal_text(param, None),
                _ => self.expr(param),
            };
            args.push(code.print_go());
        }
        self.w
            .line(format!("sqlResult = {name}({})", args.join(", ")));
        let program = self.program;
        finish_sql(self, program, sql, &SqlSyntax::new(SQL_SYNTAX));
    }

    fn stmt_inner(&mut self, stmt: &Stmt) {
        let program = self.program;
        match stmt {
            Stmt::TryExcept { .. } | Stmt::TryFinally { .. } | Stmt::Raise(_) | Stmt::Reraise => {
                self.stmt(stmt)
            }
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
                let target = index(self.expr(array), position).print_go();
                let value = self.coerce(value, &elem, *round).print_go();
                self.w.line(format!("{target} = {value}"));
            }
            Stmt::SetField {
                object,
                field,
                value,
                round,
            } => self.set_field(object, *field, value, *round),
            Stmt::CallMethod {
                object,
                routine,
                args,
            } => {
                let code = self.method_call(object, *routine, args).print_go();
                self.w.line(code);
            }
            Stmt::CallSuper { routine, args } => {
                let code = self.super_call(*routine, args).print_go();
                self.w.line(code);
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
                let target = self.place(place).print_go();
                let ty = place.ty(program);
                let decimal = matches!(ty, Type::Decimal(_));
                if let Some(picture) = store_picture(program, place, value) {
                    let code = self.fitted(value, &ty, *round, picture).print_go();
                    self.w.line(format!("{target} = {code}"));
                    return;
                }
                let compound = compound_op(program, place, value, false)
                    .filter(|_| *round == Round::Truncate || ty.is_integral())
                    .filter(|_| !decimal);
                if let Some((op, rhs)) = compound {
                    let rhs = if *rhs == Expr::Int(1) && op != BinOp::Mul && !decimal {
                        None
                    } else {
                        let rhs_ty = if ty == Type::Str {
                            Type::Str
                        } else {
                            ty.clone()
                        };
                        Some(self.coerce(rhs, &rhs_ty, Round::Truncate).print_go())
                    };
                    self.w.line(compound_line(&target, op, rhs, ""));
                } else {
                    let value = self.coerce(value, &ty, *round).print_go();
                    self.w.line(format!("{target} = {value}"));
                }
            }
            Stmt::Log { parts, newline } => {
                let pieces = log_pieces(program, parts);
                let line = self.log(&pieces, *newline);
                self.w.line(line);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => comun::if_chain(
                self,
                (),
                |head| format!("if {head} {{"),
                cond,
                then_body,
                else_body,
            ),
            Stmt::Switch {
                subject,
                arms,
                default,
            } => {
                if switch_has_break(arms, default) {
                    let chain = switch_to_if(subject.as_ref(), arms, default);
                    self.stmt(&chain);
                    return;
                }
                let tagged = subject
                    .as_ref()
                    .is_some_and(|subject| literal_labels(program, subject, arms, true));
                match subject {
                    Some(subject) if tagged => {
                        let head = self.expr(subject).print_go();
                        self.w.line(format!("switch {head} {{"));
                        for arm in arms {
                            let labels: Vec<String> = arm
                                .labels
                                .iter()
                                .filter_map(|label| match label {
                                    Label::Value(value) => Some(self.expr(value).print_go()),
                                    _ => None,
                                })
                                .collect();
                            self.case(&format!("case {}:", labels.join(", ")), &arm.body);
                        }
                    }
                    _ => {
                        self.w.line("switch {");
                        for arm in arms {
                            let cond = arm_condition(subject.as_ref(), arm);
                            let cond = self.expr(&cond).print_go();
                            self.case(&format!("case {cond}:"), &arm.body);
                        }
                    }
                }
                if let Some(default) = default
                    && !default.is_empty()
                {
                    self.case("default:", default);
                }
                self.w.line("}");
            }
            Stmt::While { cond, body } => {
                let cond = self.expr(cond).print_go();
                self.w.open(format!("for {cond} {{"));
                self.block(body);
                self.w.close("}");
            }
            Stmt::DoUntil { body, until } => {
                self.w.open("for {");
                self.block(body);
                let cond = self.expr(until).print_go();
                self.w.open(format!("if {cond} {{"));
                self.w.line("break");
                self.w.close("}");
                self.w.close("}");
            }
            Stmt::For {
                var,
                from,
                to,
                step,
                body,
            } => {
                let ty = program.var(*var).ty.clone();
                let name = self.names.var(*var).to_string();
                let from = self.coerce(from, &ty, Round::Truncate).print_go();
                let to = self.coerce(to, &ty, Round::Truncate);
                let compare = bin(
                    if *step > 0 { "<=" } else { ">=" },
                    P_CMP,
                    Assoc::None,
                    atom(name.clone()),
                    to,
                )
                .print_go();
                let increment = match *step {
                    1 => format!("{name}++"),
                    -1 => format!("{name}--"),
                    step if step > 0 => format!("{name} += {step}"),
                    step => format!("{name} -= {}", step.unsigned_abs()),
                };
                self.w
                    .open(format!("for {name} = {from}; {compare}; {increment} {{"));
                self.block(body);
                self.w.close("}");
            }
            Stmt::Times { count, body } => {
                let count = self.coerce(count, &Type::Int, Round::Truncate).print_go();
                self.w.open(format!("for range {count} {{"));
                self.block(body);
                self.w.close("}");
            }
            Stmt::Call { routine, args } => {
                let code = self.call(*routine, args).print_go();
                self.w.line(code);
            }
            Stmt::Return(None) => self.w.line("return"),
            Stmt::Return(Some(value)) => {
                let ty = self.ret.clone().unwrap_or_else(|| self.ty(value));
                let code = self.coerce(value, &ty, Round::Truncate).print_go();
                self.w.line(format!("return {code}"));
            }
            Stmt::Halt => {
                self.imports.insert("os");
                self.w.line("os.Exit(0)");
            }
            Stmt::Break | Stmt::Continue | Stmt::Todo(_) | Stmt::TodoAt(..) => {
                jump(self, stmt, "", "//");
            }
            Stmt::Sql(sql) => self.sql(sql),
            Stmt::Fail(text) => self.w.line(format!("panic({})", quote(text, false))),
            Stmt::Eval(value) => {
                let code = self.expr(value).print_go();
                self.w.line(code);
            }
        }
    }

    fn case(&mut self, head: &str, body: &[Stmt]) {
        self.w.line(head);
        self.w.indent();
        self.block(body);
        self.w.dedent();
    }

    fn verb(&self, expr: &Expr, spec: Spec) -> String {
        let ty = self.ty(expr);
        match spec {
            _ if matches!(ty, Type::Decimal(_)) => "%s".into(),
            Spec::Fixed(digits) => format!("%.{digits}f"),
            Spec::Int if ty.is_integral() => "%d".into(),
            _ if ty == Type::Str => "%s".into(),
            _ => "%v".into(),
        }
    }

    fn printf_args(&mut self, pieces: &[Piece<'_>]) -> (String, Vec<Code>) {
        let mut pattern = String::new();
        let mut args = Vec::new();
        for piece in pieces {
            match piece {
                Piece::Text(text) => pattern.push_str(&text.replace('%', "%%")),
                Piece::Value(expr, spec) => {
                    pattern.push_str(&self.verb(expr, *spec));
                    let decimal = matches!(self.ty(expr), Type::Decimal(_));
                    let code = match spec {
                        Spec::Fixed(digits) if decimal => self.decimal_text(expr, Some(*digits)),
                        _ if decimal => self.decimal_text(expr, None),
                        Spec::Fixed(_) => self.as_float(expr),
                        _ => self.expr(expr),
                    };
                    args.push(code);
                }
            }
        }
        (pattern, args)
    }

    fn log(&mut self, pieces: &[Piece<'_>], newline: bool) -> String {
        let function = if newline { "Println" } else { "Print" };
        if !self.program.storage.is_empty() {
            let message = self.sprintf(pieces).print_go();
            return format!("fmt.{function}(string(_cobolBytes({message})))");
        }
        if self.program.display == DisplayMode::Stdout {
            self.imports.insert("fmt");
            let message = self.sprintf(pieces).print_go();
            return format!("fmt.{function}({message})");
        }
        self.imports.insert("log");
        if pieces.iter().all(|piece| matches!(piece, Piece::Text(_))) {
            let text: String = pieces
                .iter()
                .map(|piece| match piece {
                    Piece::Text(text) => text.as_str(),
                    Piece::Value(..) => "",
                })
                .collect();
            return format!("log.Println({})", quote(&text, false));
        }
        let (pattern, args) = self.printf_args(pieces);
        let mut all = vec![atom(quote(&pattern, false))];
        all.extend(args);
        call("log.Printf", all).print_go()
    }

    fn sprintf(&mut self, pieces: &[Piece<'_>]) -> Code {
        let simple = pieces.iter().all(|piece| match piece {
            Piece::Text(_) => true,
            Piece::Value(expr, Spec::Plain) => self.ty(expr) == Type::Str,
            Piece::Value(..) => false,
        });
        if simple && !pieces.is_empty() {
            let mut codes = pieces.iter().map(|piece| match piece {
                Piece::Text(text) => atom(quote(text, false)),
                Piece::Value(expr, _) => self.expr(expr),
            });
            let first = codes.next().unwrap_or(atom("\"\""));
            let rest: Vec<Code> = codes.collect();
            return rest
                .into_iter()
                .fold(first, |acc, next| bin("+", P_ADD, Assoc::Left, acc, next));
        }
        self.imports.insert("fmt");
        let (pattern, args) = self.printf_args(pieces);
        let mut all = vec![atom(quote(&pattern, false))];
        all.extend(args);
        call("fmt.Sprintf", all)
    }

    fn arguments(&mut self, routine: RoutineId, args: &[Expr]) -> Vec<Code> {
        lowered_args!(self, routine, args, code => method(code, "Clone", vec![]))
    }

    fn call(&mut self, routine: RoutineId, args: &[Expr]) -> Code {
        let codes = self.arguments(routine, args);
        call(self.names.routine(routine).to_string(), codes)
    }

    fn fitted(&mut self, value: &Expr, ty: &Type, round: Round, picture: Picture) -> Code {
        let width = picture_width(&picture, ty);
        if let Type::Decimal(scale) = ty {
            let code = self.at_scale(value, *scale, round);
            self.use_helper(Helper::FitPicture);
            return call(
                "fitPic",
                vec![
                    code,
                    atom(width.to_string()),
                    atom(picture.signed.to_string()),
                ],
            );
        }
        if self.program.source == crate::model::SourceLanguage::Cobol
            && may_exceed(self.program, value, 9.0e18)
        {
            let code = self.at_scale(value, 0, round);
            self.use_helper(Helper::FitPicture);
            return call(
                "int",
                vec![call(
                    "fitPic",
                    vec![
                        code,
                        atom(width.to_string()),
                        atom(picture.signed.to_string()),
                    ],
                )],
            );
        }
        let code = self.coerce(value, ty, round);
        self.use_helper(Helper::FitInt);
        call(
            "fitInt",
            vec![
                code,
                atom(width.to_string()),
                atom(picture.signed.to_string()),
            ],
        )
    }

    fn helper(&mut self, helper: Helper, name: &str, args: Vec<Code>) -> Code {
        self.use_helper(helper);
        call(name, args)
    }

    fn big_literal(&mut self, digits: &str) -> Code {
        self.imports.insert("math/big");
        let plain = digits.trim_start_matches('-').replace('_', "");
        if plain.len() > 18 {
            let text = quote(&digits.replace('_', ""), false);
            return self.helper(Helper::DecLiteral, "decLiteral", vec![atom(text)]);
        }
        call("big.NewInt", vec![atom(digits)])
    }

    fn power(&mut self, exponent: u32) -> Code {
        if exponent <= 18 {
            return self.big_literal(&power_of_ten(exponent));
        }
        self.helper(Helper::Pow10, "pow10", vec![atom(exponent.to_string())])
    }

    fn widen(&mut self, code: Code, ty: &Type) -> Code {
        self.imports.insert("math/big");
        if matches!(ty, Type::Decimal(_)) {
            return call("big.NewInt", vec![code]);
        }
        call("big.NewInt", vec![call("int64", vec![code])])
    }

    fn narrowed(&mut self, code: Code) -> Code {
        match code {
            Code::Call(name, mut args) if name == "big.NewInt" && args.len() == 1 => {
                match args.pop() {
                    Some(Code::Call(inner, rest)) if inner == "int64" && rest.len() == 1 => {
                        call("int64", rest)
                    }
                    Some(other) => other,
                    None => atom("0"),
                }
            }
            code => self.helper(Helper::Narrow, "narrow", vec![code]),
        }
    }

    fn scale_of(&self, expr: &Expr) -> u32 {
        exact_scale(self.program, expr)
    }

    fn scaled(&mut self, expr: &Expr) -> Code {
        if let Some(text) = literal_number(expr).or_else(|| constant_literal(self.program, expr))
            && let Some(digits) = scaled_literal(&text, literal_scale(&text), false)
        {
            return self.big_literal(&digits);
        }
        let ty = self.ty(expr);
        if let Expr::Var(id) = expr
            && matches!(ty, Type::Decimal(_))
            && self.program.views.contains_key(id)
        {
            return self.read_storage(*id);
        }
        let wide = matches!(expr, Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul, ..))
            && may_exceed(self.program, expr, 9.0e18);
        if ty.is_integral() && !wide {
            let code = self.plain(expr);
            return self.widen(code, &ty);
        }
        if ty == Type::Float && self.scale_of(expr) == super::FLOAT_SCALE {
            let value = self.as_float(expr);
            return self.helper(
                Helper::ScaleFloat,
                "scaleFloat",
                vec![value, atom(super::FLOAT_SCALE.to_string())],
            );
        }
        match expr {
            Expr::Unary(UnOp::Neg, inner) => {
                let value = self.scaled(inner);
                call("new(big.Int).Neg", vec![value])
            }
            Expr::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mod), left, right) => {
                let scale = self.scale_of(expr);
                let l = self.at_scale(left, scale, Round::Truncate);
                let r = self.at_scale(right, scale, Round::Truncate);
                let (helper, name) = match op {
                    BinOp::Add => (Helper::DecAdd, "decAdd"),
                    BinOp::Sub => (Helper::DecSub, "decSub"),
                    _ => (Helper::DecRem, "decRem"),
                };
                self.helper(helper, name, vec![l, r])
            }
            Expr::Binary(BinOp::Mul, left, right) => {
                let l = self.scaled(left);
                let r = self.scaled(right);
                self.helper(Helper::DecMul, "decMul", vec![l, r])
            }
            Expr::Binary(BinOp::Div, left, right) => {
                let sl = self.scale_of(left);
                let sr = self.scale_of(right);
                let shift = division_scale(sl, sr) + sr - sl;
                let l = self.scaled(left);
                let r = self.scaled(right);
                self.helper(
                    Helper::DecQuo,
                    "decQuo",
                    vec![l, r, atom(shift.to_string())],
                )
            }
            Expr::Binary(BinOp::Pow, left, right) => match power_exponent(right) {
                Some(exponent) => {
                    let base = self.scaled(left);
                    let mut code = base.clone();
                    for _ in 1..exponent {
                        code = self.helper(Helper::DecMul, "decMul", vec![code, base.clone()]);
                    }
                    code
                }
                None => {
                    self.imports.insert("math");
                    let l = self.as_float(left);
                    let r = self.as_float(right);
                    let power = call("math.Pow", vec![l, r]);
                    self.helper(
                        Helper::ScaleFloat,
                        "scaleFloat",
                        vec![power, atom(super::FLOAT_SCALE.to_string())],
                    )
                }
            },
            Expr::Builtin(Builtin::NumVal, args) if args.len() == 1 => {
                let scale = self.scale_of(expr);
                self.numval(&args[0], scale)
            }
            Expr::Builtin(Builtin::Abs, args) if args.len() == 1 => {
                let value = self.scaled(&args[0]);
                call("new(big.Int).Abs", vec![value])
            }
            Expr::Builtin(builtin @ (Builtin::Max | Builtin::Min), args) if !args.is_empty() => {
                self.big_extreme(*builtin, args, self.scale_of(expr))
            }
            _ => {
                let code = self.plain(expr);
                self.widen(code, &ty)
            }
        }
    }

    fn at_scale(&mut self, expr: &Expr, target: u32, round: Round) -> Code {
        if let Some(text) = literal_number(expr).or_else(|| constant_literal(self.program, expr))
            && let Some(digits) = scaled_literal(&text, target, round == Round::HalfUp)
        {
            return self.big_literal(&digits);
        }
        if self.ty(expr) == Type::Str {
            let value = self.as_float(expr);
            return self.helper(
                Helper::ScaleFloat,
                "scaleFloat",
                vec![value, atom(target.to_string())],
            );
        }
        rescaled(self, expr, target, round)
    }

    fn numval(&mut self, text: &Expr, scale: u32) -> Code {
        let text = self.expr(text);
        self.helper(
            Helper::NumVal,
            "numval",
            vec![text, atom(scale.to_string())],
        )
    }

    fn rescale(&mut self, code: Code, from: u32, to: u32, round: Round) -> Code {
        match from.cmp(&to) {
            std::cmp::Ordering::Equal => code,
            std::cmp::Ordering::Less => {
                let factor = self.power(to - from);
                self.helper(Helper::DecMul, "decMul", vec![code, factor])
            }
            std::cmp::Ordering::Greater => {
                let divisor = self.power(from - to);
                if round == Round::HalfUp {
                    self.helper(Helper::RoundDiv, "roundDiv", vec![code, divisor])
                } else {
                    self.helper(Helper::DecDiv, "decDiv", vec![code, divisor])
                }
            }
        }
    }

    fn decimal_text(&mut self, expr: &Expr, digits: Option<u32>) -> Code {
        let (code, scale) = match digits {
            Some(digits) => (self.at_scale(expr, digits, Round::HalfUp), digits),
            None => {
                let scale = natural_scale(self.program, expr, DIVISION_SCALE);
                (self.at_scale(expr, scale, Round::Truncate), scale)
            }
        };
        self.helper(
            Helper::FormatScaled,
            "formatScaled",
            vec![code, atom(scale.to_string())],
        )
    }

    fn as_float(&mut self, expr: &Expr) -> Code {
        match self.ty(expr) {
            Type::Decimal(_) => {
                let scale = self.scale_of(expr);
                let number = self.scaled(expr);
                self.helper(
                    Helper::ScaledFloat,
                    "scaledFloat",
                    vec![number, atom(scale.to_string())],
                )
            }
            Type::Int | Type::Long => match expr {
                Expr::Int(value) => atom(format!("{value}.0")),
                _ => call("float64", vec![self.expr(expr)]),
            },
            Type::Str => {
                self.helpers.insert(Helper::Atof);
                call("atof", vec![self.expr(expr)])
            }
            _ => self.expr(expr),
        }
    }

    fn as_text(&mut self, expr: &Expr) -> Code {
        match self.ty(expr) {
            Type::Str => self.expr(expr),
            Type::Int | Type::Long => {
                self.imports.insert("strconv");
                call("strconv.Itoa", vec![self.expr(expr)])
            }
            Type::Decimal(_) => self.decimal_text(expr, None),
            Type::Float => {
                self.imports.insert("strconv");
                call(
                    "strconv.FormatFloat",
                    vec![self.expr(expr), atom("'g'"), atom("15"), atom("64")],
                )
            }
            Type::Bool => {
                self.imports.insert("strconv");
                call("strconv.FormatBool", vec![self.expr(expr)])
            }
            _ => {
                self.imports.insert("fmt");
                call("fmt.Sprint", vec![self.expr(expr)])
            }
        }
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        let from = self.ty(expr);
        let decimal = matches!(from, Type::Decimal(_));
        match to {
            Type::Object(dest) => self.upcast(expr, &from, *dest),
            Type::Opaque(_) if matches!(from, Type::Collection(_)) => {
                let value = self.expr(expr);
                self.helper(Helper::AsObject, "rtlObjeto", vec![value])
            }
            Type::Opaque(_) if matches!(from, Type::Object(_)) => {
                let value = self.expr(expr).print_go();
                atom(format!(
                    "func() any {{ if value := {value}; value != nil {{ return value }}; return nil }}()"
                ))
            }
            Type::Decimal(scale) => {
                let code = self.at_scale(expr, *scale, round);
                self.narrowed(code)
            }
            Type::Int | Type::Long if decimal => {
                let whole = self.at_scale(expr, 0, round);
                let whole = self.narrowed(whole);
                call("int", vec![whole])
            }
            Type::Int | Type::Long => match from {
                Type::Float => {
                    if round == Round::HalfUp {
                        self.imports.insert("math");
                        call("int", vec![call("math.Round", vec![self.expr(expr)])])
                    } else {
                        call("int", vec![self.expr(expr)])
                    }
                }
                Type::Str => {
                    self.helpers.insert(Helper::Atoi);
                    call("atoi", vec![self.expr(expr)])
                }
                _ => self.expr(expr),
            },
            Type::Float => match from {
                Type::Int | Type::Long => match expr {
                    Expr::Int(value) => atom(value.to_string()),
                    _ => call("float64", vec![self.expr(expr)]),
                },
                _ => self.as_float(expr),
            },
            Type::Str => self.as_text(expr),
            _ => self.expr(expr),
        }
    }

    fn plain(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::SelfRef(_) => atom("self"),
            Expr::Caught(class) => self.caught_expr(*class),
            Expr::Nil => atom("nil"),
            Expr::Field(object, field) => {
                let object = self.expr(object);
                prop(object, self.names.var(*field))
            }
            Expr::Index(id, idx) => self.element(*id, idx),
            Expr::Elem(array, position) => {
                let position = self.coerce(position, &Type::Int, Round::Truncate);
                index(self.expr(array), position)
            }
            Expr::NewArray { elem, len } => {
                let len = self.coerce(len, &Type::Int, Round::Truncate).print_go();
                atom(self.new_array(elem, &len))
            }
            Expr::NewCollection(found, args) => {
                super::colecciones::collection_new(self, found, args)
            }
            Expr::New { class, ctor, args } => self.instance(*class, *ctor, args),
            Expr::Method {
                object,
                routine,
                args,
            } => self.method_call(object, *routine, args),
            Expr::Super { routine, args } => self.super_call(*routine, args),
            Expr::Int(_) | Expr::Dec(_) | Expr::Real(_) | Expr::Str(_) | Expr::Bool(_) => {
                plain_literal(expr)
            }
            Expr::Var(id) if self.program.views.contains_key(id) => self.read_storage(*id),
            Expr::Var(id) => atom(self.names.var(*id)),
            Expr::Unary(UnOp::BitNot, inner) => un("^", P_UNARY, self.expr(inner)),
            Expr::Unary(op, inner) => unary(*op, self.expr(inner), P_UNARY),
            Expr::Binary(op, left, right) => self.binary(*op, left, right, expr),
            Expr::Call(id, args) => self.call(*id, args),
            Expr::Builtin(builtin, args) => self.builtin(*builtin, args),
            Expr::Format(parts) => self.sprintf(&format_pieces(parts)),
        }
    }

    fn mixed_operand(&mut self, expr: &Expr, float: bool) -> Code {
        if matches!(self.ty(expr), Type::Decimal(_)) {
            return self.as_float(expr);
        }
        if float && self.ty(expr).is_integral() && !matches!(expr, Expr::Int(_)) {
            call("float64", vec![self.expr(expr)])
        } else {
            self.expr(expr)
        }
    }

    fn binary(&mut self, op: BinOp, left: &Expr, right: &Expr, whole: &Expr) -> Code {
        let program = self.program;
        let result = self.ty(whole);
        if op == BinOp::Add && result == Type::Str {
            let mut pieces = Vec::new();
            concat_parts(program, whole, &mut pieces);
            return self.sprintf(&pieces);
        }
        let lt = self.ty(left);
        let rt = self.ty(right);
        let decimal = matches!(lt, Type::Decimal(_)) || matches!(rt, Type::Decimal(_));
        if decimal && (op.is_comparison() || op == BinOp::IntDiv) {
            let scale = self.scale_of(left).max(self.scale_of(right));
            let l = self.at_scale(left, scale, Round::Truncate);
            let r = self.at_scale(right, scale, Round::Truncate);
            if op == BinOp::IntDiv {
                let quotient = self.helper(Helper::DecDiv, "decDiv", vec![l, r]);
                let quotient = self.narrowed(quotient);
                return call("int", vec![quotient]);
            }
            let compared = super::code::method(l, "Cmp", vec![r]);
            let symbol = match op {
                BinOp::Eq => "==",
                BinOp::Ne => "!=",
                BinOp::Lt => "<",
                BinOp::Le => "<=",
                BinOp::Gt => ">",
                _ => ">=",
            };
            return bin(symbol, P_CMP, Assoc::None, compared, atom("0"));
        }
        if op.is_comparison() && (matches!(lt, Type::Object(_)) || matches!(rt, Type::Object(_))) {
            let (l, r) = self.object_pair(left, right, &lt, &rt);
            let symbol = if op == BinOp::Eq { "==" } else { "!=" };
            return bin(symbol, P_CMP, Assoc::None, l, r);
        }
        if op.is_comparison() {
            let symbol = match op {
                BinOp::Eq => "==",
                BinOp::Ne => "!=",
                BinOp::Lt => "<",
                BinOp::Le => "<=",
                BinOp::Gt => ">",
                _ => ">=",
            };
            let float = lt.is_fractional() || rt.is_fractional();
            let l = self.mixed_operand(left, float);
            let r = self.mixed_operand(right, float);
            return bin(symbol, P_CMP, Assoc::None, l, r);
        }
        match op {
            BinOp::And | BinOp::Or => {
                let (symbol, prec) = if op == BinOp::And {
                    ("&&", P_AND)
                } else {
                    ("||", P_OR)
                };
                let (l, r) = (self.expr(left), self.expr(right));
                return bin(symbol, prec, Assoc::Left, l, r);
            }
            BinOp::Pow => {
                self.imports.insert("math");
                let l = self.as_float(left);
                let r = self.as_float(right);
                return call("math.Pow", vec![l, r]);
            }
            BinOp::IntDiv if !(lt.is_integral() && rt.is_integral()) => {
                let (l, r) = (self.as_float(left), self.as_float(right));
                return call("int", vec![bin("/", P_MUL, Assoc::Left, l, r)]);
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
                let (symbol, prec) = match op {
                    BinOp::BitAnd => ("&", P_MUL),
                    BinOp::BitOr => ("|", P_ADD),
                    _ => ("^", P_ADD),
                };
                let (l, r) = (self.expr(left), self.expr(right));
                return bin(symbol, prec, Assoc::Left, l, r);
            }
            BinOp::Shl | BinOp::Shr => {
                let index = usize::from(op == BinOp::Shr) + 2 * usize::from(lt != Type::Int);
                let (l, r) = (self.expr(left), self.expr(right));
                return self.helper(Helper::Shift(index), SHIFTS[index].0, vec![l, r]);
            }
            _ => {}
        }
        let float = result.is_fractional();
        if op == BinOp::Mod && float {
            self.imports.insert("math");
            let l = self.as_float(left);
            let r = self.as_float(right);
            return call("math.Mod", vec![l, r]);
        }
        let symbol = match op {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Mod => "%",
            _ => "/",
        };
        let prec = if matches!(op, BinOp::Add | BinOp::Sub) {
            P_ADD
        } else {
            P_MUL
        };
        let both_literal = matches!(left, Expr::Int(_)) && matches!(right, Expr::Int(_));
        let l = if float && both_literal {
            self.as_float(left)
        } else {
            self.mixed_operand(left, float)
        };
        let r = self.mixed_operand(right, float);
        bin(symbol, prec, Assoc::Left, l, r)
    }

    fn big_extreme(&mut self, builtin: Builtin, args: &[Expr], scale: u32) -> Code {
        let codes = args
            .iter()
            .map(|arg| self.at_scale(arg, scale, Round::Truncate))
            .collect();
        if builtin == Builtin::Max {
            self.helper(Helper::DecMax, "decMax", codes)
        } else {
            self.helper(Helper::DecMin, "decMin", codes)
        }
    }

    fn builtin(&mut self, builtin: Builtin, args: &[Expr]) -> Code {
        if let Builtin::Collection(op) = builtin {
            return super::colecciones::collection_call(self, op, args);
        }
        if builtin == Builtin::ReadLine {
            return self.helper(Helper::ReadLine, "acceptLine", vec![]);
        }
        if builtin == Builtin::CurrentDate {
            return self.helper(Helper::CurrentDate, "currentDate", vec![]);
        }
        if let Builtin::Rtl(op) = builtin {
            return super::comun::rtl_call(self, &rtl::STYLE, op, args);
        }
        let Some(first) = args.first() else {
            return atom("nil");
        };
        match builtin {
            Builtin::CurrentDate | Builtin::ReadLine | Builtin::Rtl(_) | Builtin::Collection(_) => {
                atom("nil")
            }
            Builtin::Max | Builtin::Min => {
                let ty = Expr::Builtin(builtin, args.to_vec()).ty(self.program);
                if let Type::Decimal(scale) = ty {
                    let code = self.big_extreme(builtin, args, scale);
                    return self.narrowed(code);
                }
                let codes = args
                    .iter()
                    .map(|arg| self.coerce(arg, &ty, Round::Truncate))
                    .collect();
                call(
                    if builtin == Builtin::Max {
                        "max"
                    } else {
                        "min"
                    },
                    codes,
                )
            }
            Builtin::TrimStart => {
                self.imports.insert("strings");
                call("strings.TrimLeft", vec![self.expr(first), atom("\" \"")])
            }
            Builtin::TrimEnd => {
                self.imports.insert("strings");
                call("strings.TrimRight", vec![self.expr(first), atom("\" \"")])
            }
            Builtin::Reverse => {
                let value = self.expr(first);
                self.helper(Helper::Reverse, "reverseText", vec![value])
            }
            Builtin::Ord => {
                let text = self.expr(first);
                let bytes = if self.program.storage.is_empty() {
                    text
                } else {
                    call("_cobolBytes", vec![text])
                };
                let code = call("int", vec![index(bytes, atom("0"))]);
                bin("+", P_ADD, Assoc::Left, code, atom("1"))
            }
            Builtin::Char => {
                let code = self.coerce(first, &Type::Int, Round::Truncate);
                let code = bin("-", P_ADD, Assoc::Left, code, atom("1"));
                if self.program.storage.is_empty() {
                    call("string", vec![call("rune", vec![code])])
                } else {
                    call(
                        "_cobolText",
                        vec![atom(format!("[]byte{{byte({})}}", code.print_go()))],
                    )
                }
            }
            Builtin::Floor => match self.ty(first) {
                Type::Decimal(_) => {
                    let scale = self.scale_of(first);
                    let value = self.scaled(first);
                    let divisor = self.power(scale);
                    let floored = call("new(big.Int).Div", vec![value, divisor]);
                    let narrowed = self.narrowed(floored);
                    call("int", vec![narrowed])
                }
                Type::Float => {
                    self.imports.insert("math");
                    call("int", vec![call("math.Floor", vec![self.expr(first)])])
                }
                _ => self.expr(first),
            },
            Builtin::ToStr => self.as_text(first),
            Builtin::ToInt => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::ToFloat => self.as_float(first),
            Builtin::NumVal => self.numval(first, super::NUMVAL_SCALE),
            Builtin::TestNumVal => {
                let text = self.expr(first);
                self.helper(Helper::TestNumVal, "testNumval", vec![text])
            }
            Builtin::Fixed(digits) if matches!(self.ty(first), Type::Decimal(_)) => {
                self.decimal_text(first, Some(digits))
            }
            Builtin::Fixed(digits) => {
                self.imports.insert("fmt");
                let value = self.as_float(first);
                call(
                    "fmt.Sprintf",
                    vec![atom(quote(&format!("%.{digits}f"), false)), value],
                )
            }
            Builtin::ArrayLength => call("len", vec![self.expr(first)]),
            Builtin::Length => {
                let text = self.expr(first);
                let value = if self.program.storage.is_empty() {
                    text
                } else {
                    call("_cobolBytes", vec![text])
                };
                call("len", vec![value])
            }
            Builtin::Upper => {
                self.imports.insert("strings");
                call("strings.ToUpper", vec![self.expr(first)])
            }
            Builtin::Lower => {
                self.imports.insert("strings");
                call("strings.ToLower", vec![self.expr(first)])
            }
            Builtin::Trim => {
                self.imports.insert("strings");
                call("strings.TrimSpace", vec![self.expr(first)])
            }
            Builtin::Abs => {
                if self.ty(first).is_integral() {
                    let value = self.expr(first);
                    let negated = un("-", P_UNARY, value.clone());
                    call("max", vec![value, negated])
                } else {
                    self.imports.insert("math");
                    call("math.Abs", vec![self.as_float(first)])
                }
            }
            Builtin::Round => {
                if self.ty(first).is_integral() {
                    self.expr(first)
                } else {
                    self.imports.insert("math");
                    call(
                        "int",
                        vec![call("math.RoundToEven", vec![self.as_float(first)])],
                    )
                }
            }
            Builtin::Trunc => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::Sqrt => {
                self.imports.insert("math");
                call("math.Sqrt", vec![self.as_float(first)])
            }
            Builtin::Substr | Builtin::RecordSlice => {
                let program = self.program;
                substring(self, program, args, |text, begin, end| {
                    if program.storage.is_empty() {
                        slice(text, begin, end)
                    } else {
                        let bytes = call("_cobolBytes", vec![text]);
                        call("_cobolText", vec![slice(bytes, begin, end)])
                    }
                })
            }
            Builtin::Pos => {
                self.imports.insert("strings");
                position(self, args, P_ADD, |haystack, needle| {
                    call("strings.Index", vec![haystack, needle])
                })
            }
            Builtin::IsNumeric => {
                self.helpers.insert(Helper::IsNumeric);
                call("isNumeric", vec![self.as_text(first)])
            }
            Builtin::Picture(picture) => {
                self.use_helper(Helper::FormatPicture);
                let value = if matches!(self.ty(first), Type::Decimal(_)) {
                    self.at_scale(first, picture.scale, Round::Truncate)
                } else {
                    let code = self.expr(first);
                    self.widen(code, &Type::Int)
                };
                call(
                    "fmtPic",
                    vec![
                        value,
                        atom(picture.digits.to_string()),
                        atom(picture.scale.to_string()),
                        atom(picture.signed.to_string()),
                    ],
                )
            }
            Builtin::FileOpen(mode, format) => {
                self.use_helper(Helper::Files);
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
            Builtin::FileClose | Builtin::FileRecord | Builtin::FileRead | Builtin::FileWrite => {
                self.use_helper(Helper::Files);
                let codes = args
                    .iter()
                    .map(|arg| match arg.ty(self.program) {
                        Type::Str | Type::Bool => self.plain(arg),
                        _ => self.coerce(arg, &Type::Int, Round::Truncate),
                    })
                    .collect();
                let name = match builtin {
                    Builtin::FileClose => "fileClose",
                    Builtin::FileRead => "fileRead",
                    Builtin::FileWrite => "fileWrite",
                    _ => "fileRecord",
                };
                call(name, codes)
            }
            Builtin::GroupRaw | Builtin::GroupCompare | Builtin::GroupOverpunch(_) => {
                group_builtin(self, builtin, args)
            }
            Builtin::RecordNum(_) => {
                self.use_helper(Helper::Records);
                call("recNum", vec![self.plain(first)])
            }
            Builtin::StorageDisplay | Builtin::StorageNumeric => {
                storage_builtin(&STORAGE_API, self.program, builtin, first)
            }
            Builtin::RecordDigits(picture) => {
                self.use_helper(Helper::Records);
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
                self.imports.insert("fmt");
                call(
                    "fmt.Sprintf",
                    vec![
                        atom(quote(&format!("%-{width}.{width}s"), false)),
                        self.expr(first),
                    ],
                )
            }
        }
    }
}

fn aligned(rows: Vec<(String, String)>) -> Vec<String> {
    let width = rows
        .iter()
        .map(|(name, _)| name.chars().count())
        .max()
        .unwrap_or(0);
    rows.into_iter()
        .map(|(name, rest)| format!("{name:<width$} {rest}"))
        .collect()
}

fn go_constructor(type_name: &str) -> String {
    match type_name.rsplit_once('.') {
        Some((package, name)) => format!("{package}.New{name}"),
        None => format!("New{type_name}"),
    }
}

pub fn records(program: &Program, package: &str, defs: &[crate::engine::ir::RecordDef]) -> String {
    let names = assign_names(
        program,
        &Style {
            snake: false,
            reserved: reserved(),
            entry: "main",
            public_pascal: true,
        },
    );
    let mut generator = Go {
        program,
        names,
        w: Writer::new("\t"),
        imports: BTreeSet::new(),
        helpers: BTreeSet::new(),
        collections: BTreeSet::new(),
        ret: None,
        upcasts: BTreeSet::new(),
        factories: BTreeSet::new(),
        members: BTreeSet::new(),
        closures: Vec::new(),
        caught: Vec::new(),
        catchers: BTreeSet::new(),
        loops: 0,
        tries: 0,
    };
    for def in defs {
        let class = &def.type_name;
        generator.w.blank();
        generator.w.open(format!("type {class} struct {{"));
        let mut fields = Vec::new();
        let mut inits = Vec::new();
        let mut arrays = Vec::new();
        for id in &def.fields {
            let var = program.var(*id);
            let name = generator.names.var(*id).to_string();
            fields.push((name.clone(), generator.type_name(&var.ty)));
            match &var.init {
                Some(_) if matches!(var.ty, Type::Array(..)) => arrays.push((name, var)),
                Some(init) => {
                    let value = generator.coerce(init, &var.ty, Round::Truncate).print_go();
                    inits.push((format!("{name}:"), format!("{value},")));
                }
                None => {}
            }
        }
        for line in aligned(fields) {
            generator.w.line(line);
        }
        generator.w.close("}");
        generator.w.blank();
        generator.w.open(format!("func New{class}() *{class} {{"));
        let head = if arrays.is_empty() {
            "return &"
        } else {
            "record := &"
        };
        if inits.is_empty() {
            generator.w.line(format!("{head}{class}{{}}"));
        } else {
            generator.w.open(format!("{head}{class}{{"));
            for line in aligned(inits) {
                generator.w.line(line);
            }
            generator.w.close("}");
        }
        if !arrays.is_empty() {
            for (name, var) in arrays {
                generator.fill(&format!("record.{name}"), var);
            }
            generator.w.line("return record");
        }
        generator.w.close("}");
        generator.w.blank();
        generator
            .w
            .open(format!("func (r *{class}) Clone() *{class} {{"));
        generator.w.line("clone := *r");
        generator.w.line("return &clone");
        generator.w.close("}");
    }
    generator.helpers();
    let Go { w, imports, .. } = generator;
    let body = w.finish();
    let imports: BTreeSet<&str> = imports
        .into_iter()
        .filter(|item| *item != "math/big" || body.contains("big."))
        .collect();
    go_file(package, &imports, &body)
}

const SQL_SYNTAX: [&str; 12] = [
    "sqlResult.row",
    "sqlResult.code",
    "sqlResult.state",
    "if sqlResult.code == 0 {",
    "if {value} == nil {",
    "} else {",
    "",
    "}",
    "sqlScaled({value}, {scale})",
    "sqlInt({value})",
    "sqlInt({value})",
    "sqlText({value}, {width})",
];
