macro_rules! lowered_args {
    ($emitter:expr, $routine:expr, $args:expr, $code:ident => $copy:expr) => {
        super::routine_args($emitter.program, $routine, $args, |arg, ty, copied| {
            let $code = match ty {
                Some(ty) => $emitter.coerce(arg, ty, crate::engine::ir::Round::Truncate),
                None => $emitter.expr(arg),
            };
            if copied { $copy } else { $code }
        })
    };
}

macro_rules! emitter_sources {
    ($dir:literal, $definitions:expr, $imports:expr, $separator:expr) => {
        mod archivos;
        mod sql;
        mod storage;

        use archivos::{FILE_HELPERS, RECORD_HELPERS};
        use sql::{SQL_CURSORS, SQL_HELPERS};

        pub(crate) fn reserved() -> &'static [&'static str] {
            static WORDS: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
            WORDS.get_or_init(|| {
                super::harvest(
                    concat!(
                        include_str!(concat!($dir, ".rs")),
                        include_str!(concat!($dir, "/sql.rs")),
                        include_str!(concat!($dir, "/archivos.rs"))
                    ),
                    RESERVED,
                    $definitions,
                    $imports,
                    $separator,
                )
            })
        }
    };
}

pub mod code;
mod colecciones;
macro_rules! rtl_sources {
    ($ext:literal) => {
        &[
            (Rtl::Slice, include_str!(concat!("rtl/slice.", $ext))),
            (Rtl::Delete, include_str!(concat!("rtl/delete.", $ext))),
            (Rtl::Insert, include_str!(concat!("rtl/insert.", $ext))),
            (Rtl::ReplaceAll, include_str!(concat!("rtl/replace.", $ext))),
            (
                Rtl::SetLength,
                include_str!(concat!("rtl/set_length.", $ext)),
            ),
            (Rtl::PosEx, include_str!(concat!("rtl/pos_ex.", $ext))),
            (
                Rtl::StrToIntDef,
                include_str!(concat!("rtl/to_int_def.", $ext)),
            ),
            (
                Rtl::StrToFloatDef,
                include_str!(concat!("rtl/to_float_def.", $ext)),
            ),
        ]
    };
}

mod comun;
pub mod excepciones;
pub mod go;
pub mod java;
pub mod node;
pub mod python;
pub mod rust;

use std::collections::{BTreeSet, HashSet};

use crate::model::TargetLanguage;
use code::{Assoc, Code, atom, bin};

use super::ir::{
    Arm, BinOp, Builtin, Expr, Holder, Label, Part, Picture, Place, Program, ProgramKind,
    RoutineId, Spec, Sql, SqlAction, Stmt, StorageFormat, StorageView, Type, Var, VarId, VarKind,
    walk_stmts,
};
use super::names;
use super::transform::fold;

pub fn generate(program: &Program, target: TargetLanguage, fragment: bool) -> String {
    match target {
        TargetLanguage::Java => java::generate(program, fragment),
        TargetLanguage::Node => node::generate(program, fragment),
        TargetLanguage::Python => python::generate(program, fragment),
        TargetLanguage::Go => go::generate(program, fragment),
        TargetLanguage::Rust => rust::generate(program, fragment),
    }
}

pub fn file_name(program: &Program, target: TargetLanguage) -> String {
    let base = &program.name;
    match target {
        TargetLanguage::Java => format!("{}.java", names::pascal(base)),
        TargetLanguage::Node => format!("{}.mjs", names::kebab(base)),
        TargetLanguage::Python => format!("{}.py", names::snake(base)),
        TargetLanguage::Go => format!("{}.go", names::snake(base)),
        TargetLanguage::Rust => rust::file_name(program),
    }
}

pub struct Writer {
    lines: Vec<String>,
    depth: usize,
    unit: &'static str,
}

impl Writer {
    pub fn new(unit: &'static str) -> Self {
        Self {
            lines: Vec::new(),
            depth: 0,
            unit,
        }
    }

    pub fn line(&mut self, text: impl AsRef<str>) {
        let text = text.as_ref();
        if text.is_empty() {
            self.lines.push(String::new());
        } else {
            self.lines
                .push(format!("{}{}", self.unit.repeat(self.depth), text));
        }
    }

    pub fn open(&mut self, text: impl AsRef<str>) {
        self.line(text);
        self.depth += 1;
    }

    pub fn close(&mut self, text: impl AsRef<str>) {
        self.depth = self.depth.saturating_sub(1);
        self.line(text);
    }

    pub fn close_open(&mut self, text: impl AsRef<str>) {
        self.depth = self.depth.saturating_sub(1);
        self.line(text);
        self.depth += 1;
    }

    pub fn indent(&mut self) {
        self.depth += 1;
    }

