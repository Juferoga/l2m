use std::collections::BTreeSet;

use super::code::{Assoc, Code, atom, bin, call, index, method, prop, un};
use super::comun::{self, Branch, Sink};
use super::{
    DIVISION_SCALE, Names, Piece, SqlSyntax, Style, Writer, assign_names, concat_parts,
    constant_scale, exact_tree, format_pieces, literal_labels, literal_number, literal_scale,
    log_pieces, natural_scale, power_exponent, power_of_ten, quote_rust, read_vars, scaled_literal,
    sql_arguments, sql_outcome, sql_verb, substr_bounds, switch_to_if, write_sql_outcome,
};
use crate::engine::ir::{
    BinOp, Builtin, ClassId, Dispatch, Expr, Label, MethodKind, Place, Program, ProgramKind, Round,
    RoutineId, Spec, Sql, Stmt, StorageView, Type, UnOp, Var, VarId, VarKind, has_sql, walk_stmts,
};
use crate::engine::names::{pascal, snake};
use crate::engine::rtl::Rtl;
use crate::model::SourceLanguage;

mod archivos;
mod colecciones;
mod excepciones;
pub(crate) mod flujo;
mod rtl;
mod sql;
mod storage;

use archivos::{FILE_HELPERS, RECORD_HELPERS};

use flujo::{Access, analyze_local, routine_access, unreachable, uses_this};
use sql::SQL_HELPERS;

pub(crate) fn reserved() -> &'static [&'static str] {
    static WORDS: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| {
        super::harvest(
            concat!(
                include_str!("rust.rs"),
                include_str!("rust/sql.rs"),
                include_str!("rust/excepciones.rs")
            ),
            RESERVED,
            &["\"fn ", "open(\"fn "],
            &[],
            ':',
        )
    })
}

const RESERVED: &str = "
    sql use_db sql_result sql_params SqlSession SqlResult SqlValue Db sql_failure sql_scaled
    sql_text as async await break const continue crate dyn else enum extern false fn for if
    impl in let loop match mod move mut pub ref return self static struct super trait true
    type unsafe use where while abstract become box do final gen macro override priv try
    typeof unsized virtual yield union std core main new run i64 i128 f64 bool str usize
    atoi atof is_numeric round_div narrow dec_add dec_sub dec_mul dec_div dec_rem
    format_scaled format_float fmt_pic same_object CobFile COB_FILES file_path file_status
    file_failure file_open file_close file_read file_record file_write rec_num rec_digits group_overpunch group_raw group_compare
    delphi_raise delphi_catch DelphiThrown DELPHI_THROWN RunUnit run_unit shared_program
    with_run_unit
";

const P_OR: u8 = 1;
const P_AND: u8 = 2;
const P_CMP: u8 = 3;
const P_BOR: u8 = 4;
const P_BXOR: u8 = 5;
const P_BAND: u8 = 6;
const P_ADD: u8 = 8;
const P_MUL: u8 = 9;
const P_CAST: u8 = 10;
const P_UNARY: u8 = 11;

const WIDE: &str = "i128::from";

const GROUP_RAW: &str = r#"fn group_raw(raw: &str, formatted: &str) -> String {
    if raw.is_empty() { formatted } else { raw }.to_string()
}"#;

const GROUP_OVERPUNCH: &str = r#"fn group_overpunch(value: &str, leading: bool) -> String {
    let mut chars = value.as_bytes().to_vec();
    let last = chars.len() - 1;
    let (source, target) = if leading { (last, 0) } else { (0, last) };
    let (sign, digit) = (chars[source], chars[target]);
    if (b'p'..=b'y').contains(&sign) && digit.is_ascii_digit() {
        chars[source] = sign - b'p' + b'0';
        chars[target] = digit - b'0' + b'p';
    }
    String::from_utf8(chars).expect("DISPLAY")
}"#;

const GROUP_COMPARE: &str = r#"fn group_compare(left: &str, right: &str) -> i64 {
    let left = left.as_bytes();
    let right = right.as_bytes();
    for at in 0..left.len().max(right.len()) {
        let a = left.get(at).copied().unwrap_or(b' ');
        let b = right.get(at).copied().unwrap_or(b' ');
        if a != b {
            return i64::from(a) - i64::from(b);
        }
    }
    0
}"#;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Helper {
    ReadLine,
    CurrentDate,
    Atoi,
    Atof,
    IsNumeric,
    NumVal,
    TestNumVal,
    DecAdd,
    DecSub,
    DecMul,
    DecDiv,
    DecRem,
    RoundDiv,
    Narrow,
    FitPicture,
    FormatScaled,
    FormatPicture,
    FormatFloat,
    SameObject,
    RunUnit,
    SharedProgram,
    Sql,
    Files,
    Records,
    GroupRaw,
    GroupCompare,
    GroupOverpunch,
    Rtl(Rtl),
    Exceptions,
}

const READ_LINE: &str = "fn accept_line() -> String {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).expect(\"stdin\");
    if line.ends_with('\\n') {
        line.pop();
    }
    if line.ends_with('\\r') {
        line.pop();
    }
    line
}";

const CURRENT_DATE: &str = "fn current_date() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0);
    let days = millis.div_euclid(86_400_000);
    let rest = millis.rem_euclid(86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        \"{year:04}{month:02}{day:02}{:02}{:02}{:02}{:02}+0000\",
        rest / 3_600_000,
        rest / 60_000 % 60,
        rest / 1_000 % 60,
        rest % 1_000 / 10
    )
}";

const DEC_ADD: &str = "fn dec_add(left: i128, right: i128) -> i128 {
    left.checked_add(right).expect(\"desbordamiento decimal\")
}";

const DEC_SUB: &str = "fn dec_sub(left: i128, right: i128) -> i128 {
    left.checked_sub(right).expect(\"desbordamiento decimal\")
}";

const DEC_MUL: &str = "fn dec_mul(left: i128, right: i128) -> i128 {
    left.checked_mul(right).expect(\"desbordamiento decimal\")
}";

const DEC_DIV: &str = "fn dec_div(left: i128, right: i128) -> i128 {
    left.checked_div(right).expect(\"desbordamiento decimal o división por cero\")
}";

const DEC_REM: &str = "fn dec_rem(left: i128, right: i128) -> i128 {
    left.checked_rem(right).expect(\"desbordamiento decimal o división por cero\")
}";

const ROUND_DIV: &str = "fn round_div(value: i128, divisor: i128) -> i128 {
    let half = divisor / 2;
    let biased = if value < 0 {
        value.checked_sub(half)
    } else {
        value.checked_add(half)
    };
    biased
        .and_then(|biased| biased.checked_div(divisor))
        .expect(\"desbordamiento decimal o división por cero\")
}";

const NARROW: &str = "fn narrow(value: i128) -> i64 {
    i64::try_from(value).expect(\"desbordamiento decimal: el valor no cabe en i64\")
}";

const FIT_PICTURE: &str = "fn fit_pic(value: i128, width: u32, signed: bool) -> i64 {
    let kept = value % 10i128.pow(width);
    narrow(if signed { kept } else { kept.abs() })
}";

const FORMAT_SCALED: &str = "fn format_scaled(value: i128, scale: usize) -> String {
    let sign = if value < 0 { \"-\" } else { \"\" };
    let text = format!(\"{:0width$}\", value.unsigned_abs(), width = scale + 1);
    if scale == 0 {
        return format!(\"{sign}{text}\");
    }
    let (whole, fraction) = text.split_at(text.len() - scale);
    format!(\"{sign}{whole}.{fraction}\")
}";

const FORMAT_PICTURE: &str =
    "fn fmt_pic(value: i128, digits: usize, scale: usize, signed: bool) -> String {
    let width = digits + scale;
    let text = format!(\"{:0width$}\", value.unsigned_abs());
    let text = &text[text.len() - width..];
    let body = if scale > 0 {
        format!(\"{}.{}\", &text[..digits], &text[digits..])
    } else {
        text.to_string()
    };
    match (signed, value < 0) {
        (false, _) => body,
        (true, true) => format!(\"-{body}\"),
        (true, false) => format!(\"+{body}\"),
    }
}";

const FORMAT_FLOAT: &str = "fn format_float(value: f64) -> String {
    let text = format!(\"{value:.14e}\");
    let rounded: f64 = text.parse().unwrap_or(value);
    rounded.to_string()
}";

const SAME_OBJECT: &str =
    "fn same_object<T>(left: &Option<Rc<RefCell<T>>>, right: &Option<Rc<RefCell<T>>>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => Rc::ptr_eq(left, right),
        (None, None) => true,
        _ => false,
    }
}";

const RUN_UNIT: &str =
    "type RunUnit = std::collections::HashMap<std::any::TypeId, std::rc::Rc<dyn std::any::Any>>;";

const SHARED_PROGRAM: &str = "fn shared_program<T: 'static>(
    run_unit: &mut RunUnit,
    create: fn(&mut RunUnit) -> T,
) -> std::rc::Rc<std::cell::RefCell<T>> {
    let key = std::any::TypeId::of::<T>();
    if let Some(found) = run_unit.get(&key) {
        return found.clone().downcast().expect(\"programa de la unidad de ejecución\");
    }
    let created = std::rc::Rc::new(std::cell::RefCell::new(create(run_unit)));
    run_unit.insert(key, created.clone());
    created
}";

const ATOI: &str = "fn atoi(text: &str) -> i64 {
    text.trim().parse().unwrap_or(0)
}";

const ATOF: &str = "fn atof(text: &str) -> f64 {
    text.trim().parse().unwrap_or(0.0)
}";

const NUMVAL: &str = "fn numval(text: &str, scale: u32) -> i128 {
    let bytes = text.trim_end_matches([' ', '\\0']).as_bytes();
    let mut digits = String::new();
    let mut decimals = 0u32;
    let mut point = false;
    let mut sign = 0;
    for (i, &ch) in bytes.iter().enumerate() {
        if let Some(&next) = bytes.get(i + 1) {
            let pair = [ch.to_ascii_uppercase(), next.to_ascii_uppercase()];
            if &pair == b\"CR\" || &pair == b\"DB\" {
                sign = -1;
                break;
            }
        }
        match ch {
            b'0' if digits.is_empty() && !point => {}
            b'0'..=b'9' => {
                digits.push(char::from(ch));
                decimals += u32::from(point);
            }
            b'+' | b'-' if sign == 0 => sign = if ch == b'-' { -1 } else { 1 },
            b'.' => point = true,
            _ => {}
        }
    }
    while decimals > scale {
        digits.pop();
        decimals -= 1;
    }
    let mut value: i128 = if digits.is_empty() {
        0
    } else {
        digits.parse().expect(\"desbordamiento decimal en NUMVAL\")
    };
    for _ in decimals..scale {
        value = value.checked_mul(10).expect(\"desbordamiento decimal en NUMVAL\");
    }
    if sign < 0 { -value } else { value }
}";

const TEST_NUMVAL: &str = "fn test_numval(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let size = bytes.len();
    let at = |index: usize| i64::try_from(index).unwrap_or(i64::MAX);
    if size == 0 {
        return 1;
    }
    let mut n = 0;
    let mut sign = false;
    while n < size {
        match bytes[n] {
            b'0'..=b'9' | b'.' => break,
            b'+' | b'-' if sign => return at(n + 1),
            b'+' | b'-' => sign = true,
            b' ' => {}
            _ => return at(n + 1),
        }
        n += 1;
    }
    if n == size {
        return at(size + 1);
    }
    let mut digits = 0;
    let mut point = false;
    let mut space = false;
    while n < size {
        match bytes[n] {
            b'0'..=b'9' => {
                digits += 1;
                if digits > 38 || space {
                    return at(n + 1);
                }
            }
            b'.' => {
                if point || space {
                    return at(n + 1);
                }
                point = true;
                if digits > 0 && !bytes[n - 1].is_ascii_digit() {
                    return at(n + 1);
                }
                if digits == 0 && n + 1 < size && !bytes[n + 1].is_ascii_digit() {
                    return at(n + 2);
                }
            }
            b' ' => space = true,
            b'+' | b'-' => {
                if sign {
                    return at(n + 1);
                }
                n += 1;
                break;
            }
            ch @ (b'C' | b'D') => {
                if sign {
                    return at(n + 1);
                }
                let next = if ch == b'C' { b'R' } else { b'B' };
                if bytes.get(n + 1) == Some(&next) {
                    n += 2;
                    break;
                }
                return at(n + 2);
            }
            _ => return at(n + 1),
        }
        n += 1;
    }
    if digits == 0 {
        return at(size + 1);
    }
    match bytes[n..].iter().position(|&ch| ch != b' ') {
        Some(offset) => at(n + offset + 1),
        None => 0,
    }
}";

const IS_NUMERIC: &str = "fn is_numeric(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit())
}";

pub fn file_name(program: &Program) -> String {
    if program.kind == ProgramKind::Library {
        format!("{}.rs", snake(&program.name))
    } else {
        "main.rs".to_string()
    }
}

struct Rust<'a> {
    program: &'a Program,
    names: Names,
    w: Writer,
    helpers: BTreeSet<Helper>,
    ret: Option<Type>,
    access: Vec<Access>,
    loops: Vec<Option<String>>,
    allows: BTreeSet<&'static str>,
    collections: BTreeSet<crate::engine::colecciones::Kind>,
    type_name: String,
    current: Option<ClassId>,
    guard: bool,
    closures: Vec<crate::engine::emit::excepciones::Closure>,
    caught: Vec<String>,
    results: Vec<String>,
    tries: usize,
}

