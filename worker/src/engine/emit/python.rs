use std::collections::BTreeSet;

use super::code::{Assoc, Code, atom, bin, call, index, method, prop, un};
use super::comun::{
    Lowered, Sink, StorageApi, entry_bindings, finish_sql, flag_title, jump, position,
    storage_builtin, storage_chr, storage_line, storage_ord, storage_read, substring,
};
use super::{
    Names, Piece, SqlSyntax, Style, Writer, assign_names, assigned_globals, compound_op,
    concat_parts, decimal_unit, division_scale, exact_scale, format_pieces, global_lines,
    has_literal_text, holder_lines, is_library, literal_labels, log_pieces, quote, sql_arguments,
    sql_verb, store_picture, switch_to_if, write_globals, write_holders,
};
use crate::engine::ir::{
    BinOp, Builtin, Expr, Label, MethodKind, Place, Program, ProgramKind, Round, Spec, Sql, Stmt,
    StorageView, Type, UnOp, Var, VarId, has_cursor, has_sql, walk_stmts,
};
use crate::engine::rtl::Rtl;
use crate::engine::transform::fold;
use crate::model::{DisplayMode, SourceLanguage};

mod colecciones;
mod rtl;

emitter_sources!(
    "python",
    &["def "],
    &["imports.insert(\"", "decimals.insert(\""],
    '.'
);

mod excepciones;

const RESERVED: &str = "
    db sql_result sql_cursors SqlResult False None True and as assert async await break
    class continue def del elif else except finally for from global if import in is lambda
    nonlocal not or pass raise return try while with yield match case type print input len
    str int float list dict set sum min max abs round format range id object bool open map
    filter logger logging sys math datetime uuid Decimal main ROUND_DOWN ROUND_HALF_UP os cob_files file_path
    file_status file_open file_close file_read file_record file_write rec_num rec_digits group_overpunch group_compare
";

const P_OR: u8 = 1;
const P_AND: u8 = 2;
const P_NOT: u8 = 3;
const P_CMP: u8 = 4;
const P_BOR: u8 = 5;
const P_BXOR: u8 = 6;
const P_BAND: u8 = 7;
const P_ADD: u8 = 9;
const P_MUL: u8 = 10;
const P_UNARY: u8 = 11;
const P_POW: u8 = 12;

const GROUP_OVERPUNCH: &str = r#"def group_overpunch(value, leading):
    chars = list(value)
    source, target = (-1, 0) if leading else (0, -1)
    sign, digit = chars[source], chars[target]
    if "p" <= sign <= "y" and "0" <= digit <= "9":
        chars[source] = chr(ord(sign) - ord("p") + ord("0"))
        chars[target] = chr(ord(digit) - ord("0") + ord("p"))
        return "".join(chars)
    return value"#;

const GROUP_COMPARE: &str = r#"def group_compare(left, right):
    a = left.encode()
    b = right.encode()
    width = max(len(a), len(b))
    a = a.ljust(width, b" ")
    b = b.ljust(width, b" ")
    return (a > b) - (a < b)"#;

struct Python<'a> {
    program: &'a Program,
    names: Names,
    w: Writer,
    imports: BTreeSet<&'static str>,
    decimals: BTreeSet<&'static str>,
    format_pic: bool,
    dec_div: bool,
    fit_pic: bool,
    current_date: bool,
    numval: bool,
    test_numval: bool,
    precision: u32,
    in_ctor: bool,
    sql: bool,
    cursors: bool,
    files: bool,
    records: bool,
    group_compare: bool,
    group_overpunch: bool,
    rtl: BTreeSet<Rtl>,
    collections: BTreeSet<crate::engine::colecciones::Kind>,
    int_div: bool,
    bits: bool,
    caught: Vec<String>,
}

fn precision(program: &Program) -> u32 {
    let mut scale = 0;
    let mut visit = |stmts: &[Stmt]| {
        walk_stmts(stmts, &mut |stmt| {
            for expr in stmt.exprs() {
                expr.walk(&mut |inner| {
                    if matches!(inner.ty(program), Type::Decimal(_)) {
                        scale = scale.max(exact_scale(program, inner));
                    }
                });
            }
        });
    };
    visit(&program.entry);
    for routine in &program.routines {
        visit(&routine.body);
    }
    scale + 40
}

fn exact_arithmetic(program: &Program, body: &[Stmt]) -> bool {
    let mut found = false;
    walk_stmts(body, &mut |stmt| {
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| {
                if matches!(
                    inner,
                    Expr::Binary(BinOp::Mul | BinOp::Div | BinOp::Pow, ..)
                ) && matches!(inner.ty(program), Type::Decimal(_))
                {
                    found = true;
                }
            });
        }
    });
    found
}

fn decimal_import(header: &mut String, decimals: BTreeSet<&str>) {
    if !decimals.is_empty() {
        let mut list: Vec<&str> = decimals.into_iter().collect();
        list.sort_by_key(|name| {
            let kind = if name.chars().all(|ch| !ch.is_ascii_lowercase()) {
                0
            } else if name.starts_with(|ch: char| ch.is_ascii_uppercase()) {
                1
            } else {
                2
            };
            (kind, *name)
        });
        header.push_str(&format!("from decimal import {}\n", list.join(", ")));
    }
}

pub fn generate(program: &Program, fragment: bool) -> String {
    let mut generator = Python::new(program, has_sql(program), has_cursor(program));
    generator.module(fragment);
    generator.helpers();
    let library = is_library(program) || program.link.called();
    if !fragment && !library {
        generator.w.blanks(2);
        generator.w.open("if __name__ == \"__main__\":");
        generator
            .w
            .line("logging.basicConfig(level=logging.INFO, format=\"%(message)s\")");
        generator.w.line("main()");
        generator.w.dedent();
    }
    let Python {
        w,
        mut imports,
        decimals,
        ..
    } = generator;
    let body = w.finish();
    let mut header = String::new();
    if !fragment {
        imports.insert("logging");
    }
    for import in &imports {
        header.push_str(&format!("import {import}\n"));
    }
    decimal_import(&mut header, decimals);
    let mut linked = BTreeSet::new();
    for dep in &program.link.deps {
        linked.insert(format!("from {} import {}\n", dep.import, dep.instance));
    }
    for holder in &program.link.holders {
        linked.insert(format!(
            "from {} import {}\n",
            holder.import, holder.type_name
        ));
    }
    if !linked.is_empty() {
        header.push('\n');
        for line in linked {
            header.push_str(&line);
        }
    }
    if !fragment {
        header.push_str("\nlogger = logging.getLogger(__name__)\n");
    }
    if header.is_empty() {
        return body;
    }
    let body = body.trim_start_matches('\n');
    if body.trim().is_empty() {
        return header;
    }
    let separator = if body.starts_with("def ") {
        "\n\n"
    } else {
        "\n"
    };
    format!("{header}{separator}{body}")
}

