use std::collections::BTreeSet;

use super::code::{Assoc, Code, atom, bin, call, index, method, prop, un};
use super::comun::{
    self, Branch, Group, Grouped, LoopStyle, Looping, Lowered, Sink, StorageApi, braced_loop,
    entry_bindings, entry_parameters, finish_sql, flag_lower, group_builtin, jump, position,
    storage_builtin, storage_chr, storage_line, storage_ord, storage_read, substring,
    write_storage_source,
};
use super::{
    Names, Piece, SqlSyntax, Style, Writer, assign_names, compound_line, compound_op, is_library,
    literal_labels, log_pieces, quote, sql_head, switch_has_break, switch_to_if,
};
use crate::engine::ir::{
    BinOp, Builtin, ClassId, Dispatch, Expr, Label, MethodKind, Part, Picture, Place, Program,
    ProgramKind, Round, RoutineId, Spec, Sql, Stmt, StorageView, Type, UNBOUNDED_SCALE, UnOp, Var,
    VarId, VarKind, Visibility, has_cursor, has_sql,
};
use crate::engine::names::pascal;
use crate::engine::rtl::Rtl;
use crate::model::DisplayMode;

mod colecciones;
mod rtl;

emitter_sources!(
    "java",
    &[
        "private static BigDecimal ",
        "private static long ",
        "private static String ",
        "private static int ",
        "private static boolean ",
    ],
    &["imports.insert(\""],
    '.'
);

mod excepciones;

const RESERVED: &str = "
    abstract assert boolean break byte case catch char class const continue default do
    double else enum extends final finally float for goto if implements import instanceof
    int interface long native new package private protected public return short static
    strictfp super switch synchronized this throw throws transient try void volatile while
    true false null var record yield sealed permits logger args String Math BigDecimal
    RoundingMode MathContext Locale Arrays System Integer Long Double Object main equals
    hashCode toString getClass notify notifyAll wait clone finalize jdbcTemplate sqlCursors
    sqlResult SqlResult sqlQuery sqlUpdate sqlCommand sqlOpen sqlFetch sqlClose sqlFailure
    sqlRow sqlDecimal sqlInt sqlLong sqlText CobFile cobFiles filePath fileStatus fileOpen
    fileClose fileRead fileRecord fileWrite recNum recDigits groupOverpunch groupRaw groupCompare Map HashMap
    Execution execution runUnit
";

const RUN_UNIT: &str = "runUnit";
const RUN_UNIT_TYPE: &str = "java.util.Map<Object, Object>";
const NEW_RUN_UNIT: &str = "new java.util.HashMap<>()";

struct Facade {
    name: String,
    params: Vec<(String, String)>,
    returns: Option<String>,
}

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
const P_UNARY: u8 = 14;

const READ_LINE: &str = r#"private static String acceptLine() {
    var bytes = new java.io.ByteArrayOutputStream();
    try {
        for (int ch; (ch = System.in.read()) != -1 && ch != '\n'; ) {
            bytes.write(ch);
        }
    } catch (java.io.IOException error) {
        throw new java.io.UncheckedIOException(error);
    }
    String line = bytes.toString(java.nio.charset.StandardCharsets.UTF_8);
    return line.endsWith("\r") ? line.substring(0, line.length() - 1) : line;
}"#;

const NUMVAL: &str = "private static BigDecimal numval(String text) {
    int end = text.length();
    while (end > 0 && (text.charAt(end - 1) == ' ' || text.charAt(end - 1) == '\\0')) {
        end--;
    }
    StringBuilder digits = new StringBuilder();
    int decimals = 0;
    boolean point = false;
    int sign = 0;
    for (int i = 0; i < end; i++) {
        char ch = text.charAt(i);
        if (i + 1 < end) {
            String pair = text.substring(i, i + 2).toUpperCase(Locale.ROOT);
            if (pair.equals(\"CR\") || pair.equals(\"DB\")) {
                sign = -1;
                break;
            }
        }
        if (ch >= '0' && ch <= '9') {
            if (ch == '0' && digits.length() == 0 && !point) {
                continue;
            }
            digits.append(ch);
            if (point) {
                decimals++;
            }
        } else if ((ch == '+' || ch == '-') && sign == 0) {
            sign = ch == '-' ? -1 : 1;
        } else if (ch == '.') {
            point = true;
        }
    }
    if (digits.length() == 0) {
        return BigDecimal.ZERO;
    }
    BigDecimal value = new BigDecimal(new BigInteger(digits.toString()), decimals);
    return sign < 0 ? value.negate() : value;
}";

const TEST_NUMVAL: &str = "private static int testNumval(String text) {
    int size = text.length();
    if (size == 0) {
        return 1;
    }
    int n = 0;
    boolean sign = false;
    for (; n < size; n++) {
        char ch = text.charAt(n);
        if (isDigit(ch) || ch == '.') {
            break;
        }
        if (ch == '+' || ch == '-') {
            if (sign) {
                return n + 1;
            }
            sign = true;
        } else if (ch != ' ') {
            return n + 1;
        }
    }
    if (n == size) {
        return size + 1;
    }
    int digits = 0;
    boolean point = false;
    boolean space = false;
    scan:
    for (; n < size; n++) {
        char ch = text.charAt(n);
        switch (ch) {
            case '0', '1', '2', '3', '4', '5', '6', '7', '8', '9' -> {
                digits++;
                if (digits > 38 || space) {
                    return n + 1;
                }
            }
            case '.' -> {
                if (point || space) {
                    return n + 1;
                }
                point = true;
                if (digits > 0 && !isDigit(text.charAt(n - 1))) {
                    return n + 1;
                }
                if (digits == 0 && n < size - 1 && !isDigit(text.charAt(n + 1))) {
                    return n + 2;
                }
            }
            case ' ' -> space = true;
            case '+', '-' -> {
                if (sign) {
                    return n + 1;
                }
                n++;
                break scan;
            }
            case 'C', 'D' -> {
                if (sign) {
                    return n + 1;
                }
                if (n < size - 1 && text.charAt(n + 1) == (ch == 'C' ? 'R' : 'B')) {
                    n += 2;
                    break scan;
                }
                return n + 2;
            }
            default -> {
                return n + 1;
            }
        }
    }
    if (digits == 0) {
        return size + 1;
    }
    for (; n < size; n++) {
        if (text.charAt(n) != ' ') {
            return n + 1;
        }
    }
    return 0;
}

private static boolean isDigit(char ch) {
    return ch >= '0' && ch <= '9';
}";

const GROUP_RAW: &str = r#"private static String groupRaw(String raw, String formatted) {
    return raw.isEmpty() ? formatted : raw;
}"#;

const GROUP_OVERPUNCH: &str = r#"private static String groupOverpunch(String value, boolean leading) {
    char[] chars = value.toCharArray();
    int source = leading ? chars.length - 1 : 0;
    int target = leading ? 0 : chars.length - 1;
    char sign = chars[source];
    char digit = chars[target];
    if (sign >= 'p' && sign <= 'y' && digit >= '0' && digit <= '9') {
        chars[source] = (char) (sign - 'p' + '0');
        chars[target] = (char) (digit - '0' + 'p');
        return new String(chars);
    }
    return value;
}"#;

const GROUP_COMPARE: &str = r#"private static int groupCompare(String left, String right) {
    byte[] a = left.getBytes(java.nio.charset.StandardCharsets.UTF_8);
    byte[] b = right.getBytes(java.nio.charset.StandardCharsets.UTF_8);
    for (int i = 0; i < Math.max(a.length, b.length); i++) {
        int l = i < a.length ? Byte.toUnsignedInt(a[i]) : ' ';
        int r = i < b.length ? Byte.toUnsignedInt(b[i]) : ' ';
        if (l != r) {
            return l - r;
        }
    }
    return 0;
}"#;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Helper {
    ReadLine,
    FitPicture,
    FitInt,
    FormatFloat,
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
}

struct Java<'a> {
    program: &'a Program,
    names: Names,
    imports: BTreeSet<&'static str>,
    helpers: BTreeSet<Helper>,
    collections: BTreeSet<crate::engine::colecciones::Kind>,
    w: Writer,
    loops: usize,
    ctor: bool,
    qualified: bool,
    execution: String,
    caught: Vec<(String, ClassId)>,
}