pub fn generate(program: &Program, fragment: bool) -> String {
    let names = assign_names(
        program,
        &Style {
            snake: true,
            reserved: reserved(),
            entry: "run",
            public_pascal: false,
        },
    );
    let mut type_name = pascal(&program.name);
    if reserved().contains(&type_name.as_str()) || type_name == "Self" || type_name == "String" {
        type_name.push_str("Program");
    }
    let mut generator = Rust {
        program,
        names,
        w: Writer::new("    "),
        helpers: BTreeSet::new(),
        ret: None,
        access: routine_access(program),
        loops: Vec::new(),
        allows: BTreeSet::new(),
        collections: BTreeSet::new(),
        type_name,
        current: None,
        guard: false,
        closures: Vec::new(),
        caught: Vec::new(),
        results: Vec::new(),
        tries: 0,
    };
    generator.module(fragment);
    generator.helpers();
    let Rust {
        w,
        mut allows,
        names,
        ..
    } = generator;
    let body = w.finish();
    let unused_const = program.globals.iter().any(|id| {
        program.var(*id).kind == VarKind::Const
            && body
                .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
                .filter(|word| *word == names.var(*id))
                .count()
                < 2
    });
    if unused_const {
        allows.insert("dead_code");
    }
    if fragment || allows.is_empty() {
        return body;
    }
    let list: Vec<&str> = allows.into_iter().collect();
    format!("#![allow({})]\n\n{body}", list.join(", "))
}

pub fn records(program: &Program, defs: &[crate::engine::ir::RecordDef]) -> String {
    let names = assign_names(
        program,
        &Style {
            snake: true,
            reserved: reserved(),
            entry: "run",
            public_pascal: false,
        },
    );
    let mut generator = Rust {
        program,
        names,
        w: Writer::new("    "),
        helpers: BTreeSet::new(),
        ret: None,
        access: routine_access(program),
        loops: Vec::new(),
        allows: BTreeSet::new(),
        collections: BTreeSet::new(),
        type_name: String::new(),
        current: None,
        guard: false,
        closures: Vec::new(),
        caught: Vec::new(),
        results: Vec::new(),
        tries: 0,
    };
    for def in defs {
        let class = &def.type_name;
        let mut fields = Vec::new();
        for id in &def.fields {
            let var = program.var(*id);
            let name = generator.names.var(*id).to_string();
            let name = name.rsplit('.').next().unwrap_or(&name).to_string();
            let ty = generator.rust_type(&var.ty);
            let value = generator.initial(var);
            fields.push((name, ty, value));
        }
        generator.w.blank();
        generator.w.line("#[derive(Clone)]");
        generator.w.open(format!("pub struct {class} {{"));
        for (name, ty, _) in &fields {
            generator.w.line(format!("pub {name}: {ty},"));
        }
        generator.w.close("}");
        generator.w.blank();
        generator.w.open(format!("impl {class} {{"));
        generator.w.open("pub fn new() -> Self {");
        generator.w.open("Self {");
        for (name, _, value) in &fields {
            generator.w.line(format!("{name}: {value},"));
        }
        generator.w.close("}");
        generator.w.close("}");
        generator.w.close("}");
    }
    generator.helpers();
    let body = generator.w.finish();
    format!("#![allow(dead_code)]\n\n{}", body.trim_start_matches('\n'))
}

fn is_cast(code: &Code) -> bool {
    code.print().contains(" as ")
}

fn compare(symbol: &'static str, left: Code, right: Code) -> Code {
    let left = if is_cast(&left) {
        Code::Paren(Box::new(left))
    } else {
        left
    };
    bin(symbol, P_CMP, Assoc::None, left, right)
}

fn cast(code: Code, ty: &str) -> Code {
    bin("as", P_CAST, Assoc::Left, code, atom(ty))
}

fn shift(left: bool, narrow: bool, value: Code, count: Code) -> Code {
    let (signed, unsigned) = if narrow {
        ("i32", "u32")
    } else {
        ("i64", "u64")
    };
    let value = if narrow { cast(value, signed) } else { value };
    let shifted = if left {
        method(value, "wrapping_shl", vec![count])
    } else {
        cast(
            method(cast(value, unsigned), "wrapping_shr", vec![count]),
            signed,
        )
    };
    if narrow {
        cast(shifted, "i64")
    } else {
        shifted
    }
}

fn float_literal(text: &str) -> String {
    if text.contains(['.', 'e', 'E']) {
        text.to_string()
    } else {
        format!("{text}.0")
    }
}

fn is_number_atom(code: &Code) -> bool {
    matches!(code, Code::Atom(text) if !text.is_empty()
        && text.trim_start_matches('-').chars().all(|ch| ch.is_ascii_digit() || ch == '_'))
}

fn symbol_of(op: BinOp) -> &'static str {
    match op {
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        _ => ">=",
    }
}

fn escape_braces(text: &str) -> String {
    text.replace('{', "{{").replace('}', "}}")
}

impl Sink for Rust<'_> {
    fn writer(&mut self) -> &mut Writer {
        &mut self.w
    }
}

impl Branch<()> for Rust<'_> {
    fn condition(&mut self, expr: &Expr, first: bool) -> String {
        if first {
            return self.expr(expr).print();
        }
        let prior = self.guard;
        self.guard = self.hazard(&[expr], false);
        let cond = self.expr(expr).print();
        self.guard = prior;
        cond
    }

    fn branch(&mut self, body: &[Stmt], _ctx: ()) {
        self.block(body);
    }
}