    pub fn dedent(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    pub fn blank(&mut self) {
        if self.lines.last().is_some_and(|line| !line.is_empty()) {
            self.lines.push(String::new());
        }
    }

    pub fn blanks(&mut self, count: usize) {
        self.blank();
        if count > 1 && !self.lines.is_empty() {
            while self
                .lines
                .iter()
                .rev()
                .take_while(|line| line.is_empty())
                .count()
                < count
            {
                self.lines.push(String::new());
            }
        }
    }

    pub fn source(&mut self, text: &str) {
        for line in text.lines() {
            let trimmed = line.trim_start_matches(' ');
            let depth = (line.len() - trimmed.len()) / 4;
            self.depth += depth;
            self.line(trimmed);
            self.depth -= depth;
        }
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn last_line(&self) -> Option<&str> {
        self.lines.last().map(String::as_str)
    }

    pub fn only_comments_since(&self, start: usize, marker: &str) -> bool {
        self.lines[start.min(self.lines.len())..]
            .iter()
            .all(|line| line.trim().is_empty() || line.trim_start().starts_with(marker))
    }

    pub fn take_from(&mut self, start: usize) -> Vec<String> {
        self.lines.split_off(start.min(self.lines.len()))
    }

    pub fn finish(mut self) -> String {
        while self.lines.last().is_some_and(|line| line.is_empty()) {
            self.lines.pop();
        }
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }
}

fn storage_args(view: StorageView, data: Code, builtin: Builtin) -> Vec<Code> {
    let mut args = vec![
        data,
        atom(quote(storage_mode(view.format), false)),
        atom(storage_digits(view).to_string()),
    ];
    if builtin == Builtin::StorageDisplay {
        args.push(atom(view.picture.unwrap().scale.to_string()));
    }
    args.push(atom(
        view.picture
            .is_some_and(|picture| picture.signed)
            .to_string(),
    ));
    args
}

fn storage_view(program: &Program, expr: &Expr) -> StorageView {
    let Expr::Var(var) = expr else { unreachable!() };
    program.views[var]
}

fn storage_digits(view: StorageView) -> u32 {
    view.picture
        .map_or(0, |picture| picture.digits + picture.scale)
}

fn storage_mode(format: StorageFormat) -> &'static str {
    match format {
        StorageFormat::Text => "text",
        StorageFormat::Display => "display",
        StorageFormat::Overpunch { leading: true } => "leading-overpunch",
        StorageFormat::Overpunch { leading: false } => "trailing-overpunch",
        StorageFormat::Separate { leading: true } => "leading-separate",
        StorageFormat::Separate { leading: false } => "trailing-separate",
        StorageFormat::Binary => "binary",
        StorageFormat::Packed => "packed",
    }
}

fn storage_name(area: usize) -> String {
    format!("_cobol_area_{area}")
}

fn counted_for(name: &str, from: &str, to: Code, step: i64, relational: u8) -> String {
    let compare = bin(
        if step > 0 { "<=" } else { ">=" },
        relational,
        Assoc::None,
        atom(name),
        to,
    )
    .print();
    let increment = match step {
        1 => format!("{name}++"),
        -1 => format!("{name}--"),
        step if step > 0 => format!("{name} += {step}"),
        step => format!("{name} -= {}", step.unsigned_abs()),
    };
    format!("for ({name} = {from}; {compare}; {increment}) {{")
}

struct SqlSyntax {
    row: &'static str,
    code: &'static str,
    state: &'static str,
    guard: &'static str,
    absent: &'static str,
    otherwise: &'static str,
    end: &'static str,
    close: &'static str,
    decimal: &'static str,
    int: &'static str,
    long: &'static str,
    text: &'static str,
}

impl SqlSyntax {
    fn new(
        [
            row,
            code,
            state,
            guard,
            absent,
            otherwise,
            end,
            close,
            decimal,
            int,
            long,
            text,
        ]: [&'static str; 12],
    ) -> Self {
        Self {
            row,
            code,
            state,
            guard,
            absent,
            otherwise,
            end,
            close,
            decimal,
            int,
            long,
            text,
        }
    }

    fn convert(&self, ty: Type, value: &str, width: u32) -> String {
        let template = match ty {
            Type::Decimal(_) => self.decimal,
            Type::Int => self.int,
            Type::Long => self.long,
            _ => self.text,
        };
        let scale = match ty {
            Type::Decimal(scale) => scale,
            _ => 0,
        };
        template
            .replace("{value}", value)
            .replace("{scale}", &scale.to_string())
            .replace("{width}", &width.to_string())
    }
}

struct SqlFetch {
    assign: String,
    indicator: Option<[String; 2]>,
    value: String,
}

struct SqlOutcome {
    code: Option<String>,
    state: Option<String>,
    rows: Vec<SqlFetch>,
}

fn global_lines(
    program: &Program,
    mut line: impl FnMut(VarId, &Var, bool) -> String,
) -> [Vec<String>; 2] {
    let mut lines = [Vec::new(), Vec::new()];
    for (slot, constant) in [true, false].into_iter().enumerate() {
        for id in &program.globals {
            let var = program.var(*id);
            if (var.kind == VarKind::Const) == constant {
                lines[slot].push(line(*id, var, constant));
            }
        }
    }
    lines
}

fn write_globals(w: &mut Writer, prefix: &str, program: &Program, globals: [Vec<String>; 2]) {
    write_notes(w, prefix, program);
    for group in globals {
        w.blank();
        for line in group {
            w.line(line);
        }
    }
}

fn holder_lines(
    program: &Program,
    names: &Names,
    mut line: impl FnMut(&str, &Holder) -> String,
) -> Vec<String> {
    program
        .link
        .holders
        .iter()
        .map(|holder| line(names.var(holder.var), holder))
        .collect()
}

fn write_holders(w: &mut Writer, holders: Vec<String>) {
    if !holders.is_empty() {
        w.blank();
    }
    for line in holders {
        w.line(line);
    }
}

fn compound_line(target: &str, op: BinOp, rhs: Option<String>, end: &str) -> String {
    match rhs {
        None => {
            let suffix = if op == BinOp::Add { "++" } else { "--" };
            format!("{target}{suffix}{end}")
        }
        Some(rhs) => {
            let symbol = match op {
                BinOp::Add => "+=",
                BinOp::Sub => "-=",
                _ => "*=",
            };
            format!("{target} {symbol} {rhs}{end}")
        }
    }
}

fn indexed(name: Code, idx: Option<Code>) -> Code {
    match idx {
        Some(idx) => code::index(name, idx),
        None => name,
    }
}

fn substr_bounds(program: &Program, args: &[Expr]) -> (Expr, Expr) {
    let start = args.get(1).cloned().unwrap_or(Expr::Int(1));
    let length = args.get(2).cloned().unwrap_or(Expr::Int(0));
    let begin = fold(program, Expr::binary(BinOp::Sub, start, Expr::Int(1)));
    let end = fold(program, Expr::binary(BinOp::Add, begin.clone(), length));
    (begin, end)
}

fn routine_args(
    program: &Program,
    routine: RoutineId,
    args: &[Expr],
    mut lower: impl FnMut(&Expr, Option<&Type>, bool) -> Code,
) -> Vec<Code> {
    let target = program.routine(routine);
    let mut codes = Vec::new();
    for (position, arg) in args.iter().enumerate() {
        let ty = target
            .params
            .get(position)
            .map(|param| &program.var(*param).ty);
        codes.push(lower(arg, ty, program.link.by_content(routine, position)));
    }
    codes
}

fn sql_head(sql: &Sql, java: bool) -> (&'static str, Vec<String>) {
    let mut args: Vec<String> = Vec::new();
    if let Some(cursor) = sql.cursor() {
        args.push(quote(cursor, java));
    }
    let name = match &sql.action {
        SqlAction::Query => "sqlQuery",
        SqlAction::Update => "sqlUpdate",
        SqlAction::Commit | SqlAction::Rollback => "sqlCommand",
        SqlAction::Open(_) => "sqlOpen",
        SqlAction::Fetch(_) => "sqlFetch",
        SqlAction::Close(_) => "sqlClose",
    };
    if !matches!(sql.action, SqlAction::Fetch(_) | SqlAction::Close(_)) {
        args.push(quote(&sql.text, java));
    }
    (name, args)
}

fn sql_verb(action: &SqlAction) -> &'static str {
    match action {
        SqlAction::Query => "query",
        SqlAction::Update => "update",
        SqlAction::Commit => "commit",
        SqlAction::Rollback => "rollback",
        SqlAction::Open(_) => "open",
        SqlAction::Fetch(_) => "fetch",
        SqlAction::Close(_) => "close",
    }
}

fn sql_arguments(sql: &Sql, quote: fn(&str) -> String) -> (Vec<String>, bool) {
    let mut args: Vec<String> = Vec::new();
    if let Some(cursor) = sql.cursor() {
        args.push(quote(cursor));
    }
    let carries = matches!(
        sql.action,
        SqlAction::Query | SqlAction::Update | SqlAction::Open(_)
    );
    if carries {
        args.push(quote(&sql.text));
    }
    (args, carries)
}

fn sql_outcome(
    sql: &Sql,
    program: &Program,
    syntax: &SqlSyntax,
    mut assign: impl FnMut(&Place, &str) -> String,
) -> SqlOutcome {
    SqlOutcome {
        code: sql.code.as_ref().map(|place| assign(place, syntax.code)),
        state: sql.state.as_ref().map(|place| assign(place, syntax.state)),
        rows: sql
            .into
            .iter()
            .enumerate()
            .map(|(column, target)| {
                let value = format!("{}[{column}]", syntax.row);
                SqlFetch {
                    assign: assign(
                        &target.place,
                        &syntax.convert(target.place.ty(program), &value, target.width),
                    ),
                    indicator: target
                        .indicator
                        .as_ref()
                        .map(|place| [assign(place, "-1"), assign(place, "0")]),
                    value,
                }
            })
            .collect(),
    }
}

fn write_sql_outcome(w: &mut Writer, outcome: SqlOutcome, syntax: &SqlSyntax) {
    let close = |w: &mut Writer| match syntax.close {
        "" => w.dedent(),
        text => w.close(text),
    };
    if let Some(target) = outcome.code {
        w.line(target);
    }
    if let Some(target) = outcome.state {
        w.line(target);
    }
    if outcome.rows.is_empty() {
        return;
    }
    w.open(syntax.guard);
    for row in outcome.rows {
        match row.indicator {
            Some([absent, present]) => {
                w.open(syntax.absent.replace("{value}", &row.value));
                w.line(absent);
                w.close_open(syntax.otherwise);
                w.line(present);
                w.line(row.assign);
                close(w);
            }
            None => w.line(row.assign),
        }
    }
    close(w);
}

pub fn harvest(
    source: &'static str,
    base: &'static str,
    definitions: &[&str],
    imports: &[&str],
    separator: char,
) -> Vec<&'static str> {
    let mut words: Vec<&'static str> = base.split_whitespace().collect();
    let identifier = |text: &'static str| {
        let end = text
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
            .unwrap_or(text.len());
        let word = &text[..end];
        (!word.is_empty() && !word.starts_with(|ch: char| ch.is_ascii_digit())).then_some(word)
    };
    for prefix in definitions {
        for (at, _) in source.match_indices(prefix) {
            if let Some(word) = identifier(&source[at + prefix.len()..]) {
                words.push(word);
            }
        }
    }
    for prefix in imports {
        for (at, _) in source.match_indices(prefix) {
            let rest = &source[at + prefix.len()..];
            let path = &rest[..rest.find('"').unwrap_or(0)];
            let last = path.rsplit(separator).next().unwrap_or(path);
            if let Some(word) = identifier(&path[path.len() - last.len()..]) {
                words.push(word);
            }
        }
    }
    words.sort_unstable();
    words.dedup();
    words
}