pub fn generate(program: &Program, fragment: bool) -> String {
    let names = assign_names(
        program,
        &Style {
            snake: false,
            reserved: reserved(),
            entry: "run",
            public_pascal: false,
        },
    );
    let mut generator = Java {
        program,
        names,
        imports: BTreeSet::new(),
        helpers: BTreeSet::new(),
        collections: BTreeSet::new(),
        w: Writer::new("    "),
        loops: 0,
        ctor: false,
        qualified: false,
        execution: String::new(),
        caught: Vec::new(),
    };
    if fragment {
        generator.members(true);
        generator.helpers();
        return generator.w.finish();
    }
    generator.execution = execution_class(program);
    generator.w.indent();
    generator.w.indent();
    generator.members(false);
    generator.helpers();
    let state = std::mem::replace(&mut generator.w, Writer::new("    ")).finish();
    generator.w.indent();
    generator.service();
    let class = pascal(&program.name);
    let library = is_library(program) || program.link.called();
    generator.imports.insert("org.slf4j.Logger");
    generator.imports.insert("org.slf4j.LoggerFactory");
    if library {
        generator
            .imports
            .insert("org.springframework.stereotype.Service");
    } else {
        generator
            .imports
            .insert("org.springframework.boot.CommandLineRunner");
        generator
            .imports
            .insert("org.springframework.stereotype.Component");
    }
    let Java {
        imports,
        w,
        execution,
        ..
    } = generator;
    let service = w.finish();
    let mut out = String::from("package app.migrated;\n\n");
    for import in &imports {
        out.push_str(&format!("import {import};\n"));
    }
    out.push('\n');
    if library {
        out.push_str(&format!("@Service\npublic class {class} {{\n\n"));
    } else {
        out.push_str(&format!(
            "@Component\npublic class {class} implements CommandLineRunner {{\n\n"
        ));
    }
    out.push_str(&format!(
        "    private static final Logger logger = LoggerFactory.getLogger({class}.class);\n"
    ));
    if !service.trim().is_empty() {
        out.push('\n');
        out.push_str(&service);
    }
    out.push_str(&format!("\n    private final class {execution} {{\n"));
    if !state.trim().is_empty() {
        out.push('\n');
        out.push_str(&state);
    }
    out.push_str("    }\n}\n");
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
    slice: Java::storage_slice,
};

const LOOPS: LoopStyle = LoopStyle {
    counter_type: "int",
    relational: P_REL,
};

impl Sink for Java<'_> {
    fn writer(&mut self) -> &mut Writer {
        &mut self.w
    }
}

impl Lowered for Java<'_> {
    fn expr(&mut self, expr: &Expr) -> Code {
        Java::expr(self, expr)
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        Java::coerce(self, expr, to, round)
    }

    fn variable(&self, id: VarId) -> String {
        self.names.var(id).to_string()
    }

    fn sql_assign(&mut self, place: &Place, value: &str, end: &str) -> String {
        let Some(&view) = self.program.views.get(&place.var) else {
            let target = self.place(place).print();
            return format!("{target} = {value}{end}");
        };
        let value = if let Some(picture) = view.picture {
            if matches!(place.ty(self.program), Type::Decimal(_)) {
                Self::storage_scaled(atom(value), picture.scale)
            } else {
                call("java.math.BigInteger.valueOf", vec![atom(value)])
            }
        } else {
            atom(value)
        };
        storage_line(&STORAGE_API, view, value, ";")
    }
}

impl Grouped for Java<'_> {
    fn group_helper(&mut self, group: Group) {
        self.helpers.insert(match group {
            Group::Raw => Helper::GroupRaw,
            Group::Compare => Helper::GroupCompare,
            Group::Overpunch => Helper::GroupOverpunch,
        });
    }
}

impl<'r> Branch<Option<&'r Type>> for Java<'_> {
    fn condition(&mut self, expr: &Expr, _first: bool) -> String {
        self.expr(expr).print()
    }

    fn branch(&mut self, body: &[Stmt], ctx: Option<&'r Type>) {
        self.block(body, ctx);
    }
}

impl<'r> Looping<Option<&'r Type>> for Java<'_> {
    fn counter(&mut self) -> String {
        self.names.fresh("i", self.loops)
    }

    fn repeat(&mut self, body: &[Stmt], ctx: Option<&'r Type>) {
        self.looped(body, ctx);
    }
}