impl Rust<'_> {
    fn ty(&self, expr: &Expr) -> Type {
        expr.ty(self.program)
    }

    fn rust_type(&self, ty: &Type) -> String {
        match ty {
            Type::Object(class) => self.object_type(*class),
            Type::Opaque(_) => "Option<std::rc::Rc<dyn std::any::Any>>".into(),
            Type::Int | Type::Long | Type::Decimal(_) | Type::Unknown => "i64".into(),
            Type::Float => "f64".into(),
            Type::Str => "String".into(),
            Type::Bool => "bool".into(),
            Type::Array(inner, size) => format!("[{}; {size}]", self.rust_type(inner)),
            Type::Dynamic(inner) => format!("Rc<RefCell<Vec<{}>>>", self.rust_type(inner)),
            Type::Collection(found) => self.collection_type(found),
        }
    }

    fn new_array(&self, elem: &Type, len: &str) -> String {
        if len == "0" {
            return "Rc::new(RefCell::new(Vec::new()))".into();
        }
        let value = self.default_value(elem);
        if self.program.is_record(elem) {
            return format!("Rc::new(RefCell::new((0..{len}).map(|_| {value}).collect()))");
        }
        format!("Rc::new(RefCell::new(vec![{value}; {len}]))")
    }

    fn object_type(&self, class: ClassId) -> String {
        let root = self.program.root_class(class);
        format!("Option<Rc<RefCell<{}>>>", self.names.class(root))
    }

    fn const_type(&self, ty: &Type) -> String {
        if *ty == Type::Str {
            "&str".into()
        } else {
            self.rust_type(ty)
        }
    }

    fn default_value(&self, ty: &Type) -> String {
        match ty {
            Type::Object(class) if self.program.class(*class).record => format!(
                "{}::{}()",
                self.names.class(*class),
                self.new_name(*class, None)
            ),
            Type::Object(_) | Type::Opaque(_) | Type::Collection(_) => "None".into(),
            Type::Int | Type::Long | Type::Decimal(_) | Type::Unknown => "0".into(),
            Type::Float => "0.0".into(),
            Type::Str => "String::new()".into(),
            Type::Bool => "false".into(),
            Type::Dynamic(inner) => self.new_array(inner, "0"),
            Type::Array(inner, size) => {
                if matches!(
                    inner.as_ref(),
                    Type::Str | Type::Array(..) | Type::Object(_) | Type::Collection(_)
                ) {
                    let value = self.default_value(inner);
                    format!("std::array::from_fn(|_| {value})")
                } else {
                    format!("[{}; {size}]", self.default_value(inner))
                }
            }
        }
    }

    fn initial(&mut self, var: &Var) -> String {
        match (&var.init, &var.ty) {
            (Some(Expr::Str(text)), Type::Str) if var.kind == VarKind::Const => quote_rust(text),
            (Some(init), Type::Array(inner, size)) => {
                let value = self.store(init, inner, Round::Truncate).print();
                if matches!(inner.as_ref(), Type::Str) {
                    format!("std::array::from_fn(|_| {value})")
                } else {
                    format!("[{value}; {size}]")
                }
            }
            (Some(init), ty) => {
                let ty = ty.clone();
                self.store(init, &ty, Round::Truncate).print()
            }
            (None, ty) => self.default_value(ty),
        }
    }

    fn module(&mut self, fragment: bool) {
        let program = self.program;
        super::write_notes(&mut self.w, "//", program);
        self.w.blank();
        let dynamic = program
            .vars
            .iter()
            .any(|var| matches!(var.ty, Type::Dynamic(_)));
        if !program.classes.is_empty() || dynamic {
            self.w.line("use std::cell::RefCell;");
            self.w.line("use std::rc::Rc;");
            self.w.blank();
            self.allows.insert("dead_code");
            if program.classes.iter().all(|class| class.methods.is_empty()) {
                self.allows.insert("unused_imports");
            }
        }
        let reads = self.all_reads();
        for id in &program.globals {
            let var = program.var(*id);
            if var.kind == VarKind::Const {
                if !reads.contains(id) {
                    self.allows.insert("dead_code");
                }
                let name = self.names.var(*id).to_string();
                let ty = self.const_type(&var.ty);
                let value = self.initial(var);
                self.w.line(format!("const {name}: {ty} = {value};"));
            }
        }
        self.w.blank();
        self.hierarchies();
        let fields: Vec<VarId> = program
            .globals
            .iter()
            .copied()
            .filter(|id| program.var(*id).kind != VarKind::Const)
            .collect();
        for id in &fields {
            if !reads.contains(id) {
                self.allows.insert("dead_code");
            }
        }
        let library = program.kind == ProgramKind::Library;
        let linked = program.link.active();
        let visibility = if library || linked { "pub " } else { "" };
        let mut members: Vec<(String, String, String)> = Vec::new();
        for (area, bytes) in program.storage.iter().enumerate() {
            members.push((
                super::storage_name(area),
                "Vec<u8>".into(),
                format!("_cobol_memory({})", quote_rust(&hex::encode(bytes))),
            ));
        }
        for holder in &program.link.holders {
            let used = reads.contains(&holder.var)
                || holder.fields.iter().any(|field| reads.contains(field));
            if !used {
                self.allows.insert("dead_code");
            }
            members.push((
                self.names.var(holder.var).to_string(),
                holder.type_name.clone(),
                format!("{}::new()", holder.type_name),
            ));
        }
        for dep in &program.link.deps {
            let ty = format!("{}::{}", dep.import, dep.class);
            self.helpers.insert(Helper::SharedProgram);
            members.push((
                dep.instance.clone(),
                format!("std::rc::Rc<std::cell::RefCell<{ty}>>"),
                format!("shared_program(run_unit, {ty}::with_run_unit)"),
            ));
        }
        let sql = has_sql(program);
        if sql {
            self.helpers.insert(Helper::Sql);
            self.allows.insert("dead_code");
            members.push((
                "sql".into(),
                "SqlSession".into(),
                "SqlSession::new()".into(),
            ));
        }
        if fragment {
            for area in 0..program.storage.len() {
                self.w
                    .line(format!("{}: Vec<u8>,", super::storage_name(area)));
            }
            for id in &fields {
                let line = format!(
                    "{}: {},",
                    self.names.var(*id),
                    self.rust_type(&program.var(*id).ty)
                );
                self.w.line(line);
            }
            if program.kind == ProgramKind::Program {
                self.w.blank();
                self.block(&program.entry);
            }
            self.routines(fragment);
            return;
        }
        let type_name = self.type_name.clone();
        if fields.is_empty() && members.is_empty() {
            self.w.line(format!("{visibility}struct {type_name};"));
        } else {
            self.w.open(format!("{visibility}struct {type_name} {{"));
            for id in &fields {
                let line = format!(
                    "{}: {},",
                    self.names.var(*id),
                    self.rust_type(&program.var(*id).ty)
                );
                self.w.line(line);
            }
            for (name, ty, _) in &members {
                self.w.line(format!("{name}: {ty},"));
            }
            self.w.close("}");
        }
        let entry = program
            .link
            .module
            .as_ref()
            .is_none_or(|module| !module.called && module.package == "main");
        let main = program.kind == ProgramKind::Program && entry;
        let deps = !program.link.deps.is_empty();
        self.w.blank();
        self.w.open(format!("impl {type_name} {{"));
        self.w.open(format!("{visibility}fn new() -> Self {{"));
        if deps {
            self.helpers.insert(Helper::RunUnit);
            if !main {
                self.allows.insert("dead_code");
            }
            self.w.line("Self::with_run_unit(&mut RunUnit::new())");
            self.w.close("}");
            self.w.blank();
            self.w.open(format!(
                "{visibility}fn with_run_unit(run_unit: &mut RunUnit) -> Self {{"
            ));
        }
        if fields.is_empty() && members.is_empty() {
            self.w.line("Self");
        } else {
            self.w.open("Self {");
            for id in &fields {
                let var = program.var(*id);
                let value = self.initial(var);
                let line = format!("{}: {value},", self.names.var(*id));
                self.w.line(line);
            }
            for (name, _, init) in &members {
                self.w.line(format!("{name}: {init},"));
            }
            self.w.close("}");
        }
        self.w.close("}");
        if linked && !deps && !main {
            self.helpers.insert(Helper::RunUnit);
            self.w.blank();
            self.w.open(format!(
                "{visibility}fn with_run_unit(_run_unit: &mut RunUnit) -> Self {{"
            ));
            self.w.line("Self::new()");
            self.w.close("}");
        }
        if sql {
            self.w.blank();
            self.w.open(format!(
                "{visibility}fn use_db(&mut self, db: Box<dyn Db>) {{"
            ));
            self.w.line("self.sql.db = Some(db);");
            self.w.close("}");
        }
        let called = program.link.called();
        if program.kind == ProgramKind::Program {
            self.w.blank();
            if program.entry.is_empty() {
                self.w.line("fn run(&mut self) {}");
            } else {
                self.w.open("fn run(&mut self) {");
                if unreachable(&program.entry) {
                    self.allows.insert("unreachable_code");
                }
                self.block(&program.entry);
                self.w.close("}");
            }
        }
        if called {
            self.entry_call();
        }
        self.routines(fragment);
        self.w.close("}");
        if main {
            self.w.blank();
            self.w.open("fn main() {");
            self.w.line(format!("{type_name}::new().run();"));
            self.w.close("}");
        }
    }

    fn entry_call(&mut self) {
        let program = self.program;
        let module = program.link.module.clone().unwrap_or_default();
        let mut params = vec!["&mut self".to_string()];
        let mut copies = Vec::new();
        for param in &program.link.entry_params {
            let Some(holder) = program.link.holder(param.holder) else {
                continue;
            };
            params.push(format!("{}: &mut {}", param.name, holder.type_name));
            copies.push((self.names.var(param.holder).to_string(), param.name.clone()));
        }
        self.w.blank();
        self.w.open(format!(
            "pub fn {}({}) {{",
            module.entry_name,
            params.join(", ")
        ));
        for (field, param) in &copies {
            self.w.line(format!("self.{field} = {param}.clone();"));
        }
        self.w.line("self.run();");
        for (field, param) in &copies {
            self.w.line(format!("*{param} = self.{field}.clone();"));
        }
        self.w.close("}");
    }

    fn all_reads(&self) -> BTreeSet<VarId> {
        let program = self.program;
        let mut used = read_vars(&program.entry);
        let mut visit = |stmt: &Stmt| {
            if let Stmt::Assign { place, .. } = stmt {
                used.insert(place.var);
            }
        };
        walk_stmts(&program.entry, &mut visit);
        for routine in &program.routines {
            walk_stmts(&routine.body, &mut visit);
        }
        for routine in &program.routines {
            used.extend(read_vars(&routine.body));
        }
        used
    }

    fn called(&self) -> BTreeSet<RoutineId> {
        let program = self.program;
        let mut out = BTreeSet::new();
        let mut visit = |stmt: &Stmt| {
            if let Stmt::Call { routine, .. } = stmt {
                out.insert(*routine);
            }
            for expr in stmt.exprs() {
                expr.walk(&mut |inner| {
                    if let Expr::Call(routine, _) = inner {
                        out.insert(*routine);
                    }
                });
            }
        };
        walk_stmts(&program.entry, &mut visit);
        for routine in &program.routines {
            walk_stmts(&routine.body, &mut visit);
        }
        out
    }

    fn routines(&mut self, fragment: bool) {
        let program = self.program;
        let called = self.called();
        for (position, routine) in program.routines.iter().enumerate() {
            if program.link.is_extern(RoutineId(position)) || program.is_method(RoutineId(position))
            {
                continue;
            }
            self.w.blank();
            let exposed = program.kind == ProgramKind::Library && routine.public;
            if !exposed && !called.contains(&RoutineId(position)) && !fragment {
                self.allows.insert("dead_code");
            }
            let mut params = Vec::new();
            match self.access[position] {
                Access::None => {}
                Access::Ref => params.push("&self".to_string()),
                Access::Mut => params.push("&mut self".to_string()),
            }
            let name = self.names.routines[position].clone();
            self.routine_fn(position, &name, params, exposed);
        }
    }

    fn routine_fn(&mut self, position: usize, name: &str, mut params: Vec<String>, exposed: bool) {
        let program = self.program;
        let routine = &program.routines[position];
        let read = read_vars(&routine.body);
        let mut hidden = false;
        let mut endless = false;
        walk_stmts(&routine.body, &mut |stmt| {
            hidden |= matches!(stmt, Stmt::Todo(_) | Stmt::TodoAt(..));
            endless |= matches!(
                stmt,
                Stmt::While {
                    cond: Expr::Bool(true),
                    ..
                }
            );
        });
        if hidden {
            self.allows.insert("unused_assignments");
        }
        if endless {
            self.allows.insert("while_true");
        }
        if routine
            .locals
            .iter()
            .any(|id| program.var(*id).kind == VarKind::Const)
        {
            self.allows.insert("non_snake_case");
        }
        for id in &routine.params {
            let var = program.var(*id);
            let name = self.names.var(*id);
            let ty = self.rust_type(&var.ty);
            if program.by_ref.contains(id) {
                params.push(format!("{name}: &mut {ty}"));
                continue;
            }
            let assigned = self.assigned(&routine.body, *id);
            if !read.contains(id) {
                self.allows.insert("unused_variables");
                if assigned {
                    self.allows.insert("unused_assignments");
                }
            }
            let local = analyze_local(program, &routine.body, *id);
            let mutable = if local.needs_mut || assigned {
                "mut "
            } else {
                ""
            };
            params.push(format!("{mutable}{name}: {ty}"));
        }
        let returns = match &routine.returns {
            Some(ty) => format!(" -> {}", self.rust_type(ty)),
            None => String::new(),
        };
        let visibility = if exposed { "pub " } else { "" };
        if routine.body.is_empty() && routine.locals.is_empty() {
            self.w.line(format!(
                "{visibility}fn {}({}){returns} {{}}",
                name,
                params.join(", ")
            ));
            return;
        }
        self.w.open(format!(
            "{visibility}fn {}({}){returns} {{",
            name,
            params.join(", ")
        ));
        let mut merged: Vec<VarId> = Vec::new();
        let mut skip = 0;
        for stmt in &routine.body {
            let Stmt::Assign {
                place: Place { var, index: None },
                value,
                ..
            } = stmt
            else {
                break;
            };
            let fits = routine.locals.contains(var)
                && program.var(*var).init.is_none()
                && !merged.contains(var)
                && !value.mentions(*var)
                && !analyze_local(program, &routine.body, *var).needs_init;
            if !fits {
                break;
            }
            merged.push(*var);
            skip += 1;
        }
        for id in &routine.locals {
            if merged.contains(id) {
                continue;
            }
            let var = program.var(*id);
            let name = self.names.var(*id).to_string();
            let ty = self.rust_type(&var.ty);
            if !read.contains(id) {
                self.allows.insert("unused_variables");
            }
            let local = analyze_local(program, &routine.body, *id);
            let mutable = if local.needs_mut { "mut " } else { "" };
            if var.init.is_some()
                || local.needs_init
                || program.is_record(&var.ty)
                || program.record_elements(&var.ty).is_some()
            {
                let value = self.initial(var);
                self.w.line(format!("let {mutable}{name}: {ty} = {value};"));
            } else {
                self.w.line(format!("let {mutable}{name}: {ty};"));
            }
        }
        for stmt in &routine.body[..skip] {
            if let Stmt::Assign {
                place,
                value,
                round,
            } = stmt
            {
                let var = program.var(place.var);
                let name = self.names.var(place.var).to_string();
                let ty = self.rust_type(&var.ty);
                if !read.contains(&place.var) {
                    self.allows.insert("unused_variables");
                }
                let local = analyze_local(program, &routine.body, place.var);
                let mutable = if local.needs_mut { "mut " } else { "" };
                let value = self.store(value, &var.ty, *round).print();
                self.w.line(format!("let {mutable}{name}: {ty} = {value};"));
            }
        }
        let body = &routine.body[skip..];
        if unreachable(body) {
            self.allows.insert("unreachable_code");
        }
        self.ret = routine.returns.clone();
        match body.split_last() {
            Some((Stmt::Return(Some(value)), rest)) if routine.returns.is_some() => {
                self.block(rest);
                self.guard = self.hazard(&[value], false);
                let code = self.returned(value).print();
                self.guard = false;
                if code.starts_with('{') {
                    self.w.line(format!("return {code};"));
                } else {
                    self.w.line(code);
                }
            }
            _ => self.block(body),
        }
        self.ret = None;
        self.w.close("}");
    }

    fn impl_name(&self, routine: RoutineId) -> String {
        let class = self
            .program
            .method(routine)
            .map_or(ClassId(0), |method| method.class);
        format!(
            "{}_{}",
            snake(self.names.class(class)),
            self.names.routine(routine)
        )
    }

    fn new_name(&self, class: ClassId, ctor: Option<RoutineId>) -> String {
        let base = format!("new_{}", snake(self.names.class(class)));
        match ctor {
            Some(ctor) => format!("{base}_{}", self.names.routine(ctor)),
            None => base,
        }
    }

    fn members_of(&self, root: ClassId) -> Vec<ClassId> {
        (0..self.program.classes.len())
            .map(ClassId)
            .filter(|class| self.program.root_class(*class) == root)
            .collect()
    }

    fn virtuals_of(&self, members: &[ClassId]) -> Vec<RoutineId> {
        let program = self.program;
        members
            .iter()
            .flat_map(|class| program.class(*class).methods.iter().copied())
            .filter(|routine| {
                program.method(*routine).is_some_and(|method| {
                    method.dispatch == Dispatch::Virtual && method.overrides.is_none()
                })
            })
            .collect()
    }

    fn tag_name(&self, members: &[ClassId]) -> String {
        let mut tag = "class_kind".to_string();
        let taken: BTreeSet<&str> = members
            .iter()
            .flat_map(|class| self.program.class(*class).fields.iter())
            .map(|field| self.names.var(*field))
            .collect();
        while taken.contains(tag.as_str()) {
            tag.push('_');
        }
        tag
    }

    fn created(&self) -> BTreeSet<(usize, Option<usize>)> {
        let program = self.program;
        let mut out = BTreeSet::new();
        let mut visit = |stmt: &Stmt| {
            for expr in stmt.exprs() {
                expr.walk(&mut |inner| {
                    if let Expr::New { class, ctor, .. } = inner {
                        out.insert((class.0, ctor.map(|ctor| ctor.0)));
                    }
                });
            }
        };
        walk_stmts(&program.entry, &mut visit);
        for routine in &program.routines {
            walk_stmts(&routine.body, &mut visit);
        }
        if let Some(failures) = super::colecciones::failures(program)
            && super::colecciones::uses_collections(program)
        {
            for (_, class) in failures.raised() {
                out.insert((class.0, Some(failures.create.0)));
            }
        }
        for var in &program.vars {
            if let Some(class) = program
                .record_class(&var.ty)
                .or_else(|| program.record_elements(&var.ty))
            {
                out.insert((class.0, None));
            }
        }
        out
    }

    fn hierarchies(&mut self) {
        let program = self.program;
        for position in 0..program.classes.len() {
            let root = ClassId(position);
            if program.class(root).base.is_none() {
                self.hierarchy(root);
            }
        }
        self.w.blank();
    }

    fn signature(&self, routine: RoutineId) -> (Vec<String>, Vec<String>) {
        let program = self.program;
        let mut params = Vec::new();
        let mut args = Vec::new();
        for id in &program.routine(routine).params {
            let name = self.names.var(*id).to_string();
            let ty = self.rust_type(&program.var(*id).ty);
            if program.by_ref.contains(id) {
                params.push(format!("{name}: &mut {ty}"));
            } else {
                params.push(format!("{name}: {ty}"));
            }
            args.push(name);
        }
        (params, args)
    }

    fn hierarchy(&mut self, root: ClassId) {
        let program = self.program;
        let members = self.members_of(root);
        let virtuals = self.virtuals_of(&members);
        let owner = self.names.class(root).to_string();
        let kind = format!("{owner}Kind");
        let tagged = !virtuals.is_empty() || program.class(root).exception;
        let tag = self.tag_name(&members);
        self.w.blank();
        if tagged {
            self.w.line("#[derive(Clone, Copy)]");
            self.w.open(format!("enum {kind} {{"));
            for class in &members {
                self.w.line(format!("{},", self.names.class(*class)));
            }
            self.w.close("}");
            self.w.blank();
        }
        let fields: Vec<VarId> = members
            .iter()
            .flat_map(|class| program.class(*class).fields.iter().copied())
            .collect();
        self.w.open(format!("struct {owner} {{"));
        if tagged {
            self.w.line(format!("{tag}: {kind},"));
        }
        for id in &fields {
            let line = format!(
                "{}: {},",
                self.names.var(*id),
                self.rust_type(&program.var(*id).ty)
            );
            self.w.line(line);
        }
        self.w.close("}");
        self.w.blank();
        self.w.open(format!("impl {owner} {{"));
        let mut first = true;
        let created = self.created();
        for class in &members {
            for ctor in std::iter::once(None).chain(
                program
                    .routines
                    .iter()
                    .enumerate()
                    .filter(|(position, _)| {
                        program
                            .method(RoutineId(*position))
                            .is_some_and(|method| method.kind == MethodKind::Constructor)
                    })
                    .map(|(position, _)| Some(position)),
            ) {
                if !created.contains(&(class.0, ctor)) {
                    continue;
                }
                if !std::mem::take(&mut first) {
                    self.w.blank();
                }
                let ctor = ctor.map(RoutineId);
                self.creator(
                    &owner,
                    &kind,
                    tagged.then_some(tag.as_str()),
                    &fields,
                    *class,
                    ctor,
                );
            }
        }
        for class in &members {
            for routine in &program.class(*class).methods {
                let Some(info) = program.method(*routine) else {
                    continue;
                };
                if info.is_abstract {
                    continue;
                }
                if !std::mem::take(&mut first) {
                    self.w.blank();
                }
                self.current = Some(*class);
                let name = self.impl_name(*routine);
                let params = vec![format!("this: &Rc<RefCell<{owner}>>")];
                if !uses_this(&program.routine(*routine).body) {
                    self.allows.insert("unused_variables");
                }
                self.routine_fn(routine.0, &name, params, false);
                self.current = None;
            }
        }
        for routine in &virtuals {
            if !std::mem::take(&mut first) {
                self.w.blank();
            }
            self.dispatcher(&owner, &kind, &tag, &members, *routine);
        }
        self.w.close("}");
    }

    fn creator(
        &mut self,
        owner: &str,
        kind: &str,
        tag: Option<&str>,
        fields: &[VarId],
        class: ClassId,
        ctor: Option<RoutineId>,
    ) {
        let program = self.program;
        let (params, args) = match ctor {
            Some(ctor) => self.signature(ctor),
            None => (Vec::new(), Vec::new()),
        };
        self.w.open(format!(
            "fn {}({}) -> {} {{",
            self.new_name(class, ctor),
            params.join(", "),
            self.object_type(class)
        ));
        self.w
            .open(format!("let this = Rc::new(RefCell::new({owner} {{"));
        if let Some(tag) = tag {
            self.w
                .line(format!("{tag}: {kind}::{},", self.names.class(class)));
        }
        for id in fields {
            let value = self.default_value(&program.var(*id).ty);
            self.w.line(format!("{}: {value},", self.names.var(*id)));
        }
        self.w.close("}));");
        if let Some(ctor) = ctor {
            let mut all = vec!["&this".to_string()];
            all.extend(args);
            self.w.line(format!(
                "{owner}::{}({});",
                self.impl_name(ctor),
                all.join(", ")
            ));
        }
        self.w.line("Some(this)");
        self.w.close("}");
    }

    fn dispatcher(
        &mut self,
        owner: &str,
        kind: &str,
        tag: &str,
        members: &[ClassId],
        routine: RoutineId,
    ) {
        let program = self.program;
        let (mut params, args) = self.signature(routine);
        params.insert(0, format!("this: &Rc<RefCell<{owner}>>"));
        let returns = match &program.routine(routine).returns {
            Some(ty) => format!(" -> {}", self.rust_type(ty)),
            None => String::new(),
        };
        let mut groups: Vec<(Option<String>, Vec<ClassId>)> = Vec::new();
        for class in members {
            let target = program
                .ancestors(*class)
                .into_iter()
                .rev()
                .flat_map(|ancestor| program.class(ancestor).methods.iter().copied())
                .find(|candidate| {
                    program.root_method(*candidate) == routine
                        && program
                            .method(*candidate)
                            .is_some_and(|method| !method.is_abstract)
                })
                .map(|candidate| self.impl_name(candidate));
            match groups.iter_mut().find(|(name, _)| *name == target) {
                Some((_, classes)) => classes.push(*class),
                None => groups.push((target, vec![*class])),
            }
        }
        self.w.open(format!(
            "fn {}({}){returns} {{",
            self.names.routine(routine),
            params.join(", ")
        ));
        let mut all = vec!["this".to_string()];
        all.extend(args);
        let arms: Vec<(String, String)> = groups
            .iter()
            .map(|(target, classes)| {
                let labels: Vec<String> = classes
                    .iter()
                    .map(|class| format!("{kind}::{}", self.names.class(*class)))
                    .collect();
                let body = match target {
                    Some(name) => format!("{owner}::{name}({})", all.join(", ")),
                    None => "panic!(\"llamada a un método abstracto\")".to_string(),
                };
                (labels.join(" | "), body)
            })
            .collect();
        match arms.as_slice() {
            [(_, body)] => {
                if groups[0].0.is_none() {
                    let unused = match all.as_slice() {
                        [only] => only.clone(),
                        _ => format!("({})", all.join(", ")),
                    };
                    self.w.line(format!("let _ = {unused};"));
                }
                self.w.line(body)
            }
            _ => {
                self.w.line(format!("let kind = this.borrow().{tag};"));
                self.w.open("match kind {");
                for (labels, body) in &arms {
                    self.w.line(format!("{labels} => {body},"));
                }
                self.w.close("}");
            }
        }
        self.w.close("}");
    }

    fn hazard(&self, exprs: &[&Expr], call: bool) -> bool {
        let mut field = false;
        let mut calls = call;
        for expr in exprs {
            expr.walk(&mut |inner| match inner {
                Expr::Field(..) | Expr::Elem(..) => field = true,
                Expr::Method { .. } | Expr::Super { .. } | Expr::New { .. } | Expr::Call(..) => {
                    calls = true;
                }
                _ => {}
            });
        }
        field && calls
    }

    fn has_field(expr: &Expr) -> bool {
        let mut found = false;
        expr.walk(&mut |inner| {
            if matches!(inner, Expr::Field(..)) {
                found = true;
            }
        });
        found
    }

    fn recv(&mut self, object: &Expr) -> Code {
        if matches!(object, Expr::SelfRef(_)) {
            return atom("this");
        }
        let place = self.view(object);
        method(
            method(place, "as_ref", Vec::new()),
            "expect",
            vec![atom(quote_rust("objeto nil"))],
        )
    }

    fn view(&mut self, expr: &Expr) -> Code {
        let object = matches!(
            self.ty(expr),
            Type::Object(_) | Type::Opaque(_) | Type::Dynamic(_) | Type::Collection(_)
        );
        match expr {
            Expr::Var(id) if object => self.var_code(*id),
            Expr::Elem(array, position) if object => self.elem_read(array, position, false),
            Expr::Index(id, idx) if object => {
                let base = self.var_code(*id);
                let idx = self.usize_of(idx);
                index(base, idx)
            }
            Expr::Field(inner, field) => self.field_read(inner, *field, false),
            _ => self.expr(expr),
        }
    }

    fn field_read(&mut self, object: &Expr, field: VarId, owned: bool) -> Code {
        let recv = self.recv(object);
        let name = self.names.var(field).to_string();
        let shared = matches!(
            self.program.var(field).ty,
            Type::Str | Type::Object(_) | Type::Opaque(_) | Type::Dynamic(_) | Type::Collection(_)
        );
        let read = prop(method(recv, "borrow", Vec::new()), name);
        if self.guard {
            let value = if shared {
                method(read, "clone", Vec::new())
            } else {
                read
            };
            self.allows.insert("unused_braces");
            return atom(format!("{{ {} }}", value.print()));
        }
        if shared && owned {
            method(read, "clone", Vec::new())
        } else {
            read
        }
    }

    fn elem_read(&mut self, array: &Expr, position: &Expr, owned: bool) -> Code {
        let base = self.view(array);
        let position = self.usize_of(position);
        let shared = matches!(
            self.ty(&Expr::Elem(Box::new(array.clone()), Box::new(Expr::Int(0)))),
            Type::Str | Type::Object(_) | Type::Dynamic(_) | Type::Collection(_)
        );
        let read = index(method(base, "borrow", Vec::new()), position);
        if self.guard {
            let value = if shared {
                method(read, "clone", Vec::new())
            } else {
                read
            };
            self.allows.insert("unused_braces");
            return atom(format!("{{ {} }}", value.print()));
        }
        if shared && owned {
            method(read, "clone", Vec::new())
        } else {
            read
        }
    }

    fn touches_arrays(expr: &Expr) -> bool {
        let mut found = false;
        expr.walk(&mut |inner| {
            found |= matches!(
                inner,
                Expr::Elem(..)
                    | Expr::Field(..)
                    | Expr::Call(..)
                    | Expr::Method { .. }
                    | Expr::Super { .. }
                    | Expr::New { .. }
                    | Expr::Builtin(Builtin::ArrayLength, _)
            );
        });
        found
    }

    fn set_elem(&mut self, array: &Expr, position: &Expr, value: &Expr, round: Round) {
        let elem = self
            .ty(array)
            .dynamic_element()
            .cloned()
            .unwrap_or(Type::Unknown);
        let at = if Self::touches_arrays(position) {
            let temp = self.names.fresh("index", 0);
            let code = self.usize_of(position).print();
            self.w.line(format!("let {temp} = {code};"));
            atom(temp)
        } else {
            self.usize_of(position)
        };
        let code = self.store(value, &elem, round).print();
        let stored = if Self::touches_arrays(value) {
            let temp = self.names.fresh("value", 0);
            self.w.line(format!("let {temp} = {code};"));
            temp
        } else {
            code
        };
        let base = self.view(array);
        let target = index(method(base, "borrow_mut", Vec::new()), at);
        self.w.line(format!("{} = {stored};", target.print()));
    }

    fn object_compare(&mut self, op: BinOp, left: &Expr, right: &Expr) -> Code {
        if matches!(left, Expr::Nil) || matches!(right, Expr::Nil) {
            let other = if matches!(right, Expr::Nil) {
                left
            } else {
                right
            };
            let view = self.view(other);
            let name = if op == BinOp::Eq {
                "is_none"
            } else {
                "is_some"
            };
            return method(view, name, Vec::new());
        }
        let l = self.view(left);
        let r = self.view(right);
        if matches!(self.ty(left), Type::Opaque(_)) && matches!(self.ty(right), Type::Opaque(_)) {
            let (l, r) = (l.print(), r.print());
            let same = atom(format!(
                "{l}.as_ref().zip({r}.as_ref()).map_or({l}.is_none() && {r}.is_none(), |(a, b)| std::rc::Rc::ptr_eq(a, b))"
            ));
            return if op == BinOp::Eq {
                same
            } else {
                un("!", P_UNARY, same)
            };
        }
        self.helpers.insert(Helper::SameObject);
        let same = call(
            "same_object",
            vec![un("&", P_UNARY, l), un("&", P_UNARY, r)],
        );
        if op == BinOp::Eq {
            same
        } else {
            un("!", P_UNARY, same)
        }
    }

    fn method_args(
        &mut self,
        routine: RoutineId,
        args: &[Expr],
    ) -> (Vec<String>, Vec<Code>, Vec<String>) {
        let program = self.program;
        let target = program.routine(routine);
        let mut prelude = Vec::new();
        let mut postlude = Vec::new();
        let mut codes = Vec::new();
        for (position, arg) in args.iter().enumerate() {
            let param = target.params.get(position).copied();
            let ty = param
                .map(|param| program.var(param).ty.clone())
                .unwrap_or_else(|| self.ty(arg));
            if !self.by_ref_param(routine, position) {
                codes.push(self.store(arg, &ty, Round::Truncate));
                continue;
            }
            match arg {
                Expr::Var(id) if program.by_ref.contains(id) => {
                    codes.push(atom(self.names.var(*id)));
                }
                Expr::Var(id) => {
                    let place = self.place(&Place::scalar(*id));
                    codes.push(un("&mut ", P_UNARY, place));
                }
                Expr::Index(id, idx) => {
                    let place = self.place(&Place {
                        var: *id,
                        index: Some(idx.clone()),
                    });
                    codes.push(un("&mut ", P_UNARY, place));
                }
                Expr::Elem(array, position) => {
                    let temp = self.names.fresh("elem_arg", 0);
                    let read = self.elem_read(array, position, true).print();
                    let base = self.view(array);
                    let at = self.usize_of(position);
                    let target = index(method(base, "borrow_mut", Vec::new()), at).print();
                    prelude.push(format!("let mut {temp} = {read};"));
                    postlude.push(format!("{target} = {temp};"));
                    codes.push(atom(format!("&mut {temp}")));
                }
                Expr::Field(object, field) => {
                    let temp = self.names.fresh("field_arg", 0);
                    let read = self.field_read(object, *field, true).print();
                    let recv = self.recv(object).print();
                    let name = self.names.var(*field).to_string();
                    prelude.push(format!("let mut {temp} = {read};"));
                    postlude.push(format!("{recv}.borrow_mut().{name} = {temp};"));
                    codes.push(atom(format!("&mut {temp}")));
                }
                _ => {
                    let value = self.store(arg, &ty, Round::Truncate);
                    codes.push(un("&mut ", P_UNARY, value));
                }
            }
        }
        (prelude, codes, postlude)
    }

    fn method_parts(
        &mut self,
        object: Option<&Expr>,
        routine: RoutineId,
        args: &[Expr],
    ) -> (Vec<String>, Code, Vec<String>) {
        let program = self.program;
        let class = program
            .method(routine)
            .map_or(ClassId(0), |method| method.class);
        let owner = self.names.class(program.root_class(class)).to_string();
        let receiver = match object {
            Some(object) => self.recv(object),
            None => atom("this"),
        };
        let (prelude, mut codes, postlude) = self.method_args(routine, args);
        codes.insert(0, receiver);
        let name = if object.is_some() && program.is_virtual(routine) {
            self.names.routine(program.root_method(routine)).to_string()
        } else {
            self.impl_name(routine)
        };
        (prelude, call(format!("{owner}::{name}"), codes), postlude)
    }

    fn wrapped(prelude: Vec<String>, code: Code, postlude: Vec<String>) -> Code {
        if prelude.is_empty() && postlude.is_empty() {
            return code;
        }
        Self::scoped(prelude, code, postlude)
    }

    fn scoped(prelude: Vec<String>, code: Code, postlude: Vec<String>) -> Code {
        let mut text = String::from("{ ");
        for line in prelude {
            text.push_str(&line);
            text.push(' ');
        }
        text.push_str(&format!("let returned = {}; ", code.print()));
        for line in postlude {
            text.push_str(&line);
            text.push(' ');
        }
        text.push_str("returned }");
        atom(text)
    }

    fn method_expr(&mut self, object: Option<&Expr>, routine: RoutineId, args: &[Expr]) -> Code {
        let (prelude, code, postlude) = self.method_parts(object, routine, args);
        Self::wrapped(prelude, code, postlude)
    }

    fn new_expr(&mut self, class: ClassId, ctor: Option<RoutineId>, args: &[Expr]) -> Code {
        let owner = self.names.class(self.program.root_class(class)).to_string();
        let (prelude, codes, postlude) = match ctor {
            Some(ctor) => self.method_args(ctor, args),
            None => (Vec::new(), Vec::new(), Vec::new()),
        };
        let code = call(format!("{owner}::{}", self.new_name(class, ctor)), codes);
        Self::wrapped(prelude, code, postlude)
    }

    fn emit_call(&mut self, prelude: Vec<String>, code: Code, postlude: Vec<String>) {
        if prelude.is_empty() && postlude.is_empty() {
            self.w.line(format!("{};", code.print()));
            return;
        }
        self.w.open("{");
        for line in prelude {
            self.w.line(line);
        }
        self.w.line(format!("{};", code.print()));
        for line in postlude {
            self.w.line(line);
        }
        self.w.close("}");
    }

    fn set_field(&mut self, object: &Expr, field: VarId, value: &Expr, round: Round) {
        let program = self.program;
        let ty = program.var(field).ty.clone();
        let name = self.names.var(field).to_string();
        let simple = matches!(object, Expr::SelfRef(_) | Expr::Var(_) | Expr::Index(..));
        let target = if simple {
            self.recv(object)
        } else {
            let temp = self.names.fresh("target", 0);
            let code = self.expr(object).print();
            self.w.line(format!("let {temp} = {code};"));
            method(
                method(atom(temp), "as_ref", Vec::new()),
                "expect",
                vec![atom(quote_rust("objeto nil"))],
            )
        };
        let place = prop(method(target, "borrow_mut", Vec::new()), name.clone());
        if let Expr::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), left, right) = value
            && matches!(&**left, Expr::Field(inner, id) if *id == field && **inner == *object)
            && !Self::has_field(right)
        {
            let rt = self.ty(right);
            let compound = match &ty {
                Type::Int | Type::Long => rt.is_integral(),
                Type::Float => rt.is_numeric() && !matches!(rt, Type::Decimal(_)),
                Type::Str => *op == BinOp::Add && rt == Type::Str,
                _ => false,
            };
            if compound {
                let symbol = match op {
                    BinOp::Add => "+=",
                    BinOp::Sub => "-=",
                    _ => "*=",
                };
                let rhs = if ty == Type::Str {
                    self.str_arg(right).print()
                } else {
                    self.coerce(right, &ty, Round::Truncate).print()
                };
                self.w.line(format!("{} {symbol} {rhs};", place.print()));
                return;
            }
        }
        let code = self.store(value, &ty, round).print();
        if Self::has_field(value) {
            let temp = self.names.fresh("value", 0);
            self.w.line(format!("let {temp} = {code};"));
            self.w.line(format!("{} = {temp};", place.print()));
        } else {
            self.w.line(format!("{} = {code};", place.print()));
        }
    }

    fn assigned(&self, body: &[Stmt], id: VarId) -> bool {
        let mut found = false;
        walk_stmts(body, &mut |stmt| match stmt {
            Stmt::Assign { place, .. } if place.var == id => found = true,
            Stmt::For { var, .. } if *var == id => found = true,
            _ => {}
        });
        found
    }

    fn helpers(&mut self) {
        if !self.program.storage.is_empty() {
            self.allows.insert("dead_code");
            self.w.blank();
            self.w.source(storage::STORAGE);
        }

        self.collections
            .extend(super::colecciones::declared_kinds(self.program));
        if super::colecciones::uses_collections(self.program) {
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
            if helper == Helper::Exceptions {
                let text = self.exception_helpers();
                self.w.source(&text);
                continue;
            }
            let source = match helper {
                Helper::ReadLine => READ_LINE,
                Helper::CurrentDate => CURRENT_DATE,
                Helper::Atoi => ATOI,
                Helper::Atof => ATOF,
                Helper::IsNumeric => IS_NUMERIC,
                Helper::NumVal => NUMVAL,
                Helper::TestNumVal => TEST_NUMVAL,
                Helper::DecAdd => DEC_ADD,
                Helper::DecSub => DEC_SUB,
                Helper::DecMul => DEC_MUL,
                Helper::DecDiv => DEC_DIV,
                Helper::DecRem => DEC_REM,
                Helper::RoundDiv => ROUND_DIV,
                Helper::Narrow => NARROW,
                Helper::FitPicture => FIT_PICTURE,
                Helper::FormatScaled => FORMAT_SCALED,
                Helper::FormatPicture => FORMAT_PICTURE,
                Helper::FormatFloat => FORMAT_FLOAT,
                Helper::SameObject => SAME_OBJECT,
                Helper::RunUnit => RUN_UNIT,
                Helper::SharedProgram => SHARED_PROGRAM,
                Helper::Sql => SQL_HELPERS,
                Helper::Files => FILE_HELPERS,
                Helper::GroupRaw => GROUP_RAW,
                Helper::GroupCompare => GROUP_COMPARE,
                Helper::GroupOverpunch => GROUP_OVERPUNCH,
                Helper::Records => RECORD_HELPERS,
                Helper::Rtl(op) => rtl::source(op).unwrap_or(""),
                Helper::Exceptions => continue,
            };
            self.w.source(source);
        }
    }

    fn block(&mut self, body: &[Stmt]) {
        for stmt in body {
            self.stmt(stmt);
        }
    }

    fn var_code(&self, id: VarId) -> Code {
        let var = self.program.var(id);
        let name = self.names.var(id);
        match var.kind {
            VarKind::Global => prop(atom("self"), name),
            VarKind::Const => atom(name),
            _ if self.program.by_ref.contains(&id) => un("*", P_UNARY, atom(name)),
            _ => atom(name),
        }
    }

    fn usize_of(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::Int(value) if *value >= 0 => atom(value.to_string()),
            _ => cast(self.coerce(expr, &Type::Int, Round::Truncate), "usize"),
        }
    }

    fn sql(&mut self, sql: &Sql) {
        let mut params = Vec::new();
        for param in &sql.params {
            let value = match self.ty(param) {
                Type::Decimal(_) => {
                    format!(
                        "SqlValue::Decimal({})",
                        self.decimal_text(param, None).print()
                    )
                }
                Type::Str => format!("SqlValue::Text({})", self.owned(param).print()),
                _ => format!(
                    "SqlValue::Int({})",
                    self.store(param, &Type::Long, Round::Truncate).print()
                ),
            };
            params.push(value);
        }
        let (mut args, carries) = sql_arguments(sql, quote_rust);
        let name = sql_verb(&sql.action);
        if carries {
            if params.is_empty() {
                args.push("&[]".into());
            } else {
                self.w
                    .line(format!("let sql_params = [{}];", params.join(", ")));
                args.push("&sql_params".into());
            }
        }
        let call = format!("self.sql.{name}({})", args.join(", "));
        if sql.code.is_none() && sql.state.is_none() && sql.into.is_empty() {
            self.w.line(format!("{call};"));
            return;
        }
        self.w.line(format!("let sql_result = {call};"));
        let program = self.program;
        let syntax = SqlSyntax::new(SQL_SYNTAX);
        let outcome = sql_outcome(sql, program, &syntax, |place, value| {
            self.sql_assign(place, value, syntax.end)
        });
        write_sql_outcome(&mut self.w, outcome, &syntax);
    }

    fn storage_slice(view: StorageView, mutable: bool) -> Code {
        let borrow = if mutable { "&mut " } else { "&" };
        atom(format!(
            "{borrow}self.{}[{}..{}]",
            super::storage_name(view.area),
            view.offset,
            view.offset + view.width
        ))
    }

    fn read_storage(&self, id: VarId) -> Code {
        let view = self.program.views[&id];
        let data = Self::storage_slice(view, false);
        let Some(picture) = view.picture else {
            return call("_cobol_text", vec![data]);
        };
        let number = call(
            "_cobol_number",
            vec![
                data,
                atom(quote_rust(super::storage_mode(view.format))),
                atom(picture.signed.to_string()),
            ],
        );
        match self.program.var(id).ty {
            Type::Int | Type::Long => cast(number, "i64"),
            _ => number,
        }
    }

    fn write_storage(&mut self, view: StorageView, value: &Expr, round: Round) {
        let value = if let Some(picture) = view.picture {
            self.at_scale(value, picture.scale, round)
        } else {
            un("&", P_UNARY, self.as_text(value))
        };
        self.w.line(Self::storage_write_line(view, value));
    }

    fn storage_write_line(view: StorageView, value: Code) -> String {
        let mut args = vec![value, Self::storage_slice(view, true)];
        let name = if let Some(picture) = view.picture {
            args.extend([
                atom(quote_rust(super::storage_mode(view.format))),
                atom(super::storage_digits(view).to_string()),
                atom(picture.signed.to_string()),
            ]);
            "_cobol_write_number"
        } else {
            "_cobol_write_text"
        };
        format!("{};", call(name, args).print())
    }

    fn sql_assign(&mut self, place: &Place, value: &str, end: &str) -> String {
        let Some(&view) = self.program.views.get(&place.var) else {
            let target = self.place(place).print();
            return format!("{target} = {value}{end}");
        };
        let value = if view.picture.is_some() {
            call("i128::from", vec![atom(value)])
        } else {
            un("&", P_UNARY, atom(value))
        };
        Self::storage_write_line(view, value)
    }

    fn storage_builtin(&self, builtin: Builtin, expr: &Expr) -> Code {
        let view = super::storage_view(self.program, expr);
        let name = if builtin == Builtin::StorageDisplay {
            "_cobol_display"
        } else {
            "_cobol_numeric"
        };
        call(
            name,
            super::storage_args(view, Self::storage_slice(view, false), builtin),
        )
    }

    fn place(&mut self, place: &Place) -> Code {
        let base = self.var_code(place.var);
        match &place.index {
            Some(idx) => {
                let idx = self.usize_of(idx);
                index(base, idx)
            }
            None => base,
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        let prior = self.guard;
        let calls = matches!(
            stmt,
            Stmt::CallMethod { .. } | Stmt::CallSuper { .. } | Stmt::Call { .. }
        );
        self.guard = matches!(
            stmt,
            Stmt::Switch {
                subject: Some(_),
                ..
            }
        ) || self.hazard(&stmt.exprs(), calls);
        self.stmt_inner(stmt);
        self.guard = prior;
    }

    fn stmt_inner(&mut self, stmt: &Stmt) {
        let program = self.program;
        match stmt {
            Stmt::SetField {
                object,
                field,
                value,
                round,
            } => self.set_field(object, *field, value, *round),
            Stmt::SetElem {
                array,
                index,
                value,
                round,
            } => self.set_elem(array, index, value, *round),
            Stmt::CallMethod {
                object,
                routine,
                args,
            } => {
                let (prelude, code, postlude) = self.method_parts(Some(object), *routine, args);
                self.emit_call(prelude, code, postlude);
            }
            Stmt::CallSuper { routine, args } => {
                let (prelude, code, postlude) = self.method_parts(None, *routine, args);
                self.emit_call(prelude, code, postlude);
            }
            Stmt::Assign {
                place,
                value,
                round,
            } => self.assign(place, value, *round),
            Stmt::Log { parts, newline } => {
                let pieces = log_pieces(program, parts);
                if !program.storage.is_empty() {
                    let text = self.format_string(&pieces).print();
                    if *newline {
                        self.w.line(format!("_cobol_print(&{text});"));
                    } else {
                        self.w.line(format!(
                            "std::io::Write::write_all(&mut std::io::stdout().lock(), &_cobol_bytes(&{text})).unwrap();"
                        ));
                        self.w
                            .line("std::io::Write::flush(&mut std::io::stdout()).unwrap();");
                    }
                } else if *newline {
                    let line = self.format_call("println!", &pieces);
                    self.w.line(format!("{line};"));
                } else {
                    let line = self.format_call("print!", &pieces);
                    let line = if line == "print!()" {
                        "print!(\"\")".to_string()
                    } else {
                        line
                    };
                    self.w.line(format!("{line};"));
                    self.w
                        .line("std::io::Write::flush(&mut std::io::stdout()).unwrap();");
                }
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
                let tagged = subject
                    .as_ref()
                    .is_some_and(|subject| literal_labels(program, subject, arms, true));
                let Some(subject) = subject.as_ref().filter(|_| tagged) else {
                    let chain = switch_to_if(subject.as_ref(), arms, default);
                    self.stmt(&chain);
                    return;
                };
                let text = self.ty(subject) == Type::Str;
                let head = if text {
                    self.str_view(subject)
                } else {
                    self.expr(subject)
                };
                self.w.open(format!("match {} {{", head.print()));
                for arm in arms {
                    let labels: Vec<String> = arm
                        .labels
                        .iter()
                        .filter_map(|label| match label {
                            Label::Value(Expr::Int(value)) => Some(value.to_string()),
                            Label::Value(Expr::Str(text)) => Some(quote_rust(text)),
                            _ => None,
                        })
                        .collect();
                    self.arm(&labels.join(" | "), &arm.body);
                }
                match default {
                    Some(default) => self.arm("_", default),
                    None => self.w.line("_ => {}"),
                }
                self.w.close("}");
            }
            Stmt::While { cond, body } => {
                let cond = self.expr(cond).print();
                self.w.open(format!("while {cond} {{"));
                self.loops.push(None);
                self.block(body);
                self.loops.pop();
                self.w.close("}");
            }
            Stmt::DoUntil { body, until } => {
                self.w.open("loop {");
                self.loops.push(None);
                self.block(body);
                self.loops.pop();
                let cond = self.expr(until).print();
                self.w.open(format!("if {cond} {{"));
                self.w.line("break;");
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
                let target = self.var_code(*var).print();
                let start = self.store(from, &ty, Round::Truncate).print();
                self.w.line(format!("{target} = {start};"));
                let op = if *step > 0 { BinOp::Le } else { BinOp::Ge };
                let cond = Expr::binary(op, Expr::Var(*var), to.clone());
                let cond = self.expr(&cond).print();
                let amount = i128::from(step.unsigned_abs()) * 10i128.pow(ty.scale().min(18));
                let symbol = if *step > 0 { "+=" } else { "-=" };
                let increment = format!("{target} {symbol} {amount};");
                self.w.open(format!("while {cond} {{"));
                self.loops.push(Some(increment.clone()));
                self.block(body);
                self.loops.pop();
                self.w.line(increment);
                self.w.close("}");
            }
            Stmt::Times { count, body } => {
                let count = self.coerce(count, &Type::Int, Round::Truncate).print();
                self.w.open(format!("for _ in 0..{count} {{"));
                self.loops.push(None);
                self.block(body);
                self.loops.pop();
                self.w.close("}");
            }
            Stmt::Call { routine, args } => {
                let (prelude, code, postlude) = self.call_parts(*routine, args);
                self.emit_call(prelude, code, postlude);
            }
            Stmt::Return(value) if self.in_closure() => self.leave(value.as_ref()),
            Stmt::Break if self.leave_loop(2) => {}
            Stmt::Continue if self.leave_loop(3) => {}
            Stmt::TryExcept { body, handlers } => self.try_except(body, handlers),
            Stmt::TryFinally { body, finally } => self.try_finally(body, finally),
            Stmt::Raise(value) => self.raise(value),
            Stmt::Reraise => self.reraise(),
            Stmt::Return(None) => self.w.line("return;"),
            Stmt::Return(Some(value)) => {
                let code = self.returned(value).print();
                self.w.line(format!("return {code};"));
            }
            Stmt::Halt => self.w.line("std::process::exit(0);"),
            Stmt::Break => self.w.line("break;"),
            Stmt::Continue => {
                if let Some(Some(increment)) = self.loops.last() {
                    let increment = increment.clone();
                    self.w.line(increment);
                }
                self.w.line("continue;");
            }
            Stmt::Todo(todo) => super::write_todo(&mut self.w, "//", todo, None),
            Stmt::TodoAt(todo, line) => super::write_todo(&mut self.w, "//", todo, Some(*line)),
            Stmt::Sql(sql) => self.sql(sql),
            Stmt::Fail(text) => self.w.line(format!("panic!({});", quote_rust(text))),
            Stmt::Eval(value) => {
                let code = self.expr(value).print();
                self.w.line(format!("{code};"));
            }
        }
    }

    fn assign(&mut self, place: &Place, value: &Expr, round: Round) {
        let program = self.program;
        if let Some(view) = program.views.get(&place.var) {
            self.write_storage(*view, value, round);
            return;
        }
        let target = self.place(place).print();
        let ty = place.ty(program);
        if let Some(picture) = super::store_picture(program, place, value) {
            let scale = match ty {
                Type::Decimal(scale) => scale,
                _ => 0,
            };
            let code = self.at_scale(value, scale, round);
            self.helpers.insert(Helper::FitPicture);
            self.helpers.insert(Helper::Narrow);
            let width = super::picture_width(&picture, &ty);
            let code = call(
                "fit_pic",
                vec![
                    code,
                    atom(width.to_string()),
                    atom(picture.signed.to_string()),
                ],
            );
            self.w.line(format!("{target} = {};", code.print()));
            return;
        }
        if let Expr::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), left, right) = value
            && **left == place.as_expr()
        {
            let rt = self.ty(right);
            let compound = match &ty {
                Type::Int | Type::Long => rt.is_integral(),
                Type::Float => rt.is_numeric() && !matches!(rt, Type::Decimal(_)),
                Type::Str => *op == BinOp::Add && rt == Type::Str && !right.mentions(place.var),
                _ => false,
            };
            if compound {
                let symbol = match op {
                    BinOp::Add => "+=",
                    BinOp::Sub => "-=",
                    _ => "*=",
                };
                let rhs = if ty == Type::Str {
                    self.str_arg(right).print()
                } else {
                    self.coerce(right, &ty, Round::Truncate).print()
                };
                self.w.line(format!("{target} {symbol} {rhs};"));
                return;
            }
        }
        let reads_field = Self::has_field(value);
        let value_expr = value;
        let value = self.store(value, &ty, round).print();
        let rebuilds = matches!(ty, Type::Dynamic(_)) && Self::touches_arrays(value_expr);
        if (matches!(
            ty,
            Type::Object(_) | Type::Opaque(_) | Type::Dynamic(_) | Type::Collection(_)
        ) && reads_field)
            || rebuilds
        {
            let temp = self.names.fresh("value", 0);
            self.w.line(format!("let {temp} = {value};"));
            self.w.line(format!("{target} = {temp};"));
            return;
        }
        self.w.line(format!("{target} = {value};"));
    }

    fn returned(&mut self, value: &Expr) -> Code {
        let ty = self.ret.clone().unwrap_or_else(|| self.ty(value));
        if let Expr::Var(id) = value
            && ty == Type::Str
            && self.ty(value) == Type::Str
            && matches!(
                self.program.var(*id).kind,
                VarKind::Local | VarKind::Result | VarKind::Param
            )
            && !self.program.by_ref.contains(id)
        {
            return atom(self.names.var(*id));
        }
        self.store(value, &ty, Round::Truncate)
    }

    fn store(&mut self, value: &Expr, ty: &Type, round: Round) -> Code {
        match ty {
            Type::Decimal(scale) => {
                let code = self.at_scale(value, *scale, round);
                self.narrowed(code)
            }
            _ => self.coerce(value, ty, round),
        }
    }

    fn narrowed(&mut self, code: Code) -> Code {
        match code {
            Code::Call(name, mut args) if name == WIDE && args.len() == 1 => {
                args.pop().unwrap_or(atom("0"))
            }
            code if is_number_atom(&code) => code,
            code => {
                self.helpers.insert(Helper::Narrow);
                call("narrow", vec![code])
            }
        }
    }

    fn arm(&mut self, head: &str, body: &[Stmt]) {
        if body.is_empty() {
            self.w.line(format!("{head} => {{}}"));
            return;
        }
        self.w.open(format!("{head} => {{"));
        self.block(body);
        self.w.close("}");
    }

    fn format_args(&mut self, pieces: &[Piece<'_>]) -> (String, Vec<Code>) {
        let mut pattern = String::new();
        let mut args = Vec::new();
        for piece in pieces {
            match piece {
                Piece::Text(text) => pattern.push_str(&escape_braces(text)),
                Piece::Value(expr, spec) => {
                    let decimal = matches!(self.ty(expr), Type::Decimal(_));
                    let code = match spec {
                        Spec::Fixed(digits) if decimal => {
                            pattern.push_str("{}");
                            self.decimal_text(expr, Some(*digits))
                        }
                        _ if decimal => {
                            pattern.push_str("{}");
                            self.decimal_text(expr, None)
                        }
                        Spec::Fixed(digits) => {
                            pattern.push_str(&format!("{{:.{digits}}}"));
                            self.as_float(expr)
                        }
                        _ => {
                            pattern.push_str("{}");
                            self.view(expr)
                        }
                    };
                    args.push(code);
                }
            }
        }
        (pattern, args)
    }

    fn format_call(&mut self, name: &str, pieces: &[Piece<'_>]) -> String {
        let (pattern, args) = self.format_args(pieces);
        let mut all = vec![quote_rust(&pattern)];
        all.extend(args.iter().map(Code::print));
        if pattern.is_empty() && args.is_empty() {
            return format!("{name}()");
        }
        format!("{name}({})", all.join(", "))
    }

    fn format_string(&mut self, pieces: &[Piece<'_>]) -> Code {
        if pieces.iter().all(|piece| matches!(piece, Piece::Text(_))) {
            let text: String = pieces
                .iter()
                .map(|piece| match piece {
                    Piece::Text(text) => text.as_str(),
                    Piece::Value(..) => "",
                })
                .collect();
            return call("String::from", vec![atom(quote_rust(&text))]);
        }
        if let [Piece::Value(expr, Spec::Plain)] = pieces
            && self.ty(expr) == Type::Str
        {
            return self.owned(expr);
        }
        atom(self.format_call("format!", pieces))
    }

    fn by_ref_param(&self, routine: RoutineId, position: usize) -> bool {
        self.program
            .routine(routine)
            .params
            .get(position)
            .is_some_and(|param| self.program.by_ref.contains(param))
    }

    fn calls_where(&self, expr: &Expr, test: impl Fn(RoutineId) -> bool) -> bool {
        let mut found = false;
        expr.walk(&mut |inner| {
            if let Expr::Call(routine, _) = inner
                && test(*routine)
            {
                found = true;
            }
        });
        found
    }

    fn calls_mut(&self, expr: &Expr) -> bool {
        self.calls_where(expr, |routine| self.access[routine.0] == Access::Mut)
    }

    fn shared_program(&self, routine: RoutineId) -> bool {
        self.program.link.active() && self.program.link.is_extern(routine)
    }

    fn fresh_instance(&self, routine: RoutineId) -> Option<(String, String)> {
        if !self.shared_program(routine) {
            return None;
        }
        let full = self.names.routine(routine).to_string();
        let (instance, name) = full.split_once('.')?;
        let dep = self
            .program
            .link
            .deps
            .iter()
            .find(|dep| dep.instance == instance)?;
        Some((format!("{}::{}", dep.import, dep.class), name.to_string()))
    }

    fn routine_call_name(&self, routine: RoutineId) -> String {
        let name = self.names.routine(routine).to_string();
        if self.shared_program(routine) {
            return name.replacen('.', ".borrow_mut().", 1);
        }
        name
    }

    fn call_parts(
        &mut self,
        routine: RoutineId,
        args: &[Expr],
    ) -> (Vec<String>, Code, Vec<String>) {
        let program = self.program;
        let target = program.routine(routine);
        let access = self.access[routine.0];
        let mut prelude = Vec::new();
        let mut postlude = Vec::new();
        let mut codes = Vec::new();
        if program.link.is_extern(routine) && program.source == SourceLanguage::Cobol {
            for (position, arg) in args.iter().enumerate() {
                let code = self.expr(arg);
                let code = if program.link.by_content(routine, position) {
                    method(code, "clone", Vec::new())
                } else {
                    code
                };
                codes.push(un("&mut ", P_UNARY, code));
            }
            let name = self.routine_call_name(routine);
            return (prelude, method(atom("self"), name, codes), postlude);
        }
        for (position, arg) in args.iter().enumerate() {
            let param = target.params.get(position).copied();
            let param_ty = param.map(|param| program.var(param).ty.clone());
            let param_name = param
                .map(|param| self.names.var(param).to_string())
                .unwrap_or_else(|| "arg".to_string());
            if self.by_ref_param(routine, position)
                && let Expr::Elem(array, at) = arg
            {
                let temp = self.names.fresh(&format!("{param_name}_arg"), 0);
                let read = self.elem_read(array, at, true).print();
                let base = self.view(array);
                let slot = self.usize_of(at);
                let target = index(method(base, "borrow_mut", Vec::new()), slot).print();
                prelude.push(format!("let mut {temp} = {read};"));
                postlude.push(format!("{target} = {temp};"));
                codes.push(atom(format!("&mut {temp}")));
                continue;
            }
            if self.by_ref_param(routine, position) {
                let place = match arg {
                    Expr::Var(id) => Some(Place::scalar(*id)),
                    Expr::Index(id, idx) => Some(Place {
                        var: *id,
                        index: Some(idx.clone()),
                    }),
                    _ => None,
                };
                let Some(place) = place else {
                    let ty = param_ty.unwrap_or_else(|| self.ty(arg));
                    let value = self.store(arg, &ty, Round::Truncate);
                    codes.push(un("&mut ", P_UNARY, value));
                    continue;
                };
                let var = program.var(place.var);
                let shared = args
                    .iter()
                    .enumerate()
                    .any(|(other, expr)| other != position && expr.mentions(place.var));
                let global = var.kind == VarKind::Global;
                if program.by_ref.contains(&place.var) && place.index.is_none() && !shared {
                    codes.push(atom(self.names.var(place.var)));
                } else if shared || (global && access != Access::None) {
                    let temp = self.names.fresh(&format!("{param_name}_arg"), 0);
                    let source = self.place(&place).print();
                    let copy = if matches!(
                        var.ty.element(),
                        Type::Str | Type::Opaque(_) | Type::Dynamic(_) | Type::Collection(_)
                    ) {
                        format!("{source}.clone()")
                    } else {
                        source.clone()
                    };
                    prelude.push(format!("let mut {temp} = {copy};"));
                    postlude.push(format!("{source} = {temp};"));
                    codes.push(atom(format!("&mut {temp}")));
                } else {
                    let code = self.place(&place);
                    codes.push(un("&mut ", P_UNARY, code));
                }
                continue;
            }
            let code = match &param_ty {
                Some(ty) => self.store(arg, ty, Round::Truncate),
                None => self.expr(arg),
            };
            let nested = self.shared_program(routine)
                && self.calls_where(arg, |inner| self.shared_program(inner));
            if nested || (access != Access::None && self.calls_mut(arg)) {
                let temp = self.names.fresh(&format!("{param_name}_arg"), 0);
                prelude.push(format!("let {temp} = {};", code.print()));
                codes.push(atom(temp));
            } else {
                codes.push(code);
            }
        }
        let name = self.routine_call_name(routine);
        let code = match access {
            Access::None if self.current.is_some() => {
                call(format!("{}::{name}", self.type_name), codes)
            }
            Access::None => call(format!("Self::{name}"), codes),
            _ if self.current.is_some() && self.fresh_instance(routine).is_some() => {
                let (module, name) = self.fresh_instance(routine).expect("modulo");
                method(call(format!("{module}::new"), Vec::new()), name, codes)
            }
            _ if self.current.is_some() => {
                self.allows.insert("unreachable_code");
                atom("unimplemented!(\"rutina con estado global invocada desde un método\")")
            }
            _ => method(atom("self"), name, codes),
        };
        (prelude, code, postlude)
    }

    fn call(&mut self, routine: RoutineId, args: &[Expr]) -> Code {
        let (prelude, code, postlude) = self.call_parts(routine, args);
        if self.shared_program(routine) {
            return Self::scoped(prelude, code, postlude);
        }
        Self::wrapped(prelude, code, postlude)
    }

    fn scale_of(&self, expr: &Expr, want: u32) -> u32 {
        natural_scale(self.program, expr, want)
    }

    fn helper_call(&mut self, helper: Helper, name: &str, args: Vec<Code>) -> Code {
        self.helpers.insert(helper);
        call(name, args)
    }

    fn widen(&mut self, code: Code) -> Code {
        if is_number_atom(&code) {
            code
        } else {
            call(WIDE, vec![code])
        }
    }

    fn float_to_scaled(&mut self, value: Code, scale: u32) -> Code {
        let factor = atom(format!("{}.0", power_of_ten(scale)));
        let product = bin("*", P_MUL, Assoc::Left, value, factor);
        cast(call("f64::round", vec![product]), "i128")
    }

    fn scaled(&mut self, expr: &Expr, want: u32) -> Code {
        if let Some(text) =
            literal_number(expr).or_else(|| super::constant_literal(self.program, expr))
            && let Some(digits) = scaled_literal(&text, literal_scale(&text), false)
        {
            return atom(digits);
        }
        let ty = self.ty(expr);
        let wide = matches!(expr, Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul, ..))
            && super::may_exceed(self.program, expr, 9.0e18);
        if ty.is_integral() && !wide {
            let code = self.plain(expr);
            return self.widen(code);
        }
        if let Some(scale) = constant_scale(self.program, expr) {
            let value = self.plain(expr);
            return self.float_to_scaled(value, scale);
        }
        if ty == Type::Float && !exact_tree(self.program, expr) {
            let value = self.as_float(expr);
            return self.float_to_scaled(value, want);
        }
        match expr {
            Expr::Unary(UnOp::Neg, inner) => un("-", P_UNARY, self.scaled(inner, want)),
            Expr::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mod), left, right) => {
                let scale = self.scale_of(expr, want);
                let l = self.at_scale(left, scale, Round::Truncate);
                let r = self.at_scale(right, scale, Round::Truncate);
                let (helper, name) = match op {
                    BinOp::Add => (Helper::DecAdd, "dec_add"),
                    BinOp::Sub => (Helper::DecSub, "dec_sub"),
                    _ => (Helper::DecRem, "dec_rem"),
                };
                self.helper_call(helper, name, vec![l, r])
            }
            Expr::Binary(BinOp::Mul, left, right) => {
                let inner = want.max(DIVISION_SCALE);
                let l = self.scaled(left, inner);
                let r = self.scaled(right, inner);
                self.helper_call(Helper::DecMul, "dec_mul", vec![l, r])
            }
            Expr::Binary(BinOp::Div, left, right) => {
                let sl = self.scale_of(left, want);
                let sr = self.scale_of(right, want);
                let (l, r) = if want + sr >= sl {
                    (
                        self.at_scale(left, want + sr, Round::Truncate),
                        self.scaled(right, want),
                    )
                } else {
                    (
                        self.scaled(left, want),
                        self.at_scale(right, sl - want, Round::Truncate),
                    )
                };
                self.helper_call(Helper::DecDiv, "dec_div", vec![l, r])
            }
            Expr::Binary(BinOp::Pow, left, right) => match power_exponent(right) {
                Some(exponent) => {
                    let base = self.scaled(left, want);
                    let mut code = base.clone();
                    for _ in 1..exponent {
                        code =
                            self.helper_call(Helper::DecMul, "dec_mul", vec![code, base.clone()]);
                    }
                    code
                }
                None => {
                    let l = self.as_float(left);
                    let r = self.as_float(right);
                    let power = call("f64::powf", vec![l, r]);
                    self.float_to_scaled(power, want)
                }
            },
            Expr::Builtin(Builtin::NumVal, args) if args.len() == 1 => {
                let scale = self.scale_of(expr, want);
                self.numval(&args[0], scale)
            }
            Expr::Builtin(Builtin::Abs, args) if args.len() == 1 => {
                let value = self.scaled(&args[0], want);
                call("i128::abs", vec![value])
            }
            Expr::Builtin(builtin @ (Builtin::Max | Builtin::Min), args) if !args.is_empty() => {
                let scale = self.scale_of(expr, want);
                self.scaled_extreme(*builtin, args, scale)
            }
            _ => {
                let code = self.plain(expr);
                self.widen(code)
            }
        }
    }

    fn at_scale(&mut self, expr: &Expr, target: u32, round: Round) -> Code {
        if let Some(text) =
            literal_number(expr).or_else(|| super::constant_literal(self.program, expr))
            && let Some(digits) = scaled_literal(&text, target, round == Round::HalfUp)
        {
            return atom(digits);
        }
        if self.ty(expr) == Type::Str {
            let value = self.as_float(expr);
            return self.float_to_scaled(value, target);
        }
        let want = if round == Round::HalfUp {
            target + 1
        } else {
            target
        };
        let scale = self.scale_of(expr, want);
        let code = self.scaled(expr, want);
        self.rescale(code, scale, target, round)
    }

    fn numval(&mut self, text: &Expr, scale: u32) -> Code {
        let text = self.str_arg(text);
        self.helper_call(
            Helper::NumVal,
            "numval",
            vec![text, atom(scale.to_string())],
        )
    }

    fn rescale(&mut self, code: Code, from: u32, to: u32, round: Round) -> Code {
        match from.cmp(&to) {
            std::cmp::Ordering::Equal => code,
            std::cmp::Ordering::Less => {
                let factor = atom(power_of_ten(to - from));
                self.helper_call(Helper::DecMul, "dec_mul", vec![code, factor])
            }
            std::cmp::Ordering::Greater => {
                let divisor = atom(power_of_ten(from - to));
                if round == Round::HalfUp {
                    self.helper_call(Helper::RoundDiv, "round_div", vec![code, divisor])
                } else {
                    self.helper_call(Helper::DecDiv, "dec_div", vec![code, divisor])
                }
            }
        }
    }

    fn decimal_text(&mut self, expr: &Expr, digits: Option<u32>) -> Code {
        let (code, scale) = match digits {
            Some(digits) => (self.at_scale(expr, digits, Round::HalfUp), digits),
            None => {
                let scale = self.scale_of(expr, DIVISION_SCALE);
                (self.scaled(expr, DIVISION_SCALE), scale)
            }
        };
        self.helper_call(
            Helper::FormatScaled,
            "format_scaled",
            vec![code, atom(scale.to_string())],
        )
    }

    fn as_float(&mut self, expr: &Expr) -> Code {
        match self.ty(expr) {
            Type::Decimal(_) => {
                let scale = self.scale_of(expr, DIVISION_SCALE);
                let number = cast(self.scaled(expr, DIVISION_SCALE), "f64");
                if scale == 0 {
                    number
                } else {
                    let divisor = atom(format!("{}.0", power_of_ten(scale)));
                    bin("/", P_MUL, Assoc::Left, number, divisor)
                }
            }
            Type::Int | Type::Long => match expr {
                Expr::Int(value) => atom(format!("{value}.0")),
                _ => cast(self.expr(expr), "f64"),
            },
            Type::Str => {
                let text = self.str_arg(expr);
                self.helper_call(Helper::Atof, "atof", vec![text])
            }
            _ => self.expr(expr),
        }
    }

    fn str_arg(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::Str(text) => atom(quote_rust(text)),
            Expr::Var(id) if self.program.var(*id).kind == VarKind::Const => {
                atom(self.names.var(*id))
            }
            _ => {
                let code = self.view(expr);
                un("&", P_UNARY, code)
            }
        }
    }

    fn str_view(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::Str(text) => atom(quote_rust(text)),
            Expr::Var(id) if self.program.var(*id).kind == VarKind::Const => {
                atom(self.names.var(*id))
            }
            _ => method(self.view(expr), "as_str", Vec::new()),
        }
    }

    fn owned(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::Str(text) => call("String::from", vec![atom(quote_rust(text))]),
            Expr::Var(id) if self.program.var(*id).kind == VarKind::Const => {
                method(atom(self.names.var(*id)), "to_string", Vec::new())
            }
            Expr::Var(_) | Expr::Index(..) => method(self.expr(expr), "clone", Vec::new()),
            _ => self.expr(expr),
        }
    }

    fn as_text(&mut self, expr: &Expr) -> Code {
        match self.ty(expr) {
            Type::Str => self.owned(expr),
            Type::Decimal(_) => self.decimal_text(expr, None),
            Type::Float => {
                let value = self.expr(expr);
                self.helper_call(Helper::FormatFloat, "format_float", vec![value])
            }
            _ => method(self.expr(expr), "to_string", Vec::new()),
        }
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        let from = self.ty(expr);
        let decimal = matches!(from, Type::Decimal(_));
        match to {
            Type::Decimal(scale) => self.at_scale(expr, *scale, round),
            Type::Int | Type::Long if decimal => {
                let want = u32::from(round == Round::HalfUp);
                let scale = self.scale_of(expr, want);
                let code = self.scaled(expr, want);
                let whole = self.rescale(code, scale, 0, round);
                self.narrowed(whole)
            }
            Type::Int | Type::Long => match from {
                Type::Float => {
                    let value = self.expr(expr);
                    if round == Round::HalfUp {
                        cast(call("f64::round", vec![value]), "i64")
                    } else {
                        cast(value, "i64")
                    }
                }
                Type::Str => {
                    let text = self.str_arg(expr);
                    self.helper_call(Helper::Atoi, "atoi", vec![text])
                }
                _ => self.expr(expr),
            },
            Type::Float => match from {
                Type::Int | Type::Long => match expr {
                    Expr::Int(value) => atom(format!("{value}.0")),
                    _ => cast(self.expr(expr), "f64"),
                },
                _ => self.as_float(expr),
            },
            Type::Str => self.as_text(expr),
            Type::Opaque(_) if matches!(from, Type::Object(_) | Type::Collection(_)) => method(
                self.expr(expr),
                "map",
                vec![atom("|value| value as std::rc::Rc<dyn std::any::Any>")],
            ),
            _ => self.expr(expr),
        }
    }

    fn expr(&mut self, expr: &Expr) -> Code {
        if matches!(self.ty(expr), Type::Decimal(_)) {
            return self.scaled(expr, DIVISION_SCALE);
        }
        self.plain(expr)
    }

    fn plain(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::SelfRef(_) => atom("Some(Rc::clone(this))"),
            Expr::Caught(_) => self.caught_code(),
            Expr::Nil => atom("None"),
            Expr::Field(object, field) => self.field_read(object, *field, true),
            Expr::New { class, ctor, args } => self.new_expr(*class, *ctor, args),
            Expr::Method {
                object,
                routine,
                args,
            } => self.method_expr(Some(object), *routine, args),
            Expr::Super { routine, args } => self.method_expr(None, *routine, args),
            Expr::Int(value) if i32::try_from(*value).is_err() => atom(format!("{value}_i64")),
            Expr::Int(value) => atom(value.to_string()),
            Expr::Dec(text) | Expr::Real(text) => atom(float_literal(text)),
            Expr::Str(text) => atom(quote_rust(text)),
            Expr::Bool(value) => atom(value.to_string()),
            Expr::Var(id) if self.program.views.contains_key(id) => self.read_storage(*id),
            Expr::Var(id) => {
                let code = self.var_code(*id);
                self.cloned_object(expr, code)
            }
            Expr::Index(id, idx) => {
                let base = self.var_code(*id);
                let idx = self.usize_of(idx);
                let code = index(base, idx);
                self.cloned_object(expr, code)
            }
            Expr::Elem(array, position) => self.elem_read(array, position, true),
            Expr::NewArray { elem, len } => {
                let len = self.usize_of(len).print();
                atom(self.new_array(elem, &len))
            }
            Expr::NewCollection(found, args) => {
                super::colecciones::collection_new(self, found, args)
            }
            Expr::Unary(UnOp::Neg, inner) => un("-", P_UNARY, self.expr(inner)),
            Expr::Unary(UnOp::Not | UnOp::BitNot, inner) => un("!", P_UNARY, self.expr(inner)),
            Expr::Binary(op, left, right) => self.binary(*op, left, right, expr),
            Expr::Call(id, args) => self.call(*id, args),
            Expr::Builtin(builtin, args) => self.builtin(*builtin, args),
            Expr::Format(parts) => self.format_string(&format_pieces(parts)),
        }
    }

    fn cloned_object(&self, expr: &Expr, code: Code) -> Code {
        if matches!(
            self.ty(expr),
            Type::Object(_) | Type::Opaque(_) | Type::Dynamic(_) | Type::Collection(_)
        ) {
            method(code, "clone", Vec::new())
        } else {
            code
        }
    }

    fn mixed_operand(&mut self, expr: &Expr, float: bool) -> Code {
        if matches!(self.ty(expr), Type::Decimal(_)) {
            return self.as_float(expr);
        }
        if float && self.ty(expr).is_integral() {
            return self.as_float(expr);
        }
        self.expr(expr)
    }

    fn binary(&mut self, op: BinOp, left: &Expr, right: &Expr, whole: &Expr) -> Code {
        let program = self.program;
        let result = self.ty(whole);
        if op == BinOp::Add && result == Type::Str {
            let mut pieces = Vec::new();
            concat_parts(program, whole, &mut pieces);
            return self.format_string(&pieces);
        }
        let lt = self.ty(left);
        let rt = self.ty(right);
        let shared =
            |ty: &Type| matches!(ty, Type::Object(_) | Type::Opaque(_) | Type::Collection(_));
        if op.is_comparison() && (shared(&lt) || shared(&rt)) {
            return self.object_compare(op, left, right);
        }
        let decimal = matches!(lt, Type::Decimal(_)) || matches!(rt, Type::Decimal(_));
        if decimal && (op.is_comparison() || op == BinOp::IntDiv) {
            let scale = self
                .scale_of(left, DIVISION_SCALE)
                .max(self.scale_of(right, DIVISION_SCALE));
            let l = self.at_scale(left, scale, Round::Truncate);
            let r = self.at_scale(right, scale, Round::Truncate);
            if op == BinOp::IntDiv {
                let quotient = self.helper_call(Helper::DecDiv, "dec_div", vec![l, r]);
                return self.narrowed(quotient);
            }
            return compare(symbol_of(op), l, r);
        }
        if op.is_comparison() {
            if lt == Type::Str || rt == Type::Str {
                let ordering = !matches!(op, BinOp::Eq | BinOp::Ne);
                let (l, r) = if ordering {
                    (self.str_view(left), self.str_view(right))
                } else {
                    (self.view(left), self.view(right))
                };
                return compare(symbol_of(op), l, r);
            }
            let float = lt.is_fractional() || rt.is_fractional();
            let l = self.mixed_operand(left, float);
            let r = self.mixed_operand(right, float);
            return compare(symbol_of(op), l, r);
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
                let l = self.as_float(left);
                let r = self.as_float(right);
                return call("f64::powf", vec![l, r]);
            }
            BinOp::IntDiv if !(lt.is_integral() && rt.is_integral()) => {
                let (l, r) = (self.as_float(left), self.as_float(right));
                return cast(bin("/", P_MUL, Assoc::Left, l, r), "i64");
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
                let (symbol, prec) = match op {
                    BinOp::BitAnd => ("&", P_BAND),
                    BinOp::BitOr => ("|", P_BOR),
                    _ => ("^", P_BXOR),
                };
                let (l, r) = (self.expr(left), self.expr(right));
                return bin(symbol, prec, Assoc::Left, l, r);
            }
            BinOp::Shl | BinOp::Shr => {
                let value = self.expr(left);
                let value = if matches!(left, Expr::Int(_)) && lt != Type::Int {
                    cast(value, "i64")
                } else {
                    value
                };
                let count = match right {
                    Expr::Int(count) if u32::try_from(*count).is_ok() => atom(count.to_string()),
                    _ => cast(self.expr(right), "u32"),
                };
                return shift(op == BinOp::Shl, lt == Type::Int, value, count);
            }
            _ => {}
        }
        let float = result.is_fractional();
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
        let l = self.mixed_operand(left, float);
        let r = self.mixed_operand(right, float);
        bin(symbol, prec, Assoc::Left, l, r)
    }

    fn scaled_extreme(&mut self, builtin: Builtin, args: &[Expr], scale: u32) -> Code {
        let name = if builtin == Builtin::Max {
            "std::cmp::max"
        } else {
            "std::cmp::min"
        };
        let mut codes: Vec<Code> = args
            .iter()
            .map(|arg| self.at_scale(arg, scale, Round::Truncate))
            .collect();
        let mut code = codes.remove(0);
        for next in codes {
            code = call(name, vec![code, next]);
        }
        code
    }

    fn builtin(&mut self, builtin: Builtin, args: &[Expr]) -> Code {
        if let Builtin::Collection(op) = builtin {
            return super::colecciones::collection_call(self, op, args);
        }
        if matches!(builtin, Builtin::StorageDisplay | Builtin::StorageNumeric) {
            return self.storage_builtin(builtin, &args[0]);
        }
        if builtin == Builtin::ReadLine {
            return self.helper_call(Helper::ReadLine, "accept_line", vec![]);
        }
        if builtin == Builtin::CurrentDate {
            return self.helper_call(Helper::CurrentDate, "current_date", Vec::new());
        }
        if let Builtin::Rtl(op) = builtin {
            return super::comun::rtl_call(self, &rtl::STYLE, op, args);
        }
        let Some(first) = args.first() else {
            return atom("Default::default()");
        };
        match builtin {
            Builtin::CurrentDate | Builtin::ReadLine | Builtin::Rtl(_) | Builtin::Collection(_) => {
                atom("String::new()")
            }
            Builtin::Max | Builtin::Min => {
                let ty = Expr::Builtin(builtin, args.to_vec()).ty(self.program);
                match ty {
                    Type::Decimal(scale) => {
                        let code = self.scaled_extreme(builtin, args, scale);
                        self.narrowed(code)
                    }
                    _ => {
                        let name = match (&ty, builtin == Builtin::Max) {
                            (Type::Float, true) => "f64::max",
                            (Type::Float, false) => "f64::min",
                            (_, true) => "std::cmp::max",
                            (_, false) => "std::cmp::min",
                        };
                        let mut codes: Vec<Code> = args
                            .iter()
                            .map(|arg| self.coerce(arg, &ty, Round::Truncate))
                            .collect();
                        let mut code = codes.remove(0);
                        for next in codes {
                            code = call(name, vec![code, next]);
                        }
                        code
                    }
                }
            }
            Builtin::TrimStart | Builtin::TrimEnd => {
                let name = if builtin == Builtin::TrimStart {
                    "trim_start"
                } else {
                    "trim_end"
                };
                method(
                    method(self.expr(first), name, Vec::new()),
                    "to_string",
                    Vec::new(),
                )
            }
            Builtin::Reverse => {
                let chars = method(
                    method(self.expr(first), "chars", Vec::new()),
                    "rev",
                    Vec::new(),
                );
                method(chars, "collect::<String>", Vec::new())
            }
            Builtin::Ord => {
                let bytes = if self.program.storage.is_empty() {
                    method(self.expr(first), "as_bytes", Vec::new())
                } else {
                    call("_cobol_bytes", vec![self.str_arg(first)])
                };
                let code = cast(index(bytes, atom("0")), "i64");
                bin("+", P_ADD, Assoc::Left, code, atom("1"))
            }
            Builtin::Char => {
                let code = self.coerce(first, &Type::Int, Round::Truncate);
                let code = cast(bin("-", P_ADD, Assoc::Left, code, atom("1")), "u8");
                if self.program.storage.is_empty() {
                    method(call("char::from", vec![code]), "to_string", Vec::new())
                } else {
                    call("_cobol_text", vec![atom(format!("&[{}]", code.print()))])
                }
            }
            Builtin::Floor => match self.ty(first) {
                Type::Decimal(_) => {
                    let scale = self.scale_of(first, 0);
                    let value = self.scaled(first, 0);
                    let floored = call("i128::div_euclid", vec![value, atom(power_of_ten(scale))]);
                    self.narrowed(floored)
                }
                Type::Float => cast(call("f64::floor", vec![self.expr(first)]), "i64"),
                _ => self.expr(first),
            },
            Builtin::ToStr => self.as_text(first),
            Builtin::ToInt => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::ToFloat => self.as_float(first),
            Builtin::NumVal => {
                let code = self.numval(first, DIVISION_SCALE);
                self.narrowed(code)
            }
            Builtin::TestNumVal => {
                let text = self.str_arg(first);
                self.helper_call(Helper::TestNumVal, "test_numval", vec![text])
            }
            Builtin::Fixed(digits) if matches!(self.ty(first), Type::Decimal(_)) => {
                self.decimal_text(first, Some(digits))
            }
            Builtin::Fixed(digits) => {
                let value = self.as_float(first);
                atom(format!(
                    "format!({}, {})",
                    quote_rust(&format!("{{:.{digits}}}")),
                    value.print()
                ))
            }
            Builtin::ArrayLength => {
                let base = self.view(first);
                cast(
                    method(method(base, "borrow", Vec::new()), "len", Vec::new()),
                    "i64",
                )
            }
            Builtin::Length => {
                let value = if self.program.storage.is_empty() {
                    self.expr(first)
                } else {
                    call("_cobol_bytes", vec![self.str_arg(first)])
                };
                cast(method(value, "len", Vec::new()), "i64")
            }
            Builtin::Upper => method(self.expr(first), "to_uppercase", Vec::new()),
            Builtin::Lower => method(self.expr(first), "to_lowercase", Vec::new()),
            Builtin::Trim => method(
                method(self.expr(first), "trim", Vec::new()),
                "to_string",
                Vec::new(),
            ),
            Builtin::Abs => match self.ty(first) {
                ty if ty.is_integral() => call("i64::abs", vec![self.expr(first)]),
                _ => call("f64::abs", vec![self.as_float(first)]),
            },
            Builtin::Round => {
                if self.ty(first).is_integral() {
                    self.expr(first)
                } else {
                    let value = self.as_float(first);
                    cast(call("f64::round_ties_even", vec![value]), "i64")
                }
            }
            Builtin::Trunc => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::Sqrt => call("f64::sqrt", vec![self.as_float(first)]),
            Builtin::Substr => {
                let (begin, end) = substr_bounds(self.program, args);
                let begin = self.usize_of(&begin).print();
                let end = self.usize_of(&end).print();
                let bounds = atom(format!("{begin}..{end}"));
                if self.program.storage.is_empty() {
                    method(index(self.expr(first), bounds), "to_string", Vec::new())
                } else {
                    let bytes = call("_cobol_bytes", vec![self.str_arg(first)]);
                    call("_cobol_text", vec![un("&", P_UNARY, index(bytes, bounds))])
                }
            }
            Builtin::RecordSlice => {
                let (begin, _) = substr_bounds(self.program, args);
                let chars = method(self.expr(first), "chars", Vec::new());
                let tail = method(chars, "skip", vec![self.usize_of(&begin)]);
                let piece = method(tail, "take", vec![self.usize_of(&args[2])]);
                method(piece, "collect::<String>", Vec::new())
            }
            Builtin::Pos => {
                let haystack = match args.get(1) {
                    Some(arg) => self.expr(arg),
                    None => atom("\"\""),
                };
                let needle = self.str_arg(first);
                let found = method(haystack, "find", vec![needle]);
                method(found, "map_or", vec![atom("0"), atom("|at| at as i64 + 1")])
            }
            Builtin::IsNumeric => {
                let text = if self.ty(first) == Type::Str {
                    self.str_arg(first)
                } else {
                    un("&", P_UNARY, self.as_text(first))
                };
                self.helper_call(Helper::IsNumeric, "is_numeric", vec![text])
            }
            Builtin::Picture(picture) => {
                let value = if matches!(self.ty(first), Type::Decimal(_)) {
                    self.at_scale(first, picture.scale, Round::Truncate)
                } else {
                    let code = self.expr(first);
                    self.widen(code)
                };
                self.helper_call(
                    Helper::FormatPicture,
                    "fmt_pic",
                    vec![
                        value,
                        atom(picture.digits.to_string()),
                        atom(picture.scale.to_string()),
                        atom(picture.signed.to_string()),
                    ],
                )
            }
            Builtin::FileOpen(mode, format) => {
                self.allows.insert("dead_code");
                let codes = vec![
                    self.str_arg(first),
                    self.str_arg(&args[1]),
                    atom(quote_rust(mode.letter())),
                    self.expr(&args[2]),
                    self.expr(&args[3]),
                    atom(format.fixed_width().to_string()),
                ];
                self.helper_call(Helper::Files, "file_open", codes)
            }
            Builtin::FileClose | Builtin::FileRecord | Builtin::FileRead | Builtin::FileWrite => {
                self.allows.insert("dead_code");
                let codes = args
                    .iter()
                    .map(|arg| match arg.ty(self.program) {
                        Type::Str => self.str_arg(arg),
                        Type::Bool => self.expr(arg),
                        _ => self.coerce(arg, &Type::Long, Round::Truncate),
                    })
                    .collect();
                let name = match builtin {
                    Builtin::FileClose => "file_close",
                    Builtin::FileRead => "file_read",
                    Builtin::FileWrite => "file_write",
                    _ => "file_record",
                };
                self.helper_call(Helper::Files, name, codes)
            }
            Builtin::GroupRaw | Builtin::GroupCompare => {
                let (helper, name) = match builtin {
                    Builtin::GroupRaw => (Helper::GroupRaw, "group_raw"),
                    _ => (Helper::GroupCompare, "group_compare"),
                };
                let left = self.str_arg(first);
                let right = self.str_arg(&args[1]);
                self.helper_call(helper, name, vec![left, right])
            }
            Builtin::GroupOverpunch(leading) => {
                let text = self.str_arg(first);
                self.helper_call(
                    Helper::GroupOverpunch,
                    "group_overpunch",
                    vec![text, atom(leading.to_string())],
                )
            }
            Builtin::RecordNum(_) => {
                self.allows.insert("dead_code");
                let text = self.str_arg(first);
                self.helper_call(Helper::Records, "rec_num", vec![text])
            }
            Builtin::StorageDisplay | Builtin::StorageNumeric => unreachable!(),
            Builtin::RecordDigits(picture) => {
                self.allows.insert("dead_code");
                let value = self.at_scale(first, picture.scale, Round::Truncate);
                self.helper_call(
                    Helper::Records,
                    "rec_digits",
                    vec![
                        value,
                        atom((picture.digits + picture.scale).to_string()),
                        atom(picture.signed.to_string()),
                    ],
                )
            }
            Builtin::Pad(width) => {
                let value = self.expr(first);
                atom(format!(
                    "format!({}, {})",
                    quote_rust(&format!("{{:<{width}.{width}}}")),
                    value.print()
                ))
            }
        }
    }
}

const SQL_SYNTAX: [&str; 12] = [
    "sql_result.row",
    "sql_result.code",
    "sql_result.state.clone()",
    "if sql_result.code == 0 {",
    "if {value}.is_none() {",
    "} else {",
    ";",
    "}",
    "sql_scaled(&{value}, {scale})",
    "sql_scaled(&{value}, 0)",
    "sql_scaled(&{value}, 0)",
    "sql_text(&{value}, {width})",
];