pub struct Style {
    pub snake: bool,
    pub reserved: &'static [&'static str],
    pub entry: &'static str,
    pub public_pascal: bool,
}

pub struct Names {
    pub vars: Vec<String>,
    pub routines: Vec<String>,
    pub classes: Vec<String>,
    pub entry: String,
    taken: HashSet<String>,
}

impl Names {
    pub fn var(&self, id: VarId) -> &str {
        &self.vars[id.0]
    }

    pub fn class(&self, id: super::ir::ClassId) -> &str {
        &self.classes[id.0]
    }

    pub fn routine(&self, id: super::ir::RoutineId) -> &str {
        &self.routines[id.0]
    }

    pub fn fresh(&self, base: &str, depth: usize) -> String {
        let mut candidate = if depth == 0 {
            base.to_string()
        } else {
            format!("{base}{}", depth + 1)
        };
        let mut counter = depth + 2;
        while self.taken.contains(&candidate) {
            candidate = format!("{base}{counter}");
            counter += 1;
        }
        candidate
    }
}

fn convert(style: &Style, raw: &str) -> String {
    if style.snake {
        names::snake(raw)
    } else {
        names::camel(raw)
    }
}

fn unique(style: &Style, base: String, taken: &mut HashSet<String>, suffix: &str) -> String {
    let mut candidate = base.clone();
    if style.reserved.contains(&candidate.as_str()) || candidate == style.entry {
        candidate = if style.snake {
            format!("{base}_{}", suffix.to_ascii_lowercase())
        } else {
            format!("{base}{suffix}")
        };
    }
    let stem = candidate.clone();
    let mut counter = 2;
    while taken.contains(&candidate) || style.reserved.contains(&candidate.as_str()) {
        candidate = format!("{stem}{counter}");
        counter += 1;
    }
    taken.insert(candidate.clone());
    candidate
}