impl Java<'_> {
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
            match helper {
                Helper::ReadLine => self.w.source(READ_LINE),
                Helper::Sql => {
                    for import in [
                        "java.math.BigDecimal",
                        "java.math.RoundingMode",
                        "java.sql.ResultSet",
                        "java.sql.SQLException",
                        "org.springframework.dao.DataAccessException",
                        "org.springframework.dao.EmptyResultDataAccessException",
                        "org.springframework.dao.IncorrectResultSizeDataAccessException",
                    ] {
                        self.imports.insert(import);
                    }
                    self.w.source(SQL_HELPERS);
                }
                Helper::SqlCursors => {
                    self.imports.insert("java.util.List");
                    self.imports.insert("java.util.Iterator");
                    self.w.source(SQL_CURSORS);
                }
                Helper::Files => {
                    self.imports.insert("java.util.HashMap");
                    self.imports.insert("java.util.Map");
                    self.w.source(FILE_HELPERS);
                }
                Helper::GroupRaw => self.w.source(GROUP_RAW),
                Helper::GroupCompare => self.w.source(GROUP_COMPARE),
                Helper::GroupOverpunch => self.w.source(GROUP_OVERPUNCH),
                Helper::Records => {
                    self.imports.insert("java.math.BigDecimal");
                    self.imports.insert("java.math.RoundingMode");
                    self.w.source(RECORD_HELPERS);
                }
                Helper::FitPicture => {
                    self.imports.insert("java.math.BigDecimal");
                    self.w.open(
                        "private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {",
                    );
                    self.w
                        .line("BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));");
                    self.w.line("return signed ? kept : kept.abs();");
                    self.w.close("}");
                }
                Helper::NumVal => {
                    self.imports.insert("java.math.BigDecimal");
                    self.imports.insert("java.math.BigInteger");
                    self.imports.insert("java.util.Locale");
                    self.w.source(NUMVAL);
                }
                Helper::TestNumVal => self.w.source(TEST_NUMVAL),
                Helper::Rtl(op) => {
                    if let Some(text) = rtl::source(op) {
                        self.w.source(text);
                    }
                }
                Helper::FitInt => {
                    self.w.open(
                        "private static long fitInt(long value, int digits, boolean signed) {",
                    );
                    self.w
                        .line("long kept = value % (long) Math.pow(10, digits);");
                    self.w.line("return signed ? kept : Math.abs(kept);");
                    self.w.close("}");
                }
                Helper::FormatFloat => {
                    self.imports.insert("java.math.BigDecimal");
                    self.imports.insert("java.math.MathContext");
                    self.w
                        .open("private static String formatFloat(double value) {");
                    self.w.line(
                        "BigDecimal rounded = new BigDecimal(value).round(new MathContext(15));",
                    );
                    self.w
                        .line("return rounded.stripTrailingZeros().toPlainString();");
                    self.w.close("}");
                }
                Helper::FormatPicture => {
                    self.imports.insert("java.math.BigDecimal");
                    self.imports.insert("java.math.RoundingMode");
                    self.w.open(
                        "private static String fmtPic(BigDecimal value, int digits, int scale, boolean signed) {",
                    );
                    self.w.line("String text = value.abs().setScale(scale, RoundingMode.DOWN).unscaledValue().toString();");
                    self.w.line("int width = digits + scale;");
                    self.w
                        .line("text = \"0\".repeat(Math.max(0, width - text.length())) + text;");
                    self.w.line("text = text.substring(text.length() - width);");
                    self.w.open("if (scale > 0) {");
                    self.w
                        .line("text = text.substring(0, digits) + \".\" + text.substring(digits);");
                    self.w.close("}");
                    self.w.open("if (!signed) {");
                    self.w.line("return text;");
                    self.w.close("}");
                    self.w
                        .line("return (value.signum() < 0 ? \"-\" : \"+\") + text;");
                    self.w.close("}");
                }
            }
        }
    }

    fn type_name(&mut self, ty: &Type) -> String {
        match ty {
            Type::Object(class) if self.qualified => {
                format!("{}.{}", self.execution, self.names.class(*class))
            }
            Type::Object(class) => self.names.class(*class).to_string(),
            Type::Int => "int".into(),
            Type::Long => "long".into(),
            Type::Decimal(_) => {
                self.imports.insert("java.math.BigDecimal");
                "BigDecimal".into()
            }
            Type::Float => "double".into(),
            Type::Str => "String".into(),
            Type::Bool => "boolean".into(),
            Type::Array(inner, _) | Type::Dynamic(inner) => format!("{}[]", self.type_name(inner)),
            Type::Collection(found) => self.collection_type(found),
            Type::Opaque(_) | Type::Unknown => "Object".into(),
        }
    }

    fn default_value(&mut self, ty: &Type) -> String {
        match ty {
            Type::Object(class) if self.program.class(*class).record => {
                format!("new {}()", self.names.class(*class))
            }
            Type::Object(_) => "null".into(),
            Type::Int | Type::Long => "0".into(),
            Type::Decimal(_) => {
                self.imports.insert("java.math.BigDecimal");
                "BigDecimal.ZERO".into()
            }
            Type::Float => "0.0".into(),
            Type::Str => "\"\"".into(),
            Type::Bool => "false".into(),
            Type::Array(inner, size) => match self.program.record_class(inner) {
                Some(class) => {
                    self.imports.insert("java.util.stream.Stream");
                    let name = self.names.class(class);
                    format!("Stream.generate({name}::new).limit({size}).toArray({name}[]::new)")
                }
                None => self.array_creation(inner, &size.to_string()),
            },
            Type::Dynamic(inner) => self.new_array(inner, "0"),
            Type::Opaque(_) | Type::Collection(_) | Type::Unknown => "null".into(),
        }
    }

    fn new_array(&mut self, elem: &Type, len: &str) -> String {
        let fill = match elem {
            _ if len == "0" => None,
            Type::Str => Some("() -> \"\"".to_string()),
            Type::Decimal(_) => {
                self.imports.insert("java.math.BigDecimal");
                Some("() -> BigDecimal.ZERO".to_string())
            }
            Type::Object(class) if self.program.class(*class).record => {
                Some(format!("{}::new", self.names.class(*class)))
            }
            _ => None,
        };
        let name = self.type_name(elem);
        match fill {
            Some(supplier) => {
                self.imports.insert("java.util.stream.Stream");
                format!("Stream.generate({supplier}).limit({len}).toArray({name}[]::new)")
            }
            None => self.array_creation(elem, len),
        }
    }

    fn initializer(&mut self, var: &Var) -> String {
        match (&var.init, &var.ty) {
            (Some(_), Type::Array(..)) | (None, _) => self.default_value(&var.ty),
            (Some(init), ty) => self.coerce(init, ty, Round::Truncate).print(),
        }
    }

    fn element_fill(&mut self, var: &Var) -> Option<String> {
        let Type::Array(inner, _) = &var.ty else {
            return None;
        };
        match &var.init {
            Some(init) => Some(self.coerce(init, inner, Round::Truncate).print()),
            None if matches!(inner.as_ref(), Type::Str | Type::Decimal(_)) => {
                Some(self.default_value(inner))
            }
            None => None,
        }
    }

    fn members(&mut self, fragment: bool) {
        let program = self.program;
        super::write_notes(&mut self.w, "//", program);
        self.w.blank();
        for id in &program.globals {
            let var = program.var(*id);
            if var.kind != VarKind::Const {
                continue;
            }
            let ty = self.type_name(&var.ty);
            let value = self.initializer(var);
            self.w.line(format!(
                "private static final {ty} {} = {value};",
                self.names.var(*id)
            ));
        }
        self.w.blank();
        for (area, bytes) in program.storage.iter().enumerate() {
            let name = super::storage_name(area);
            let parts = bytes
                .chunks(2048)
                .map(|chunk| quote(&hex::encode(chunk), true))
                .collect::<Vec<_>>();
            self.w.line(format!(
                "private final byte[] {name} = _cobolMemory({});",
                parts.join(", ")
            ));
        }
        let mut fills = Vec::new();
        for id in &program.globals {
            let var = program.var(*id);
            if var.kind == VarKind::Const {
                continue;
            }
            let ty = self.type_name(&var.ty);
            let name = self.names.var(*id).to_string();
            let needs_value = var.init.is_some()
                || matches!(
                    var.ty,
                    Type::Decimal(_) | Type::Str | Type::Array(..) | Type::Dynamic(_)
                )
                || program.is_record(&var.ty);
            if needs_value {
                let value = self.initializer(var);
                self.w.line(format!("private {ty} {name} = {value};"));
            } else {
                self.w.line(format!("private {ty} {name};"));
            }
            if let Some(value) = self.element_fill(var) {
                fills.push(format!("Arrays.fill({name}, {value});"));
            }
        }
        if !fills.is_empty() {
            self.imports.insert("java.util.Arrays");
            self.w.blank();
            self.w.open("{");
            for fill in fills {
                self.w.line(fill);
            }
            self.w.close("}");
        }
        self.holders();
        if fragment {
            self.injected();
        }
        self.sql_state(fragment);
        if !fragment {
            self.execution_constructor();
        }
        if program.link.called() {
            self.w.blank();
            let module = program.link.module.clone().unwrap_or_default();
            let params = entry_parameters(program, |name, ty| {
                format!("{} {name}", ty.unwrap_or("Object"))
            });
            self.w.open(format!(
                "public void {}({}) {{",
                module.entry_name,
                params.join(", ")
            ));
            entry_bindings(&mut self.w, program, &self.names, "this.", ";");
            self.block(&program.entry, None);
            self.w.close("}");
        } else if program.kind == ProgramKind::Program {
            self.w.blank();
            if fragment {
                self.block(&program.entry, None);
            } else {
                self.w.open("void run(String... args) {");
                self.block(&program.entry, None);
                self.w.close("}");
            }
        }
        for (position, routine) in program.routines.iter().enumerate() {
            let id = RoutineId(position);
            if program.link.is_extern(id) || program.is_method(id) {
                continue;
            }
            self.w.blank();
            let returns = match &routine.returns {
                Some(ty) => self.type_name(ty),
                None => "void".into(),
            };
            let visibility = if routine.public { "public" } else { "private" };
            self.routine(id, &format!("{visibility} {returns}"));
        }
        for position in 0..program.classes.len() {
            self.w.blank();
            self.class(ClassId(position));
        }
    }

    fn routine(&mut self, id: RoutineId, head: &str) {
        let program = self.program;
        let routine = program.routine(id);
        let mut params = Vec::new();
        for param in &routine.params {
            let ty = self.type_name(&program.var(*param).ty);
            params.push(format!("{ty} {}", self.names.var(*param)));
        }
        self.w.open(format!(
            "{head} {}({}) {{",
            self.names.routine(id),
            params.join(", ")
        ));
        for local in &routine.locals {
            let var = program.var(*local);
            let ty = self.type_name(&var.ty);
            let value = self.initializer(var);
            self.w
                .line(format!("{ty} {} = {value};", self.names.var(*local)));
        }
        self.block(&routine.body, routine.returns.as_ref());
        if self.ctor {
            self.w.line("return this;");
        }
        self.w.close("}");
    }

    fn is_abstract_class(&self, class: ClassId) -> bool {
        let program = self.program;
        let chain = program.ancestors(class);
        let mut latest: Vec<(RoutineId, bool)> = Vec::new();
        for owner in chain {
            for id in &program.class(owner).methods {
                let Some(method) = program.method(*id) else {
                    continue;
                };
                if method.dispatch == Dispatch::Static {
                    continue;
                }
                let root = program.root_method(*id);
                match latest.iter_mut().find(|(known, _)| *known == root) {
                    Some(entry) => entry.1 = method.is_abstract,
                    None => latest.push((root, method.is_abstract)),
                }
            }
        }
        latest.iter().any(|(_, is_abstract)| *is_abstract)
    }

    fn visibility(vis: Visibility) -> &'static str {
        match vis {
            Visibility::Public => "public",
            _ => "protected",
        }
    }

    fn class(&mut self, class: ClassId) {
        let program = self.program;
        let info = program.class(class);
        let name = self.names.class(class).to_string();
        let modifier = if info.interface {
            "interface"
        } else if self.is_abstract_class(class) {
            "abstract class"
        } else {
            "class"
        };
        let extends = match info.base {
            Some(base) if program.class(base).interface && !info.interface => {
                format!(" implements {}", self.names.class(base))
            }
            Some(base) => format!(" extends {}", self.names.class(base)),
            None if info.exception => " extends RuntimeException".to_string(),
            None => String::new(),
        };
        self.w.open(format!("{modifier} {name}{extends} {{"));
        for (field, vis) in info.fields.iter().zip(&info.field_visibility) {
            let var = program.var(*field);
            let ty = self.type_name(&var.ty);
            let value = self.default_value(&var.ty);
            self.w.line(format!(
                "{} {ty} {} = {value};",
                Self::visibility(*vis),
                self.names.var(*field)
            ));
        }
        for id in &info.methods {
            let Some(method) = program.method(*id) else {
                continue;
            };
            self.w.blank();
            let routine = program.routine(*id);
            let root = program
                .method(program.root_method(*id))
                .map(|m| m.visibility);
            let vis = match (method.dispatch, root) {
                (Dispatch::Override, Some(root)) => Self::visibility(root),
                _ => Self::visibility(method.visibility),
            };
            if method.kind == MethodKind::Constructor {
                let head = format!("{vis} {name}");
                self.ctor = true;
                self.routine(*id, &head);
                self.ctor = false;
                continue;
            }
            let returns = match &routine.returns {
                Some(ty) => self.type_name(ty),
                None => "void".into(),
            };
            if method.is_abstract {
                let mut params = Vec::new();
                for param in &routine.params {
                    let ty = self.type_name(&program.var(*param).ty);
                    params.push(format!("{ty} {}", self.names.var(*param)));
                }
                let head = if info.interface {
                    returns
                } else {
                    format!("{vis} abstract {returns}")
                };
                self.w.line(format!(
                    "{head} {}({});",
                    self.names.routine(*id),
                    params.join(", ")
                ));
                continue;
            }
            if method.dispatch == Dispatch::Override {
                self.w.line("@Override");
            }
            let modifier = if method.dispatch == Dispatch::Static {
                "final "
            } else {
                ""
            };
            self.routine(*id, &format!("{vis} {modifier}{returns}"));
        }
        self.w.close("}");
    }

    fn holders(&mut self) {
        let link = &self.program.link;
        if !link.active() || link.holders.is_empty() {
            return;
        }
        self.w.blank();
        for holder in &link.holders {
            let name = self.names.var(holder.var).to_string();
            if holder.linkage {
                self.w.line(format!("private {} {name};", holder.type_name));
            } else {
                self.w.line(format!(
                    "private {} {name} = new {}();",
                    holder.type_name, holder.type_name
                ));
            }
        }
    }

    fn injected(&mut self) -> Vec<(String, String)> {
        let program = self.program;
        let mut params: Vec<(String, String)> = Vec::new();
        if program.link.active() && !program.link.deps.is_empty() {
            self.w.blank();
            for dep in &program.link.deps {
                self.w
                    .line(format!("private final {} {};", dep.class, dep.instance));
                params.push((dep.class.clone(), dep.instance.clone()));
            }
        }
        if has_sql(program) {
            self.imports
                .insert("org.springframework.jdbc.core.JdbcTemplate");
            self.w.blank();
            self.w.line("private final JdbcTemplate jdbcTemplate;");
            params.push(("JdbcTemplate".into(), "jdbcTemplate".into()));
        }
        params
    }

    fn sql_state(&mut self, fragment: bool) {
        let program = self.program;
        if !has_sql(program) {
            return;
        }
        self.helpers.insert(Helper::Sql);
        if !fragment {
            self.w.blank();
        }
        if has_cursor(program) {
            self.helpers.insert(Helper::SqlCursors);
            self.imports.insert("java.util.HashMap");
            self.imports.insert("java.util.Iterator");
            self.imports.insert("java.util.Map");
            self.w.line(
                "private final Map<String, Iterator<Object[]>> sqlCursors = new HashMap<>();",
            );
        }
        self.w
            .line("private SqlResult sqlResult = new SqlResult(0, \"00000\", null);");
    }

    fn shares_unit(&self) -> bool {
        self.program.link.active() && !self.program.link.deps.is_empty()
    }

    fn execution_constructor(&mut self) {
        if !self.shares_unit() {
            return;
        }
        self.w.blank();
        self.w
            .line(format!("private final {RUN_UNIT_TYPE} {RUN_UNIT};"));
        self.w.blank();
        self.w.open(format!(
            "private {}({RUN_UNIT_TYPE} {RUN_UNIT}) {{",
            self.execution
        ));
        self.w.line(format!("this.{RUN_UNIT} = {RUN_UNIT};"));
        self.w.close("}");
    }

    fn new_execution(&self, unit: &str) -> String {
        let unit = if self.shares_unit() { unit } else { "" };
        format!("new {}({unit})", self.execution)
    }

    fn facades(&mut self) -> Vec<Facade> {
        let program = self.program;
        let mut facades = Vec::new();
        if program.link.called() {
            facades.push(Facade {
                name: program
                    .link
                    .module
                    .as_ref()
                    .map(|module| module.entry_name.clone())
                    .unwrap_or_default(),
                params: program
                    .link
                    .entry_params
                    .iter()
                    .map(|param| {
                        let ty = program
                            .link
                            .holder(param.holder)
                            .map_or("Object", |holder| holder.type_name.as_str());
                        (ty.to_string(), param.name.clone())
                    })
                    .collect(),
                returns: None,
            });
        }
        if !is_library(program) {
            return facades;
        }
        self.qualified = true;
        for (position, routine) in program.routines.iter().enumerate() {
            let id = RoutineId(position);
            if !routine.public || program.link.is_extern(id) || program.is_method(id) {
                continue;
            }
            let params = routine
                .params
                .iter()
                .map(|param| {
                    let ty = self.type_name(&program.var(*param).ty);
                    (ty, self.names.var(*param).to_string())
                })
                .collect();
            let returns = routine.returns.as_ref().map(|ty| self.type_name(ty));
            facades.push(Facade {
                name: self.names.routine(id).to_string(),
                params,
                returns,
            });
        }
        self.qualified = false;
        facades
    }

    fn facade(&mut self, facade: &Facade, unit: bool, receiver: &str, lead: Option<&str>) {
        let mut params: Vec<String> = facade
            .params
            .iter()
            .map(|(ty, name)| format!("{ty} {name}"))
            .collect();
        if unit {
            params.insert(0, format!("{RUN_UNIT_TYPE} {RUN_UNIT}"));
        }
        let args: Vec<&str> = lead
            .into_iter()
            .chain(facade.params.iter().map(|(_, name)| name.as_str()))
            .collect();
        let result = if facade.returns.is_some() {
            "return "
        } else {
            ""
        };
        self.w.blank();
        self.w.open(format!(
            "public {} {}({}) {{",
            facade.returns.as_deref().unwrap_or("void"),
            facade.name,
            params.join(", ")
        ));
        self.w.line(format!(
            "{result}{receiver}{}({});",
            facade.name,
            args.join(", ")
        ));
        self.w.close("}");
    }

    fn service(&mut self) {
        let program = self.program;
        let params = self.injected();
        if !params.is_empty() {
            self.w.blank();
            let list: Vec<String> = params
                .iter()
                .map(|(class, name)| format!("{class} {name}"))
                .collect();
            self.w.open(format!(
                "public {}({}) {{",
                pascal(&program.name),
                list.join(", ")
            ));
            for (_, name) in &params {
                self.w.line(format!("this.{name} = {name};"));
            }
            self.w.close("}");
        }
        if !is_library(program) && !program.link.called() {
            let execution = self.new_execution(NEW_RUN_UNIT);
            self.w.blank();
            self.w.line("@Override");
            self.w.open("public void run(String... args) {");
            self.w.line(format!("{execution}.run(args);"));
            self.w.close("}");
            return;
        }
        let facades = self.facades();
        if !program.link.active() {
            let receiver = format!("{}.", self.new_execution(""));
            for facade in &facades {
                self.facade(facade, false, &receiver, None);
            }
            return;
        }
        let lookup = format!("execution({RUN_UNIT}).");
        for facade in &facades {
            self.facade(facade, false, "", Some(NEW_RUN_UNIT));
            self.facade(facade, true, &lookup, None);
        }
        let execution = self.new_execution(RUN_UNIT);
        let class = self.execution.clone();
        self.w.blank();
        self.w.open(format!(
            "private {class} execution({RUN_UNIT_TYPE} {RUN_UNIT}) {{"
        ));
        self.w.line(format!(
            "return ({class}) {RUN_UNIT}.computeIfAbsent(this, key -> {execution});"
        ));
        self.w.close("}");
    }

    fn storage_slice(view: StorageView) -> Code {
        call(
            "java.util.Arrays.copyOfRange",
            vec![
                atom(super::storage_name(view.area)),
                atom(view.offset.to_string()),
                atom((view.offset + view.width).to_string()),
            ],
        )
    }

    fn read_storage(&mut self, id: VarId) -> Code {
        let view = self.program.views[&id];
        let ty = self.program.var(id).ty.clone();
        storage_read(
            &STORAGE_API,
            view,
            Self::storage_slice(view),
            |number, _| match ty {
                Type::Decimal(scale) => {
                    self.imports.insert("java.math.BigDecimal");
                    call("new BigDecimal", vec![number, atom(scale.to_string())])
                }
                Type::Int => method(number, "intValue", vec![]),
                _ => method(number, "longValue", vec![]),
            },
        )
    }

    fn storage_scaled(value: Code, scale: u32) -> Code {
        let scaled = method(value, "movePointRight", vec![atom(scale.to_string())]);
        method(scaled, "toBigInteger", vec![])
    }

    fn write_storage(&mut self, view: StorageView, value: &Expr, round: Round) {
        let value = if let Some(picture) = view.picture {
            let value = self.coerce(value, &Type::Decimal(picture.scale), round);
            Self::storage_scaled(value, picture.scale)
        } else {
            self.as_text(value)
        };
        self.w.line(storage_line(&STORAGE_API, view, value, ";"));
    }

    fn sql(&mut self, sql: &Sql) {
        let (name, mut args) = sql_head(sql, true);
        for param in &sql.params {
            args.push(self.expr(param).print());
        }
        self.w
            .line(format!("sqlResult = {name}({});", args.join(", ")));
        let program = self.program;
        finish_sql(self, program, sql, &SqlSyntax::new(SQL_SYNTAX));
    }

    fn block(&mut self, body: &[Stmt], ret: Option<&Type>) {
        self.guarded(body, ret);
    }

    fn stmt(&mut self, stmt: &Stmt, ret: Option<&Type>) {
        let program = self.program;
        match stmt {
            Stmt::SetField {
                object,
                field,
                value,
                round,
            } => {
                let ty = program.var(*field).ty.clone();
                let target = prop(self.receiver(object), self.names.var(*field)).print();
                let value = self.coerce(value, &ty, *round).print();
                self.w.line(format!("{target} = {value};"));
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
                let target = index(self.expr(array), position).print();
                let value = self.coerce(value, &elem, *round).print();
                self.w.line(format!("{target} = {value};"));
            }
            Stmt::CallMethod {
                object,
                routine,
                args,
            } => {
                let codes = self.arguments(*routine, args);
                let code = method(
                    self.receiver(object),
                    self.names.routine(*routine).to_string(),
                    codes,
                );
                self.w.line(format!("{};", code.print()));
            }
            Stmt::CallSuper { routine, args } => {
                let codes = self.arguments(*routine, args);
                let code = method(
                    atom("super"),
                    self.names.routine(*routine).to_string(),
                    codes,
                );
                self.w.line(format!("{};", code.print()));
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
                if let Some(picture) = super::store_picture(program, place, value) {
                    let code = self
                        .fitted(value, &place.ty(program), *round, picture)
                        .print();
                    self.w.line(format!("{target} = {code};"));
                } else if let Some((op, rhs)) = compound_op(program, place, value, false) {
                    let rhs =
                        (*rhs != Expr::Int(1) || op == BinOp::Mul).then(|| self.expr(rhs).print());
                    self.w.line(compound_line(&target, op, rhs, ";"));
                } else {
                    let ty = place.ty(program);
                    let value = self.coerce(value, &ty, *round).print();
                    self.w.line(format!("{target} = {value};"));
                }
            }

            Stmt::Log { parts, newline } => {
                let line = self.log(parts, *newline);
                self.w.line(line);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => comun::if_chain(
                self,
                ret,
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
                    literal_labels(program, subject, arms, false)
                        && !switch_has_break(arms, default)
                });
                match subject {
                    Some(subject) if eligible => self.switch(subject, arms, default, ret),
                    _ => {
                        let chain = switch_to_if(subject.as_ref(), arms, default);
                        self.stmt(&chain, ret);
                    }
                }
            }
            Stmt::While { .. } | Stmt::DoUntil { .. } | Stmt::For { .. } | Stmt::Times { .. } => {
                braced_loop(self, program, stmt, ret, &LOOPS);
            }
            Stmt::Call { routine, args } => {
                let code = self.call(*routine, args).print();
                self.w.line(format!("{code};"));
            }
            Stmt::Return(None) if self.ctor => self.w.line("return this;"),
            Stmt::Return(None) => self.w.line("return;"),
            Stmt::Return(Some(value)) => {
                let code = match ret {
                    Some(ty) => self.coerce(value, ty, Round::Truncate),
                    None => self.expr(value),
                };
                self.w.line(format!("return {};", code.print()));
            }
            Stmt::Halt => self.w.line("System.exit(0);"),
            Stmt::Break | Stmt::Continue | Stmt::Todo(_) | Stmt::TodoAt(..) => {
                jump(self, stmt, ";", "//");
            }
            Stmt::Sql(sql) => self.sql(sql),
            Stmt::TryExcept { body, handlers } => self.try_except(body, handlers, ret),
            Stmt::TryFinally { body, finally } => self.try_finally(body, finally, ret),
            Stmt::Raise(value) => self.raise(value),
            Stmt::Reraise => self.reraise(),
            Stmt::Fail(text) => self.w.line(format!(
                "throw new UnsupportedOperationException({});",
                quote(text, true)
            )),
            Stmt::Eval(value) => {
                let code = self.expr(value).print();
                self.w.line(format!("{code};"));
            }
        }
    }

    fn looped(&mut self, body: &[Stmt], ret: Option<&Type>) {
        self.loops += 1;
        self.block(body, ret);
        self.loops -= 1;
    }

    fn switch(
        &mut self,
        subject: &Expr,
        arms: &[crate::engine::ir::Arm],
        default: &Option<Vec<Stmt>>,
        ret: Option<&Type>,
    ) {
        let subject = self.expr(subject).print();
        self.w.open(format!("switch ({subject}) {{"));
        for arm in arms {
            let labels: Vec<String> = arm
                .labels
                .iter()
                .map(|label| match label {
                    Label::Value(value) => self.expr(value).print(),
                    _ => String::new(),
                })
                .collect();
            self.case(&format!("case {}", labels.join(", ")), &arm.body, ret);
        }
        if let Some(default) = default
            && !default.is_empty()
        {
            self.case("default", default, ret);
        }
        self.w.close("}");
    }

    fn case(&mut self, head: &str, body: &[Stmt], ret: Option<&Type>) {
        if let [single @ (Stmt::Assign { .. } | Stmt::Log { .. } | Stmt::Call { .. })] = body {
            let start = self.w.len();
            self.stmt(single, ret);
            let lines = self.w.take_from(start);
            let text = lines.join(" ");
            self.w.line(format!("{head} -> {}", text.trim()));
            return;
        }
        self.w.open(format!("{head} -> {{"));
        self.block(body, ret);
        self.w.close("}");
    }

    fn log(&mut self, parts: &[Expr], newline: bool) -> String {
        let program = self.program;
        let pieces = log_pieces(program, parts);
        if !program.storage.is_empty() {
            let mut values = vec!["\"\"".to_string()];
            for piece in pieces {
                let value = match piece {
                    Piece::Text(text) => quote(&text, true),
                    Piece::Value(expr, Spec::Fixed(digits)) => self.fixed(expr, digits).print(),
                    Piece::Value(expr, _) => self.as_text(expr).print(),
                };
                values.push(value);
            }
            let text = values.join(" + ");
            return if newline {
                format!("_cobolPrint({text});")
            } else {
                format!("System.out.writeBytes(_cobolBytes({text}));")
            };
        }
        if program.display == DisplayMode::Stdout {
            let mut codes = pieces.into_iter().map(|piece| match piece {
                Piece::Text(text) => atom(quote(&text, true)),
                Piece::Value(expr, Spec::Fixed(digits)) => self.fixed(expr, digits),
                Piece::Value(expr, _) => self.as_text(expr),
            });
            let first = codes.next().unwrap_or_else(|| atom("\"\""));
            let text = codes.fold(first, |acc, next| bin("+", P_ADD, Assoc::Left, acc, next));
            let function = if newline { "println" } else { "print" };
            return format!("System.out.{function}({});", text.print());
        }
        let literal = pieces.iter().any(|piece| {
            matches!(piece, Piece::Text(text) if text.contains('\\') || text.contains("{}"))
        });
        let mut pattern = String::new();
        let mut args = Vec::new();
        for piece in &pieces {
            match piece {
                Piece::Text(text) if literal => {
                    pattern.push_str("{}");
                    args.push(quote(text, true));
                }
                Piece::Text(text) => pattern.push_str(text),
                Piece::Value(expr, spec) => {
                    pattern.push_str("{}");
                    let code = match spec {
                        Spec::Fixed(digits) => self.fixed(expr, *digits),
                        _ => self.expr(expr),
                    };
                    args.push(code.print());
                }
            }
        }
        let mut all = vec![quote(&pattern, true)];
        all.extend(args);
        format!("logger.info({});", all.join(", "))
    }

    fn fixed(&mut self, expr: &Expr, digits: u32) -> Code {
        let value = if self.ty(expr).is_integral() {
            un("(double) ", P_UNARY, self.expr(expr))
        } else {
            self.expr(expr)
        };
        let locale = self.locale();
        call(
            "String.format",
            vec![locale, atom(quote(&format!("%.{digits}f"), true)), value],
        )
    }

    fn locale(&mut self) -> Code {
        self.imports.insert("java.util.Locale");
        atom("Locale.ROOT")
    }

    fn call(&mut self, routine: RoutineId, args: &[Expr]) -> Code {
        let mut codes = self.arguments(routine, args);
        if self.shares_unit() && self.program.link.is_extern(routine) {
            codes.insert(0, atom(RUN_UNIT));
        }
        call(self.names.routine(routine).to_string(), codes)
    }

    fn arguments(&mut self, routine: RoutineId, args: &[Expr]) -> Vec<Code> {
        lowered_args!(self, routine, args, code => method(code, "copy", vec![]))
    }

    fn fitted(&mut self, value: &Expr, ty: &Type, round: Round, picture: Picture) -> Code {
        let width = picture.digits;
        let args = |code: Code| {
            vec![
                code,
                atom(width.to_string()),
                atom(picture.signed.to_string()),
            ]
        };
        if !ty.is_integral() {
            self.helpers.insert(Helper::FitPicture);
            let code = self.coerce(value, ty, round);
            return call("fitPic", args(code));
        }
        self.helpers.insert(Helper::FitInt);
        let mut code = self.coerce(value, &Type::Long, round);
        if self.ty(value).is_integral() && super::may_exceed(self.program, value, 2.0e9) {
            code = exact_long(code);
        }
        let code = call("fitInt", args(code));
        if *ty == Type::Int {
            un("(int) ", P_UNARY, code)
        } else {
            code
        }
    }

    fn big(&mut self, text: &str) -> Code {
        self.imports.insert("java.math.BigDecimal");
        match text {
            "0" => atom("BigDecimal.ZERO"),
            "1" => atom("BigDecimal.ONE"),
            "10" => atom("BigDecimal.TEN"),
            _ => call("new BigDecimal", vec![atom(quote(text, true))]),
        }
    }

    fn dec(&mut self, expr: &Expr) -> Code {
        self.imports.insert("java.math.BigDecimal");
        match self.ty(expr) {
            Type::Decimal(_) => self.expr(expr),
            Type::Int | Type::Long => match expr {
                Expr::Int(value) => match value {
                    0 | 1 | 10 => self.big(&value.to_string()),
                    _ => call("BigDecimal.valueOf", vec![self.expr(expr)]),
                },
                _ => call("BigDecimal.valueOf", vec![self.expr(expr)]),
            },
            Type::Float => match expr {
                Expr::Real(text) => self.big(text),
                _ => match super::constant_literal(self.program, expr) {
                    Some(text) => self.big(&text),
                    None => call("BigDecimal.valueOf", vec![self.expr(expr)]),
                },
            },
            Type::Str => call(
                "new BigDecimal",
                vec![method(self.expr(expr), "trim", vec![])],
            ),
            _ => self.expr(expr),
        }
    }

    fn rounding(&mut self, round: Round) -> Code {
        self.imports.insert("java.math.RoundingMode");
        atom(match round {
            Round::HalfUp => "RoundingMode.HALF_UP",
            Round::Truncate => "RoundingMode.DOWN",
        })
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        let from = self.ty(expr);
        match to {
            Type::Decimal(scale) => {
                let code = self.dec(expr);
                let from_scale = match from {
                    Type::Decimal(value) => value,
                    Type::Float | Type::Str => UNBOUNDED_SCALE,
                    _ => 0,
                };
                if from_scale > *scale {
                    let mode = self.rounding(round);
                    method(code, "setScale", vec![atom(scale.to_string()), mode])
                } else {
                    code
                }
            }
            Type::Int | Type::Long => {
                let int = *to == Type::Int;
                match from {
                    Type::Decimal(_) => {
                        let mut code = self.expr(expr);
                        if round == Round::HalfUp {
                            let mode = self.rounding(round);
                            code = method(code, "setScale", vec![atom("0"), mode]);
                        }
                        method(code, if int { "intValue" } else { "longValue" }, vec![])
                    }
                    Type::Float => {
                        let inner = if round == Round::HalfUp {
                            call("Math.round", vec![self.expr(expr)])
                        } else {
                            self.expr(expr)
                        };
                        un(if int { "(int) " } else { "(long) " }, P_UNARY, inner)
                    }
                    Type::Long if int => un("(int) ", P_UNARY, self.expr(expr)),
                    Type::Str => call(
                        if int {
                            "Integer.parseInt"
                        } else {
                            "Long.parseLong"
                        },
                        vec![method(self.expr(expr), "trim", vec![])],
                    ),
                    _ => self.expr(expr),
                }
            }
            Type::Float => match from {
                Type::Decimal(_) => method(self.expr(expr), "doubleValue", vec![]),
                Type::Str => call(
                    "Double.parseDouble",
                    vec![method(self.expr(expr), "trim", vec![])],
                ),
                _ => self.expr(expr),
            },
            Type::Str => self.as_text(expr),
            _ => self.expr(expr),
        }
    }

    fn receiver(&mut self, object: &Expr) -> Code {
        self.expr(object)
    }

    fn as_text(&mut self, expr: &Expr) -> Code {
        match self.ty(expr) {
            Type::Str => self.expr(expr),
            Type::Decimal(_) => method(self.expr(expr), "toPlainString", vec![]),
            Type::Float => {
                self.helpers.insert(Helper::FormatFloat);
                call("formatFloat", vec![self.expr(expr)])
            }
            _ => call("String.valueOf", vec![self.expr(expr)]),
        }
    }

    fn expr(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::SelfRef(_) => atom("this"),
            Expr::Caught(class) => atom(self.caught_expr(*class)),
            Expr::Nil => atom("null"),
            Expr::Field(object, field) => prop(self.receiver(object), self.names.var(*field)),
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
                let Some(ctor) = ctor else {
                    return created;
                };
                let codes = self.arguments(*ctor, args);
                let initialized = method(created, self.names.routine(*ctor).to_string(), codes);
                let owner = self.program.method(*ctor).map(|method| method.class);
                if owner == Some(*class) {
                    initialized
                } else {
                    Code::Paren(Box::new(call(
                        format!("({})", self.names.class(*class)),
                        vec![initialized],
                    )))
                }
            }
            Expr::Method {
                object,
                routine,
                args,
            } => {
                let codes = self.arguments(*routine, args);
                method(
                    self.receiver(object),
                    self.names.routine(*routine).to_string(),
                    codes,
                )
            }
            Expr::Super { routine, args } => {
                let codes = self.arguments(*routine, args);
                method(
                    atom("super"),
                    self.names.routine(*routine).to_string(),
                    codes,
                )
            }
            Expr::Int(value) => {
                if i32::try_from(*value).is_ok() {
                    atom(value.to_string())
                } else {
                    atom(format!("{value}L"))
                }
            }
            Expr::Dec(text) => self.big(text),
            Expr::Real(text) => atom(text.clone()),
            Expr::Str(text) => atom(quote(text, true)),
            Expr::Bool(value) => atom(value.to_string()),
            Expr::Var(id) if self.program.views.contains_key(id) => self.read_storage(*id),
            Expr::Var(id) => atom(self.names.var(*id)),
            Expr::Index(id, idx) => self.element(*id, idx),
            Expr::Unary(UnOp::Neg, inner) => {
                if matches!(self.ty(inner), Type::Decimal(_)) {
                    method(self.expr(inner), "negate", vec![])
                } else {
                    un("-", P_UNARY, self.expr(inner))
                }
            }
            Expr::Unary(UnOp::Not, inner) => un("!", P_UNARY, self.expr(inner)),
            Expr::Unary(UnOp::BitNot, inner) => un("~", P_UNARY, self.expr(inner)),
            Expr::Binary(op, left, right) => self.binary(*op, left, right, expr),
            Expr::Call(id, args) => self.call(*id, args),
            Expr::Builtin(builtin, args) => self.builtin(*builtin, args),
            Expr::Format(parts) => self.format(parts),
        }
    }

    fn binary(&mut self, op: BinOp, left: &Expr, right: &Expr, whole: &Expr) -> Code {
        let lt = self.ty(left);
        let rt = self.ty(right);
        if op.is_comparison() {
            let (symbol, prec) = comparison(op);
            if matches!(lt, Type::Decimal(_)) || matches!(rt, Type::Decimal(_)) {
                let compared = method(self.dec(left), "compareTo", vec![self.dec(right)]);
                return bin(symbol, prec, Assoc::None, compared, atom("0"));
            }
            if lt == Type::Str || rt == Type::Str {
                if matches!(op, BinOp::Eq | BinOp::Ne) {
                    let (receiver, argument) = if matches!(right, Expr::Str(_)) {
                        (right, left)
                    } else {
                        (left, right)
                    };
                    let receiver = self.as_text(receiver);
                    let argument = self.as_text(argument);
                    let equals = method(receiver, "equals", vec![argument]);
                    return if op == BinOp::Eq {
                        equals
                    } else {
                        un("!", P_UNARY, equals)
                    };
                }
                let left = self.as_text(left);
                let right = self.as_text(right);
                let compared = method(left, "compareTo", vec![right]);
                return bin(symbol, prec, Assoc::None, compared, atom("0"));
            }
            let left = self.expr(left);
            let right = self.expr(right);
            return bin(symbol, prec, Assoc::None, left, right);
        }
        match op {
            BinOp::And => {
                let (l, r) = (self.expr(left), self.expr(right));
                return bin("&&", P_AND, Assoc::Left, l, r);
            }
            BinOp::Or => {
                let (l, r) = (self.expr(left), self.expr(right));
                return bin("||", P_OR, Assoc::Left, l, r);
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor | BinOp::Shl | BinOp::Shr => {
                let (symbol, prec) = match op {
                    BinOp::BitAnd => ("&", P_BAND),
                    BinOp::BitOr => ("|", P_BOR),
                    BinOp::BitXor => ("^", P_BXOR),
                    BinOp::Shl => ("<<", P_SHIFT),
                    _ => (">>>", P_SHIFT),
                };
                let (l, r) = (self.expr(left), self.expr(right));
                return bin(symbol, prec, Assoc::Left, l, r);
            }
            _ => {}
        }
        let result = self.ty(whole);
        if result == Type::Str {
            let (l, r) = (self.expr(left), self.expr(right));
            return bin("+", P_ADD, Assoc::Left, l, r);
        }
        if matches!(result, Type::Decimal(_)) {
            return self.decimal_binary(op, left, right);
        }
        match op {
            BinOp::Pow => {
                let (l, r) = (self.expr(left), self.expr(right));
                call("Math.pow", vec![l, r])
            }
            BinOp::Div if lt.is_integral() && rt.is_integral() => {
                let l = un("(double) ", P_UNARY, self.expr(left));
                let r = self.expr(right);
                bin("/", P_MUL, Assoc::Left, l, r)
            }
            BinOp::IntDiv if !(lt.is_integral() && rt.is_integral()) => {
                let l = self.expr(left);
                let r = self.expr(right);
                un("(long) ", P_UNARY, bin("/", P_MUL, Assoc::Left, l, r))
            }
            _ => {
                let (symbol, prec) = match op {
                    BinOp::Add => ("+", P_ADD),
                    BinOp::Sub => ("-", P_ADD),
                    BinOp::Mul => ("*", P_MUL),
                    BinOp::Mod => ("%", P_MUL),
                    _ => ("/", P_MUL),
                };
                let (l, r) = (self.expr(left), self.expr(right));
                bin(symbol, prec, Assoc::Left, l, r)
            }
        }
    }

    fn decimal_binary(&mut self, op: BinOp, left: &Expr, right: &Expr) -> Code {
        let l = self.dec(left);
        match op {
            BinOp::Pow => {
                if let Expr::Int(exponent) = right
                    && *exponent >= 0
                {
                    return method(l, "pow", vec![atom(exponent.to_string())]);
                }
                let base = method(l, "doubleValue", vec![]);
                let exponent = self.coerce(right, &Type::Float, Round::Truncate);
                call(
                    "BigDecimal.valueOf",
                    vec![call("Math.pow", vec![base, exponent])],
                )
            }
            BinOp::Div => {
                self.imports.insert("java.math.RoundingMode");
                let scale = super::division_scale(
                    super::exact_scale(self.program, left),
                    super::exact_scale(self.program, right),
                );
                let r = self.dec(right);
                method(
                    l,
                    "divide",
                    vec![r, atom(scale.to_string()), atom("RoundingMode.DOWN")],
                )
            }
            _ => {
                let name = match op {
                    BinOp::Add => "add",
                    BinOp::Sub => "subtract",
                    BinOp::Mul => "multiply",
                    BinOp::Mod => "remainder",
                    _ => "divideToIntegralValue",
                };
                let r = self.dec(right);
                method(l, name, vec![r])
            }
        }
    }

    fn extreme(&mut self, builtin: Builtin, args: &[Expr]) -> Code {
        let ty = Expr::Builtin(builtin, args.to_vec()).ty(self.program);
        let name = if builtin == Builtin::Max {
            "max"
        } else {
            "min"
        };
        let mut codes: Vec<Code> = args
            .iter()
            .map(|arg| self.coerce(arg, &ty, Round::Truncate))
            .collect();
        let mut code = codes.remove(0);
        for next in codes {
            code = match ty {
                Type::Decimal(_) => method(code, name, vec![next]),
                _ => call(format!("Math.{name}"), vec![code, next]),
            };
        }
        code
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
            self.imports.insert("java.time.ZonedDateTime");
            self.imports.insert("java.time.format.DateTimeFormatter");
            let pattern = call(
                "DateTimeFormatter.ofPattern",
                vec![atom(quote("yyyyMMddHHmmssSSxx", true))],
            );
            return method(call("ZonedDateTime.now", vec![]), "format", vec![pattern]);
        }
        if let Builtin::Rtl(op) = builtin {
            return super::comun::rtl_call(self, &rtl::STYLE, op, args);
        }
        let Some(first) = args.first() else {
            return atom("null");
        };
        match builtin {
            Builtin::CurrentDate | Builtin::ReadLine | Builtin::Rtl(_) | Builtin::Collection(_) => {
                atom("null")
            }
            Builtin::Max | Builtin::Min => self.extreme(builtin, args),
            Builtin::TrimStart => method(self.expr(first), "stripLeading", vec![]),
            Builtin::TrimEnd => method(self.expr(first), "stripTrailing", vec![]),
            Builtin::Reverse => {
                let builder = call("new StringBuilder", vec![self.expr(first)]);
                method(method(builder, "reverse", vec![]), "toString", vec![])
            }
            Builtin::Ord if !self.program.storage.is_empty() => {
                storage_ord(self, first, P_ADD, "_cobolBytes", |byte| {
                    call("Byte.toUnsignedInt", vec![byte])
                })
            }
            Builtin::Char if !self.program.storage.is_empty() => {
                storage_chr(self, &STORAGE_API, first, P_ADD, |code| {
                    atom(format!("new byte[] {{ (byte) ({code}) }}"))
                })
            }
            Builtin::Ord => {
                let code = method(self.expr(first), "charAt", vec![atom("0")]);
                bin("+", P_ADD, Assoc::Left, code, atom("1"))
            }
            Builtin::Char => {
                let code = self.coerce(first, &Type::Int, Round::Truncate);
                let code = bin("-", P_ADD, Assoc::Left, code, atom("1"));
                call("String.valueOf", vec![un("(char) ", P_UNARY, code)])
            }
            Builtin::Floor => match self.ty(first) {
                Type::Decimal(_) => {
                    self.imports.insert("java.math.RoundingMode");
                    let floored = method(
                        self.expr(first),
                        "setScale",
                        vec![atom("0"), atom("RoundingMode.FLOOR")],
                    );
                    method(floored, "intValue", vec![])
                }
                Type::Float => un(
                    "(int) ",
                    P_UNARY,
                    call("Math.floor", vec![self.expr(first)]),
                ),
                _ => self.expr(first),
            },
            Builtin::ToStr => self.as_text(first),
            Builtin::ToInt => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::ToFloat => self.coerce(first, &Type::Float, Round::Truncate),
            Builtin::NumVal => {
                self.helpers.insert(Helper::NumVal);
                call("numval", vec![self.expr(first)])
            }
            Builtin::TestNumVal => {
                self.helpers.insert(Helper::TestNumVal);
                call("testNumval", vec![self.expr(first)])
            }
            Builtin::Fixed(digits) => self.fixed(first, digits),
            Builtin::Length => method(self.expr(first), "length", vec![]),
            Builtin::ArrayLength => prop(self.expr(first), "length"),
            Builtin::Upper => method(self.expr(first), "toUpperCase", vec![]),
            Builtin::Lower => method(self.expr(first), "toLowerCase", vec![]),
            Builtin::Trim => method(self.expr(first), "trim", vec![]),
            Builtin::Abs => match self.ty(first) {
                Type::Decimal(_) => method(self.expr(first), "abs", vec![]),
                _ => call("Math.abs", vec![self.expr(first)]),
            },
            Builtin::Round => match self.ty(first) {
                Type::Decimal(_) => {
                    self.imports.insert("java.math.RoundingMode");
                    let rounded = method(
                        self.expr(first),
                        "setScale",
                        vec![atom("0"), atom("RoundingMode.HALF_EVEN")],
                    );
                    method(rounded, "intValue", vec![])
                }
                Type::Float => un("(int) ", P_UNARY, call("Math.rint", vec![self.expr(first)])),
                _ => self.expr(first),
            },
            Builtin::Trunc => self.coerce(first, &Type::Int, Round::Truncate),
            Builtin::Sqrt => call(
                "Math.sqrt",
                vec![self.coerce(first, &Type::Float, Round::Truncate)],
            ),
            Builtin::Substr | Builtin::RecordSlice => {
                let program = self.program;
                substring(self, program, args, |text, begin, end| {
                    method(text, "substring", vec![begin, end])
                })
            }
            Builtin::Pos => position(self, args, P_ADD, |haystack, needle| {
                method(haystack, "indexOf", vec![needle])
            }),
            Builtin::IsNumeric => method(
                self.as_text(first),
                "matches",
                vec![atom(quote("\\d+", true))],
            ),
            Builtin::Picture(picture) => {
                self.helpers.insert(Helper::FormatPicture);
                let value = self.dec(first);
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
                self.helpers.insert(Helper::Files);
                let codes = vec![
                    self.expr(first),
                    self.as_text(&args[1]),
                    atom(quote(mode.letter(), true)),
                    self.expr(&args[2]),
                    self.expr(&args[3]),
                    atom(format.fixed_width().to_string()),
                ];
                call("fileOpen", codes)
            }
            Builtin::FileClose | Builtin::FileRecord => {
                self.helpers.insert(Helper::Files);
                let codes = args.iter().map(|arg| self.expr(arg)).collect();
                let name = if builtin == Builtin::FileClose {
                    "fileClose"
                } else {
                    "fileRecord"
                };
                call(name, codes)
            }
            Builtin::FileRead => {
                self.helpers.insert(Helper::Files);
                let codes = vec![
                    self.expr(first),
                    self.coerce(&args[1], &Type::Int, Round::Truncate),
                    self.expr(&args[2]),
                    self.expr(&args[3]),
                ];
                call("fileRead", codes)
            }
            Builtin::FileWrite => {
                self.helpers.insert(Helper::Files);
                let codes = vec![
                    self.expr(first),
                    self.as_text(&args[1]),
                    self.coerce(&args[2], &Type::Int, Round::Truncate),
                    self.coerce(&args[3], &Type::Int, Round::Truncate),
                    self.expr(&args[4]),
                ];
                call("fileWrite", codes)
            }
            Builtin::GroupRaw | Builtin::GroupCompare | Builtin::GroupOverpunch(_) => {
                group_builtin(self, builtin, args)
            }
            Builtin::RecordNum(picture) => {
                self.helpers.insert(Helper::Records);
                let text = self.expr(first);
                call("recNum", vec![text, atom(picture.scale.to_string())])
            }
            Builtin::StorageDisplay | Builtin::StorageNumeric => {
                storage_builtin(&STORAGE_API, self.program, builtin, first)
            }
            Builtin::RecordDigits(picture) => {
                self.helpers.insert(Helper::Records);
                let value = self.dec(first);
                call(
                    "recDigits",
                    vec![
                        value,
                        atom(picture.scale.to_string()),
                        atom((picture.digits + picture.scale).to_string()),
                        atom(picture.signed.to_string()),
                    ],
                )
            }
            Builtin::Pad(width) => {
                let locale = self.locale();
                call(
                    "String.format",
                    vec![
                        locale,
                        atom(quote(&format!("%-{width}.{width}s"), true)),
                        self.expr(first),
                    ],
                )
            }
        }
    }

    fn format(&mut self, parts: &[Part]) -> Code {
        let mut pattern = String::new();
        let mut args = vec![];
        for part in parts {
            match part {
                Part::Text(text) => pattern.push_str(&text.replace('%', "%%")),
                Part::Value(expr, spec) => {
                    let ty = self.ty(expr);
                    match spec {
                        Spec::Int if ty.is_integral() => {
                            pattern.push_str("%d");
                            args.push(self.expr(expr));
                        }
                        Spec::Fixed(digits) => {
                            pattern.push_str(&format!("%.{digits}f"));
                            let value = if ty.is_integral() {
                                un("(double) ", P_UNARY, self.expr(expr))
                            } else {
                                self.expr(expr)
                            };
                            args.push(value);
                        }
                        _ => {
                            pattern.push_str("%s");
                            args.push(self.expr(expr));
                        }
                    }
                }
            }
        }
        let mut all = vec![self.locale(), atom(quote(&pattern, true))];
        all.extend(args);
        call("String.format", all)
    }
}