impl<'a> Python<'a> {
    fn new(program: &'a Program, sql: bool, cursors: bool) -> Self {
        let names = assign_names(
            program,
            &Style {
                snake: true,
                reserved: reserved(),
                entry: "main",
                public_pascal: false,
            },
        );
        Python {
            program,
            names,
            w: Writer::new("    "),
            imports: BTreeSet::new(),
            decimals: BTreeSet::new(),
            format_pic: false,
            dec_div: false,
            fit_pic: false,
            current_date: false,
            numval: false,
            test_numval: false,
            precision: precision(program),
            in_ctor: false,
            sql,
            cursors,
            files: false,
            records: false,
            group_compare: false,
            group_overpunch: false,
            rtl: BTreeSet::new(),
            collections: BTreeSet::new(),
            int_div: false,
            bits: false,
            caught: Vec::new(),
        }
    }
}

const STORAGE_API: StorageApi = StorageApi {
    text: "_cobol_text",
    number: "_cobol_number",
    write_text: "_cobol_write_text",
    write_number: "_cobol_write_number",
    display: "_cobol_display",
    numeric: "_cobol_numeric",
    flag: flag_title,
    slice: Python::storage_slice,
};

impl Sink for Python<'_> {
    fn writer(&mut self) -> &mut Writer {
        &mut self.w
    }
}

impl Lowered for Python<'_> {
    fn expr(&mut self, expr: &Expr) -> Code {
        Python::expr(self, expr)
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        Python::coerce(self, expr, to, round)
    }

    fn variable(&self, id: VarId) -> String {
        self.names.var(id).to_string()
    }

    fn sql_assign(&mut self, place: &Place, value: &str, end: &str) -> String {
        let Some(&view) = self.program.views.get(&place.var) else {
            let target = self.place(place).print();
            return format!("{target} = {value}{end}");
        };
        let value = if let Some(picture) = view
            .picture
            .filter(|_| matches!(place.ty(self.program), Type::Decimal(_)))
        {
            Self::storage_scaled(atom(value), picture.scale)
        } else {
            atom(value)
        };
        storage_line(&STORAGE_API, view, value, "")
    }
}