pub fn assign_names(program: &Program, style: &Style) -> Names {
    let mut taken: HashSet<String> = style.reserved.iter().map(|word| word.to_string()).collect();
    taken.insert(style.entry.to_string());
    let mut vars = vec![String::new(); program.vars.len()];
    let link = &program.link;
    for word in &link.taken {
        taken.insert(word.clone());
    }
    for (id, name) in &link.var_names {
        if let Some(slot) = vars.get_mut(id.0) {
            *slot = name.clone();
        }
        let root = name.split('.').next().unwrap_or(name);
        taken.insert(root.to_string());
    }
    for id in &program.globals {
        if link.var_names.contains_key(id) {
            continue;
        }
        let var = program.var(*id);
        let base = if var.kind == VarKind::Const {
            names::upper_snake(&var.display)
        } else {
            convert(style, &var.display)
        };
        vars[id.0] = unique(style, base, &mut taken, "Value");
    }
    let mut routines = Vec::with_capacity(program.routines.len());
    for (position, routine) in program.routines.iter().enumerate() {
        if program.is_method(super::ir::RoutineId(position)) {
            routines.push(String::new());
            continue;
        }
        if let Some(name) = link.routine_names.get(&super::ir::RoutineId(position)) {
            routines.push(name.clone());
            continue;
        }
        let base = if style.public_pascal && routine.public {
            names::pascal(&routine.display)
        } else {
            convert(style, &routine.display)
        };
        routines.push(unique(style, base, &mut taken, "Proc"));
    }
    let mut classes = vec![String::new(); program.classes.len()];
    if !program.classes.is_empty() {
        taken.insert(names::pascal(&program.name));
    }
    for (position, class) in program.classes.iter().enumerate() {
        let display = class_display(&class.display);
        classes[position] = unique(style, names::pascal(&display), &mut taken, "Class");
    }
    member_names(program, style, &taken, &mut vars, &mut routines);
    let mut all = taken.clone();
    for routine in &program.routines {
        let mut scope = taken.clone();
        for id in routine.params.iter().chain(routine.locals.iter()) {
            if link.var_names.contains_key(id) {
                continue;
            }
            let var = program.var(*id);
            let base = match var.kind {
                VarKind::Result => "result".to_string(),
                VarKind::Const => names::upper_snake(&var.display),
                _ => convert(style, &var.display),
            };
            let name = unique(style, base, &mut scope, "Value");
            all.insert(name.clone());
            vars[id.0] = name;
        }
    }
    Names {
        vars,
        routines,
        classes,
        entry: style.entry.to_string(),
        taken: all,
    }
}

fn class_display(display: &str) -> String {
    if display == "Exception" {
        return "DelphiException".into();
    }
    let mut chars = display.chars();
    match (chars.next(), chars.next()) {
        (Some('T' | 't'), Some(second)) if second.is_ascii_uppercase() => display[1..].to_string(),
        _ => display.to_string(),
    }
}

fn field_display(display: &str) -> String {
    let mut chars = display.chars();
    match (chars.next(), chars.next()) {
        (Some('F' | 'f'), Some(second)) if second.is_ascii_uppercase() || second == '_' => {
            display[1..].trim_start_matches('_').to_string()
        }
        _ => display.to_string(),
    }
}

fn member_names(
    program: &Program,
    style: &Style,
    taken: &HashSet<String>,
    vars: &mut [String],
    routines: &mut [String],
) {
    let mut scopes: Vec<Option<HashSet<String>>> = vec![None; program.classes.len()];
    let mut constructors: Vec<std::collections::HashMap<String, String>> =
        vec![std::collections::HashMap::new(); program.classes.len()];
    let mut seen: HashSet<(usize, String)> = HashSet::new();
    for (position, class) in program.classes.iter().enumerate() {
        let id = super::ir::ClassId(position);
        let root = program.root_class(id);
        let scope = scopes[root.0].get_or_insert_with(|| taken.clone());
        for field in &class.fields {
            let var = program.var(*field);
            let base = convert(style, &field_display(&var.display));
            vars[field.0] = unique(style, base, scope, "Field");
        }
        for routine in &class.methods {
            let Some(method) = program.method(*routine) else {
                continue;
            };
            let display = &program.routine(*routine).display;
            if let Some(parent) = method.overrides {
                routines[routine.0] = routines[parent.0].clone();
                continue;
            }
            if method.kind == super::ir::MethodKind::Constructor {
                let key = display.to_ascii_lowercase();
                let repeated = !seen.insert((position, key.clone()));
                if !repeated && let Some(name) = constructors[root.0].get(&key) {
                    routines[routine.0] = name.clone();
                    continue;
                }
                let name = unique(style, convert(style, display), scope, "Ctor");
                constructors[root.0]
                    .entry(key)
                    .or_insert_with(|| name.clone());
                routines[routine.0] = name;
                continue;
            }
            routines[routine.0] = unique(style, convert(style, display), scope, "Method");
        }
    }
}

pub fn quote(text: &str, java: bool) -> String {
    quote_with(text, |code| {
        if java && code < 0x100 {
            format!("\\{code:03o}")
        } else {
            format!("\\u{code:04x}")
        }
    })
}

pub fn quote_rust(text: &str) -> String {
    quote_with(text, |code| format!("\\u{{{code:x}}}"))
}

pub fn invisible(ch: char) -> bool {
    let code = ch as u32;
    code < 0x20
        || (0x7f..=0x9f).contains(&code)
        || (0x200b..=0x200f).contains(&code)
        || (0x2028..=0x202e).contains(&code)
        || (0x2060..=0x2069).contains(&code)
        || code == 0xfeff
}