fn comparison(op: BinOp) -> (&'static str, u8) {
    match op {
        BinOp::Eq => ("==", P_EQ),
        BinOp::Ne => ("!=", P_EQ),
        BinOp::Lt => ("<", P_REL),
        BinOp::Le => ("<=", P_REL),
        BinOp::Gt => (">", P_REL),
        _ => (">=", P_REL),
    }
}

fn execution_class(program: &Program) -> String {
    let taken: BTreeSet<&str> = program
        .link
        .holders
        .iter()
        .map(|holder| holder.type_name.as_str())
        .chain(program.link.deps.iter().map(|dep| dep.class.as_str()))
        .collect();
    let own = pascal(&program.name);
    let mut name = "Execution".to_string();
    while name == own || taken.contains(name.as_str()) {
        name.push_str("State");
    }
    name
}

pub fn record(program: &Program, def: &crate::engine::ir::RecordDef) -> String {
    let names = assign_names(
        program,
        &Style {
            snake: false,
            reserved: reserved(),
            entry: "run",
            public_pascal: false,
        },
    );
    let mut generator = Java {
        program,
        names,
        imports: BTreeSet::new(),
        helpers: BTreeSet::new(),
        collections: BTreeSet::new(),
        w: Writer::new("    "),
        loops: 0,
        ctor: false,
        qualified: false,
        execution: String::new(),
        caught: Vec::new(),
    };
    let class = &def.type_name;
    generator.w.indent();
    let mut fills = Vec::new();
    let mut copies = Vec::new();
    for id in &def.fields {
        let var = program.var(*id);
        let ty = generator.type_name(&var.ty);
        let name = generator.names.var(*id).to_string();
        let needs_value =
            var.init.is_some() || matches!(var.ty, Type::Decimal(_) | Type::Str | Type::Array(..));
        if needs_value {
            let value = generator.initializer(var);
            generator.w.line(format!("public {ty} {name} = {value};"));
        } else {
            generator.w.line(format!("public {ty} {name};"));
        }
        if let Type::Array(..) = &var.ty {
            if let Some(value) = generator.element_fill(var) {
                fills.push(format!("Arrays.fill({name}, {value});"));
            }
            copies.push(format!("copy.{name} = {name}.clone();"));
        } else {
            copies.push(format!("copy.{name} = {name};"));
        }
    }
    generator.w.blank();
    generator.w.open(format!("public {class}() {{"));
    if !fills.is_empty() {
        generator.imports.insert("java.util.Arrays");
    }
    for fill in fills {
        generator.w.line(fill);
    }
    generator.w.close("}");
    generator.w.blank();
    generator.w.open(format!("public {class} copy() {{"));
    generator.w.line(format!("{class} copy = new {class}();"));
    for line in copies {
        generator.w.line(line);
    }
    generator.w.line("return copy;");
    generator.w.close("}");
    let Java { imports, w, .. } = generator;
    let body = w.finish();
    let mut out = format!("package {};\n\n", def.package);
    if !imports.is_empty() {
        for import in &imports {
            out.push_str(&format!("import {import};\n"));
        }
        out.push('\n');
    }
    out.push_str(&format!("public class {class} {{\n\n"));
    out.push_str(&body);
    out.push_str("}\n");
    out
}

fn exact_long(code: Code) -> Code {
    match code {
        Code::Bin {
            op, left, right, ..
        } if matches!(op, "+" | "-" | "*") => {
            let name = match op {
                "+" => "Math.addExact",
                "-" => "Math.subtractExact",
                _ => "Math.multiplyExact",
            };
            call(name, vec![exact_long(*left), exact_long(*right)])
        }
        Code::Paren(inner) => exact_long(*inner),
        Code::Atom(text) if text.chars().all(|ch| ch.is_ascii_digit()) => atom(format!("{text}L")),
        Code::Atom(_) | Code::Index(..) | Code::Prop(..) => un("(long) ", P_UNARY, code),
        other => other,
    }
}

const SQL_SYNTAX: [&str; 12] = [
    "sqlResult.row()",
    "sqlResult.code()",
    "sqlResult.state()",
    "if (sqlResult.code() == 0) {",
    "if ({value} == null) {",
    "} else {",
    ";",
    "}",
    "sqlDecimal({value}, {scale})",
    "sqlInt({value})",
    "sqlLong({value})",
    "sqlText({value}, {width})",
];