impl Python<'_> {
    fn ty(&self, expr: &Expr) -> Type {
        expr.ty(self.program)
    }

    fn helpers(&mut self) {
        if !self.program.storage.is_empty() {
            self.w.blanks(2);
            self.w.source(storage::STORAGE);
        }

        if self.int_div {
            self.w.blanks(2);
            self.w.source(rtl::INT_DIV);
        }
        if self.bits {
            self.w.blanks(2);
            self.w.source(rtl::BITS);
        }
        self.collections
            .extend(super::colecciones::declared_kinds(self.program));
        if !self.collections.is_empty() {
            self.w.blanks(2);
            let hook = self.failure_hook();
            self.w.source(&hook);
        }
        for kind in self.collections.clone() {
            self.w.blanks(2);
            self.w.source(colecciones::text(kind));
        }
        let ops: Vec<Rtl> = self.rtl.iter().copied().collect();
        for op in ops {
            if let Some((text, imports)) = rtl::source(op) {
                self.imports.extend(imports.iter().copied());
                self.w.blanks(2);
                self.w.source(text);
            }
        }

        if self.files {
            self.imports.insert("os");
            self.imports.insert("sys");
            self.w.blanks(2);
            self.w.source(FILE_HELPERS);
        }
        if self.group_overpunch {
            self.w.blanks(2);
            self.w.source(GROUP_OVERPUNCH);
        }
        if self.group_compare {
            self.w.blanks(2);
            self.w.source(GROUP_COMPARE);
        }
        if self.records {
            self.decimals.insert("Decimal");
            self.w.blanks(2);
            self.w.source(RECORD_HELPERS);
        }
        if self.sql {
            self.decimals.insert("Decimal");
            self.decimals.insert("ROUND_DOWN");
            self.w.blanks(2);
            self.w.source(SQL_HELPERS);
            if self.cursors {
                self.w.blanks(2);
                self.w.source(SQL_CURSORS);
            }
        }
        if self.dec_div {
            let decimal = self.decimal();
            self.decimals.insert("ROUND_DOWN");
            self.decimals.insert("localcontext");
            self.w.blanks(2);
            self.w.open("def dec_div(left, right, scale):");
            self.w
                .open("with localcontext(prec=scale + 40, rounding=ROUND_DOWN):");
            self.w.line(format!(
                "return ({decimal}(left) / right).quantize({decimal}(1).scaleb(-scale))"
            ));
            self.w.dedent();
            self.w.dedent();
        }
        if self.fit_pic {
            self.w.blanks(2);
            self.w.open("def fit_pic(value, digits, signed=False):");
            self.w.line("kept = abs(value) % 10**digits");
            self.w
                .line("return -kept if signed and value < 0 else kept");
            self.w.dedent();
        }
        if self.current_date {
            self.imports.insert("datetime");
            self.w.blanks(2);
            self.w.open("def current_date():");
            self.w.line("now = datetime.datetime.now().astimezone()");
            self.w
                .line("hundredths = f\"{now.microsecond // 10000:02d}\"");
            self.w
                .line("return now.strftime(\"%Y%m%d%H%M%S\") + hundredths + now.strftime(\"%z\")");
            self.w.dedent();
        }
        if self.numval {
            self.decimal();
            self.w.blanks(2);
            self.w.source(NUMVAL);
        }
        if self.test_numval {
            self.w.blanks(2);
            self.w.source(TEST_NUMVAL);
        }
        if !self.format_pic {
            return;
        }
        let decimal = self.decimal();
        self.w.blanks(2);
        self.w
            .open("def format_pic(value, digits, scale, signed=False):");
        self.w
            .line(format!("scaled = int({decimal}(value).scaleb(scale))"));
        self.w
            .line("text = str(abs(scaled)).zfill(digits + scale)[-(digits + scale):]");
        self.w.open("if scale:");
        self.w.line("text = f\"{text[:digits]}.{text[digits:]}\"");
        self.w.dedent();
        self.w.open("if signed:");
        self.w
            .line("return (\"-\" if scaled < 0 else \"+\") + text");
        self.w.dedent();
        self.w.line("return text");
        self.w.dedent();
    }

    fn decimal(&mut self) -> &'static str {
        self.decimals.insert("Decimal");
        "Decimal"
    }

    fn type_hint(&mut self, ty: &Type) -> String {
        match ty {
            Type::Int | Type::Long => "int".into(),
            Type::Decimal(_) => self.decimal().into(),
            Type::Float => "float".into(),
            Type::Str => "str".into(),
            Type::Bool => "bool".into(),
            Type::Array(inner, _) | Type::Dynamic(inner) => {
                format!("list[{}]", self.type_hint(inner))
            }
            Type::Object(id) => format!("\"{}\"", self.names.class(*id)),
            Type::Collection(found) => format!("\"{}\"", super::colecciones::names(found)),
            Type::Opaque(_) | Type::Unknown => "object".into(),
        }
    }

    fn default_value(&mut self, ty: &Type) -> String {
        match ty {
            Type::Object(class) if self.program.class(*class).record => {
                format!("{}()", self.names.class(*class))
            }
            Type::Object(_) => "None".into(),
            Type::Int | Type::Long => "0".into(),
            Type::Decimal(_) => format!("{}(0)", self.decimal()),
            Type::Float => "0.0".into(),
            Type::Str => "\"\"".into(),
            Type::Bool => "False".into(),
            Type::Array(inner, size) if self.program.is_record(inner) => {
                format!("[{} for _ in range({size})]", self.default_value(inner))
            }
            Type::Array(inner, size) => format!("[{}] * {size}", self.default_value(inner)),
            Type::Dynamic(inner) => self.new_array(inner, "0"),
            Type::Opaque(_) | Type::Collection(_) | Type::Unknown => "None".into(),
        }
    }

    fn new_array(&mut self, elem: &Type, len: &str) -> String {
        if len == "0" {
            return "[]".into();
        }
        if self.program.is_record(elem) {
            return format!("[{} for _ in range({len})]", self.default_value(elem));
        }
        format!("[{}] * {len}", self.default_value(elem))
    }

    fn initializer(&mut self, var: &Var) -> String {
        let Some(init) = &var.init else {
            return self.default_value(&var.ty);
        };
        match &var.ty {
            Type::Array(inner, size) => {
                let value = self.coerce(init, inner, Round::Truncate).print();
                format!("[{value}] * {size}")
            }
            ty => self.coerce(init, ty, Round::Truncate).print(),
        }
    }

    fn module(&mut self, fragment: bool) {
        let program = self.program;
        let mut late = Vec::new();
        let globals = global_lines(program, |id, var, _| {
            let value = self.initializer(var);
            let line = format!("{} = {value}", self.names.var(id));
            if program.is_record(&var.ty) || program.record_elements(&var.ty).is_some() {
                late.push(line);
                return String::new();
            }
            line
        })
        .map(|group| group.into_iter().filter(|line| !line.is_empty()).collect());
        write_globals(&mut self.w, "#", program, globals);
        for (area, bytes) in program.storage.iter().enumerate() {
            let name = super::storage_name(area);
            self.w.line(format!(
                "{name} = bytearray.fromhex({})",
                quote(&hex::encode(bytes), false)
            ));
        }
        let holders = holder_lines(program, &self.names, |name, holder| {
            if holder.linkage {
                format!("{name} = None")
            } else {
                format!("{name} = {}()", holder.type_name)
            }
        });
        write_holders(&mut self.w, holders);
        if self.sql {
            self.w.blank();
            self.w.line("db = None");
            if self.cursors {
                self.w.line("sql_cursors = {}");
            }
            self.w.blanks(if fragment { 1 } else { 2 });
            self.w.open("def use_db(connection):");
            self.w.line("global db");
            self.w.line("db = connection");
            self.w.dedent();
        }
        for position in 0..program.classes.len() {
            self.class(crate::engine::ir::ClassId(position), fragment);
        }
        if !late.is_empty() {
            self.w.blanks(if fragment { 1 } else { 2 });
            for line in late {
                self.w.line(line);
            }
        }
        if fragment && program.kind == ProgramKind::Program {
            self.w.blank();
            self.block(&program.entry, false);
        }
        for (position, _) in program.routines.iter().enumerate() {
            let id = crate::engine::ir::RoutineId(position);
            if program.link.is_extern(id) || program.is_method(id) {
                continue;
            }
            self.w.blanks(if fragment { 1 } else { 2 });
            self.routine(id);
        }
        if !fragment && program.link.called() {
            self.w.blanks(2);
            let module = program.link.module.clone().unwrap_or_default();
            let mut params = Vec::new();
            let mut holders = Vec::new();
            for param in &program.link.entry_params {
                let hint = program
                    .link
                    .holder(param.holder)
                    .map(|holder| holder.type_name.clone())
                    .unwrap_or_else(|| "object".into());
                params.push(format!("{}: {hint}", param.name));
                holders.push(self.names.var(param.holder).to_string());
            }
            self.w
                .open(format!("def {}({}):", module.entry_name, params.join(", ")));
            let assigned = assigned_globals(self.program, &program.entry);
            for id in assigned {
                let name = self.names.var(id).to_string();
                if !name.contains('.') && !holders.contains(&name) {
                    holders.push(name);
                }
            }
            if !holders.is_empty() {
                self.w.line(format!("global {}", holders.join(", ")));
            }
            entry_bindings(&mut self.w, program, &self.names, "", "");
            self.block(&program.entry, true);
            self.w.dedent();
        } else if !fragment && program.kind == ProgramKind::Program {
            self.w.blanks(2);
            self.w.open("def main():");
            self.globals(&program.entry);
            self.precise_block(&program.entry, true);
            self.w.dedent();
        }
    }

    fn routine(&mut self, id: crate::engine::ir::RoutineId) {
        let program = self.program;
        let routine = program.routine(id);
        let method = program.method(id);
        let mut params = Vec::new();
        if method.is_some() {
            params.push("self".to_string());
        }
        for param in &routine.params {
            let hint = self.type_hint(&program.var(*param).ty);
            params.push(format!("{}: {hint}", self.names.var(*param)));
        }
        if method.is_some_and(|method| method.is_abstract && program.class(method.class).interface)
        {
            self.w.line("@abc.abstractmethod");
        }
        let returns = match (&routine.returns, method) {
            (Some(ty), _) => format!(" -> {}", self.type_hint(ty)),
            (None, Some(method)) if method.kind == MethodKind::Constructor => {
                let class = self.names.class(method.class);
                format!(" -> \"{class}\"")
            }
            _ => String::new(),
        };
        self.w.open(format!(
            "def {}({}){returns}:",
            self.names.routines[id.0],
            params.join(", ")
        ));
        if method.is_none() {
            self.globals(&routine.body);
        }
        for local in &routine.locals {
            let var = program.var(*local);
            let value = self.initializer(var);
            self.w.line(format!("{} = {value}", self.names.var(*local)));
        }
        let constructor = method.is_some_and(|method| method.kind == MethodKind::Constructor);
        let abstract_body = method.is_some_and(|method| method.is_abstract);
        self.in_ctor = constructor;
        if abstract_body {
            self.w.line("raise NotImplementedError");
        } else {
            let empty = routine.locals.is_empty() && !constructor;
            self.precise_block(&routine.body, empty);
        }
        if constructor {
            self.w.line("return self");
        }
        self.in_ctor = false;
        self.w.dedent();
    }

    fn class(&mut self, id: crate::engine::ir::ClassId, fragment: bool) {
        let program = self.program;
        let class = program.class(id);
        self.w.blanks(if fragment { 1 } else { 2 });
        let name = self.names.class(id).to_string();
        match class.base {
            Some(base) => {
                let base = self.names.class(base).to_string();
                self.w.open(format!("class {name}({base}):"));
            }
            None if class.interface => {
                self.imports.insert("abc");
                self.w.open(format!("class {name}(abc.ABC):"));
            }
            None if class.exception => self.w.open(format!("class {name}(Exception):")),
            None => self.w.open(format!("class {name}:")),
        }
        let start = self.w.len();
        if !class.fields.is_empty() {
            self.w.open("def __init__(self):");
            if class.base.is_some() || class.exception {
                self.w.line("super().__init__()");
            }
            for field in &class.fields {
                let var = program.var(*field);
                let value = self.initializer(var);
                self.w
                    .line(format!("self.{} = {value}", self.names.var(*field)));
            }
            self.w.dedent();
        }
        for method in &class.methods {
            if self.w.len() > start {
                self.w.blank();
            }
            self.routine(*method);
        }
        if self.w.len() == start {
            self.w.line("pass");
        }
        self.w.dedent();
    }

    fn arguments(&mut self, routine: crate::engine::ir::RoutineId, args: &[Expr]) -> Vec<Code> {
        let program = self.program;
        let target = program.routine(routine);
        args.iter()
            .enumerate()
            .map(|(position, arg)| match target.params.get(position) {
                Some(param) => self.coerce(arg, &program.var(*param).ty, Round::Truncate),
                None => self.expr(arg),
            })
            .collect()
    }

    fn storage_slice(view: StorageView) -> Code {
        atom(format!(
            "{}[{}:{}]",
            super::storage_name(view.area),
            view.offset,
            view.offset + view.width
        ))
    }

    fn read_storage(&mut self, id: VarId) -> Code {
        let view = self.program.views[&id];
        let decimal = matches!(self.program.var(id).ty, Type::Decimal(_));
        storage_read(
            &STORAGE_API,
            view,
            Self::storage_slice(view),
            |number, picture| {
                if decimal {
                    let value = call(self.decimal(), vec![number]);
                    method(value, "scaleb", vec![atom(format!("-{}", picture.scale))])
                } else {
                    number
                }
            },
        )
    }

    fn storage_scaled(value: Code, scale: u32) -> Code {
        let scaled = method(value, "scaleb", vec![atom(scale.to_string())]);
        call("int", vec![scaled])
    }

    fn write_storage(&mut self, view: StorageView, value: &Expr, round: Round) {
        let value = if let Some(picture) = view.picture {
            let value = self.coerce(value, &Type::Decimal(picture.scale), round);
            Self::storage_scaled(value, picture.scale)
        } else {
            self.coerce(value, &Type::Str, round)
        };
        self.w.line(storage_line(&STORAGE_API, view, value, ""));
    }

    fn sql(&mut self, sql: &Sql) {
        let (mut args, carries) = sql_arguments(sql, |text| quote(text, false));
        let name = format!("sql_{}", sql_verb(&sql.action));
        if carries {
            let mut params = Vec::new();
            for param in &sql.params {
                params.push(self.expr(param).print());
            }
            args.push(format!("[{}]", params.join(", ")));
        }
        let call = format!("{name}({})", args.join(", "));
        if sql.code.is_none() && sql.state.is_none() && sql.into.is_empty() {
            self.w.line(call);
            return;
        }
        self.w.line(format!("sql_result = {call}"));
        let program = self.program;
        finish_sql(self, program, sql, &SqlSyntax::new(SQL_SYNTAX));
    }

    fn globals(&mut self, body: &[Stmt]) {
        let assigned = assigned_globals(self.program, body);
        let assigned: Vec<_> = assigned
            .into_iter()
            .filter(|id| !self.names.var(*id).contains('.'))
            .collect();
        if !assigned.is_empty() {
            let list: Vec<&str> = assigned.iter().map(|id| self.names.var(*id)).collect();
            self.w.line(format!("global {}", list.join(", ")));
        }
    }

    fn precise_block(&mut self, body: &[Stmt], needs_pass: bool) {
        if !exact_arithmetic(self.program, body) {
            self.block(body, needs_pass);
            return;
        }
        self.decimals.insert("localcontext");
        self.w
            .open(format!("with localcontext(prec={}):", self.precision));
        self.block(body, true);
        self.w.dedent();
    }

    fn block(&mut self, body: &[Stmt], needs_pass: bool) {
        let start = self.w.len();
        for stmt in body {
            self.stmt(stmt);
        }
        if needs_pass && self.w.only_comments_since(start, "#") {
            self.w.line("pass");
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        let program = self.program;
        match stmt {
            Stmt::SetField {
                object,
                field,
                value,
                round,
            } => {
                let target = prop(self.expr(object), self.names.var(*field)).print();
                let ty = program.var(*field).ty.clone();
                let value = self.coerce(value, &ty, *round).print();
                self.w.line(format!("{target} = {value}"));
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
                self.w.line(format!("{target} = {value}"));
            }
            Stmt::CallMethod {
                object,
                routine,
                args,
            } => {
                let codes = self.arguments(*routine, args);
                let receiver = self.expr(object);
                let code = method(receiver, self.names.routine(*routine), codes).print();
                self.w.line(code);
            }
            Stmt::CallSuper { routine, args } => {
                let codes = self.arguments(*routine, args);
                let code = method(atom("super()"), self.names.routine(*routine), codes).print();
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
                let target = self.place(place).print();
                let compound = compound_op(program, place, value, true)
                    .filter(|_| *round == Round::Truncate || place.ty(program).is_integral());
                if let Some(picture) = store_picture(program, place, value) {
                    let ty = place.ty(program);
                    let code = self.coerce(value, &ty, *round);
                    self.fit_pic = true;
                    let mut args = vec![code, atom(picture.digits.to_string())];
                    if picture.signed {
                        args.push(atom("signed=True"));
                    }
                    let code = call("fit_pic", args).print();
                    self.w.line(format!("{target} = {code}"));
                } else if let Some((op, rhs)) = compound {
                    let symbol = match op {
                        BinOp::Add => "+=",
                        BinOp::Sub => "-=",
                        _ => "*=",
                    };
                    let rhs = self.expr(rhs).print();
                    self.w.line(format!("{target} {symbol} {rhs}"));
                } else {
                    let ty = place.ty(program);
                    let value = self.coerce(value, &ty, *round).print();
                    self.w.line(format!("{target} = {value}"));
                }
            }
            Stmt::Log { parts, newline } => {
                let pieces = log_pieces(program, parts);
                self.log(&pieces, *newline);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => self.if_chain(cond, then_body, else_body),
            Stmt::Switch {
                subject,
                arms,
                default,
            } => {
                let eligible = subject
                    .as_ref()
                    .is_some_and(|subject| literal_labels(program, subject, arms, true));
                match subject {
                    Some(subject) if eligible => {
                        let subject = self.expr(subject).print();
                        self.w.open(format!("match {subject}:"));
                        for arm in arms {
                            let labels: Vec<String> = arm
                                .labels
                                .iter()
                                .filter_map(|label| match label {
                                    Label::Value(value) => Some(self.expr(value).print()),
                                    _ => None,
                                })
                                .collect();
                            self.w.open(format!("case {}:", labels.join(" | ")));
                            self.block(&arm.body, true);
                            self.w.dedent();
                        }
                        if let Some(default) = default
                            && !default.is_empty()
                        {
                            self.w.open("case _:");
                            self.block(default, true);
                            self.w.dedent();
                        }
                        self.w.dedent();
                    }
                    _ => {
                        let chain = switch_to_if(subject.as_ref(), arms, default);
                        self.stmt(&chain);
                    }
                }
            }
            Stmt::While { cond, body } => {
                let cond = self.expr(cond).print();
                self.w.open(format!("while {cond}:"));
                self.block(body, true);
                self.w.dedent();
            }
            Stmt::DoUntil { body, until } => {
                self.w.open("while True:");
                self.block(body, false);
                let cond = self.expr(until).print();
                self.w.open(format!("if {cond}:"));
                self.w.line("break");
                self.w.dedent();
                self.w.dedent();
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
                let stop = fold(
                    program,
                    Expr::binary(
                        if *step > 0 { BinOp::Add } else { BinOp::Sub },
                        to.clone(),
                        Expr::Int(1),
                    ),
                );
                let mut args = vec![
                    self.coerce(from, &ty, Round::Truncate).print(),
                    self.coerce(&stop, &ty, Round::Truncate).print(),
                ];
                if *step != 1 {
                    args.push(step.to_string());
                }
                self.w
                    .open(format!("for {name} in range({}):", args.join(", ")));
                self.block(body, true);
                self.w.dedent();
            }
            Stmt::Times { count, body } => {
                let count = self.coerce(count, &Type::Int, Round::Truncate).print();
                self.w.open(format!("for _ in range({count}):"));
                self.block(body, true);
                self.w.dedent();
            }
            Stmt::Call { routine, args } => {
                let code = self.call(*routine, args).print();
                self.w.line(code);
            }
            Stmt::Return(None) if self.in_ctor => self.w.line("return self"),
            Stmt::Return(None) => self.w.line("return"),
            Stmt::Return(Some(value)) => {
                let code = self.expr(value).print();
                self.w.line(format!("return {code}"));
            }
            Stmt::Halt => {
                self.imports.insert("sys");
                self.w.line("sys.exit(0)");
            }
            Stmt::Break | Stmt::Continue | Stmt::Todo(_) | Stmt::TodoAt(..) => {
                jump(self, stmt, "", "#");
            }
            Stmt::Sql(sql) => self.sql(sql),
            Stmt::TryExcept { body, handlers } => self.try_except(body, handlers),
            Stmt::TryFinally { body, finally } => self.try_finally(body, finally),
            Stmt::Raise(value) => self.raise(value),
            Stmt::Reraise => self.reraise(),
            Stmt::Fail(text) => self
                .w
                .line(format!("raise NotImplementedError({})", quote(text, false))),
            Stmt::Eval(value) => {
                let code = self.expr(value).print();
                self.w.line(code);
            }
        }
    }

    fn if_chain(&mut self, cond: &Expr, then_body: &[Stmt], else_body: &[Stmt]) {
        let cond = self.expr(cond).print();
        self.w.open(format!("if {cond}:"));
        self.block(then_body, true);
        self.w.dedent();
        let mut rest = else_body;
        loop {
            if rest.is_empty() {
                return;
            }
            if let [
                Stmt::If {
                    cond,
                    then_body,
                    else_body,
                },
            ] = rest
            {
                let cond = self.expr(cond).print();
                self.w.open(format!("elif {cond}:"));
                self.block(then_body, true);
                self.w.dedent();
                rest = else_body;
                continue;
            }
            self.w.open("else:");
            self.block(rest, true);
            self.w.dedent();
            return;
        }
    }

    fn log(&mut self, pieces: &[Piece<'_>], newline: bool) {
        if !self.program.storage.is_empty() {
            self.imports.insert("sys");
            let text = self.fstring(pieces).print();
            if newline {
                self.w.line(format!("_cobol_print({text})"));
            } else {
                self.w
                    .line(format!("sys.stdout.buffer.write(_cobol_bytes({text}))"));
                self.w.line("sys.stdout.buffer.flush()");
            }
            return;
        }
        let has_values = pieces.iter().any(|piece| matches!(piece, Piece::Value(..)));
        if self.program.display == DisplayMode::Stdout {
            let text = if !has_values {
                let joined: String = pieces
                    .iter()
                    .map(|piece| match piece {
                        Piece::Text(text) => text.as_str(),
                        Piece::Value(..) => "",
                    })
                    .collect();
                quote(&joined, false)
            } else {
                self.fstring(pieces).print()
            };
            let line = if newline {
                format!("print({text})")
            } else {
                format!("print({text}, end=\"\", flush=True)")
            };
            self.w.line(line);
            return;
        }
        let mut pattern = String::new();
        let mut args = Vec::new();
        for piece in pieces {
            match piece {
                Piece::Text(text) => {
                    if has_values {
                        pattern.push_str(&text.replace('%', "%%"));
                    } else {
                        pattern.push_str(text);
                    }
                }
                Piece::Value(expr, spec) => {
                    let ty = self.ty(expr);
                    pattern.push_str(&match spec {
                        Spec::Int if ty.is_integral() => "%d".to_string(),
                        Spec::Fixed(digits) => format!("%.{digits}f"),
                        _ => "%s".to_string(),
                    });
                    args.push(self.expr(expr).print());
                }
            }
        }
        let mut all = vec![quote(&pattern, false)];
        all.extend(args);
        self.w.line(format!("logger.info({})", all.join(", ")));
    }

    fn fstring(&mut self, pieces: &[Piece<'_>]) -> Code {
        let mut out = String::from("f\"");
        let mut fallback = false;
        for piece in pieces {
            match piece {
                Piece::Text(text) => {
                    let quoted = quote(text, false);
                    let inner = &quoted[1..quoted.len() - 1];
                    out.push_str(&inner.replace('{', "{{").replace('}', "}}"));
                }
                Piece::Value(expr, spec) => {
                    let code = self.expr(expr).print();
                    if code.contains(['"', '\\', '{', '}', '\'']) {
                        fallback = true;
                    }
                    match spec {
                        Spec::Fixed(digits) => out.push_str(&format!("{{{code}:.{digits}f}}")),
                        _ => out.push_str(&format!("{{{code}}}")),
                    }
                }
            }
        }
        out.push('"');
        if !fallback {
            return atom(out);
        }
        let mut parts: Vec<Code> = Vec::new();
        for piece in pieces {
            parts.push(match piece {
                Piece::Text(text) => atom(quote(text, false)),
                Piece::Value(expr, Spec::Fixed(digits)) => call(
                    "format",
                    vec![self.expr(expr), atom(quote(&format!(".{digits}f"), false))],
                ),
                Piece::Value(expr, _) => self.coerce(expr, &Type::Str, Round::Truncate),
            });
        }
        let mut iter = parts.into_iter();
        let first = iter.next().unwrap_or(atom("\"\""));
        iter.fold(first, |acc, next| bin("+", P_ADD, Assoc::Left, acc, next))
    }

    fn call(&mut self, routine: crate::engine::ir::RoutineId, args: &[Expr]) -> Code {
        let codes = lowered_args!(self, routine, args, code => {
            self.imports.insert("copy");
            call("copy.deepcopy", vec![code])
        });
        call(self.names.routine(routine).to_string(), codes)
    }

    fn rounding(&mut self, round: Round) -> Code {
        let name = match round {
            Round::HalfUp => "ROUND_HALF_UP",
            Round::Truncate => "ROUND_DOWN",
        };
        self.decimals.insert(name);
        atom(format!("rounding={name}"))
    }

    fn quantize(&mut self, code: Code, scale: u32, round: Round) -> Code {
        let unit = call(
            self.decimal(),
            vec![atom(quote(&decimal_unit(scale), false))],
        );
        let mode = self.rounding(round);
        method(code, "quantize", vec![unit, mode])
    }

    fn coerce(&mut self, expr: &Expr, to: &Type, round: Round) -> Code {
        let from = self.ty(expr);
        match to {
            Type::Decimal(scale) => match from {
                Type::Decimal(value) => {
                    let code = self.expr(expr);
                    if value > *scale {
                        self.quantize(code, *scale, round)
                    } else {
                        code
                    }
                }
                Type::Float => {
                    let inner = call("str", vec![self.expr(expr)]);
                    let code = call(self.decimal(), vec![inner]);
                    self.quantize(code, *scale, round)
                }
                Type::Int | Type::Long => match expr {
                    Expr::Int(value) => call(self.decimal(), vec![atom(value.to_string())]),
                    _ => {
                        let inner = self.expr(expr);
                        call(self.decimal(), vec![inner])
                    }
                },
                Type::Str => {
                    let inner = self.expr(expr);
                    call(self.decimal(), vec![inner])
                }
                _ => self.expr(expr),
            },
            Type::Int | Type::Long => match from {
                Type::Decimal(_) => {
                    let code = self.expr(expr);
                    if round == Round::HalfUp {
                        let rounded = self.quantize(code, 0, round);
                        call("int", vec![rounded])
                    } else {
                        call("int", vec![code])
                    }
                }
                Type::Float => {
                    let code = self.expr(expr);
                    call(
                        if round == Round::HalfUp {
                            "round"
                        } else {
                            "int"
                        },
                        vec![code],
                    )
                }
                Type::Str => call("int", vec![self.expr(expr)]),
                _ => self.expr(expr),
            },
            Type::Float => match from {
                Type::Decimal(_) | Type::Str => call("float", vec![self.expr(expr)]),
                _ => self.expr(expr),
            },
            Type::Str if from == Type::Float => {
                call("format", vec![self.expr(expr), atom(quote(".15g", false))])
            }
            Type::Str if from != Type::Str => call("str", vec![self.expr(expr)]),
            _ => self.expr(expr),
        }
    }

    fn expr(&mut self, expr: &Expr) -> Code {
        match expr {
            Expr::SelfRef(_) => atom("self"),
            Expr::Caught(_) => atom(self.caught_name()),
            Expr::Nil => atom("None"),
            Expr::Field(object, field) => prop(self.expr(object), self.names.var(*field)),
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
                let created = call(self.names.class(*class).to_string(), vec![]);
                match ctor {
                    Some(ctor) => {
                        let codes = self.arguments(*ctor, args);
                        method(created, self.names.routine(*ctor), codes)
                    }
                    None => created,
                }
            }
            Expr::Method {
                object,
                routine,
                args,
            } => {
                let codes = self.arguments(*routine, args);
                method(self.expr(object), self.names.routine(*routine), codes)
            }
            Expr::Super { routine, args } => {
                let codes = self.arguments(*routine, args);
                method(atom("super()"), self.names.routine(*routine), codes)
            }
            Expr::Int(value) => atom(value.to_string()),
            Expr::Dec(text) => call(self.decimal(), vec![atom(quote(text, false))]),
            Expr::Real(text) => atom(text.clone()),
            Expr::Str(text) => atom(quote(text, false)),
            Expr::Bool(value) => atom(if *value { "True" } else { "False" }),
            Expr::Var(id) if self.program.views.contains_key(id) => self.read_storage(*id),
            Expr::Var(id) => atom(self.names.var(*id)),
            Expr::Index(id, idx) => self.element(*id, idx),
            Expr::Unary(UnOp::Neg, inner) => un("-", P_UNARY, self.expr(inner)),
            Expr::Unary(UnOp::Not, inner) => un("not ", P_NOT, self.expr(inner)),
            Expr::Unary(UnOp::BitNot, inner) => un("~", P_UNARY, self.expr(inner)),
            Expr::Binary(op, left, right) => self.binary(*op, left, right, expr),
            Expr::Call(id, args) => self.call(*id, args),
            Expr::Builtin(builtin, args) => self.builtin(*builtin, args),
            Expr::Format(parts) => self.fstring(&format_pieces(parts)),
        }
    }

    fn operand(&mut self, expr: &Expr, decimal_context: bool) -> Code {
        if decimal_context && self.ty(expr) == Type::Float {
            let inner = call("str", vec![self.expr(expr)]);
            return call(self.decimal(), vec![inner]);
        }
        self.expr(expr)
    }

    fn binary(&mut self, op: BinOp, left: &Expr, right: &Expr, whole: &Expr) -> Code {
        let program = self.program;
        let result = self.ty(whole);
        if op == BinOp::Div && matches!(result, Type::Decimal(_)) {
            let scale = division_scale(exact_scale(program, left), exact_scale(program, right));
            let l = self.operand(left, true);
            let r = self.operand(right, true);
            self.dec_div = true;
            return call("dec_div", vec![l, r, atom(scale.to_string())]);
        }
        if op == BinOp::Add && result == Type::Str {
            let mut pieces = Vec::new();
            concat_parts(program, whole, &mut pieces);
            if has_literal_text(&pieces) {
                return self.fstring(&pieces);
            }
            let l = self.coerce(left, &Type::Str, Round::Truncate);
            let r = self.coerce(right, &Type::Str, Round::Truncate);
            return bin("+", P_ADD, Assoc::Left, l, r);
        }
        let lt = self.ty(left);
        let rt = self.ty(right);
        if matches!(op, BinOp::Eq | BinOp::Ne)
            && (matches!(left, Expr::Nil)
                || matches!(right, Expr::Nil)
                || matches!(lt, Type::Object(_))
                || matches!(rt, Type::Object(_)))
        {
            let l = self.expr(left);
            let r = self.expr(right);
            let symbol = if op == BinOp::Eq { "is" } else { "is not" };
            return bin(symbol, P_CMP, Assoc::None, l, r);
        }
        if matches!(op, BinOp::IntDiv | BinOp::Mod)
            && program.source == SourceLanguage::Delphi
            && lt.is_integral()
            && rt.is_integral()
        {
            self.int_div = true;
            let name = if op == BinOp::IntDiv {
                "_rtl_div"
            } else {
                "_rtl_mod"
            };
            let l = self.expr(left);
            let r = self.expr(right);
            return call(name, vec![l, r]);
        }
        let decimal = matches!(result, Type::Decimal(_))
            || ((matches!(lt, Type::Decimal(_)) || matches!(rt, Type::Decimal(_)))
                && op.is_comparison());
        let (symbol, prec, assoc) = match op {
            BinOp::Eq => ("==", P_CMP, Assoc::None),
            BinOp::Ne => ("!=", P_CMP, Assoc::None),
            BinOp::Lt => ("<", P_CMP, Assoc::None),
            BinOp::Le => ("<=", P_CMP, Assoc::None),
            BinOp::Gt => (">", P_CMP, Assoc::None),
            BinOp::Ge => (">=", P_CMP, Assoc::None),
            BinOp::And => ("and", P_AND, Assoc::Left),
            BinOp::Or => ("or", P_OR, Assoc::Left),
            BinOp::Add => ("+", P_ADD, Assoc::Left),
            BinOp::Sub => ("-", P_ADD, Assoc::Left),
            BinOp::Mul => ("*", P_MUL, Assoc::Left),
            BinOp::Div => ("/", P_MUL, Assoc::Left),
            BinOp::IntDiv => ("//", P_MUL, Assoc::Left),
            BinOp::Mod => ("%", P_MUL, Assoc::Left),
            BinOp::Pow => ("**", P_POW, Assoc::Right),
            BinOp::BitAnd => ("&", P_BAND, Assoc::Left),
            BinOp::BitOr => ("|", P_BOR, Assoc::Left),
            BinOp::BitXor => ("^", P_BXOR, Assoc::Left),
            BinOp::Shl | BinOp::Shr => {
                self.bits = true;
                let name = if op == BinOp::Shl {
                    "_rtl_shl"
                } else {
                    "_rtl_shr"
                };
                let width = if lt == Type::Int { "32" } else { "64" };
                let (l, r) = (self.expr(left), self.expr(right));
                return call(name, vec![l, r, atom(width)]);
            }
        };
        let mut l = self.operand(left, decimal);
        let r = self.operand(right, decimal);
        if op == BinOp::Div
            && matches!(result, Type::Decimal(_))
            && !matches!(lt, Type::Decimal(_))
            && !matches!(rt, Type::Decimal(_))
        {
            l = call(self.decimal(), vec![l]);
        }
        if op == BinOp::Pow && matches!(l, Code::Un { .. }) {
            l = Code::Paren(Box::new(l));
        }
        bin(symbol, prec, assoc, l, r)
    }

    fn builtin(&mut self, builtin: Builtin, args: &[Expr]) -> Code {
        if let Builtin::Collection(op) = builtin {
            return super::colecciones::collection_call(self, op, args);
        }
        if builtin == Builtin::ReadLine {
            self.imports.insert("sys");
            return atom(r#"sys.stdin.readline().removesuffix("\n").removesuffix("\r")"#);
        }
        if builtin == Builtin::CurrentDate {
            self.current_date = true;
            return call("current_date", vec![]);
        }
        if let Builtin::Rtl(op) = builtin {
            return super::comun::rtl_call(self, &rtl::STYLE, op, args);
        }
        let Some(first) = args.first() else {
            return atom("None");
        };
        match builtin {
            Builtin::CurrentDate | Builtin::ReadLine | Builtin::Rtl(_) | Builtin::Collection(_) => {
                atom("None")
            }
            Builtin::Max | Builtin::Min => {
                let ty = Expr::Builtin(builtin, args.to_vec()).ty(self.program);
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
            Builtin::TrimStart => method(self.expr(first), "lstrip", vec![]),
            Builtin::TrimEnd => method(self.expr(first), "rstrip", vec![]),
            Builtin::Reverse => index(self.expr(first), atom("::-1")),
            Builtin::Ord if !self.program.storage.is_empty() => {
                storage_ord(self, first, P_ADD, "_cobol_bytes", |byte| byte)
            }
            Builtin::Char if !self.program.storage.is_empty() => {
                storage_chr(self, &STORAGE_API, first, P_ADD, |code| {
                    call("bytes", vec![atom(format!("({code},)"))])
                })
            }
            Builtin::Ord => {
                let code = call("ord", vec![index(self.expr(first), atom("0"))]);
                bin("+", P_ADD, Assoc::Left, code, atom("1"))
            }
            Builtin::Char => {
                let code = self.coerce(first, &Type::Int, Round::Truncate);
                call("chr", vec![bin("-", P_ADD, Assoc::Left, code, atom("1"))])
            }
            Builtin::Floor => {
                if self.ty(first).is_integral() {
                    self.expr(first)
                } else {
                    self.imports.insert("math");
                    call("math.floor", vec![self.expr(first)])
                }
            }
            Builtin::ToStr => self.coerce(first, &Type::Str, Round::Truncate),
            Builtin::ToInt => match self.ty(first) {
                Type::Int | Type::Long => self.expr(first),
                _ => call("int", vec![self.expr(first)]),
            },
            Builtin::ToFloat => call("float", vec![self.expr(first)]),
            Builtin::NumVal => {
                self.numval = true;
                call("numval", vec![self.expr(first)])
            }
            Builtin::TestNumVal => {
                self.test_numval = true;
                call("test_numval", vec![self.expr(first)])
            }
            Builtin::Fixed(digits) => call(
                "format",
                vec![self.expr(first), atom(quote(&format!(".{digits}f"), false))],
            ),
            Builtin::Length | Builtin::ArrayLength => call("len", vec![self.expr(first)]),
            Builtin::Upper => method(self.expr(first), "upper", vec![]),
            Builtin::Lower => method(self.expr(first), "lower", vec![]),
            Builtin::Trim => method(self.expr(first), "strip", vec![]),
            Builtin::Abs => call("abs", vec![self.expr(first)]),
            Builtin::Round => call("round", vec![self.expr(first)]),
            Builtin::Trunc => call("int", vec![self.expr(first)]),
            Builtin::Sqrt => {
                self.imports.insert("math");
                call("math.sqrt", vec![self.expr(first)])
            }
            Builtin::Substr | Builtin::RecordSlice => {
                let program = self.program;
                substring(self, program, args, |text, begin, end| {
                    let range = format!("{}:{}", begin.print(), end.print());
                    index(text, atom(range))
                })
            }
            Builtin::Pos => position(self, args, P_ADD, |haystack, needle| {
                method(haystack, "find", vec![needle])
            }),
            Builtin::IsNumeric => method(
                self.coerce(first, &Type::Str, Round::Truncate),
                "isdigit",
                vec![],
            ),
            Builtin::Picture(picture) => {
                self.format_pic = true;
                let mut args = vec![
                    self.expr(first),
                    atom(picture.digits.to_string()),
                    atom(picture.scale.to_string()),
                ];
                if picture.signed {
                    args.push(atom("signed=True"));
                }
                call("format_pic", args)
            }
            Builtin::FileOpen(mode, format) => {
                self.files = true;
                let codes = vec![
                    self.expr(first),
                    self.coerce(&args[1], &Type::Str, Round::Truncate),
                    atom(quote(mode.letter(), false)),
                    self.expr(&args[2]),
                    self.expr(&args[3]),
                    atom(format.fixed_width().to_string()),
                ];
                call("file_open", codes)
            }
            Builtin::FileClose | Builtin::FileRecord | Builtin::FileRead | Builtin::FileWrite => {
                self.files = true;
                let codes = args
                    .iter()
                    .map(|arg| match arg.ty(self.program) {
                        Type::Str | Type::Bool => self.expr(arg),
                        _ => self.coerce(arg, &Type::Int, Round::Truncate),
                    })
                    .collect();
                let name = match builtin {
                    Builtin::FileClose => "file_close",
                    Builtin::FileRead => "file_read",
                    Builtin::FileWrite => "file_write",
                    _ => "file_record",
                };
                call(name, codes)
            }
            Builtin::GroupRaw => bin(
                "or",
                P_OR,
                Assoc::Left,
                self.expr(first),
                self.expr(&args[1]),
            ),
            Builtin::GroupCompare => {
                self.group_compare = true;
                call("group_compare", vec![self.expr(first), self.expr(&args[1])])
            }
            Builtin::GroupOverpunch(leading) => {
                self.group_overpunch = true;
                call(
                    "group_overpunch",
                    vec![
                        self.expr(first),
                        atom(if leading { "True" } else { "False" }),
                    ],
                )
            }
            Builtin::RecordNum(picture) => {
                self.records = true;
                call(
                    "rec_num",
                    vec![self.expr(first), atom(picture.scale.to_string())],
                )
            }
            Builtin::StorageDisplay | Builtin::StorageNumeric => {
                storage_builtin(&STORAGE_API, self.program, builtin, first)
            }
            Builtin::RecordDigits(picture) => {
                self.records = true;
                let value = self.expr(first);
                call(
                    "rec_digits",
                    vec![
                        value,
                        atom(picture.scale.to_string()),
                        atom((picture.digits + picture.scale).to_string()),
                        atom(if picture.signed { "True" } else { "False" }),
                    ],
                )
            }
            Builtin::Pad(width) => {
                let cut = index(self.expr(first), atom(format!(":{width}")));
                method(cut, "ljust", vec![atom(width.to_string())])
            }
        }
    }
}

pub fn records(program: &Program, defs: &[crate::engine::ir::RecordDef]) -> String {
    let mut generator = Python::new(program, false, false);
    let mut uses_field = false;
    for def in defs {
        generator.w.blanks(2);
        generator.w.line("@dataclass");
        generator.w.open(format!("class {}:", def.type_name));
        for id in &def.fields {
            let var = program.var(*id);
            let name = generator.names.var(*id).to_string();
            let hint = generator.type_hint(&var.ty);
            let value = generator.initializer(var);
            if matches!(var.ty, Type::Array(..)) {
                uses_field = true;
                generator.w.line(format!(
                    "{name}: {hint} = field(default_factory=lambda: {value})"
                ));
            } else {
                generator.w.line(format!("{name}: {hint} = {value}"));
            }
        }
        if def.fields.is_empty() {
            generator.w.line("pass");
        }
        generator.w.dedent();
    }
    let Python { w, decimals, .. } = generator;
    let body = w.finish();
    let mut header = String::new();
    if uses_field {
        header.push_str("from dataclasses import dataclass, field\n");
    } else {
        header.push_str("from dataclasses import dataclass\n");
    }
    decimal_import(&mut header, decimals);
    format!("{header}\n\n{}", body.trim_start_matches('\n'))
}

const NUMVAL: &str = "def numval(text):
    text = text.rstrip(\" \\0\")
    digits = \"\"
    decimals = 0
    point = False
    sign = 0
    for i, ch in enumerate(text):
        if text[i:i + 2].upper() in (\"CR\", \"DB\"):
            sign = -1
            break
        if \"0\" <= ch <= \"9\":
            if ch == \"0\" and not digits and not point:
                continue
            digits += ch
            if point:
                decimals += 1
        elif ch in (\"+\", \"-\"):
            if not sign:
                sign = -1 if ch == \"-\" else 1
        elif ch == \".\":
            point = True
    if not digits:
        return Decimal(0)
    return Decimal(f\"{'-' if sign < 0 else ''}{digits}E-{decimals}\")";

const TEST_NUMVAL: &str = "def test_numval(text):
    size = len(text)
    if size == 0:
        return 1
    n = 0
    sign = False
    while n < size:
        ch = text[n]
        if \"0\" <= ch <= \"9\" or ch == \".\":
            break
        if ch in (\"+\", \"-\"):
            if sign:
                return n + 1
            sign = True
        elif ch != \" \":
            return n + 1
        n += 1
    if n == size:
        return size + 1
    digits = 0
    point = False
    space = False
    while n < size:
        ch = text[n]
        if \"0\" <= ch <= \"9\":
            digits += 1
            if digits > 38 or space:
                return n + 1
        elif ch == \".\":
            if point or space:
                return n + 1
            point = True
            if digits and not \"0\" <= text[n - 1] <= \"9\":
                return n + 1
            if not digits and n < size - 1 and not \"0\" <= text[n + 1] <= \"9\":
                return n + 2
        elif ch == \" \":
            space = True
        elif ch in (\"+\", \"-\"):
            if sign:
                return n + 1
            n += 1
            break
        elif ch in (\"C\", \"D\"):
            if sign:
                return n + 1
            if n < size - 1 and text[n + 1] == (\"R\" if ch == \"C\" else \"B\"):
                n += 2
                break
            return n + 2
        else:
            return n + 1
        n += 1
    if not digits:
        return size + 1
    for rest in range(n, size):
        if text[rest] != \" \":
            return rest + 1
    return 0";

const SQL_SYNTAX: [&str; 12] = [
    "sql_result.row",
    "sql_result.code",
    "sql_result.state",
    "if sql_result.code == 0:",
    "if {value} is None:",
    "else:",
    "",
    "",
    "sql_decimal({value}, {scale})",
    "sql_int({value})",
    "sql_int({value})",
    "sql_text({value}, {width})",
];