fn quote_with(text: &str, escape: impl Fn(u32) -> String) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if invisible(ch) => out.push_str(&escape(ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

pub fn comment_safe(text: &str) -> String {
    let ascii: String = text
        .chars()
        .map(|ch| match ch {
            '\\' => '/',
            ' '..='~' => ch,
            _ => '?',
        })
        .collect();
    ascii.replace("*/", "* /")
}

pub const TODO_MAX_LINES: usize = 40;
pub const TODO_MAX_BYTES: usize = 4096;

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn source_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            comment_safe(line.trim_end_matches('\r'))
                .trim_end()
                .to_string()
        })
        .collect();
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    while lines.first().is_some_and(|line| line.is_empty()) {
        lines.remove(0);
    }
    if let Some(first) = lines.first_mut() {
        *first = first.trim_start().to_string();
    }
    let common = lines
        .iter()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| indent_of(line))
        .min()
        .unwrap_or(0);
    for line in lines.iter_mut().skip(1) {
        let cut = common.min(indent_of(line));
        *line = line[cut..].to_string();
    }
    lines
}

pub fn todo_lines(todo: &super::ir::Todo, line: Option<usize>) -> Vec<String> {
    let mut out = todo_body(todo, line);
    if let Some(hint) = todo_hint(todo.code) {
        out.push(format!("  {hint}"));
    }
    out
}

fn todo_hint(code: &str) -> Option<&'static str> {
    match code {
        "COBOL-GOTO" => {
            Some("sin el salto, el flujo sigue de largo; revisar si corresponde return o break")
        }
        _ => None,
    }
}

fn todo_body(todo: &super::ir::Todo, line: Option<usize>) -> Vec<String> {
    let mut header = format!("TODO(legacy2modern): {}", todo.code);
    if let Some(line) = line {
        header.push_str(&format!(" (linea {line})"));
    }
    let lines = source_lines(&todo.text);
    match lines.as_slice() {
        [] => return vec![header],
        [single] if single.len() <= TODO_MAX_BYTES => {
            return vec![format!("{header} {single}")];
        }
        _ => {}
    }
    let mut out = vec![header];
    let mut bytes = 0;
    let mut shown = 0;
    for text in &lines {
        if shown == TODO_MAX_LINES || bytes + text.len() > TODO_MAX_BYTES {
            break;
        }
        bytes += text.len();
        out.push(format!("  {text}"));
        shown += 1;
    }
    if shown == 0
        && let Some(first) = lines.first()
    {
        out.push(format!("  {}", &first[..TODO_MAX_BYTES.min(first.len())]));
    }
    if shown < lines.len() {
        let rest = lines.len() - shown;
        let source = match line {
            Some(line) => format!("ver fuente linea {line}"),
            None => "ver fuente".to_string(),
        };
        out.push(format!("  ... ({rest} lineas mas, {source})"));
    }
    out
}

pub fn write_todo(w: &mut Writer, marker: &str, todo: &super::ir::Todo, line: Option<usize>) {
    for text in todo_lines(todo, line) {
        w.line(format!("{marker} {}", text.trim_end()));
    }
}

pub fn write_notes(w: &mut Writer, marker: &str, program: &Program) {
    for (position, todo) in program.notes.iter().enumerate() {
        write_todo(w, marker, todo, program.note_lines.get(position).copied());
    }
}

pub fn sql_routines(program: &Program) -> BTreeSet<super::ir::RoutineId> {
    let mut direct = BTreeSet::new();
    let mut calls: Vec<(super::ir::RoutineId, super::ir::RoutineId)> = Vec::new();
    for (position, routine) in program.routines.iter().enumerate() {
        let id = super::ir::RoutineId(position);
        walk_stmts(&routine.body, &mut |stmt| {
            if matches!(stmt, Stmt::Sql(_)) {
                direct.insert(id);
            }
            if let Stmt::Call { routine, .. } = stmt {
                calls.push((id, *routine));
            }
            for expr in stmt.exprs() {
                expr.walk(&mut |inner| {
                    if let Expr::Call(routine, _) = inner {
                        calls.push((id, *routine));
                    }
                });
            }
        });
    }
    loop {
        let before = direct.len();
        for (caller, callee) in &calls {
            if direct.contains(callee) {
                direct.insert(*caller);
            }
        }
        if direct.len() == before {
            return direct;
        }
    }
}

pub fn entry_uses_sql(program: &Program, routines: &BTreeSet<super::ir::RoutineId>) -> bool {
    let mut found = false;
    walk_stmts(&program.entry, &mut |stmt| match stmt {
        Stmt::Sql(_) => found = true,
        Stmt::Call { routine, .. } if routines.contains(routine) => found = true,
        _ => {}
    });
    found
}

pub enum Piece<'a> {
    Text(String),
    Value(&'a Expr, Spec),
}

fn format_pieces(parts: &[Part]) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    for part in parts {
        match part {
            Part::Text(text) => pieces.push(Piece::Text(text.clone())),
            Part::Value(value, spec) => pieces.push(Piece::Value(value, *spec)),
        }
    }
    pieces
}

fn push_text(out: &mut Vec<Piece<'_>>, text: String) {
    if let Some(Piece::Text(previous)) = out.last_mut() {
        previous.push_str(&text);
    } else {
        out.push(Piece::Text(text));
    }
}

pub fn concat_parts<'a>(program: &Program, expr: &'a Expr, out: &mut Vec<Piece<'a>>) {
    match expr {
        Expr::Binary(BinOp::Add, left, right) if expr.ty(program) == Type::Str => {
            concat_parts(program, left, out);
            concat_parts(program, right, out);
        }
        _ => piece(program, expr, out),
    }
}

fn piece<'a>(program: &Program, expr: &'a Expr, out: &mut Vec<Piece<'a>>) {
    match expr {
        Expr::Str(text) => push_text(out, text.clone()),
        Expr::Int(value) => push_text(out, value.to_string()),
        Expr::Format(parts) => {
            for part in parts {
                match part {
                    Part::Text(text) => push_text(out, text.clone()),
                    Part::Value(value, spec) => out.push(Piece::Value(value, *spec)),
                }
            }
        }
        Expr::Builtin(Builtin::Fixed(digits), args) if args.len() == 1 => {
            out.push(Piece::Value(&args[0], Spec::Fixed(*digits)))
        }
        Expr::Builtin(Builtin::ToStr, args) if args.len() == 1 => {
            let inner = &args[0];
            let ty = inner.ty(program);
            if ty == Type::Str {
                concat_parts(program, inner, out)
            } else if ty == Type::Float && literal_number(inner).is_none() {
                out.push(Piece::Value(expr, Spec::Plain))
            } else {
                out.push(Piece::Value(inner, Spec::Plain))
            }
        }
        Expr::Binary(BinOp::Add, _, _) if expr.ty(program) == Type::Str => {
            concat_parts(program, expr, out)
        }
        _ => out.push(Piece::Value(expr, Spec::Plain)),
    }
}

pub fn log_pieces<'a>(program: &Program, parts: &'a [Expr]) -> Vec<Piece<'a>> {
    let mut out = Vec::new();
    for part in parts {
        piece(program, part, &mut out);
    }
    out
}

pub fn has_literal_text(pieces: &[Piece<'_>]) -> bool {
    pieces.iter().any(|piece| matches!(piece, Piece::Text(_)))
}

pub fn has_break(body: &[Stmt]) -> bool {
    body.iter().any(|stmt| match stmt {
        Stmt::Break | Stmt::Continue => true,
        Stmt::While { .. } | Stmt::DoUntil { .. } | Stmt::For { .. } | Stmt::Times { .. } => false,
        other => other.children().iter().any(|child| has_break(child)),
    })
}

pub fn switch_has_break(arms: &[Arm], default: &Option<Vec<Stmt>>) -> bool {
    arms.iter().any(|arm| has_break(&arm.body)) || default.as_ref().is_some_and(|d| has_break(d))
}

pub fn literal_labels(program: &Program, subject: &Expr, arms: &[Arm], allow_long: bool) -> bool {
    let subject_ty = subject.ty(program);
    let int_like = subject_ty == Type::Int || (allow_long && subject_ty == Type::Long);
    if !int_like && subject_ty != Type::Str {
        return false;
    }
    let mut seen = BTreeSet::new();
    arms.iter().all(|arm| {
        arm.labels.iter().all(|label| match label {
            Label::Value(Expr::Int(value)) if int_like => seen.insert(value.to_string()),
            Label::Value(Expr::Str(text)) if subject_ty == Type::Str => {
                seen.insert(format!("s{text}"))
            }
            _ => false,
        })
    })
}

pub fn label_condition(subject: Option<&Expr>, label: &Label) -> Expr {
    match (subject, label) {
        (_, Label::Cond(cond)) => cond.clone(),
        (Some(subject), Label::Value(value)) => {
            Expr::binary(BinOp::Eq, subject.clone(), value.clone())
        }
        (Some(subject), Label::Range(low, high)) => Expr::binary(
            BinOp::And,
            Expr::binary(BinOp::Ge, subject.clone(), low.clone()),
            Expr::binary(BinOp::Le, subject.clone(), high.clone()),
        ),
        (None, Label::Value(value)) => value.clone(),
        (None, Label::Range(low, _)) => low.clone(),
    }
}

pub fn arm_condition(subject: Option<&Expr>, arm: &Arm) -> Expr {
    let mut conditions = arm
        .labels
        .iter()
        .map(|label| label_condition(subject, label));
    let first = conditions.next().unwrap_or(Expr::Bool(false));
    conditions.fold(first, |acc, next| Expr::binary(BinOp::Or, acc, next))
}

pub fn switch_to_if(subject: Option<&Expr>, arms: &[Arm], default: &Option<Vec<Stmt>>) -> Stmt {
    let mut tail = default.clone().unwrap_or_default();
    for arm in arms.iter().rev() {
        tail = vec![Stmt::If {
            cond: arm_condition(subject, arm),
            then_body: arm.body.clone(),
            else_body: tail,
        }];
    }
    tail.pop().unwrap_or(Stmt::If {
        cond: Expr::Bool(false),
        then_body: Vec::new(),
        else_body: Vec::new(),
    })
}

pub fn assigned_globals(program: &Program, body: &[Stmt]) -> BTreeSet<VarId> {
    let mut out = BTreeSet::new();
    walk_stmts(body, &mut |stmt| {
        if let Stmt::Sql(sql) = stmt {
            for place in sql.places() {
                if program.var(place.var).kind == VarKind::Global
                    && !program.views.contains_key(&place.var)
                {
                    out.insert(place.var);
                }
            }
        }
        let var = match stmt {
            Stmt::Assign { place, .. } => Some(place.var),
            Stmt::For { var, .. } => Some(*var),
            _ => None,
        };
        if let Some(var) = var
            && program.var(var).kind == VarKind::Global
            && !program.views.contains_key(&var)
        {
            out.insert(var);
        }
    });
    out
}

pub fn read_vars(body: &[Stmt]) -> BTreeSet<VarId> {
    let mut out = BTreeSet::new();
    walk_stmts(body, &mut |stmt| {
        if let Stmt::For { var, .. } = stmt {
            out.insert(*var);
        }
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| {
                if let Expr::Var(id) | Expr::Index(id, _) = inner {
                    out.insert(*id);
                }
            });
        }
    });
    out
}

pub fn compound_op<'a>(
    program: &Program,
    place: &super::ir::Place,
    value: &'a Expr,
    decimal_ok: bool,
) -> Option<(BinOp, &'a Expr)> {
    let Expr::Binary(op, left, right) = value else {
        return None;
    };
    if !matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul) {
        return None;
    }
    if **left != place.as_expr() {
        return None;
    }
    let target = place.ty(program);
    let value_ty = value.ty(program);
    let compatible = match (&target, &value_ty) {
        (Type::Int, Type::Int) | (Type::Long, Type::Int | Type::Long) => true,
        (Type::Float, other) => other.is_numeric() && !matches!(other, Type::Decimal(_)),
        (Type::Decimal(scale), Type::Decimal(value_scale)) => decimal_ok && value_scale <= scale,
        (Type::Str, Type::Str) => *op == BinOp::Add && right.ty(program) == Type::Str,
        _ => false,
    };
    compatible.then_some((*op, right.as_ref()))
}

pub fn is_library(program: &Program) -> bool {
    program.kind == ProgramKind::Library
}

pub fn decimal_unit(scale: u32) -> String {
    if scale == 0 {
        "1".to_string()
    } else {
        format!("0.{}1", "0".repeat(scale as usize - 1))
    }
}

pub fn power_of_ten(scale: u32) -> String {
    format!("1{}", "0".repeat(scale as usize))
}

pub fn scaled_literal(text: &str, scale: u32, half_up: bool) -> Option<String> {
    let (negative, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.trim_start_matches('+')),
    };
    let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
    if !whole
        .chars()
        .chain(fraction.chars())
        .all(|ch| ch.is_ascii_digit())
    {
        return None;
    }
    let width = scale as usize;
    let kept: String = fraction.chars().take(width).collect();
    let padded = format!("{kept:0<width$}");
    let round_up = half_up && fraction.chars().nth(width).is_some_and(|ch| ch >= '5');
    let mut value: u128 = format!("{}{padded}", if whole.is_empty() { "0" } else { whole })
        .parse()
        .ok()?;
    if round_up {
        value += 1;
    }
    let unit = 10u128.checked_pow(scale)?;
    let (integer, rest) = (value / unit, value % unit);
    let digits = if scale == 0 {
        integer.to_string()
    } else if integer == 0 {
        rest.to_string()
    } else {
        format!("{integer}_{rest:0width$}")
    };
    let sign = if negative && value != 0 { "-" } else { "" };
    Some(format!("{sign}{digits}"))
}

pub fn literal_number(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Int(value) => Some(value.to_string()),
        Expr::Dec(text) | Expr::Real(text) => Some(text.clone()),
        Expr::Unary(super::ir::UnOp::Neg, inner) => {
            let text = literal_number(inner)?;
            Some(match text.strip_prefix('-') {
                Some(rest) => rest.to_string(),
                None => format!("-{text}"),
            })
        }
        _ => None,
    }
}

pub fn literal_scale(text: &str) -> u32 {
    text.split_once('.')
        .map(|(_, fraction)| fraction.len() as u32)
        .unwrap_or(0)
}

pub const DIVISION_SCALE: u32 = 8;

pub fn natural_scale(program: &Program, expr: &Expr, want: u32) -> u32 {
    let ty = expr.ty(program);
    if ty.is_integral() {
        return 0;
    }
    if let Some(text) = literal_number(expr) {
        return literal_scale(&text);
    }
    if let Some(scale) = constant_scale(program, expr) {
        return scale;
    }
    if ty == Type::Float && !exact_tree(program, expr) {
        return want;
    }
    match expr {
        Expr::Unary(_, inner) => natural_scale(program, inner, want),
        Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mod, left, right) => {
            natural_scale(program, left, want).max(natural_scale(program, right, want))
        }
        Expr::Binary(BinOp::Mul, left, right) => {
            let inner = want.max(DIVISION_SCALE);
            natural_scale(program, left, inner) + natural_scale(program, right, inner)
        }
        Expr::Binary(BinOp::Pow, left, right) => match power_exponent(right) {
            Some(exponent) => natural_scale(program, left, want) * exponent,
            None => want,
        },
        Expr::Builtin(Builtin::Abs, args) if args.len() == 1 => {
            natural_scale(program, &args[0], want)
        }
        Expr::Builtin(Builtin::NumVal, _) => want.max(DIVISION_SCALE),
        _ => match ty {
            Type::Decimal(scale) if scale < super::ir::UNBOUNDED_SCALE => scale,
            _ => want,
        },
    }
}

pub fn power_exponent(expr: &Expr) -> Option<u32> {
    match expr {
        Expr::Int(value) if (1..=6).contains(value) => Some(*value as u32),
        _ => None,
    }
}

pub fn constant_scale(program: &Program, expr: &Expr) -> Option<u32> {
    let Expr::Var(id) = expr else {
        return None;
    };
    let var = program.var(*id);
    if var.kind != VarKind::Const || var.ty != Type::Float {
        return None;
    }
    var.init
        .as_ref()
        .and_then(literal_number)
        .map(|text| literal_scale(&text))
}

pub fn exact_tree(program: &Program, expr: &Expr) -> bool {
    if literal_number(expr).is_some()
        || expr.ty(program).is_integral()
        || constant_scale(program, expr).is_some()
    {
        return true;
    }
    match expr {
        Expr::Unary(super::ir::UnOp::Neg, inner) => exact_tree(program, inner),
        Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul, left, right) => {
            exact_tree(program, left) && exact_tree(program, right)
        }
        _ => false,
    }
}

pub const COBOL_DIVISION_DIGITS: u32 = 38;
pub const FLOAT_SCALE: u32 = 8;
pub const NUMVAL_SCALE: u32 = 18;

pub fn exact_scale(program: &Program, expr: &Expr) -> u32 {
    let ty = expr.ty(program);
    if ty.is_integral() {
        return 0;
    }
    if let Some(text) = literal_number(expr) {
        return literal_scale(&text);
    }
    if let Some(scale) = constant_scale(program, expr) {
        return scale;
    }
    if ty == Type::Float && !exact_tree(program, expr) {
        return FLOAT_SCALE;
    }
    match expr {
        Expr::Unary(_, inner) => exact_scale(program, inner),
        Expr::Binary(BinOp::Add | BinOp::Sub | BinOp::Mod, left, right) => {
            exact_scale(program, left).max(exact_scale(program, right))
        }
        Expr::Binary(BinOp::Mul, left, right) => {
            exact_scale(program, left) + exact_scale(program, right)
        }
        Expr::Binary(BinOp::Div, left, right) => {
            division_scale(exact_scale(program, left), exact_scale(program, right))
        }
        Expr::Binary(BinOp::Pow, left, right) => match power_exponent(right) {
            Some(exponent) => exact_scale(program, left) * exponent,
            None => FLOAT_SCALE,
        },
        Expr::Builtin(Builtin::Abs, args) if args.len() == 1 => exact_scale(program, &args[0]),
        Expr::Builtin(Builtin::NumVal, _) => NUMVAL_SCALE,
        _ => match ty {
            Type::Decimal(scale) if scale < super::ir::UNBOUNDED_SCALE => scale,
            _ => FLOAT_SCALE,
        },
    }
}

pub fn division_scale(dividend: u32, divisor: u32) -> u32 {
    (dividend + COBOL_DIVISION_DIGITS).saturating_sub(divisor)
}

pub fn constant_literal(program: &Program, expr: &Expr) -> Option<String> {
    let Expr::Var(id) = expr else {
        return None;
    };
    let var = program.var(*id);
    if var.kind != VarKind::Const || !var.ty.is_numeric() {
        return None;
    }
    var.init.as_ref().and_then(literal_number)
}

fn bounds(program: &Program, expr: &Expr) -> Option<(f64, f64)> {
    if let Some(text) = literal_number(expr) {
        let value: f64 = text.parse().ok()?;
        return Some((value, value));
    }
    match expr {
        Expr::Var(id) | Expr::Index(id, _) => {
            let picture = program.pictures.get(id)?;
            let high = picture_limit(picture) - picture_unit(picture);
            Some((if picture.signed { -high } else { 0.0 }, high))
        }
        Expr::Unary(super::ir::UnOp::Neg, inner) => {
            let (low, high) = bounds(program, inner)?;
            Some((-high, -low))
        }
        Expr::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), left, right) => {
            let (a, b) = bounds(program, left)?;
            let (c, d) = bounds(program, right)?;
            Some(match op {
                BinOp::Add => (a + c, b + d),
                BinOp::Sub => (a - d, b - c),
                _ => {
                    let products = [a * c, a * d, b * c, b * d];
                    let low = products.iter().copied().fold(f64::INFINITY, f64::min);
                    let high = products.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    (low, high)
                }
            })
        }
        _ => None,
    }
}

fn picture_limit(picture: &Picture) -> f64 {
    10f64.powi(picture.digits as i32)
}

fn picture_unit(picture: &Picture) -> f64 {
    10f64.powi(-(picture.scale as i32))
}

pub fn store_picture(program: &Program, place: &Place, value: &Expr) -> Option<Picture> {
    let picture = *program.pictures.get(&place.var)?;
    if !place.ty(program).is_numeric() {
        return None;
    }
    if picture.digits + picture.scale > EXACT_DIGITS {
        return (!exact_fit(program, value, &picture)).then_some(picture);
    }
    let high = picture_limit(&picture) - picture_unit(&picture);
    let low = if picture.signed { -high } else { 0.0 };
    match bounds(program, value) {
        Some((min, max)) if min >= low && max <= high => None,
        _ => Some(picture),
    }
}

pub const EXACT_DIGITS: u32 = 15;

fn exact_fit(program: &Program, value: &Expr, picture: &Picture) -> bool {
    let Some((min, max, scale)) = exact_bounds(program, value) else {
        return false;
    };
    let common = scale.max(picture.scale);
    let lift = |value: i128, from: u32| {
        10i128
            .checked_pow(common - from)
            .and_then(|factor| value.checked_mul(factor))
    };
    let high = 10i128
        .checked_pow(picture.digits + picture.scale)
        .and_then(|limit| lift(limit - 1, picture.scale));
    match (lift(min, scale), lift(max, scale), high) {
        (Some(min), Some(max), Some(high)) => {
            min >= if picture.signed { -high } else { 0 } && max <= high
        }
        _ => false,
    }
}

fn exact_bounds(program: &Program, expr: &Expr) -> Option<(i128, i128, u32)> {
    if let Some(text) = literal_number(expr) {
        let scale = literal_scale(&text);
        let value: i128 = scaled_literal(&text, scale, false)?
            .replace('_', "")
            .parse()
            .ok()?;
        return Some((value, value, scale));
    }
    match expr {
        Expr::Var(id) | Expr::Index(id, _) => {
            let picture = program.pictures.get(id)?;
            let high = 10i128.checked_pow(picture.digits + picture.scale)? - 1;
            Some((if picture.signed { -high } else { 0 }, high, picture.scale))
        }
        Expr::Unary(super::ir::UnOp::Neg, inner) => {
            let (low, high, scale) = exact_bounds(program, inner)?;
            Some((-high, -low, scale))
        }
        Expr::Binary(BinOp::Mul, left, right) => {
            let (a, b, ls) = exact_bounds(program, left)?;
            let (c, d, rs) = exact_bounds(program, right)?;
            let products = [
                a.checked_mul(c)?,
                a.checked_mul(d)?,
                b.checked_mul(c)?,
                b.checked_mul(d)?,
            ];
            let low = products.iter().copied().min()?;
            let high = products.iter().copied().max()?;
            Some((low, high, ls.checked_add(rs)?))
        }
        Expr::Binary(op @ (BinOp::Add | BinOp::Sub), left, right) => {
            let (a, b, ls) = exact_bounds(program, left)?;
            let (c, d, rs) = exact_bounds(program, right)?;
            let scale = ls.max(rs);
            let lift =
                |value: i128, from: u32| value.checked_mul(10i128.checked_pow(scale - from)?);
            let (a, b, c, d) = (lift(a, ls)?, lift(b, ls)?, lift(c, rs)?, lift(d, rs)?);
            Some(if *op == BinOp::Add {
                (a.checked_add(c)?, b.checked_add(d)?, scale)
            } else {
                (a.checked_sub(d)?, b.checked_sub(c)?, scale)
            })
        }
        _ => None,
    }
}

pub fn picture_width(picture: &Picture, ty: &Type) -> u32 {
    match ty {
        Type::Decimal(scale) => picture.digits + scale,
        _ => picture.digits,
    }
}

pub fn may_exceed(program: &Program, expr: &Expr, limit: f64) -> bool {
    match bounds(program, expr) {
        Some((low, high)) => low.abs().max(high.abs()) >= limit,
        None => {
            let mut risky = false;
            expr.walk(&mut |inner| {
                if matches!(inner, Expr::Binary(BinOp::Mul | BinOp::Pow, ..)) {
                    risky = true;
                }
            });
            risky
        }
    }
}
