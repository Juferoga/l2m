use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::ast::{
    self, ArithOp, ClassTest, DivideMode, ExitKind, Fig, IssueKind, Literal, Loop, Object, RelOp,
    SetMode, StmtKind, Subject, Target,
};
use super::sql::{self, Host, Parsed};
use crate::engine::ir::{
    Arm, BinOp, Builtin, EntryParam, Expr, Extern, Holder, Label, Picture, Place, Program, Round,
    Routine, RoutineId, Sql, SqlAction, SqlInto, Stmt, StorageFormat, StorageView, Todo, Type,
    UnOp, Var, VarId, VarKind, negate,
};
use crate::engine::rules::{Code, Rule, Tracker};
use crate::engine::{Budget, EngineError};
use crate::model::{DisplayMode, SourceLanguage};

mod blocking;
pub(crate) mod dynamic;
mod files;
mod flow;
mod groups;
mod picture;
mod storage;

use picture::{
    EditMask, MAX_PICTURE_LENGTH, Pic, display_size, edit_mask, edited_blank, edited_width,
    fit_text, picture_info, picture_length, picture_type,
};

enum Sym {
    Field {
        var: VarId,
        array: bool,
    },
    Group,
    Cond {
        parent: String,
        values: Vec<(Literal, Option<Literal>)>,
    },
    Broken {
        code: Code,
        reason: String,
    },
}

struct Frame {
    level: u32,
    group: Option<String>,
    occurs: Option<u32>,
    depending: bool,
    broken: Option<(Code, String)>,
    redefines: bool,
}

enum Fail {
    Engine(EngineError),
    Skip(Code, String),
}

impl From<EngineError> for Fail {
    fn from(error: EngineError) -> Self {
        Fail::Engine(error)
    }
}

type R<T> = Result<T, Fail>;

fn skip<T>(code: Code, message: impl Into<String>) -> R<T> {
    Err(Fail::Skip(code, message.into()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ctx {
    Value,
    Display,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Hint {
    Display,
    Text,
    Int,
    Decimal(u32),
}

#[derive(Debug, Clone, Default)]
pub struct Env {
    pub project: bool,
    pub display: DisplayMode,
    pub copybook_groups: HashSet<String>,
    pub callees: HashMap<String, Callee>,
    pub copies: Vec<(String, usize)>,
    pub missing_copies: Vec<(String, usize, String)>,
    pub copy_issues: Vec<(usize, String)>,
}

#[derive(Debug, Clone)]
pub struct Callee {
    pub module: String,
    pub params: Option<Vec<Option<String>>>,
}

struct Lower<'a> {
    budget: &'a Budget,
    env: &'a Env,
    group_meta: HashMap<String, (u32, ast::Section, bool)>,
    records: HashMap<String, VarId>,
    externs: HashMap<String, RoutineId>,
    edits: HashMap<VarId, RoutineId>,
    program: Program,
    tracker: Tracker,
    syms: HashMap<String, Sym>,
    groups: BTreeMap<String, Vec<String>>,
    units: HashMap<String, usize>,
    routines: Vec<RoutineId>,
    pictures: HashMap<VarId, Pic>,
    sizes: HashMap<VarId, u32>,
    line: usize,
    temps: HashMap<&'static str, VarId>,
    garbage: u64,
    storage: u64,
    cursors: HashMap<String, (String, Vec<Host>)>,
    sqlcode: Option<VarId>,
    sqlstate: Option<VarId>,
    dynamic: BTreeMap<String, Option<BTreeSet<String>>>,
    files: HashMap<String, files::FileEntry>,
    record_files: HashMap<String, String>,
    data_items: &'a [ast::DataItem],
    group_items: HashMap<String, Vec<usize>>,
    item_fields: HashMap<usize, VarId>,
    field_items: HashMap<VarId, usize>,
    item_occurs: HashMap<usize, u32>,
    variable_tables: HashSet<VarId>,
    group_fillers: HashMap<usize, VarId>,
    group_raw: HashMap<VarId, VarId>,
    group_decoders: HashMap<groups::DisplayField, RoutineId>,
    sections: Vec<flow::SectionPlan>,
    unit_section: Vec<usize>,
    current_section: Option<usize>,
    flow: Option<flow::FlowContext>,
}

pub fn lower(
    ast: &ast::Program,
    name: Option<&str>,
    budget: &Budget,
) -> Result<(Program, Tracker), EngineError> {
    lower_with(ast, name, budget, &Env::default())
}

pub fn lower_with(
    ast: &ast::Program,
    name: Option<&str>,
    budget: &Budget,
    env: &Env,
) -> Result<(Program, Tracker), EngineError> {
    let mut lower = Lower {
        budget,
        env,
        group_meta: HashMap::new(),
        records: HashMap::new(),
        externs: HashMap::new(),
        edits: HashMap::new(),
        storage: 0,
        program: Program::new(SourceLanguage::Cobol),
        tracker: Tracker::default(),
        syms: HashMap::new(),
        groups: BTreeMap::new(),
        units: HashMap::new(),
        routines: Vec::new(),
        pictures: HashMap::new(),
        sizes: HashMap::new(),
        line: 0,
        temps: HashMap::new(),
        garbage: 0,
        cursors: HashMap::new(),
        sqlcode: None,
        sqlstate: None,
        dynamic: if env.project {
            dynamic::targets(ast)
        } else {
            BTreeMap::new()
        },
        files: HashMap::new(),
        record_files: HashMap::new(),
        data_items: &ast.items,
        group_items: HashMap::new(),
        item_fields: HashMap::new(),
        field_items: HashMap::new(),
        item_occurs: HashMap::new(),
        variable_tables: HashSet::new(),
        group_fillers: HashMap::new(),
        group_raw: HashMap::new(),
        group_decoders: HashMap::new(),
        sections: Vec::new(),
        unit_section: Vec::new(),
        current_section: None,
        flow: None,
    };
    lower.program.display = env.display;
    lower.program.name = name
        .map(str::to_string)
        .or_else(|| ast.program_id.clone())
        .unwrap_or_else(|| "LegacyProgram".to_string());
    lower.data(ast)?;
    lower.issues(ast);
    if env.project {
        lower.copies();
        lower.records(ast);
        lower.using(ast);
    }
    lower.sql_setup(ast);
    lower.files_setup(ast);
    lower.implicit(ast)?;
    lower.procedure(ast)?;
    lower.initialize_groups()?;
    lower.sync_group_storage();
    let recognized = ast.program_id.is_some()
        || !ast.items.is_empty()
        || lower.tracker.translated > 0
        || lower.garbage < lower.tracker.statements;
    if !recognized && lower.garbage > 0 {
        return Err(EngineError::NotRecognized("COBOL"));
    }
    for (var, picture) in &lower.pictures {
        if let Pic::Numeric(picture) = picture {
            lower.program.pictures.insert(*var, *picture);
        }
    }
    blocking::loops(&lower.program, &lower.syms, &mut lower.tracker);
    Ok((lower.program, lower.tracker))
}

fn place_integral(program: &Program, place: &Place) -> bool {
    matches!(place.ty(program), Type::Int | Type::Long)
}

fn number(text: &str) -> Expr {
    let text = text.trim_start_matches('+');
    if text.contains('.') {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let whole = match whole {
            "" => "0",
            "-" => "-0",
            other => other,
        };
        if fraction.is_empty() {
            return number(whole);
        }
        return Expr::Dec(format!("{whole}.{fraction}"));
    }
    match text.parse::<i64>() {
        Ok(value) => Expr::Int(value),
        Err(_) => Expr::Dec(text.to_string()),
    }
}

fn divides_by_zero(out: &[Stmt]) -> bool {
    let mut found = false;
    for stmt in out {
        if let Stmt::Assign { value, .. } = stmt {
            value.walk(&mut |inner| {
                if let Expr::Binary(BinOp::Div | BinOp::IntDiv, _, divisor) = inner
                    && literal_text(divisor).is_some_and(|text| {
                        text.trim_start_matches(['-', '+', '0', '.']).is_empty()
                    })
                {
                    found = true;
                }
            });
        }
    }
    found
}

fn literal_text(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Int(value) => Some(value.to_string()),
        Expr::Dec(text) | Expr::Real(text) | Expr::Str(text) => Some(text.clone()),
        _ => None,
    }
}

fn shared_text(text: &str) -> String {
    let mut result = String::new();
    for ch in text.chars() {
        if ('\u{e080}'..='\u{e0ff}').contains(&ch) {
            result.push(ch);
        } else {
            result.push_str(&storage::byte_text(ch.encode_utf8(&mut [0; 4]).as_bytes()));
        }
    }
    result
}

fn looks_numeric(text: &str) -> bool {
    let trimmed = text.trim();
    !trimmed.is_empty()
        && trimmed
            .trim_start_matches(['-', '+'])
            .chars()
            .all(|ch| ch.is_ascii_digit() || ch == '.')
        && trimmed.chars().filter(|ch| *ch == '.').count() <= 1
        && trimmed.chars().any(|ch| ch.is_ascii_digit())
}

const MAX_OCCURS_ELEMENTS: u64 = 100_000;
const MAX_TEXT_STORAGE: u64 = 1 << 20;

fn literal_value(literal: &Literal, ty: &Type) -> Option<Expr> {
    let element = ty.element();
    match literal {
        Literal::Num(text) => {
            if *element == Type::Str {
                Some(Expr::Str(text.trim_start_matches('+').to_string()))
            } else {
                Some(number(text))
            }
        }
        Literal::Str(text) | Literal::Hex(text) => {
            if element.is_numeric() && looks_numeric(text) {
                Some(number(text.trim()))
            } else {
                Some(Expr::Str(text.clone()))
            }
        }
        Literal::Fig(Fig::Zero) => Some(if *element == Type::Str {
            Expr::Str("0".into())
        } else {
            Expr::Int(0)
        }),
        Literal::Fig(Fig::Space) => Some(if element.is_numeric() {
            Expr::Int(0)
        } else {
            Expr::Str(String::new())
        }),
        _ => None,
    }
}

fn default_value(ty: &Type) -> Expr {
    match ty {
        Type::Str => Expr::Str(String::new()),
        Type::Bool => Expr::Bool(false),
        Type::Decimal(_) => Expr::Dec("0".into()),
        _ => Expr::Int(0),
    }
}

fn arith_op(op: ArithOp) -> BinOp {
    match op {
        ArithOp::Add => BinOp::Add,
        ArithOp::Sub => BinOp::Sub,
        ArithOp::Mul => BinOp::Mul,
        ArithOp::Div => BinOp::Div,
        ArithOp::Pow => BinOp::Pow,
    }
}

fn rel_op(op: RelOp) -> BinOp {
    match op {
        RelOp::Eq => BinOp::Eq,
        RelOp::Ne => BinOp::Ne,
        RelOp::Lt => BinOp::Lt,
        RelOp::Le => BinOp::Le,
        RelOp::Gt => BinOp::Gt,
        RelOp::Ge => BinOp::Ge,
    }
}

fn terminal(stmts: &[ast::Stmt]) -> bool {
    matches!(
        stmts.last().map(|stmt| &stmt.kind),
        Some(StmtKind::Stop | StmtKind::Exit(ExitKind::Program))
    )
}

fn field_of(expr: &Expr) -> Option<VarId> {
    match expr {
        Expr::Var(var) | Expr::Index(var, _) => Some(*var),
        _ => None,
    }
}

fn collect_refs<'a>(expr: &'a ast::Expr, out: &mut Vec<&'a ast::Ref>) {
    match expr {
        ast::Expr::Ref(reference) => {
            out.push(reference);
            for subscript in &reference.subscripts {
                collect_refs(subscript, out);
            }
            if let Some(bounds) = &reference.slice {
                collect_refs(&bounds.0, out);
                if let Some(length) = &bounds.1 {
                    collect_refs(length, out);
                }
            }
        }
        ast::Expr::Slice(base, bounds) => {
            collect_refs(base, out);
            collect_refs(&bounds.0, out);
            if let Some(length) = &bounds.1 {
                collect_refs(length, out);
            }
        }
        ast::Expr::Func(_, args) => {
            for arg in args {
                collect_refs(arg, out);
            }
        }
        ast::Expr::Neg(inner) | ast::Expr::Not(inner) | ast::Expr::Class(_, inner, _) => {
            collect_refs(inner, out)
        }
        ast::Expr::Arith(_, left, right)
        | ast::Expr::Rel(_, left, right)
        | ast::Expr::And(left, right)
        | ast::Expr::Or(left, right) => {
            collect_refs(left, out);
            collect_refs(right, out);
        }
        _ => {}
    }
}

fn decimal_scale(expr: &ast::Expr) -> u32 {
    match expr {
        ast::Expr::Lit(Literal::Num(text)) => text
            .split_once('.')
            .map(|(_, fraction)| fraction.len() as u32)
            .unwrap_or(0),
        ast::Expr::Neg(inner) => decimal_scale(inner),
        ast::Expr::Arith(_, left, right) => decimal_scale(left).max(decimal_scale(right)),
        _ => 0,
    }
}

impl Lower<'_> {
    fn data(&mut self, ast: &ast::Program) -> Result<(), EngineError> {
        let items = &ast.items;
        let mut words = HashSet::new();
        let units = ast.units.iter().map(|unit| &unit.body);
        for body in std::iter::once(&ast.leading).chain(units) {
            storage::words(body, &mut words);
        }
        let layout = storage::layout(items, &words, self.budget)?;
        self.storage = layout.areas.iter().map(|area| area.len() as u64).sum();
        self.program.storage = layout.areas;
        let mut stack: Vec<Frame> = Vec::new();
        let mut last_named: Option<String> = None;
        for (position, item) in items.iter().enumerate() {
            self.budget.tick()?;
            if item.level == 88 {
                let (Some(name), Some(parent)) = (&item.name, &last_named) else {
                    continue;
                };
                self.syms.insert(
                    name.clone(),
                    Sym::Cond {
                        parent: parent.clone(),
                        values: item.conditions.clone(),
                    },
                );
                self.tracker.translated(Rule::CobolData, item.line);
                self.tracker.warn(
                    Code::CobolLevel88,
                    item.line,
                    format!("{name} se expande como comparación sobre {parent}"),
                );
                continue;
            }
            let name = item.name.clone();
            if item.level == 66 || item.renames {
                let message = "RENAMES (nivel 66) no tiene equivalente; no se tradujo".to_string();
                self.tracker
                    .untranslated(Code::CobolUnknown, item.line, message, 1);
                self.note(Code::CobolUnknown, item.line, &item.text);
                if let Some(name) = &name {
                    self.syms.insert(
                        name.clone(),
                        Sym::Broken {
                            code: Code::CobolUnknown,
                            reason: format!("{name} usa RENAMES"),
                        },
                    );
                }
                continue;
            }
            if (1..=49).contains(&item.level) {
                while stack.last().is_some_and(|entry| entry.level >= item.level) {
                    stack.pop();
                }
            } else {
                stack.clear();
            }
            last_named = name.clone().or(last_named);
            let mut broken = stack.iter().find_map(|entry| entry.broken.clone());
            let display = name.clone().unwrap_or_else(|| "FILLER".to_string());
            let view = layout.views[position];
            if let Some(target) = &item.redefines
                && broken.is_none()
                && view.is_none()
            {
                let reason = if target.is_empty() {
                    format!("{display} usa REDEFINES sin un nombre de campo")
                } else {
                    format!(
                        "No se pudo determinar el almacenamiento compartido de {display} con {target}"
                    )
                };
                self.tracker
                    .untranslated(Code::CobolRedefines, item.line, reason.clone(), 1);
                self.note(Code::CobolRedefines, item.line, &item.text);
                broken = Some((Code::CobolRedefines, reason));
            }
            let mut dimensions: Vec<u32> = stack.iter().filter_map(|entry| entry.occurs).collect();
            if let Some(count) = item.occurs {
                dimensions.push(count);
                if item.depending {
                    self.tracker.warn(
                        Code::CobolOccurs,
                        item.line,
                        format!(
                            "OCCURS DEPENDING ON en {display}: se reservó el tamaño máximo ({count})"
                        ),
                    );
                }
            }
            let elements = dimensions
                .iter()
                .fold(1u64, |total, count| total.saturating_mul(u64::from(*count)));
            if elements > MAX_OCCURS_ELEMENTS && broken.is_none() {
                let reason = format!(
                    "{display} reserva {elements} elementos con OCCURS y el máximo es {MAX_OCCURS_ELEMENTS}"
                );
                self.tracker
                    .untranslated(Code::CobolOccurs, item.line, reason.clone(), 1);
                self.note(Code::CobolOccurs, item.line, &item.text);
                broken = Some((Code::CobolOccurs, reason));
            }
            if let Some(picture) = item.picture.as_deref()
                && broken.is_none()
                && picture_length(picture) > MAX_PICTURE_LENGTH
            {
                let reason =
                    format!("La PIC de {display} ocupa más de {MAX_PICTURE_LENGTH} posiciones");
                self.tracker
                    .untranslated(Code::CobolUnknown, item.line, reason.clone(), 1);
                self.note(Code::CobolUnknown, item.line, &item.text);
                broken = Some((Code::CobolUnknown, reason));
            }
            if let Some(picture) = item.picture.as_deref()
                && broken.is_none()
                && view.is_none()
            {
                let width = picture_length(picture) as u64;
                let total = self.storage.saturating_add(width.saturating_mul(elements));
                if total > MAX_TEXT_STORAGE {
                    let reason = format!(
                        "{display} supera el límite de {MAX_TEXT_STORAGE} posiciones de datos del programa"
                    );
                    self.tracker
                        .untranslated(Code::CobolUnknown, item.line, reason.clone(), 1);
                    self.note(Code::CobolUnknown, item.line, &item.text);
                    broken = Some((Code::CobolUnknown, reason));
                } else {
                    self.storage = total;
                }
            }
            if dimensions.len() > 1 && broken.is_none() {
                let reason = format!("{display} es un arreglo de varias dimensiones");
                self.tracker
                    .untranslated(Code::CobolOccurs, item.line, reason.clone(), 1);
                self.note(Code::CobolOccurs, item.line, &item.text);
                broken = Some((Code::CobolOccurs, reason));
            }
            if let Some(count) = dimensions.first() {
                self.item_occurs.insert(position, *count);
            }
            let next_level = items[position + 1..]
                .iter()
                .find(|next| next.level != 88)
                .map(|next| next.level);
            let is_group = (1..=49).contains(&item.level)
                && next_level.is_some_and(|level| (2..=49).contains(&level) && level > item.level);
            if is_group {
                if let Some(name) = &name {
                    match &broken {
                        Some((code, reason)) => {
                            self.syms.insert(
                                name.clone(),
                                Sym::Broken {
                                    code: *code,
                                    reason: reason.clone(),
                                },
                            );
                        }
                        None if view.is_some() => {
                            self.shared_field(name, view.unwrap(), item.line);
                            self.groups.insert(name.clone(), Vec::new());
                        }
                        None => {
                            self.syms.insert(name.clone(), Sym::Group);
                            self.group_items
                                .entry(name.clone())
                                .or_default()
                                .push(position);
                            self.groups.insert(name.clone(), Vec::new());
                            self.group_meta.insert(
                                name.clone(),
                                (item.level, item.section, item.occurs.is_some()),
                            );
                        }
                    }
                }
                if item.occurs.is_some() && broken.is_none() {
                    self.tracker.warn(
                        Code::CobolOccurs,
                        item.line,
                        format!("OCCURS en el grupo {display} se tradujo como arreglos paralelos"),
                    );
                }
                stack.push(Frame {
                    level: item.level,
                    group: name.clone(),
                    occurs: item.occurs,
                    depending: item.depending,
                    broken,
                    redefines: item.redefines.is_some(),
                });
                continue;
            }
            if (1..=49).contains(&item.level) {
                stack.push(Frame {
                    level: item.level,
                    group: None,
                    occurs: item.occurs,
                    depending: item.depending,
                    broken: broken.clone(),
                    redefines: item.redefines.is_some(),
                });
            }
            let Some(name) = name else {
                continue;
            };
            if let Some((code, reason)) = broken {
                self.syms.insert(name, Sym::Broken { code, reason });
                continue;
            }
            if let Some(view) = view {
                let var = self.shared_field(&name, view, item.line);
                if let Some(mask) = item.picture.as_deref().and_then(edit_mask) {
                    let routine = self.edit_routine(&name, &mask, item.line);
                    self.edits.insert(var, routine);
                }
                self.add_group_field(&stack, &name);
                continue;
            }
            let base = picture_type(item);
            let size = dimensions.first().copied();
            let ty = match size {
                Some(count) => Type::Array(Box::new(base.clone()), count as usize),
                None => base.clone(),
            };
            let picture = picture_info(item);
            let init = match (&item.value, size) {
                (Some(Literal::All(text) | Literal::AllHex(text)), _)
                    if !text.is_empty() && matches!(picture, Some(Pic::Alpha(_))) =>
                {
                    let width = match picture {
                        Some(Pic::Alpha(width)) => width,
                        _ => 0,
                    };
                    let repeated = text.repeat(width as usize / text.chars().count() + 1);
                    Some(Expr::Str(fit_text(&repeated, width)))
                }
                (Some(value), _) => {
                    let converted =
                        literal_value(value, &base).map(|converted| match (picture, converted) {
                            (Some(Pic::Alpha(width)), Expr::Str(text)) => {
                                Expr::Str(fit_text(&text, width))
                            }
                            (_, converted) => converted,
                        });
                    if converted.is_none() {
                        self.tracker.warn(
                            Code::CobolUnknown,
                            item.line,
                            format!("El valor inicial de {name} no tiene equivalente; se usó el valor por defecto"),
                        );
                    }
                    converted.filter(|value| size.is_none() || *value != default_value(&base))
                }
                (None, None) => match picture {
                    Some(Pic::Alpha(width)) => Some(Expr::Str(fit_text("", width))),
                    _ => None,
                },
                (None, Some(_)) => None,
            };
            let kind = if item.constant {
                VarKind::Const
            } else {
                VarKind::Global
            };
            let var = self.program.add_var(Var {
                display: name.clone(),
                ty,
                kind,
                init,
                line: item.line,
            });
            self.program.globals.push(var);
            self.item_fields.insert(position, var);
            if size.is_some() && stack.iter().any(|entry| entry.depending) {
                self.variable_tables.insert(var);
            }
            self.field_items.insert(var, position);
            if let Some(picture) = picture {
                self.pictures.insert(var, picture);
            }
            if let Some(size) = display_size(item) {
                self.sizes.insert(var, size);
            }
            if size.is_none()
                && let Some(mask) = item.picture.as_deref().and_then(edit_mask)
            {
                let routine = self.edit_routine(&name, &mask, item.line);
                self.edits.insert(var, routine);
            }
            self.syms.insert(
                name.clone(),
                Sym::Field {
                    var,
                    array: size.is_some(),
                },
            );
            self.add_group_field(&stack, &name);
            self.tracker.translated(Rule::CobolData, item.line);
            for index in &item.indexes {
                if self.syms.contains_key(index) {
                    continue;
                }
                let var = self.program.add_var(Var {
                    display: index.clone(),
                    ty: Type::Int,
                    kind: VarKind::Global,
                    init: Some(Expr::Int(1)),
                    line: item.line,
                });
                self.program.globals.push(var);
                self.syms
                    .insert(index.clone(), Sym::Field { var, array: false });
            }
        }
        Ok(())
    }

    fn add_group_field(&mut self, stack: &[Frame], name: &str) {
        for frame in stack.iter().rev() {
            if let Some(children) = frame
                .group
                .as_ref()
                .and_then(|group| self.groups.get_mut(group))
            {
                children.push(name.to_string());
            }
            if frame.redefines {
                break;
            }
        }
    }

    fn shared_field(&mut self, name: &str, view: StorageView, line: usize) -> VarId {
        let ty = match view.picture {
            None => Type::Str,
            Some(picture) if picture.scale != 0 || picture.digits > 15 => {
                Type::Decimal(picture.scale)
            }
            Some(picture)
                if picture.digits > 9
                    || view.format == StorageFormat::Binary && view.width == 4 =>
            {
                Type::Long
            }
            Some(_) => Type::Int,
        };
        let var = self.program.add_var(Var {
            display: name.to_string(),
            ty,
            kind: VarKind::Global,
            init: None,
            line,
        });
        self.program.views.insert(var, view);
        self.pictures.insert(
            var,
            match view.picture {
                Some(picture) => Pic::Numeric(picture),
                None => Pic::Alpha(view.width as u32),
            },
        );
        self.sizes.insert(var, view.width as u32);
        self.syms
            .insert(name.to_string(), Sym::Field { var, array: false });
        self.tracker.translated(Rule::CobolData, line);
        var
    }

    fn edit_routine(&mut self, field: &str, mask: &EditMask, line: usize) -> RoutineId {
        let value = self.program.add_var(Var {
            display: "VALOR".into(),
            ty: Type::Decimal(mask.scale),
            kind: VarKind::Param,
            init: None,
            line,
        });
        let digits = self.program.add_var(Var {
            display: "DIGITOS".into(),
            ty: Type::Str,
            kind: VarKind::Local,
            init: None,
            line,
        });
        let result = self.program.add_var(Var {
            display: "Result".into(),
            ty: Type::Str,
            kind: VarKind::Result,
            init: None,
            line,
        });
        let append = |text: Expr| Stmt::Assign {
            place: Place::scalar(result),
            value: Expr::binary(BinOp::Add, Expr::Var(result), text),
            round: Round::Truncate,
        };
        let negative = Expr::binary(BinOp::Lt, Expr::Var(value), Expr::Int(0));
        let digit = |position: u32| {
            Expr::Builtin(
                Builtin::Substr,
                vec![
                    Expr::Var(digits),
                    Expr::Int(position as i64 + 1),
                    Expr::Int(1),
                ],
            )
        };
        let zeros = |count: u32| {
            Expr::binary(
                BinOp::Eq,
                Expr::Builtin(
                    Builtin::Substr,
                    vec![Expr::Var(digits), Expr::Int(1), Expr::Int(count as i64)],
                ),
                Expr::Str("0".repeat(count as usize)),
            )
        };
        let mut body = vec![
            Stmt::Assign {
                place: Place::scalar(digits),
                value: Expr::Builtin(
                    Builtin::Picture(Picture {
                        digits: mask.integer,
                        scale: mask.scale,
                        signed: false,
                    }),
                    vec![Expr::Var(value)],
                ),
                round: Round::Truncate,
            },
            Stmt::Assign {
                place: Place::scalar(result),
                value: Expr::Str(String::new()),
                round: Round::Truncate,
            },
        ];
        if mask.leading_sign {
            body.push(Stmt::If {
                cond: negative.clone(),
                then_body: vec![append(Expr::Str("-".into()))],
                else_body: vec![append(Expr::Str(" ".into()))],
            });
        }
        let mut consumed = 0u32;
        let mut fixed = false;
        let mut fraction = 0u32;
        let mut after_point = false;
        for symbol in &mask.symbols {
            match symbol {
                '.' => {
                    after_point = true;
                    body.push(append(Expr::Str(".".into())));
                }
                '9' | 'Z' if after_point => {
                    body.push(append(digit(mask.integer + 1 + fraction)));
                    fraction += 1;
                }
                '9' => {
                    fixed = true;
                    body.push(append(digit(consumed)));
                    consumed += 1;
                }
                'Z' if fixed => {
                    body.push(append(digit(consumed)));
                    consumed += 1;
                }
                'Z' => {
                    body.push(Stmt::If {
                        cond: zeros(consumed + 1),
                        then_body: vec![append(Expr::Str(" ".into()))],
                        else_body: vec![append(digit(consumed))],
                    });
                    consumed += 1;
                }
                ',' if fixed || consumed == 0 => body.push(append(Expr::Str(if fixed {
                    ",".into()
                } else {
                    " ".into()
                }))),
                ',' => body.push(Stmt::If {
                    cond: zeros(consumed),
                    then_body: vec![append(Expr::Str(" ".into()))],
                    else_body: vec![append(Expr::Str(",".into()))],
                }),
                _ => {}
            }
        }
        if mask.trailing_sign {
            body.push(Stmt::If {
                cond: negative,
                then_body: vec![append(Expr::Str("-".into()))],
                else_body: vec![append(Expr::Str(" ".into()))],
            });
        }
        if edited_blank(mask) {
            let mut zero = "0".repeat(mask.integer as usize);
            if mask.scale > 0 {
                zero.push('.');
                zero.push_str(&"0".repeat(mask.scale as usize));
            }
            body.push(Stmt::If {
                cond: Expr::binary(BinOp::Eq, Expr::Var(digits), Expr::Str(zero)),
                then_body: vec![Stmt::Assign {
                    place: Place::scalar(result),
                    value: Expr::Str(" ".repeat(edited_width(mask))),
                    round: Round::Truncate,
                }],
                else_body: Vec::new(),
            });
        }
        let id = RoutineId(self.program.routines.len());
        self.program.routines.push(Routine {
            display: format!("EDITAR-{field}"),
            params: vec![value],
            locals: vec![digits, result],
            returns: Some(Type::Str),
            result: Some(result),
            body,
            public: false,
            ends_program: false,
            line,
        });
        id
    }

    fn note(&mut self, code: Code, line: usize, text: &str) {
        self.program.notes.push(Todo {
            code: code.id(),
            text: text.to_string(),
        });
        self.program.note_lines.push(line);
    }

    fn copies(&mut self) {
        let env = self.env;
        for (_, line) in &env.copies {
            self.tracker.translated(Rule::CobolCopybook, *line);
        }
        for (name, line, text) in &env.missing_copies {
            self.tracker.untranslated(
                Code::CobolCopyMissing,
                *line,
                format!("El copybook {name} no está en el proyecto; no se incluyó"),
                1,
            );
            self.note(Code::CobolCopyMissing, *line, text);
        }
        for (line, message) in &env.copy_issues {
            self.tracker.warn(Code::CobolCall, *line, message.clone());
        }
    }

    fn call_groups(stmts: &[ast::Stmt], out: &mut HashSet<String>) {
        for stmt in stmts {
            if let StmtKind::Call(call) = &stmt.kind {
                for arg in &call.args {
                    if let ast::CallArg::Name { name, .. } = arg {
                        out.insert(name.clone());
                    }
                }
            }
            for nested in stmt.nested() {
                Self::call_groups(nested, out);
            }
        }
    }

    fn records(&mut self, ast: &ast::Program) {
        let mut passed = HashSet::new();
        Self::call_groups(&ast.leading, &mut passed);
        for unit in &ast.units {
            Self::call_groups(&unit.body, &mut passed);
        }
        let mut candidates: Vec<(String, u32, ast::Section)> = Vec::new();
        for item in &ast.items {
            let Some(name) = &item.name else {
                continue;
            };
            let Some((level, section, occurs)) = self.group_meta.get(name) else {
                continue;
            };
            if *level != 1 || *occurs {
                continue;
            }
            let wanted = *section == ast::Section::Linkage
                || self.env.copybook_groups.contains(name)
                || passed.contains(name);
            if wanted && !candidates.iter().any(|(other, _, _)| other == name) {
                candidates.push((name.clone(), item.line as u32, *section));
            }
        }
        for (name, line, section) in candidates {
            let children = self.groups.get(&name).cloned().unwrap_or_default();
            let mut fields = Vec::new();
            let mut complete = true;
            for child in &children {
                match self.syms.get(child) {
                    Some(Sym::Field { var, .. }) if !self.program.views.contains_key(var) => {
                        if !fields.contains(var) {
                            fields.push(*var);
                        }
                    }
                    _ => complete = false,
                }
            }
            if !complete || fields.is_empty() {
                continue;
            }
            let holder = self.program.add_var(Var {
                display: name.clone(),
                ty: Type::Unknown,
                kind: VarKind::Global,
                init: None,
                line: line as usize,
            });
            self.program.globals.retain(|id| !fields.contains(id));
            self.program.link.holders.push(Holder {
                var: holder,
                key: name.clone(),
                type_name: String::new(),
                import: String::new(),
                linkage: section == ast::Section::Linkage,
                fields,
            });
            self.records.insert(name, holder);
        }
    }

    fn using(&mut self, ast: &ast::Program) {
        let line = ast
            .units
            .first()
            .map(|unit| unit.line.saturating_sub(1).max(1))
            .unwrap_or(1);
        for name in &ast.using {
            match self.records.get(name) {
                Some(holder) => {
                    self.program.link.entry_params.push(EntryParam {
                        holder: *holder,
                        name: String::new(),
                    });
                    self.tracker.translated(Rule::CobolCall, line);
                }
                None => {
                    self.tracker.untranslated(
                        Code::CobolCall,
                        line,
                        format!(
                            "El parámetro {name} de PROCEDURE DIVISION USING no es un grupo de nivel 01; no se recibe"
                        ),
                        1,
                    );
                    self.note(
                        Code::CobolCall,
                        line,
                        &format!("PROCEDURE DIVISION USING {name}"),
                    );
                }
            }
        }
    }

    fn call(&mut self, line: usize, call: &ast::Call) -> R<Vec<Stmt>> {
        if let Some(name) = &call.dynamic {
            return self.dynamic_call(line, name, call);
        }
        let Some(program) = &call.program else {
            return skip(Code::CobolCall, "CALL sin nombre de programa reconocible");
        };
        if !self.env.project {
            return self.standalone_call(line, program, call);
        }
        let stmt = self.linked_call(line, program, call)?;
        if call.handlers {
            self.tracker.warn(
                Code::CobolCall,
                line,
                format!(
                    "CALL {program}: ON EXCEPTION se ignora porque el programa está en el proyecto"
                ),
            );
        }
        self.tracker.translated(Rule::CobolCall, line);
        Ok(vec![stmt])
    }

    fn dynamic_call(&mut self, line: usize, name: &str, call: &ast::Call) -> R<Vec<Stmt>> {
        if !self.env.project {
            return skip(
                Code::CobolCall,
                format!(
                    "CALL dinámico a través de {name}: el programa se decide al ejecutar; no se tradujo"
                ),
            );
        }
        let resolved = self.dynamic.get(name).cloned().flatten();
        let candidates: Vec<String> = match &resolved {
            Some(values) => values.iter().cloned().collect(),
            None => {
                let mut all: Vec<String> = self
                    .env
                    .callees
                    .keys()
                    .filter(|id| **id != self.program.name)
                    .cloned()
                    .collect();
                all.sort();
                all
            }
        };
        let mut branches = Vec::new();
        let mut missing = Vec::new();
        for program in candidates {
            if !self.env.callees.contains_key(&program) {
                missing.push(program);
                continue;
            }
            let fixed = ast::Call {
                program: Some(program.clone()),
                dynamic: None,
                ..call.clone()
            };
            match self.linked_call(line, &program, &fixed) {
                Ok(stmt) => branches.push((program, stmt)),
                Err(Fail::Skip(code, message)) if resolved.is_some() => {
                    return Err(Fail::Skip(code, message));
                }
                Err(Fail::Skip(..)) => {}
                Err(error) => return Err(error),
            }
        }
        if branches.is_empty() {
            return match resolved {
                Some(_) if !missing.is_empty() => skip(
                    Code::CobolCallMissing,
                    format!(
                        "CALL a través de {name}: {} no está en el proyecto; la llamada quedó como TODO",
                        missing.join(", ")
                    ),
                ),
                Some(_) => skip(
                    Code::CobolCall,
                    format!("CALL a través de {name}: {name} nunca recibe un nombre de programa"),
                ),
                None => skip(
                    Code::CobolCall,
                    format!(
                        "CALL dinámico a través de {name}: ningún programa del proyecto recibe esos parámetros; no se tradujo"
                    ),
                ),
            };
        }
        let mut chain = vec![Stmt::Fail(format!(
            "CALL a través de {name}: el programa pedido no está en el proyecto"
        ))];
        for (program, stmt) in branches.iter().rev() {
            let cond = self.condition(&ast::Expr::Rel(
                RelOp::Eq,
                Box::new(ast::Expr::Ref(ast::Ref {
                    name: name.to_string(),
                    qualifiers: Vec::new(),
                    subscripts: Vec::new(),
                    refmod: false,
                    slice: None,
                    line,
                })),
                Box::new(ast::Expr::Lit(Literal::Str(program.clone()))),
            ))?;
            chain = vec![Stmt::If {
                cond,
                then_body: vec![stmt.clone()],
                else_body: chain,
            }];
        }
        let listed: Vec<&str> = branches
            .iter()
            .map(|(program, _)| program.as_str())
            .collect();
        if resolved.is_none() {
            self.tracker.warn(
                Code::CobolCallDynamic,
                line,
                format!(
                    "CALL a través de {name}: {name} no recibe solo literales en el programa; se despacha por tabla entre {}",
                    listed.join(", ")
                ),
            );
        }
        for program in &missing {
            self.tracker.warn(
                Code::CobolCallMissing,
                line,
                format!(
                    "CALL a través de {name}: {program} no está en el proyecto; con ese valor la llamada falla al ejecutarse"
                ),
            );
        }
        if call.handlers {
            self.tracker.warn(
                Code::CobolCall,
                line,
                format!("CALL a través de {name}: ON EXCEPTION se ignora"),
            );
        }
        self.tracker.translated(Rule::CobolCall, line);
        Ok(chain)
    }

    fn linked_call(&mut self, line: usize, program: &str, call: &ast::Call) -> R<Stmt> {
        let Some(callee) = self.env.callees.get(program).cloned() else {
            return skip(
                Code::CobolCallMissing,
                format!("El programa {program} no está en el proyecto; la llamada quedó como TODO"),
            );
        };
        if call.returning {
            return skip(
                Code::CobolCall,
                format!("CALL {program} con RETURNING no se traduce"),
            );
        }
        let mut args = Vec::new();
        let mut by_content = Vec::new();
        for arg in &call.args {
            match arg {
                ast::CallArg::Name {
                    name,
                    passing,
                    subscripted: false,
                } if self.records.contains_key(name) => {
                    args.push(Expr::Var(self.records[name]));
                    by_content.push(*passing != ast::Passing::Reference);
                }
                ast::CallArg::Name { name, .. } => {
                    return skip(
                        Code::CobolCall,
                        format!(
                            "CALL {program}: {name} no es un grupo de nivel 01; solo se pasan grupos completos"
                        ),
                    );
                }
                ast::CallArg::Literal(_) | ast::CallArg::Omitted => {
                    return skip(
                        Code::CobolCall,
                        format!(
                            "CALL {program}: los literales y OMITTED como parámetro no se traducen"
                        ),
                    );
                }
            }
        }
        if let Some(params) = &callee.params {
            if params.len() != args.len() {
                return skip(
                    Code::CobolCall,
                    format!(
                        "CALL {program} pasa {} parámetros y el programa recibe {}",
                        args.len(),
                        params.len()
                    ),
                );
            }
            for (arg, param) in args.iter().zip(params) {
                let Expr::Var(holder) = arg else {
                    continue;
                };
                let key = self.program.link.holder(*holder).map(|h| h.key.clone());
                if param.is_some() && *param != key {
                    return skip(
                        Code::CobolCall,
                        format!(
                            "CALL {program}: {} no tiene la misma estructura que el parámetro {}",
                            key.unwrap_or_default(),
                            param.clone().unwrap_or_default()
                        ),
                    );
                }
            }
        }
        let pattern: String = by_content
            .iter()
            .map(|content| if *content { 'c' } else { 'r' })
            .collect();
        let key = format!("{program}|{pattern}");
        let routine = match self.externs.get(&key) {
            Some(id) => *id,
            None => {
                let mut params = Vec::new();
                for position in 0..args.len() {
                    params.push(self.program.add_var(Var {
                        display: format!("ARG-{}", position + 1),
                        ty: Type::Unknown,
                        kind: VarKind::Param,
                        init: None,
                        line,
                    }));
                }
                let id = RoutineId(self.program.routines.len());
                self.program.routines.push(Routine {
                    display: callee.module.clone(),
                    params,
                    locals: Vec::new(),
                    returns: None,
                    result: None,
                    body: Vec::new(),
                    public: false,
                    ends_program: false,
                    line,
                });
                self.program.link.externs.insert(
                    id,
                    Extern {
                        module: callee.module.clone(),
                        by_content: by_content.clone(),
                    },
                );
                self.externs.insert(key, id);
                id
            }
        };
        Ok(Stmt::Call { routine, args })
    }

    fn call_args(&mut self, program: &str, call: &ast::Call) -> R<(Vec<Expr>, Vec<bool>)> {
        let mut args = Vec::new();
        let mut by_content = Vec::new();
        for arg in &call.args {
            match arg {
                ast::CallArg::Name {
                    name,
                    passing,
                    subscripted: false,
                } => {
                    let names = match self.syms.get(name) {
                        Some(Sym::Group) => self.groups.get(name).cloned().unwrap_or_default(),
                        _ => vec![name.clone()],
                    };
                    if names.is_empty() {
                        return skip(
                            Code::CobolCall,
                            format!("CALL {program}: el grupo {name} no tiene campos"),
                        );
                    }
                    for field in names {
                        let (var, array) = self.field(&field)?;
                        if array {
                            return skip(
                                Code::CobolCall,
                                format!(
                                    "CALL {program}: {field} es un arreglo y no se pasa como parámetro"
                                ),
                            );
                        }
                        if *passing == ast::Passing::Reference
                            && self.program.views.contains_key(&var)
                        {
                            return skip(
                                Code::CobolCall,
                                format!(
                                    "CALL {program}: {field} comparte almacenamiento mediante REDEFINES"
                                ),
                            );
                        }
                        args.push(Expr::Var(var));
                        by_content.push(*passing != ast::Passing::Reference);
                    }
                }
                ast::CallArg::Name { name, .. } => {
                    return skip(
                        Code::CobolCall,
                        format!(
                            "CALL {program}: {name} lleva subíndice y no se pasa como parámetro"
                        ),
                    );
                }
                ast::CallArg::Literal(_) | ast::CallArg::Omitted => {
                    return skip(
                        Code::CobolCall,
                        format!(
                            "CALL {program}: los literales y OMITTED como parámetro no se traducen"
                        ),
                    );
                }
            }
        }
        Ok((args, by_content))
    }

    fn standalone_call(&mut self, line: usize, program: &str, call: &ast::Call) -> R<Vec<Stmt>> {
        let (args, by_content) = self.call_args(program, call)?;
        let pattern: String = by_content
            .iter()
            .map(|content| if *content { 'c' } else { 'r' })
            .collect();
        let key = format!("{program}|{pattern}");
        let routine = match self.externs.get(&key) {
            Some(id) => *id,
            None => {
                let mut params = Vec::new();
                for (position, arg) in args.iter().enumerate() {
                    let ty = arg.ty(&self.program);
                    params.push(self.program.add_var(Var {
                        display: format!("ARG-{}", position + 1),
                        ty,
                        kind: VarKind::Param,
                        init: None,
                        line,
                    }));
                }
                let id = RoutineId(self.program.routines.len());
                let suffix = if self
                    .externs
                    .keys()
                    .any(|other| other.starts_with(&format!("{program}|")))
                {
                    format!("-{pattern}")
                } else {
                    String::new()
                };
                self.program.routines.push(Routine {
                    display: format!("{program}{suffix}"),
                    params,
                    locals: Vec::new(),
                    returns: None,
                    result: None,
                    body: vec![Stmt::Fail(format!(
                        "El programa {program} no está incluido en la traducción"
                    ))],
                    public: false,
                    ends_program: false,
                    line,
                });
                self.externs.insert(key, id);
                id
            }
        };
        let mut message = format!(
            "El programa llamado {program} no está incluido; se generó un stub que falla al ejecutarse. Tradúzcalo en modo proyecto para enlazarlo"
        );
        if by_content.iter().any(|content| !content) {
            message.push_str("; los parámetros BY REFERENCE se pasan por valor al stub");
        }
        if call.handlers {
            message.push_str("; ON EXCEPTION se ignora");
        }
        self.tracker.warn(Code::CobolCallMissing, line, message);
        self.tracker.translated(Rule::CobolCall, line);
        Ok(vec![Stmt::Call { routine, args }])
    }

    fn temp(&mut self, key: &'static str, ty: Type) -> VarId {
        if let Some(var) = self.temps.get(key) {
            return *var;
        }
        let init = Some(default_value(&ty));
        let var = self.program.add_var(Var {
            display: key.to_string(),
            ty,
            kind: VarKind::Global,
            init,
            line: self.line,
        });
        self.program.globals.push(var);
        self.temps.insert(key, var);
        var
    }

    fn text_operand(&mut self, expr: &ast::Expr) -> R<Expr> {
        if let ast::Expr::Lit(Literal::Num(text)) = expr {
            return Ok(Expr::Str(text.clone()));
        }
        if let ast::Expr::Lit(Literal::Fig(Fig::Zero)) = expr {
            return Ok(Expr::Str("0".into()));
        }
        let value = self.expr(expr, Ctx::Display)?;
        match value.ty(&self.program) {
            Type::Str => Ok(value),
            ty if ty.is_integral() => {
                match field_of(&value).and_then(|var| self.pictures.get(&var)) {
                    Some(Pic::Numeric(picture)) if !picture.signed && picture.scale == 0 => {
                        Ok(self.displayed(value))
                    }
                    _ => skip(
                        Code::CobolUnknown,
                        "STRING y UNSTRING solo traducen campos numéricos enteros sin signo",
                    ),
                }
            }
            _ => skip(
                Code::CobolUnknown,
                "STRING y UNSTRING solo traducen textos y campos numéricos enteros sin signo",
            ),
        }
    }

    fn alpha_place(&mut self, reference: &ast::Ref, verb: &str) -> R<(Place, u32)> {
        if reference.refmod {
            return skip(
                Code::CobolUnknown,
                format!("{verb} hacia una modificación de referencia no se traduce"),
            );
        }
        let place = self.place(reference)?;
        match self.pictures.get(&place.var) {
            Some(Pic::Alpha(width)) if *width > 0 => {
                let width = *width;
                Ok((place, width))
            }
            _ => skip(
                Code::CobolUnknown,
                format!(
                    "{verb} hacia {} solo se traduce si el campo es alfanumérico",
                    reference.name
                ),
            ),
        }
    }

    fn overflow(
        &mut self,
        flag: Option<VarId>,
        handlers: &ast::Handlers,
        out: &mut Vec<Stmt>,
    ) -> Result<(), EngineError> {
        let Some(flag) = flag else {
            return Ok(());
        };
        let then_body = match &handlers.on_error {
            Some(body) => self.block(body)?,
            None => Vec::new(),
        };
        let else_body = match &handlers.not_on_error {
            Some(body) => self.block(body)?,
            None => Vec::new(),
        };
        if then_body.is_empty() && else_body.is_empty() {
            return Ok(());
        }
        let (cond, then_body, else_body) = if then_body.is_empty() {
            (negate(Expr::Var(flag)), else_body, Vec::new())
        } else {
            (Expr::Var(flag), then_body, else_body)
        };
        out.push(Stmt::If {
            cond,
            then_body,
            else_body,
        });
        Ok(())
    }

    fn string_into(&mut self, line: usize, string: &ast::StringInto) -> R<Vec<Stmt>> {
        let mut pieces = Vec::new();
        for (source, delimiter) in &string.parts {
            let source = self.text_operand(source)?;
            let delimiter = match delimiter {
                ast::Delimiter::Size => None,
                ast::Delimiter::Value(ast::Expr::Lit(Literal::All(_) | Literal::AllHex(_))) => {
                    return skip(
                        Code::CobolUnknown,
                        "DELIMITED BY ALL no se traduce en STRING",
                    );
                }
                ast::Delimiter::Value(value) => Some(self.text_operand(value)?),
            };
            pieces.push((source, delimiter));
        }
        let (target, width) = self.alpha_place(&string.into, "STRING")?;
        let pointer = match &string.pointer {
            Some(reference) => {
                let place = self.place(reference)?;
                if !place.ty(&self.program).is_integral() {
                    return skip(Code::CobolUnknown, "El puntero de STRING debe ser entero");
                }
                Some(place)
            }
            None => None,
        };
        let handled = string.handlers.on_error.is_some() || string.handlers.not_on_error.is_some();
        let text = self.temp("L2M-TEXTO", Type::Str);
        let found = self.temp("L2M-POSICION", Type::Int);
        let size = self.temp("L2M-LARGO", Type::Int);
        let flag = handled.then(|| self.temp("L2M-DESBORDE", Type::Bool));
        let set = |var: VarId, value: Expr| Stmt::Assign {
            place: Place::scalar(var),
            value,
            round: Round::Truncate,
        };
        let append = |value: Expr| set(text, Expr::binary(BinOp::Add, Expr::Var(text), value));
        let mut out = vec![set(text, Expr::Str(String::new()))];
        if let Some(flag) = flag {
            out.push(set(flag, Expr::Bool(false)));
        }
        for (source, delimiter) in pieces {
            match delimiter {
                None => out.push(append(source)),
                Some(delimiter) => {
                    out.push(set(
                        found,
                        Expr::Builtin(Builtin::Pos, vec![delimiter, source.clone()]),
                    ));
                    out.push(Stmt::If {
                        cond: Expr::binary(BinOp::Gt, Expr::Var(found), Expr::Int(0)),
                        then_body: vec![append(Expr::Builtin(
                            Builtin::Substr,
                            vec![
                                source.clone(),
                                Expr::Int(1),
                                Expr::binary(BinOp::Sub, Expr::Var(found), Expr::Int(1)),
                            ],
                        ))],
                        else_body: vec![append(source)],
                    });
                }
            }
        }
        let start = pointer.as_ref().map(Place::as_expr).unwrap_or(Expr::Int(1));
        let room = Expr::binary(BinOp::Sub, Expr::Int(i64::from(width) + 1), start.clone());
        let mut clip = vec![set(size, room.clone())];
        if let Some(flag) = flag {
            clip.push(set(flag, Expr::Bool(true)));
        }
        let current = target.as_expr();
        let mut write = vec![
            set(size, Expr::Builtin(Builtin::Length, vec![Expr::Var(text)])),
            Stmt::If {
                cond: Expr::binary(BinOp::Gt, Expr::Var(size), room.clone()),
                then_body: clip,
                else_body: Vec::new(),
            },
        ];
        let after = Expr::binary(BinOp::Add, Expr::Var(size), start.clone());
        let head = Expr::Builtin(
            Builtin::Substr,
            vec![
                current.clone(),
                Expr::Int(1),
                Expr::binary(BinOp::Sub, start.clone(), Expr::Int(1)),
            ],
        );
        let body = Expr::Builtin(
            Builtin::Substr,
            vec![Expr::Var(text), Expr::Int(1), Expr::Var(size)],
        );
        let tail = Expr::Builtin(
            Builtin::Substr,
            vec![
                current,
                after.clone(),
                Expr::binary(BinOp::Sub, room, Expr::Var(size)),
            ],
        );
        let value = if pointer.is_some() {
            Expr::binary(BinOp::Add, Expr::binary(BinOp::Add, head, body), tail)
        } else {
            Expr::binary(BinOp::Add, body, tail)
        };
        write.push(Stmt::Assign {
            place: target,
            value,
            round: Round::Truncate,
        });
        match pointer {
            Some(pointer) => {
                write.push(Stmt::Assign {
                    place: pointer,
                    value: after,
                    round: Round::Truncate,
                });
                let outside = Expr::binary(
                    BinOp::Or,
                    Expr::binary(BinOp::Lt, start.clone(), Expr::Int(1)),
                    Expr::binary(BinOp::Gt, start, Expr::Int(i64::from(width))),
                );
                let refuse = match flag {
                    Some(flag) => vec![set(flag, Expr::Bool(true))],
                    None => Vec::new(),
                };
                out.push(if refuse.is_empty() {
                    Stmt::If {
                        cond: negate(outside),
                        then_body: write,
                        else_body: Vec::new(),
                    }
                } else {
                    Stmt::If {
                        cond: outside,
                        then_body: refuse,
                        else_body: write,
                    }
                });
            }
            None => out.extend(write),
        }
        self.tracker.translated(Rule::CobolString, line);
        self.overflow(flag, &string.handlers, &mut out)?;
        Ok(out)
    }

    fn unstring(&mut self, line: usize, unstring: &ast::Unstring) -> R<Vec<Stmt>> {
        if let Some(extra) = &unstring.extra {
            return skip(Code::CobolUnknown, format!("{extra} no se traduce"));
        }
        if unstring.all || unstring.delimiters.len() != 1 {
            return skip(
                Code::CobolUnknown,
                "UNSTRING solo se traduce con un delimitador, sin ALL ni OR",
            );
        }
        let source = self.text_operand(&ast::Expr::Ref(unstring.source.clone()))?;
        let delimiter = self.text_operand(&unstring.delimiters[0])?;
        if let Expr::Str(text) = &delimiter
            && text.is_empty()
        {
            return skip(
                Code::CobolUnknown,
                "UNSTRING con delimitador vacío no se traduce",
            );
        }
        let mut targets = Vec::new();
        for reference in &unstring.into {
            targets.push(self.alpha_place(reference, "UNSTRING")?);
        }
        let handled =
            unstring.handlers.on_error.is_some() || unstring.handlers.not_on_error.is_some();
        let rest = self.temp("L2M-RESTO", Type::Str);
        let found = self.temp("L2M-POSICION", Type::Int);
        let flag = handled.then(|| self.temp("L2M-DESBORDE", Type::Bool));
        let set = |place: Place, value: Expr| Stmt::Assign {
            place,
            value,
            round: Round::Truncate,
        };
        let skip_len = match &delimiter {
            Expr::Str(text) => Expr::Int(text.chars().count() as i64),
            other => Expr::Builtin(Builtin::Length, vec![other.clone()]),
        };
        let rest_len = Expr::Builtin(Builtin::Length, vec![Expr::Var(rest)]);
        let mut out = vec![set(Place::scalar(rest), source)];
        for (place, width) in targets {
            let piece = Expr::Builtin(
                Builtin::Substr,
                vec![
                    Expr::Var(rest),
                    Expr::Int(1),
                    Expr::binary(BinOp::Sub, Expr::Var(found), Expr::Int(1)),
                ],
            );
            let next = Expr::binary(BinOp::Add, Expr::Var(found), skip_len.clone());
            let remaining = Expr::binary(
                BinOp::Add,
                Expr::binary(BinOp::Sub, rest_len.clone(), next.clone()),
                Expr::Int(1),
            );
            let cut = Expr::Builtin(Builtin::Substr, vec![Expr::Var(rest), next, remaining]);
            let fit = |value: Expr| Expr::Builtin(Builtin::Pad(width), vec![value]);
            out.push(Stmt::If {
                cond: Expr::binary(BinOp::Gt, rest_len.clone(), Expr::Int(0)),
                then_body: vec![
                    set(
                        Place::scalar(found),
                        Expr::Builtin(Builtin::Pos, vec![delimiter.clone(), Expr::Var(rest)]),
                    ),
                    Stmt::If {
                        cond: Expr::binary(BinOp::Gt, Expr::Var(found), Expr::Int(0)),
                        then_body: vec![
                            set(place.clone(), fit(piece)),
                            set(Place::scalar(rest), cut),
                        ],
                        else_body: vec![
                            set(place, fit(Expr::Var(rest))),
                            set(Place::scalar(rest), Expr::Str(String::new())),
                        ],
                    },
                ],
                else_body: Vec::new(),
            });
        }
        if let Some(flag) = flag {
            out.push(set(
                Place::scalar(flag),
                Expr::binary(BinOp::Gt, rest_len, Expr::Int(0)),
            ));
        }
        self.tracker.translated(Rule::CobolString, line);
        self.overflow(flag, &unstring.handlers, &mut out)?;
        Ok(out)
    }

    fn issues(&mut self, ast: &ast::Program) {
        for issue in &ast.issues {
            let (code, message) = match issue.kind {
                IssueKind::Copy => (
                    Code::CobolCopy,
                    "COPY incluye un copybook que no está disponible; no se tradujo".to_string(),
                ),
                IssueKind::FileDescription => (
                    Code::CobolFileIo,
                    "SD y RD (archivos de SORT y REPORT WRITER) no se traducen".to_string(),
                ),
                IssueKind::ExecSql => match self.data_sql(issue.line, &issue.text) {
                    Ok(()) => continue,
                    Err(reason) => (
                        Code::CobolExecSql,
                        format!("EXEC SQL en DATA DIVISION no se traduce: {reason}"),
                    ),
                },
                IssueKind::Screen => (
                    Code::CobolScreen,
                    "SCREEN SECTION requiere migrar la interfaz de terminal".to_string(),
                ),
                IssueKind::Declaratives => {
                    (Code::CobolUnknown, "DECLARATIVES no se traduce".to_string())
                }
                IssueKind::Unknown => (
                    Code::CobolUnknown,
                    "Entrada de datos no reconocida".to_string(),
                ),
            };
            self.tracker.untranslated(code, issue.line, message, 1);
            if matches!(issue.kind, IssueKind::Declaratives | IssueKind::Unknown) {
                self.tracker
                    .escalate(code.id(), issue.line, blocking::UNKNOWN_REASON);
            }
            self.note(code, issue.line, &issue.text);
        }
    }

    fn data_sql(&mut self, line: usize, text: &str) -> Result<(), String> {
        match sql::parse(text) {
            Parsed::IncludeSqlca => {
                self.tracker.translated(Rule::CobolSql, line);
                self.tracker.warn(
                    Code::CobolSqlPartial,
                    line,
                    "INCLUDE SQLCA se ignora: SQLCODE y SQLSTATE son variables del programa"
                        .to_string(),
                );
                Ok(())
            }
            Parsed::Ignored => {
                self.tracker.translated(Rule::CobolSql, line);
                Ok(())
            }
            Parsed::Declare {
                cursor,
                sql: text,
                params,
            } => {
                self.tracker.translated(Rule::CobolSql, line);
                self.declare_cursor(line, cursor, text, params);
                Ok(())
            }
            Parsed::Unsupported(reason) => Err(reason),
            _ => Err("la sentencia no es una declaración".to_string()),
        }
    }

    fn declare_cursor(&mut self, line: usize, cursor: String, text: String, params: Vec<Host>) {
        let upper = text.to_ascii_uppercase();
        if upper.contains("FOR UPDATE") || upper.contains("WITH HOLD") {
            self.tracker.warn(
                Code::CobolSqlPartial,
                line,
                format!(
                    "El cursor {cursor} se recorre como una lista; FOR UPDATE y WITH HOLD no se conservan"
                ),
            );
        }
        self.cursors.entry(cursor).or_insert((text, params));
    }

    fn sql_setup(&mut self, ast: &ast::Program) {
        let mut found = false;
        let mut state = false;
        let mut visit: Vec<&ast::Stmt> = ast.leading.iter().collect();
        for unit in &ast.units {
            visit.extend(unit.body.iter());
        }
        while let Some(stmt) = visit.pop() {
            if stmt.text.to_ascii_uppercase().contains("SQLSTATE") {
                state = true;
            }
            if matches!(stmt.kind, StmtKind::Exec) && sql::body(&stmt.text).is_some() {
                match sql::parse(&stmt.text) {
                    Parsed::Declare {
                        cursor,
                        sql: text,
                        params,
                    } => self.declare_cursor(stmt.line, cursor, text, params),
                    Parsed::Select { .. }
                    | Parsed::Modify { .. }
                    | Parsed::Commit
                    | Parsed::Rollback
                    | Parsed::Open(_)
                    | Parsed::Fetch { .. }
                    | Parsed::Close(_) => found = true,
                    _ => {}
                }
            }
            for nested in stmt.nested() {
                visit.extend(nested.iter());
            }
        }
        if !found {
            return;
        }
        self.sqlcode = self.sql_status(
            "SQLCODE",
            Type::Int,
            Pic::Numeric(Picture {
                digits: 9,
                scale: 0,
                signed: true,
            }),
            Expr::Int(0),
        );
        if state {
            self.sqlstate = self.sql_status(
                "SQLSTATE",
                Type::Str,
                Pic::Alpha(5),
                Expr::Str("00000".into()),
            );
        }
    }

    fn sql_status(&mut self, name: &str, ty: Type, pic: Pic, init: Expr) -> Option<VarId> {
        if let Some(sym) = self.syms.get(name) {
            if let Sym::Field { var, array: false } = sym
                && self.program.var(*var).ty == ty
            {
                return Some(*var);
            }
            self.tracker.warn(
                Code::CobolSqlPartial,
                self.line,
                format!("{name} está declarado con otro tipo; el resultado SQL no se copia ahí"),
            );
            return None;
        }
        let var = self.program.add_var(Var {
            display: name.to_string(),
            ty,
            kind: VarKind::Global,
            init: Some(init),
            line: 0,
        });
        self.program.globals.push(var);
        self.pictures.insert(var, pic);
        self.syms
            .insert(name.to_string(), Sym::Field { var, array: false });
        Some(var)
    }

    fn host_ref(&self, host: &str) -> ast::Ref {
        ast::Ref {
            name: host.to_string(),
            qualifiers: Vec::new(),
            subscripts: Vec::new(),
            refmod: false,
            slice: None,
            line: self.line,
        }
    }

    fn sql_params(&mut self, hosts: &[Host]) -> R<Vec<Expr>> {
        let mut out = Vec::new();
        for host in hosts {
            let value = self.reference(&self.host_ref(&host.name))?;
            match value.ty(&self.program) {
                Type::Int | Type::Long | Type::Decimal(_) | Type::Str
                    if !self.groups.contains_key(&host.name) =>
                {
                    out.push(value)
                }
                _ => {
                    return skip(
                        Code::CobolExecSql,
                        format!(
                            "La variable host :{} no es un campo elemental numérico o alfanumérico",
                            host.name
                        ),
                    );
                }
            }
        }
        Ok(out)
    }

    fn sql_into(&mut self, hosts: &[Host]) -> R<Vec<SqlInto>> {
        let mut out = Vec::new();
        for host in hosts {
            let place = self.place(&self.host_ref(&host.name))?;
            if !matches!(
                place.ty(&self.program),
                Type::Int | Type::Long | Type::Decimal(_) | Type::Str
            ) || self.edits.contains_key(&place.var)
                || self.groups.contains_key(&host.name)
            {
                return skip(
                    Code::CobolExecSql,
                    format!(
                        "La variable host :{} no es un campo numérico o alfanumérico simple",
                        host.name
                    ),
                );
            }
            let width = match self.pictures.get(&place.var) {
                Some(Pic::Alpha(width)) => *width,
                _ => 0,
            };
            let indicator = match &host.indicator {
                Some(name) => {
                    let indicator = self.place(&self.host_ref(name))?;
                    if !place_integral(&self.program, &indicator) {
                        return skip(
                            Code::CobolExecSql,
                            format!("El indicador :{name} no es un campo numérico entero"),
                        );
                    }
                    Some(indicator)
                }
                None => None,
            };
            out.push(SqlInto {
                place,
                width,
                indicator,
            });
        }
        Ok(out)
    }

    fn exec_sql(&mut self, line: usize, text: &str) -> R<Vec<Stmt>> {
        let (action, sql_text, params, into) = match sql::parse(text) {
            Parsed::Unsupported(reason) => {
                return skip(
                    Code::CobolExecSql,
                    format!("EXEC SQL no se tradujo: {reason}"),
                );
            }
            Parsed::IncludeSqlca => {
                self.tracker.translated(Rule::CobolSql, line);
                self.tracker.warn(
                    Code::CobolSqlPartial,
                    line,
                    "INCLUDE SQLCA se ignora: SQLCODE y SQLSTATE son variables del programa"
                        .to_string(),
                );
                return Ok(Vec::new());
            }
            Parsed::Ignored | Parsed::Declare { .. } => {
                self.tracker.translated(Rule::CobolSql, line);
                return Ok(Vec::new());
            }
            Parsed::Select {
                sql: text,
                into,
                params,
            } => (SqlAction::Query, text, params, into),
            Parsed::Modify { sql: text, params } => (SqlAction::Update, text, params, Vec::new()),
            Parsed::Commit => (
                SqlAction::Commit,
                "COMMIT".to_string(),
                Vec::new(),
                Vec::new(),
            ),
            Parsed::Rollback => (
                SqlAction::Rollback,
                "ROLLBACK".to_string(),
                Vec::new(),
                Vec::new(),
            ),
            Parsed::Open(cursor) => {
                let Some((text, params)) = self.cursors.get(&cursor).cloned() else {
                    return skip(
                        Code::CobolExecSql,
                        format!("El cursor {cursor} no está declarado con DECLARE CURSOR"),
                    );
                };
                (SqlAction::Open(cursor), text, params, Vec::new())
            }
            Parsed::Fetch { cursor, into } => {
                if !self.cursors.contains_key(&cursor) {
                    return skip(
                        Code::CobolExecSql,
                        format!("El cursor {cursor} no está declarado con DECLARE CURSOR"),
                    );
                }
                (SqlAction::Fetch(cursor), String::new(), Vec::new(), into)
            }
            Parsed::Close(cursor) => {
                if !self.cursors.contains_key(&cursor) {
                    return skip(
                        Code::CobolExecSql,
                        format!("El cursor {cursor} no está declarado con DECLARE CURSOR"),
                    );
                }
                (
                    SqlAction::Close(cursor),
                    String::new(),
                    Vec::new(),
                    Vec::new(),
                )
            }
        };
        let as_sql = |fail: Fail| match fail {
            Fail::Skip(_, message) => Fail::Skip(Code::CobolExecSql, message),
            other => other,
        };
        let params = self.sql_params(&params).map_err(as_sql)?;
        let into = self.sql_into(&into).map_err(as_sql)?;
        self.tracker.translated(Rule::CobolSql, line);
        Ok(vec![Stmt::Sql(Box::new(Sql {
            action,
            text: sql_text,
            params,
            into,
            code: self.sqlcode.map(Place::scalar),
            state: self.sqlstate.map(Place::scalar),
        }))])
    }

    fn declared(&self, name: &str) -> bool {
        self.syms.contains_key(name)
    }

    fn guess(&self, expr: &ast::Expr) -> Option<Hint> {
        match expr {
            ast::Expr::Lit(Literal::Num(text)) => Some(if text.contains('.') {
                Hint::Decimal(decimal_scale(expr))
            } else {
                Hint::Int
            }),
            ast::Expr::Lit(Literal::Str(_) | Literal::Hex(_))
            | ast::Expr::Lit(Literal::Fig(Fig::Space)) => Some(Hint::Text),
            ast::Expr::Lit(Literal::Fig(Fig::Zero)) => Some(Hint::Int),
            ast::Expr::Ref(reference) => match self.syms.get(&reference.name) {
                Some(Sym::Field { var, .. }) => match self.program.var(*var).ty.element() {
                    Type::Str => Some(Hint::Text),
                    Type::Decimal(scale) => Some(Hint::Decimal(*scale)),
                    ty if ty.is_numeric() => Some(Hint::Int),
                    _ => None,
                },
                _ => None,
            },
            ast::Expr::Arith(..) | ast::Expr::Neg(_) => {
                let scale = decimal_scale(expr);
                Some(if scale > 0 {
                    Hint::Decimal(scale)
                } else {
                    Hint::Int
                })
            }
            _ => None,
        }
    }

    fn hint(
        &self,
        hints: &mut BTreeMap<String, (Hint, usize, usize)>,
        order: &mut usize,
        name: &str,
        hint: Hint,
        line: usize,
    ) {
        if self.declared(name) || self.units.contains_key(name) {
            return;
        }
        match hints.get_mut(name) {
            Some(entry) => {
                let upgrade = match (entry.0, hint) {
                    (Hint::Display, _) => true,
                    (Hint::Int, Hint::Decimal(_)) => true,
                    (Hint::Decimal(a), Hint::Decimal(b)) => b > a,
                    _ => false,
                };
                if upgrade {
                    entry.0 = hint;
                }
            }
            None => {
                *order += 1;
                hints.insert(name.to_string(), (hint, line, *order));
            }
        }
    }

    fn hint_numeric(
        &self,
        hints: &mut BTreeMap<String, (Hint, usize, usize)>,
        order: &mut usize,
        exprs: &[&ast::Expr],
        line: usize,
    ) {
        let scale = exprs
            .iter()
            .map(|expr| decimal_scale(expr))
            .max()
            .unwrap_or(0);
        let hint = if scale > 0 {
            Hint::Decimal(scale)
        } else {
            Hint::Int
        };
        for expr in exprs {
            let mut refs = Vec::new();
            collect_refs(expr, &mut refs);
            for reference in refs {
                self.hint(hints, order, &reference.name, hint, line);
            }
        }
    }

    fn hint_condition(
        &self,
        hints: &mut BTreeMap<String, (Hint, usize, usize)>,
        order: &mut usize,
        expr: &ast::Expr,
        line: usize,
    ) {
        match expr {
            ast::Expr::Rel(_, left, right) => {
                for (one, other) in [(left, right), (right, left)] {
                    match one.as_ref() {
                        ast::Expr::Ref(reference) => {
                            let hint = self.guess(other).unwrap_or(Hint::Int);
                            self.hint(hints, order, &reference.name, hint, line);
                            for subscript in &reference.subscripts {
                                self.hint_numeric(hints, order, &[subscript], line);
                            }
                        }
                        other_expr => self.hint_numeric(hints, order, &[other_expr], line),
                    }
                }
            }
            ast::Expr::Class(test, inner, _) => {
                let hint = match test {
                    ClassTest::Numeric | ClassTest::Alphabetic => Hint::Text,
                    _ => Hint::Int,
                };
                if let ast::Expr::Ref(reference) = inner.as_ref() {
                    self.hint(hints, order, &reference.name, hint, line);
                }
            }
            ast::Expr::Not(inner) => self.hint_condition(hints, order, inner, line),
            ast::Expr::And(left, right) | ast::Expr::Or(left, right) => {
                self.hint_condition(hints, order, left, line);
                self.hint_condition(hints, order, right, line);
            }
            ast::Expr::Ref(reference) => {
                self.hint(hints, order, &reference.name, Hint::Text, line);
            }
            other => self.hint_numeric(hints, order, &[other], line),
        }
    }

    fn hint_stmts(
        &self,
        hints: &mut BTreeMap<String, (Hint, usize, usize)>,
        order: &mut usize,
        stmts: &[ast::Stmt],
    ) -> Result<(), EngineError> {
        for stmt in stmts {
            self.budget.tick()?;
            let line = stmt.line;
            match &stmt.kind {
                StmtKind::Move { from, to, .. } => {
                    let target_hint = to
                        .iter()
                        .find_map(|reference| self.guess(&ast::Expr::Ref(reference.clone())));
                    let source_hint = self.guess(from);
                    if let ast::Expr::Ref(reference) = from {
                        self.hint(
                            hints,
                            order,
                            &reference.name,
                            target_hint.unwrap_or(Hint::Text),
                            line,
                        );
                    }
                    for reference in to {
                        self.hint(
                            hints,
                            order,
                            &reference.name,
                            source_hint.unwrap_or(Hint::Text),
                            line,
                        );
                    }
                }
                StmtKind::Accept(reference) => {
                    self.hint(hints, order, &reference.name, Hint::Display, line);
                    for subscript in &reference.subscripts {
                        self.hint_numeric(hints, order, &[subscript], line);
                    }
                }
                StmtKind::Display { items, .. } => {
                    for item in items {
                        let mut refs = Vec::new();
                        collect_refs(item, &mut refs);
                        for reference in refs {
                            self.hint(hints, order, &reference.name, Hint::Display, line);
                        }
                    }
                }
                StmtKind::If { cond, .. } => self.hint_condition(hints, order, cond, line),
                StmtKind::Compute { targets, value, .. } => {
                    let mut exprs: Vec<&ast::Expr> =
                        targets.iter().map(|target| &target.operand).collect();
                    exprs.push(value);
                    self.hint_numeric(hints, order, &exprs, line);
                }
                StmtKind::Add {
                    values, to, giving, ..
                }
                | StmtKind::Subtract {
                    values,
                    from: to,
                    giving,
                    ..
                } => {
                    let mut exprs: Vec<&ast::Expr> = values.iter().collect();
                    exprs.extend(to.iter().chain(giving.iter()).map(|target| &target.operand));
                    self.hint_numeric(hints, order, &exprs, line);
                }
                StmtKind::Multiply {
                    value, by, giving, ..
                } => {
                    let mut exprs: Vec<&ast::Expr> = vec![value];
                    exprs.extend(by.iter().chain(giving.iter()).map(|target| &target.operand));
                    self.hint_numeric(hints, order, &exprs, line);
                }
                StmtKind::Divide {
                    value,
                    other,
                    giving,
                    remainder,
                    ..
                } => {
                    let remainder = remainder.clone().map(ast::Expr::Ref);
                    let mut exprs: Vec<&ast::Expr> = vec![value];
                    exprs.extend(
                        other
                            .iter()
                            .chain(giving.iter())
                            .map(|target| &target.operand),
                    );
                    exprs.extend(remainder.iter());
                    self.hint_numeric(hints, order, &exprs, line);
                }
                StmtKind::Perform { looping, .. } => match looping {
                    Loop::Times(count) => self.hint_numeric(hints, order, &[count], line),
                    Loop::Until(cond) => self.hint_condition(hints, order, cond, line),
                    Loop::Varying(list) => {
                        for varying in list {
                            let var = ast::Expr::Ref(varying.var.clone());
                            self.hint_numeric(
                                hints,
                                order,
                                &[&var, &varying.from, &varying.by],
                                line,
                            );
                            self.hint_condition(hints, order, &varying.until, line);
                        }
                    }
                    Loop::Once => {}
                },
                StmtKind::Evaluate {
                    subjects, whens, ..
                } => {
                    for (position, subject) in subjects.iter().enumerate() {
                        for when in whens {
                            for line_objects in &when.objects {
                                let Some(Object::Value { value, .. }) = line_objects.get(position)
                                else {
                                    continue;
                                };
                                match subject {
                                    Subject::Value(subject) => {
                                        if let ast::Expr::Ref(reference) = subject {
                                            let hint = self.guess(value).unwrap_or(Hint::Int);
                                            self.hint(hints, order, &reference.name, hint, line);
                                        }
                                    }
                                    _ => self.hint_condition(hints, order, value, line),
                                }
                            }
                        }
                    }
                }
                StmtKind::Set {
                    targets,
                    mode,
                    value,
                } if *mode != SetMode::To || !matches!(value, ast::Expr::Bool(_)) => {
                    let hint = if *mode == SetMode::To {
                        self.guess(value).unwrap_or(Hint::Int)
                    } else {
                        Hint::Int
                    };
                    for target in targets {
                        self.hint(hints, order, &target.name, hint, line);
                    }
                }
                _ => {}
            }
            for nested in stmt.nested() {
                self.hint_stmts(hints, order, nested)?;
            }
        }
        Ok(())
    }

    fn implicit(&mut self, ast: &ast::Program) -> Result<(), EngineError> {
        for unit in &ast.units {
            self.units.entry(unit.name.clone()).or_insert(0);
        }
        let mut hints = BTreeMap::new();
        let mut order = 0;
        self.hint_stmts(&mut hints, &mut order, &ast.leading)?;
        for unit in &ast.units {
            self.hint_stmts(&mut hints, &mut order, &unit.body)?;
        }
        let mut entries: Vec<(String, (Hint, usize, usize))> = hints.into_iter().collect();
        entries.sort_by_key(|entry| entry.1.2);
        for (name, (hint, line, _)) in entries {
            let ty = match hint {
                Hint::Display | Hint::Text => Type::Str,
                Hint::Int => Type::Int,
                Hint::Decimal(scale) => Type::Decimal(scale.max(2)),
            };
            let var = self.program.add_var(Var {
                display: name.clone(),
                ty,
                kind: VarKind::Global,
                init: None,
                line,
            });
            self.program.globals.push(var);
            self.syms
                .insert(name.clone(), Sym::Field { var, array: false });
            if ast.has_data_division {
                self.tracker.warn(
                    Code::CobolUndeclared,
                    line,
                    format!("{name} no está declarado en DATA DIVISION; se infirió su tipo"),
                );
            }
        }
        self.units.clear();
        Ok(())
    }

    fn procedure(&mut self, ast: &ast::Program) -> Result<(), EngineError> {
        self.lower_procedure(ast)
    }

    fn block(&mut self, stmts: &[ast::Stmt]) -> Result<Vec<Stmt>, EngineError> {
        let mut out = Vec::new();
        for stmt in stmts {
            out.extend(self.stmt(stmt)?);
        }
        Ok(out)
    }

    fn stmt(&mut self, stmt: &ast::Stmt) -> Result<Vec<Stmt>, EngineError> {
        self.budget.tick()?;
        match self.try_stmt(stmt) {
            Ok(out) => Ok(out),
            Err(Fail::Engine(error)) => Err(error),
            Err(Fail::Skip(code, message)) => {
                self.tracker
                    .untranslated(code, stmt.line, message, stmt.count());
                if let Some(jump) = blocking::control_flow(stmt) {
                    self.tracker.escalate(
                        code.id(),
                        stmt.line,
                        &format!("contiene {jump}; {}", blocking::FLOW_REASON),
                    );
                }
                Ok(vec![Stmt::TodoAt(
                    Todo {
                        code: code.id(),
                        text: stmt.text.clone(),
                    },
                    stmt.line,
                )])
            }
        }
    }

    fn try_stmt(&mut self, stmt: &ast::Stmt) -> R<Vec<Stmt>> {
        let line = stmt.line;
        self.line = line;
        match &stmt.kind {
            StmtKind::Move {
                from,
                to,
                corresponding,
            } => {
                if *corresponding {
                    return skip(Code::CobolUnknown, "MOVE CORRESPONDING no se traduce");
                }
                if self.is_group_operand(from)
                    || to.iter().any(|reference| self.is_group(reference))
                {
                    let out = self.move_group(from, to)?;
                    self.tracker.translated(Rule::CobolMove, line);
                    return Ok(out);
                }
                let mut out = Vec::new();
                let mut translated = None;
                for reference in to {
                    let place = self.place(reference)?;
                    let literal = match (self.program.views.get(&place.var), from) {
                        (Some(view), ast::Expr::Lit(literal))
                            if view.format == StorageFormat::Text
                                && !(self.edits.contains_key(&place.var)
                                    && *literal == Literal::Fig(Fig::Zero)) =>
                        {
                            storage::repeated_literal(literal, view.width).map(Expr::Str)
                        }
                        _ => None,
                    };
                    let value = match literal {
                        Some(value) => value,
                        None => {
                            if translated.is_none() {
                                translated = Some(self.expr(from, Ctx::Value)?);
                            }
                            translated.as_ref().unwrap().clone()
                        }
                    };
                    if self.edited_view(place.var) && self.alphanumeric(&value) {
                        return skip(
                            Code::CobolRedefines,
                            format!(
                                "MOVE de un valor no numérico a {}, campo editado con almacenamiento compartido, no se traduce",
                                reference.name
                            ),
                        );
                    }
                    out.push(self.move_to(place, value));
                }
                self.tracker.translated(Rule::CobolMove, line);
                Ok(out)
            }
            StmtKind::Accept(reference) => {
                let place = self.place(reference)?;
                let value = Expr::Builtin(Builtin::ReadLine, vec![]);
                let value = if place.ty(&self.program).is_numeric()
                    || self.edits.contains_key(&place.var)
                {
                    Expr::Builtin(Builtin::NumVal, vec![value])
                } else {
                    value
                };
                self.tracker.translated(Rule::CobolMove, line);
                Ok(vec![self.move_to(place, value)])
            }
            StmtKind::Display { items, newline } => {
                let mut parts = Vec::new();
                for item in items {
                    let value = self.expr(item, Ctx::Display)?;
                    parts.push(self.displayed(value));
                }
                self.tracker.translated(Rule::CobolDisplay, line);
                Ok(vec![Stmt::Log {
                    parts,
                    newline: *newline || self.env.display == DisplayMode::Logger,
                }])
            }
            StmtKind::DisplayScreen => skip(
                Code::CobolScreen,
                "DISPLAY de pantalla requiere migrar la interfaz de terminal",
            ),
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond = self.condition(cond)?;
                self.tracker.translated(Rule::CobolIf, line);
                let then_body = self.block(then_body)?;
                let else_body = match else_body {
                    Some(body) => self.block(body)?,
                    None => Vec::new(),
                };
                Ok(vec![Stmt::If {
                    cond,
                    then_body,
                    else_body,
                }])
            }
            StmtKind::Compute {
                targets,
                value,
                handlers,
            } => {
                let value = self.expr(value, Ctx::Value)?;
                let mut out = Vec::new();
                for target in targets {
                    let place = self.target_place(target)?;
                    out.push(self.assign(place, value.clone(), target.rounded));
                }
                self.finish_arith(stmt, handlers, &mut out)?;
                Ok(out)
            }
            StmtKind::Add {
                values,
                to,
                giving,
                handlers,
            } => {
                let mut sum = self.sum(values)?;
                let mut out = Vec::new();
                if giving.is_empty() {
                    for target in to {
                        let place = self.target_place(target)?;
                        let value = Expr::binary(BinOp::Add, place.as_expr(), sum.clone());
                        out.push(self.assign(place, value, target.rounded));
                    }
                } else {
                    for target in to {
                        let operand = self.expr(&target.operand, Ctx::Value)?;
                        sum = Expr::binary(BinOp::Add, operand, sum);
                    }
                    for target in giving {
                        let place = self.target_place(target)?;
                        out.push(self.assign(place, sum.clone(), target.rounded));
                    }
                }
                self.finish_arith(stmt, handlers, &mut out)?;
                Ok(out)
            }
            StmtKind::Subtract {
                values,
                from,
                giving,
                handlers,
            } => {
                let sum = self.sum(values)?;
                let mut out = Vec::new();
                if giving.is_empty() {
                    for target in from {
                        let place = self.target_place(target)?;
                        let value = Expr::binary(BinOp::Sub, place.as_expr(), sum.clone());
                        out.push(self.assign(place, value, target.rounded));
                    }
                } else {
                    let Some(minuend) = from.first() else {
                        return skip(Code::CobolUnknown, "SUBTRACT sin FROM");
                    };
                    let minuend = self.expr(&minuend.operand, Ctx::Value)?;
                    let value = Expr::binary(BinOp::Sub, minuend, sum);
                    for target in giving {
                        let place = self.target_place(target)?;
                        out.push(self.assign(place, value.clone(), target.rounded));
                    }
                }
                self.finish_arith(stmt, handlers, &mut out)?;
                Ok(out)
            }
            StmtKind::Multiply {
                value,
                by,
                giving,
                handlers,
            } => {
                let factor = self.expr(value, Ctx::Value)?;
                let mut out = Vec::new();
                if giving.is_empty() {
                    for target in by {
                        let place = self.target_place(target)?;
                        let value = Expr::binary(BinOp::Mul, place.as_expr(), factor.clone());
                        out.push(self.assign(place, value, target.rounded));
                    }
                } else {
                    let Some(other) = by.first() else {
                        return skip(Code::CobolUnknown, "MULTIPLY sin BY");
                    };
                    let other = self.expr(&other.operand, Ctx::Value)?;
                    let product = Expr::binary(BinOp::Mul, factor, other);
                    for target in giving {
                        let place = self.target_place(target)?;
                        out.push(self.assign(place, product.clone(), target.rounded));
                    }
                }
                self.finish_arith(stmt, handlers, &mut out)?;
                Ok(out)
            }
            StmtKind::Divide {
                value,
                mode,
                other,
                giving,
                remainder,
                handlers,
            } => {
                let operand = self.expr(value, Ctx::Value)?;
                let mut out = Vec::new();
                if giving.is_empty() {
                    for target in other {
                        let place = self.target_place(target)?;
                        let value = Expr::binary(BinOp::Div, place.as_expr(), operand.clone());
                        out.push(self.assign(place, value, target.rounded));
                    }
                } else {
                    let Some(first) = other.first() else {
                        return skip(Code::CobolUnknown, "DIVIDE incompleto");
                    };
                    let first = self.expr(&first.operand, Ctx::Value)?;
                    let (dividend, divisor) = match mode {
                        DivideMode::Into => (first, operand),
                        DivideMode::By => (operand, first),
                    };
                    let quotient = Expr::binary(BinOp::Div, dividend.clone(), divisor.clone());
                    let mut stored = None;
                    for target in giving {
                        let place = self.target_place(target)?;
                        stored.get_or_insert_with(|| place.as_expr());
                        out.push(self.assign(place, quotient.clone(), target.rounded));
                    }
                    if let (Some(reference), Some(stored)) = (remainder, stored) {
                        let place = self.place(reference)?;
                        let value = Expr::binary(
                            BinOp::Sub,
                            dividend,
                            Expr::binary(BinOp::Mul, stored, divisor),
                        );
                        out.push(self.assign(place, value, false));
                    }
                }
                self.finish_arith(stmt, handlers, &mut out)?;
                Ok(out)
            }
            StmtKind::Perform {
                target,
                looping,
                test_after,
                body,
            } => self.perform(stmt, target, looping, *test_after, body),
            StmtKind::Evaluate {
                subjects,
                whens,
                other,
            } => self.evaluate(line, subjects, whens, other),
            StmtKind::Stop => {
                self.tracker.translated(Rule::CobolStop, line);
                if self.flow.as_ref().is_some_and(|ctx| ctx.halt_exits_section) {
                    Ok(vec![Stmt::Return(Some(Expr::Int(-2)))])
                } else {
                    Ok(vec![Stmt::Halt])
                }
            }
            StmtKind::Exit(kind) => match kind {
                ExitKind::Plain => {
                    self.tracker.translated(Rule::CobolParagraph, line);
                    Ok(Vec::new())
                }
                ExitKind::Paragraph => {
                    self.tracker.translated(Rule::CobolParagraph, line);
                    if self.flow.is_some() {
                        Ok(vec![Stmt::Return(Some(Expr::Int(-1)))])
                    } else {
                        Ok(vec![Stmt::Return(None)])
                    }
                }
                ExitKind::Section => {
                    self.tracker.translated(Rule::CobolParagraph, line);
                    if self.flow.is_some() {
                        Ok(vec![Stmt::Return(Some(Expr::Int(-2)))])
                    } else {
                        Ok(vec![Stmt::Return(None)])
                    }
                }
                ExitKind::Program => {
                    self.tracker.translated(Rule::CobolStop, line);
                    if self.flow.as_ref().is_some_and(|ctx| ctx.halt_exits_section) {
                        Ok(vec![Stmt::Return(Some(Expr::Int(-2)))])
                    } else {
                        Ok(vec![Stmt::Halt])
                    }
                }
                ExitKind::Perform => {
                    self.tracker.translated(Rule::CobolPerform, line);
                    Ok(vec![Stmt::Break])
                }
                ExitKind::Cycle => {
                    self.tracker.translated(Rule::CobolPerform, line);
                    Ok(vec![Stmt::Continue])
                }
            },
            StmtKind::Continue => {
                self.tracker.translated(Rule::CobolParagraph, line);
                Ok(Vec::new())
            }
            StmtKind::GoTo { targets, depending } => self.go_to(line, targets, *depending),
            StmtKind::Set {
                targets,
                mode,
                value,
            } => self.set(line, targets, *mode, value),
            StmtKind::Initialize(refs) => {
                let mut out = Vec::new();
                for reference in refs {
                    out.extend(self.initialize(reference)?);
                }
                self.tracker.translated(Rule::CobolMove, line);
                Ok(out)
            }
            StmtKind::Exec => {
                if sql::body(&stmt.text).is_some() {
                    self.exec_sql(line, &stmt.text)
                } else if stmt.text.to_ascii_uppercase().contains("SQL") {
                    skip(
                        Code::CobolExecSql,
                        "EXEC SQL requiere una capa de acceso a datos (JDBC, ORM o driver); no se tradujo",
                    )
                } else {
                    skip(Code::CobolUnknown, "Bloque EXEC no SQL; no se tradujo")
                }
            }
            StmtKind::Copy => skip(
                Code::CobolCopy,
                "COPY incluye un copybook que no está disponible; no se tradujo",
            ),
            StmtKind::Call(call) => self.call(line, call),
            StmtKind::StringInto(string) => self.string_into(line, string),
            StmtKind::Unstring(unstring) => self.unstring(line, unstring),
            StmtKind::FileIo(verb) => skip(
                Code::CobolFileIo,
                match verb.as_str() {
                    "REWRITE" | "DELETE" | "START" => format!(
                        "{verb} requiere archivos indexados o relativos; solo se traduce E/S secuencial (OPEN, READ, WRITE, CLOSE)"
                    ),
                    _ => format!(
                        "{verb} con esta forma no se traduce (KEY, INVALID KEY, WITH LOCK, END-OF-PAGE, I-O u otra cláusula no soportada)"
                    ),
                },
            ),
            StmtKind::Open(groups) => self.open_files(groups),
            StmtKind::Close(files) => self.close_files(files),
            StmtKind::Read(read) => self.read_file(stmt, read),
            StmtKind::Write(write) => self.write_file(stmt, write),
            StmtKind::Unsupported(word) => {
                let known = super::parser::is_verb(word.split(' ').next().unwrap_or(""));
                if !known {
                    self.garbage += 1;
                    return skip(
                        Code::CobolUnknown,
                        format!("Sentencia no reconocida que empieza con {word}"),
                    );
                }
                skip(
                    Code::CobolUnknown,
                    format!("{word} no está soportado; se dejó como TODO"),
                )
            }
        }
    }

    fn finish_arith(
        &mut self,
        stmt: &ast::Stmt,
        handlers: &ast::Handlers,
        out: &mut Vec<Stmt>,
    ) -> R<()> {
        self.tracker.translated(Rule::CobolArith, stmt.line);
        if handlers.on_error.is_none() && handlers.not_on_error.is_none() {
            return Ok(());
        }
        if divides_by_zero(out) {
            out.clear();
            if let Some(body) = &handlers.on_error {
                out.extend(self.block(body)?);
            }
            return Ok(());
        }
        if let Some(cond) = self.size_check(out) {
            let mut then_body = std::mem::take(out);
            if let Some(body) = &handlers.not_on_error {
                then_body.extend(self.block(body)?);
            }
            let else_body = match &handlers.on_error {
                Some(body) => self.block(body)?,
                None => Vec::new(),
            };
            out.push(Stmt::If {
                cond,
                then_body,
                else_body,
            });
            return Ok(());
        }
        for (label, body) in [
            ("ON SIZE ERROR", &handlers.on_error),
            ("NOT ON SIZE ERROR", &handlers.not_on_error),
        ] {
            let Some(body) = body else {
                continue;
            };
            let count: u64 = body.iter().map(ast::Stmt::count).sum();
            let text = body
                .iter()
                .map(|stmt| stmt.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            self.tracker.untranslated(
                Code::CobolUnknown,
                stmt.line,
                format!("{label} no se traduce; la aritmética sí"),
                count,
            );
            out.push(Stmt::TodoAt(
                Todo {
                    code: Code::CobolUnknown.id(),
                    text: format!("{label} {text}"),
                },
                stmt.line,
            ));
        }
        Ok(())
    }

    fn size_check(&self, out: &[Stmt]) -> Option<Expr> {
        let [
            Stmt::Assign {
                place,
                value,
                round,
            },
        ] = out
        else {
            return None;
        };
        let Some(Pic::Numeric(picture)) = self.pictures.get(&place.var).copied() else {
            return None;
        };
        let digits = picture.digits as usize;
        let bound = if *round == Round::HalfUp {
            let nines = "9".repeat(digits.max(1));
            let whole = if digits == 0 { "0".to_string() } else { nines };
            format!("{whole}.{}5", "9".repeat(picture.scale as usize))
        } else {
            format!("1{}", "0".repeat(digits))
        };
        let bound = number(&bound);
        let mut checks = Vec::new();
        value.walk(&mut |inner| {
            let nonzero = |divisor: &Expr| {
                literal_text(divisor)
                    .is_some_and(|text| !text.trim_start_matches(['-', '+', '0', '.']).is_empty())
            };
            if let Expr::Binary(BinOp::Div | BinOp::IntDiv, _, divisor) = inner
                && !nonzero(divisor)
            {
                checks.push(Expr::binary(BinOp::Ne, (**divisor).clone(), Expr::Int(0)));
            }
        });
        checks.push(Expr::binary(BinOp::Lt, value.clone(), bound.clone()));
        checks.push(Expr::binary(
            BinOp::Gt,
            value.clone(),
            Expr::Unary(UnOp::Neg, Box::new(bound)),
        ));
        checks
            .into_iter()
            .reduce(|left, right| Expr::binary(BinOp::And, left, right))
    }

    fn sum(&mut self, values: &[ast::Expr]) -> R<Expr> {
        let mut iter = values.iter();
        let Some(first) = iter.next() else {
            return skip(Code::CobolUnknown, "Operación aritmética sin operandos");
        };
        let mut total = self.expr(first, Ctx::Value)?;
        for value in iter {
            let next = self.expr(value, Ctx::Value)?;
            total = Expr::binary(BinOp::Add, total, next);
        }
        Ok(total)
    }

    fn target_place(&mut self, target: &Target) -> R<Place> {
        match &target.operand {
            ast::Expr::Ref(reference) => {
                let place = self.place(reference)?;
                if target.rounded && self.edited_view(place.var) {
                    return skip(
                        Code::CobolRedefines,
                        format!(
                            "ROUNDED sobre {}, campo editado con almacenamiento compartido, no se traduce",
                            reference.name
                        ),
                    );
                }
                Ok(place)
            }
            _ => skip(
                Code::CobolUnknown,
                "El destino de la operación debe ser un campo",
            ),
        }
    }

    fn move_to(&self, place: Place, value: Expr) -> Stmt {
        let value = match self.edits.get(&place.var) {
            Some(routine) if value.ty(&self.program).is_numeric() => {
                Expr::Call(*routine, vec![value])
            }
            _ if self.program.views.contains_key(&place.var) => match (
                place.ty(&self.program),
                field_of(&value).and_then(|var| self.pictures.get(&var)),
            ) {
                (Type::Str, Some(Pic::Numeric(picture))) if picture.scale == 0 => Expr::Builtin(
                    Builtin::Picture(Picture {
                        signed: false,
                        ..*picture
                    }),
                    vec![value],
                ),
                _ => self.adapt(value, &place.ty(&self.program)),
            },
            _ => {
                let value = self.adapt(value, &place.ty(&self.program));
                self.fit(place.var, value)
            }
        };
        Stmt::Assign {
            place,
            value,
            round: Round::Truncate,
        }
    }

    fn alphanumeric(&self, value: &Expr) -> bool {
        matches!(value, Expr::Str(_))
            || field_of(value)
                .is_some_and(|var| matches!(self.pictures.get(&var), Some(Pic::Alpha(_))))
    }

    fn edited_view(&self, var: VarId) -> bool {
        self.edits.contains_key(&var) && self.program.views.contains_key(&var)
    }

    fn assign(&self, place: Place, value: Expr, rounded: bool) -> Stmt {
        if self.edited_view(place.var) {
            return self.move_to(place, value);
        }
        let ty = place.ty(&self.program);
        let value = match value {
            Expr::Binary(BinOp::Div, left, right)
                if !rounded
                    && ty.is_integral()
                    && left.ty(&self.program).is_integral()
                    && right.ty(&self.program).is_integral() =>
            {
                Expr::Binary(BinOp::IntDiv, left, right)
            }
            other => other,
        };
        Stmt::Assign {
            place,
            value,
            round: if rounded {
                Round::HalfUp
            } else {
                Round::Truncate
            },
        }
    }

    fn adapt(&self, value: Expr, ty: &Type) -> Expr {
        let value_ty = value.ty(&self.program);
        if *ty == Type::Str
            && value_ty.is_numeric()
            && let Some(text) = literal_text(&value).filter(|_| value.is_literal())
        {
            return Expr::Str(text);
        }
        if ty.is_numeric()
            && let Expr::Str(text) = &value
            && looks_numeric(text)
        {
            return number(text.trim());
        }
        value
    }

    fn harmonize(&self, left: Expr, right: Expr) -> (Expr, Expr) {
        let lt = left.ty(&self.program);
        let rt = right.ty(&self.program);
        let (left, right) = if lt == Type::Str && rt.is_numeric() {
            (left, self.as_text(right))
        } else if rt == Type::Str && lt.is_numeric() {
            (self.as_text(left), right)
        } else {
            (left, right)
        };
        let right = match field_of(&left) {
            Some(var) if matches!(right, Expr::Str(_)) => self.fit(var, right),
            _ => right,
        };
        let left = match field_of(&right) {
            Some(var) if matches!(left, Expr::Str(_)) => self.fit(var, left),
            _ => left,
        };
        (left, right)
    }

    fn fit(&self, var: VarId, value: Expr) -> Expr {
        let Some(Pic::Alpha(width)) = self.pictures.get(&var).copied() else {
            return value;
        };
        match value {
            Expr::Str(text) => {
                let text = if self.program.views.contains_key(&var) {
                    shared_text(&text)
                } else {
                    text
                };
                Expr::Str(fit_text(&text, width))
            }
            other if other.ty(&self.program) == Type::Str => {
                Expr::Builtin(Builtin::Pad(width), vec![other])
            }
            other => other,
        }
    }

    fn displayed(&self, value: Expr) -> Expr {
        let Some(var) = field_of(&value) else {
            return value;
        };
        if self
            .program
            .views
            .get(&var)
            .is_some_and(|view| view.picture.is_some())
        {
            return Expr::Builtin(Builtin::StorageDisplay, vec![value]);
        }
        match self.pictures.get(&var).copied() {
            Some(Pic::Numeric(picture)) if value.ty(&self.program).is_numeric() => {
                let text = Expr::Builtin(Builtin::Picture(picture), vec![value]);
                match self.display_field_for(var) {
                    Some(field) => field.display(text),
                    None => text,
                }
            }
            _ => value,
        }
    }

    fn as_text(&self, value: Expr) -> Expr {
        if value.is_literal()
            && let Some(text) = literal_text(&value)
        {
            return Expr::Str(text);
        }
        Expr::Builtin(Builtin::ToStr, vec![value])
    }

    fn field(&self, name: &str) -> R<(VarId, bool)> {
        match self.syms.get(name) {
            Some(Sym::Field { var, array }) => Ok((*var, *array)),
            Some(Sym::Group) => skip(
                Code::CobolUnknown,
                format!("{name} es un grupo; las referencias a grupos completos no se traducen"),
            ),
            Some(Sym::Cond { .. }) => skip(
                Code::CobolUnknown,
                format!("{name} es una condición de nivel 88 y no un campo"),
            ),
            Some(Sym::Broken { code, reason }) => skip(*code, reason.clone()),
            None => skip(Code::CobolUnknown, format!("{name} no está declarado")),
        }
    }

    fn subscript(&mut self, reference: &ast::Ref, array: bool) -> R<Option<Box<Expr>>> {
        if reference.refmod {
            return skip(
                Code::CobolUnknown,
                format!(
                    "La modificación de referencia sobre {} no se traduce",
                    reference.name
                ),
            );
        }
        if !array {
            if !reference.subscripts.is_empty() {
                return skip(
                    Code::CobolUnknown,
                    format!("{} tiene subíndice pero no es un arreglo", reference.name),
                );
            }
            return Ok(None);
        }
        if reference.subscripts.len() != 1 {
            return skip(
                Code::CobolOccurs,
                format!("{} requiere exactamente un subíndice", reference.name),
            );
        }
        let index = self.expr(&reference.subscripts[0], Ctx::Value)?;
        Ok(Some(Box::new(Expr::binary(
            BinOp::Sub,
            index,
            Expr::Int(1),
        ))))
    }

    fn place(&mut self, reference: &ast::Ref) -> R<Place> {
        let (var, array) = self.field(&reference.name)?;
        if self.program.var(var).kind == VarKind::Const {
            return skip(
                Code::CobolUnknown,
                format!(
                    "{} es una constante y no se puede modificar",
                    reference.name
                ),
            );
        }
        let index = self.subscript(reference, array)?;
        Ok(Place { var, index })
    }

    fn reference(&mut self, reference: &ast::Ref) -> R<Expr> {
        if let Some(Sym::Cond { .. }) = self.syms.get(&reference.name) {
            return self.cond_name(reference);
        }
        if let Some(bounds) = &reference.slice {
            let whole = ast::Ref {
                refmod: false,
                slice: None,
                ..reference.clone()
            };
            let base = self.reference(&whole)?;
            return self.slice(base, bounds);
        }
        let (var, array) = self.field(&reference.name)?;
        Ok(match self.subscript(reference, array)? {
            Some(index) => Expr::Index(var, index),
            None => Expr::Var(var),
        })
    }

    fn cond_target(&mut self, reference: &ast::Ref, parent: &str) -> R<Place> {
        let name = &reference.name;
        if reference.refmod || reference.slice.is_some() {
            return skip(
                Code::CobolUnknown,
                format!("La modificación de referencia sobre la condición {name} no se traduce"),
            );
        }
        let (var, array) = self.field(parent)?;
        if array && reference.subscripts.is_empty() {
            return skip(
                Code::CobolOccurs,
                format!("La condición {name} depende del arreglo {parent} y no tiene subíndice"),
            );
        }
        let index = self.subscript(reference, array)?;
        Ok(Place { var, index })
    }

    fn cond_name(&mut self, reference: &ast::Ref) -> R<Expr> {
        let name = reference.name.as_str();
        let Some(Sym::Cond { parent, values }) = self.syms.get(name) else {
            return skip(Code::CobolUnknown, format!("{name} no es una condición"));
        };
        let parent = parent.clone();
        let values = values.clone();
        let target = self.cond_target(reference, &parent)?;
        let var = target.var;
        let subject = target.as_expr();
        let ty = target.ty(&self.program);
        let mut result: Option<Expr> = None;
        for (low, high) in values {
            let Some(low) = literal_value(&low, &ty) else {
                return skip(
                    Code::CobolUnknown,
                    format!("El valor de la condición {name} no tiene equivalente"),
                );
            };
            let cond = match high.and_then(|high| literal_value(&high, &ty)) {
                Some(high) => Expr::binary(
                    BinOp::And,
                    Expr::binary(BinOp::Ge, subject.clone(), low),
                    Expr::binary(BinOp::Le, subject.clone(), high),
                ),
                None => {
                    let low = self.fit(var, low);
                    Expr::binary(BinOp::Eq, subject.clone(), low)
                }
            };
            result = Some(match result {
                Some(previous) => Expr::binary(BinOp::Or, previous, cond),
                None => cond,
            });
        }
        match result {
            Some(cond) => Ok(cond),
            None => skip(
                Code::CobolUnknown,
                format!("La condición {name} no tiene valores"),
            ),
        }
    }

    fn slice(&mut self, base: Expr, bounds: &(ast::Expr, Option<ast::Expr>)) -> R<Expr> {
        let base = match base.ty(&self.program) {
            Type::Str => base,
            ty if ty.is_integral() => match field_of(&base).and_then(|var| self.pictures.get(&var))
            {
                Some(Pic::Numeric(picture)) if !picture.signed && picture.scale == 0 => {
                    self.displayed(base)
                }
                _ => {
                    return skip(
                        Code::CobolUnknown,
                        "La modificación de referencia sobre un campo numérico con signo o decimales no se traduce",
                    );
                }
            },
            _ => {
                return skip(
                    Code::CobolUnknown,
                    "La modificación de referencia solo se traduce sobre textos y enteros sin signo",
                );
            }
        };
        let start = self.expr(&bounds.0, Ctx::Value)?;
        if !start.ty(&self.program).is_integral() {
            return skip(
                Code::CobolUnknown,
                "La posición de la modificación de referencia debe ser entera",
            );
        }
        let length = match &bounds.1 {
            Some(length) => self.expr(length, Ctx::Value)?,
            None => Expr::binary(
                BinOp::Add,
                Expr::binary(
                    BinOp::Sub,
                    Expr::Builtin(Builtin::Length, vec![base.clone()]),
                    start.clone(),
                ),
                Expr::Int(1),
            ),
        };
        if !length.ty(&self.program).is_integral() {
            return skip(
                Code::CobolUnknown,
                "La longitud de la modificación de referencia debe ser entera",
            );
        }
        Ok(Expr::Builtin(Builtin::Substr, vec![base, start, length]))
    }

    fn func(&mut self, name: &str, args: &[ast::Expr]) -> R<Expr> {
        if name == "RANDOM" {
            return skip(
                Code::CobolUnknown,
                "FUNCTION RANDOM no es determinista y cada destino tiene su propio generador; no se tradujo",
            );
        }
        if name == "LENGTH"
            && let [ast::Expr::Ref(reference)] = args
            && reference.slice.is_none()
            && let Some(Sym::Field { var, .. }) = self.syms.get(&reference.name)
            && let Some(size) = self.sizes.get(var)
        {
            self.tracker.apply(Rule::CobolFunction, self.line);
            return Ok(Expr::Int(i64::from(*size)));
        }
        let mut lowered = Vec::new();
        for arg in args {
            lowered.push(self.expr(arg, Ctx::Value)?);
        }
        let types: Vec<Type> = lowered.iter().map(|arg| arg.ty(&self.program)).collect();
        let text = types.iter().all(|ty| *ty == Type::Str);
        let numeric = types.iter().all(Type::is_numeric);
        let integral = types.iter().all(Type::is_integral);
        let count = lowered.len();
        let unary = |builtin: Builtin, lowered: Vec<Expr>| Ok(Expr::Builtin(builtin, lowered));
        let result: R<Expr> = match (name, count) {
            ("CURRENT-DATE", 0) => Ok(Expr::Builtin(Builtin::CurrentDate, Vec::new())),
            ("UPPER-CASE", 1) if text => unary(Builtin::Upper, lowered),
            ("LOWER-CASE", 1) if text => unary(Builtin::Lower, lowered),
            ("TRIM", 1) if text => unary(Builtin::Trim, lowered),
            ("TRIM LEADING", 1) if text => unary(Builtin::TrimStart, lowered),
            ("TRIM TRAILING", 1) if text => unary(Builtin::TrimEnd, lowered),
            ("REVERSE", 1) if text => unary(Builtin::Reverse, lowered),
            ("LENGTH", 1) if text => unary(Builtin::Length, lowered),
            ("ORD", 1) if text => unary(Builtin::Ord, lowered),
            ("CHAR", 1) if integral => unary(Builtin::Char, lowered),
            ("NUMVAL", 1) if text => unary(Builtin::NumVal, lowered),
            ("TEST-NUMVAL", 1) if text => unary(Builtin::TestNumVal, lowered),
            ("ABS", 1) if numeric => unary(Builtin::Abs, lowered),
            ("SQRT", 1) if numeric => unary(Builtin::Sqrt, lowered),
            ("INTEGER-PART", 1) if numeric => unary(Builtin::Trunc, lowered),
            ("INTEGER", 1) if integral => Ok(lowered.remove(0)),
            ("INTEGER", 1) if numeric => unary(Builtin::Floor, lowered),
            ("MAX", 1..) if numeric => unary(Builtin::Max, lowered),
            ("MIN", 1..) if numeric => unary(Builtin::Min, lowered),
            ("MOD", 2) if integral => {
                let right = lowered.pop().unwrap_or(Expr::Int(1));
                let left = lowered.pop().unwrap_or(Expr::Int(0));
                let first = Expr::binary(BinOp::Mod, left, right.clone());
                let shifted = Expr::binary(BinOp::Add, first, right.clone());
                Ok(Expr::binary(BinOp::Mod, shifted, right))
            }
            ("REM", 2) if numeric => {
                let right = lowered.pop().unwrap_or(Expr::Int(1));
                let left = lowered.pop().unwrap_or(Expr::Int(0));
                let quotient = Expr::Builtin(
                    Builtin::Trunc,
                    vec![Expr::binary(BinOp::Div, left.clone(), right.clone())],
                );
                Ok(Expr::binary(
                    BinOp::Sub,
                    left,
                    Expr::binary(BinOp::Mul, right, quotient),
                ))
            }
            (
                "CURRENT-DATE" | "UPPER-CASE" | "LOWER-CASE" | "TRIM" | "TRIM LEADING"
                | "TRIM TRAILING" | "REVERSE" | "LENGTH" | "ORD" | "CHAR" | "NUMVAL"
                | "TEST-NUMVAL" | "ABS" | "SQRT" | "INTEGER-PART" | "INTEGER" | "MAX" | "MIN"
                | "MOD" | "REM",
                _,
            ) => skip(
                Code::CobolUnknown,
                format!(
                    "FUNCTION {name} con {count} argumentos o con argumentos de otro tipo no se traduce"
                ),
            ),
            _ => skip(
                Code::CobolUnknown,
                format!("FUNCTION {name} no está soportada"),
            ),
        };
        let result = result?;
        self.tracker.apply(Rule::CobolFunction, self.line);
        Ok(result)
    }

    fn expr(&mut self, expr: &ast::Expr, ctx: Ctx) -> R<Expr> {
        match expr {
            ast::Expr::Lit(literal) => match literal {
                Literal::Num(text) => Ok(number(text)),
                Literal::Str(text) => Ok(Expr::Str(text.clone())),
                Literal::Hex(text) => Ok(Expr::Str(if self.program.storage.is_empty() {
                    text.clone()
                } else {
                    storage::byte_text(&storage::hex_bytes(text))
                })),
                Literal::Fig(Fig::Zero) => Ok(Expr::Int(0)),
                Literal::Fig(Fig::Space) => Ok(Expr::Str(if ctx == Ctx::Display {
                    " ".into()
                } else {
                    String::new()
                })),
                Literal::Fig(fig) => skip(
                    Code::CobolUnknown,
                    format!("La constante figurativa {fig:?} no tiene equivalente"),
                ),
                Literal::All(text) | Literal::AllHex(text) => skip(
                    Code::CobolUnknown,
                    format!("ALL \"{text}\" no tiene equivalente directo"),
                ),
            },
            ast::Expr::Ref(reference) if ctx == Ctx::Display && self.is_group(reference) => {
                self.group_operand(expr)
            }
            ast::Expr::Ref(reference) => self.reference(reference),
            ast::Expr::Func(name, args) => self.func(name, args),
            ast::Expr::Slice(base, bounds) => {
                let base = self.expr(base, Ctx::Value)?;
                self.slice(base, bounds)
            }
            ast::Expr::Neg(inner) => Ok(Expr::Unary(UnOp::Neg, Box::new(self.expr(inner, ctx)?))),
            ast::Expr::Arith(op, left, right) => {
                let left = self.expr(left, ctx)?;
                let right = self.expr(right, ctx)?;
                Ok(Expr::binary(arith_op(*op), left, right))
            }
            ast::Expr::Bool(value) => Ok(Expr::Bool(*value)),
            other => self.condition(other),
        }
    }

    fn condition(&mut self, expr: &ast::Expr) -> R<Expr> {
        match expr {
            ast::Expr::Rel(op, left, right) => {
                if self.is_group_operand(left) || self.is_group_operand(right) {
                    return self.compare_group(rel_op(*op), left, right);
                }
                let left = self.expr(left, Ctx::Value)?;
                let right = self.expr(right, Ctx::Value)?;
                let (left, right) = self.harmonize(left, right);
                Ok(Expr::binary(rel_op(*op), left, right))
            }
            ast::Expr::Class(test, inner, negated) => {
                let group = self.is_group_operand(inner);
                let value = match (group, test) {
                    (true, ClassTest::Zero) => {
                        let zero = ast::Expr::Lit(Literal::Fig(Fig::Zero));
                        let cond = self.compare_group(BinOp::Eq, inner, &zero)?;
                        return Ok(if *negated { negate(cond) } else { cond });
                    }
                    (true, ClassTest::Numeric) => self.group_operand(inner)?,
                    _ => self.expr(inner, Ctx::Value)?,
                };
                let ty = value.ty(&self.program);
                let cond = match test {
                    ClassTest::Positive => Expr::binary(BinOp::Gt, value, Expr::Int(0)),
                    ClassTest::Negative => Expr::binary(BinOp::Lt, value, Expr::Int(0)),
                    ClassTest::Zero => {
                        if ty == Type::Str {
                            Expr::binary(BinOp::Eq, value, Expr::Str("0".into()))
                        } else {
                            Expr::binary(BinOp::Eq, value, Expr::Int(0))
                        }
                    }
                    ClassTest::Numeric => {
                        if field_of(&value).is_some_and(|var| self.program.views.contains_key(&var))
                        {
                            Expr::Builtin(Builtin::StorageNumeric, vec![value])
                        } else if ty.is_numeric() {
                            Expr::Bool(true)
                        } else {
                            Expr::Builtin(Builtin::IsNumeric, vec![value])
                        }
                    }
                    ClassTest::Alphabetic => {
                        return skip(
                            Code::CobolUnknown,
                            "La prueba de clase ALPHABETIC no se traduce",
                        );
                    }
                };
                Ok(if *negated { negate(cond) } else { cond })
            }
            ast::Expr::Not(inner) => Ok(negate(self.condition(inner)?)),
            ast::Expr::And(left, right) => {
                let left = self.condition(left)?;
                let right = self.condition(right)?;
                Ok(Expr::binary(BinOp::And, left, right))
            }
            ast::Expr::Or(left, right) => {
                let left = self.condition(left)?;
                let right = self.condition(right)?;
                Ok(Expr::binary(BinOp::Or, left, right))
            }
            ast::Expr::Bool(value) => Ok(Expr::Bool(*value)),
            ast::Expr::Ref(reference)
                if matches!(self.syms.get(&reference.name), Some(Sym::Cond { .. })) =>
            {
                self.cond_name(reference)
            }
            other => {
                let value = self.expr(other, Ctx::Value)?;
                if value.ty(&self.program) == Type::Bool {
                    Ok(value)
                } else {
                    skip(Code::CobolUnknown, "Condición no reconocida")
                }
            }
        }
    }

    fn calls(&self, first: &str, last: Option<&String>) -> R<Vec<Stmt>> {
        self.calls_flow(first, last)
    }

    fn perform(
        &mut self,
        stmt: &ast::Stmt,
        target: &Option<(String, Option<String>)>,
        looping: &Loop,
        test_after: bool,
        body: &Option<Vec<ast::Stmt>>,
    ) -> R<Vec<Stmt>> {
        let calls = match target {
            Some((first, last)) => Some(self.calls(first, last.as_ref())?),
            None => None,
        };
        enum Lowered {
            Once,
            Times(Expr),
            Until(Expr),
            Varying(Vec<(Place, Expr, Expr, Expr)>),
        }
        let lowered = match looping {
            Loop::Once => Lowered::Once,
            Loop::Times(count) => Lowered::Times(self.expr(count, Ctx::Value)?),
            Loop::Until(cond) => Lowered::Until(self.condition(cond)?),
            Loop::Varying(list) => {
                let mut out = Vec::new();
                for varying in list {
                    let place = self.place(&varying.var)?;
                    let from = self.expr(&varying.from, Ctx::Value)?;
                    let by = self.expr(&varying.by, Ctx::Value)?;
                    let until = self.condition(&varying.until)?;
                    out.push((place, from, by, until));
                }
                Lowered::Varying(out)
            }
        };
        self.tracker.translated(Rule::CobolPerform, stmt.line);
        let body = match (calls, body) {
            (Some(calls), _) => calls,
            (None, Some(body)) => self.block(body)?,
            (None, None) => Vec::new(),
        };
        Ok(match lowered {
            Lowered::Once => body,
            Lowered::Times(count) => vec![Stmt::Times { count, body }],
            Lowered::Until(until) => {
                if test_after {
                    vec![Stmt::DoUntil { body, until }]
                } else {
                    vec![Stmt::While {
                        cond: negate(until),
                        body,
                    }]
                }
            }
            Lowered::Varying(list) => self.varying_chain(list, body, test_after),
        })
    }

    fn varying_chain(
        &self,
        mut list: Vec<(Place, Expr, Expr, Expr)>,
        body: Vec<Stmt>,
        test_after: bool,
    ) -> Vec<Stmt> {
        let mut body = body;
        while let Some((place, from, by, until)) = list.pop() {
            body = self.varying(place, from, by, until, body, test_after);
        }
        body
    }

    fn varying(
        &self,
        place: Place,
        from: Expr,
        by: Expr,
        until: Expr,
        body: Vec<Stmt>,
        test_after: bool,
    ) -> Vec<Stmt> {
        let var_ty = place.ty(&self.program);
        if !test_after
            && place.index.is_none()
            && !self.program.views.contains_key(&place.var)
            && var_ty.is_integral()
            && let Expr::Int(step) = by
            && step != 0
            && let Expr::Binary(op, left, limit) = &until
            && **left == Expr::Var(place.var)
            && !limit.mentions(place.var)
        {
            let to = match (op, step > 0) {
                (BinOp::Gt, true) | (BinOp::Lt, false) => Some((**limit).clone()),
                (BinOp::Ge, true) => {
                    Some(Expr::binary(BinOp::Sub, (**limit).clone(), Expr::Int(1)))
                }
                (BinOp::Le, false) => {
                    Some(Expr::binary(BinOp::Add, (**limit).clone(), Expr::Int(1)))
                }
                _ => None,
            };
            if let Some(to) = to {
                return vec![Stmt::For {
                    var: place.var,
                    from,
                    to,
                    step,
                    body,
                }];
            }
        }
        let increment = Stmt::Assign {
            value: Expr::binary(BinOp::Add, place.as_expr(), by),
            place: place.clone(),
            round: Round::Truncate,
        };
        let mut looped = body;
        looped.push(increment);
        let init = Stmt::Assign {
            place,
            value: from,
            round: Round::Truncate,
        };
        if test_after {
            vec![
                init,
                Stmt::DoUntil {
                    body: looped,
                    until,
                },
            ]
        } else {
            vec![
                init,
                Stmt::While {
                    cond: negate(until),
                    body: looped,
                },
            ]
        }
    }

    fn evaluate(
        &mut self,
        line: usize,
        subjects: &[Subject],
        whens: &[ast::When],
        other: &Option<Vec<ast::Stmt>>,
    ) -> R<Vec<Stmt>> {
        let simple = subjects.len() == 1
            && matches!(&subjects[0], Subject::Value(value) if !self.is_group_operand(value))
            && whens.iter().all(|when| {
                when.objects.iter().all(|objects| {
                    objects.len() == 1
                        && matches!(&objects[0], Object::Value { value, thru, negated: false }
                            if !self.is_group_operand(value)
                                && !thru.as_ref().is_some_and(|high| self.is_group_operand(high)))
                })
            });
        let mut labels_per_arm: Vec<Vec<Label>> = Vec::new();
        let subject_expr = if simple {
            let Subject::Value(subject) = &subjects[0] else {
                return skip(Code::CobolUnknown, "EVALUATE sin sujeto");
            };
            let subject = self.expr(subject, Ctx::Value)?;
            for when in whens {
                let mut labels = Vec::new();
                for objects in &when.objects {
                    let Object::Value { value, thru, .. } = &objects[0] else {
                        continue;
                    };
                    let low = self.expr(value, Ctx::Value)?;
                    let (_, low) = self.harmonize(subject.clone(), low);
                    match thru {
                        Some(high) => {
                            let high = self.expr(high, Ctx::Value)?;
                            let (_, high) = self.harmonize(subject.clone(), high);
                            labels.push(Label::Range(low, high));
                        }
                        None => labels.push(Label::Value(low)),
                    }
                }
                labels_per_arm.push(labels);
            }
            Some(subject)
        } else {
            enum Subj<'a> {
                True,
                False,
                Value(&'a ast::Expr, Expr),
                Group(&'a ast::Expr),
            }
            let mut lowered = Vec::new();
            for subject in subjects {
                lowered.push(match subject {
                    Subject::True => Subj::True,
                    Subject::False => Subj::False,
                    Subject::Value(value) if self.is_group_operand(value) => Subj::Group(value),
                    Subject::Value(value) => Subj::Value(value, self.expr(value, Ctx::Value)?),
                });
            }
            for when in whens {
                let mut labels = Vec::new();
                for objects in &when.objects {
                    let mut cond: Option<Expr> = None;
                    for (position, object) in objects.iter().enumerate() {
                        let Some(subject) = lowered.get(position) else {
                            return skip(
                                Code::CobolUnknown,
                                "WHEN con más objetos que sujetos en EVALUATE",
                            );
                        };
                        let part = match (subject, object) {
                            (_, Object::Any) => None,
                            (Subj::True, Object::True) | (Subj::False, Object::False) => {
                                Some(Expr::Bool(true))
                            }
                            (Subj::True, Object::False) | (Subj::False, Object::True) => {
                                Some(Expr::Bool(false))
                            }
                            (Subj::True, Object::Value { value, negated, .. }) => {
                                let cond = self.condition(value)?;
                                Some(if *negated { negate(cond) } else { cond })
                            }
                            (Subj::False, Object::Value { value, negated, .. }) => {
                                let cond = self.condition(value)?;
                                Some(if *negated { cond } else { negate(cond) })
                            }
                            (Subj::Value(_, subject), Object::True) => Some(subject.clone()),
                            (Subj::Value(_, subject), Object::False) => {
                                Some(negate(subject.clone()))
                            }
                            (Subj::Group(_), Object::True | Object::False) => {
                                return skip(
                                    Code::CobolUnknown,
                                    "El grupo en EVALUATE requiere un objeto alfanumérico",
                                );
                            }
                            (
                                Subj::Group(subject) | Subj::Value(subject, _),
                                Object::Value {
                                    value,
                                    thru,
                                    negated,
                                },
                            ) if self.is_group_operand(subject)
                                || self.is_group_operand(value)
                                || thru
                                    .as_ref()
                                    .is_some_and(|high| self.is_group_operand(high)) =>
                            {
                                let op = if thru.is_some() { BinOp::Ge } else { BinOp::Eq };
                                let low = self.evaluate_group_comparison(op, subject, value)?;
                                let cond = match thru {
                                    Some(high) => Expr::binary(
                                        BinOp::And,
                                        low,
                                        self.evaluate_group_comparison(BinOp::Le, subject, high)?,
                                    ),
                                    None => low,
                                };
                                Some(if *negated { negate(cond) } else { cond })
                            }
                            (
                                Subj::Value(_, subject),
                                Object::Value {
                                    value,
                                    thru,
                                    negated,
                                },
                            ) => {
                                let low = self.expr(value, Ctx::Value)?;
                                let (left, low) = self.harmonize(subject.clone(), low);
                                let cond = match thru {
                                    Some(high) => {
                                        let high = self.expr(high, Ctx::Value)?;
                                        let (_, high) = self.harmonize(subject.clone(), high);
                                        Expr::binary(
                                            BinOp::And,
                                            Expr::binary(BinOp::Ge, left.clone(), low),
                                            Expr::binary(BinOp::Le, left, high),
                                        )
                                    }
                                    None => Expr::binary(BinOp::Eq, left, low),
                                };
                                Some(if *negated { negate(cond) } else { cond })
                            }
                            (Subj::Group(_), Object::Value { .. }) => unreachable!(),
                        };
                        if let Some(part) = part {
                            cond = Some(match cond {
                                Some(previous) => Expr::binary(BinOp::And, previous, part),
                                None => part,
                            });
                        }
                    }
                    labels.push(Label::Cond(cond.unwrap_or(Expr::Bool(true))));
                }
                labels_per_arm.push(labels);
            }
            None
        };
        self.tracker.translated(Rule::CobolEvaluate, line);
        let mut arms = Vec::new();
        for (when, labels) in whens.iter().zip(labels_per_arm) {
            let body = self.block(&when.body)?;
            arms.push(Arm { labels, body });
        }
        let default = match other {
            Some(body) => Some(self.block(body)?),
            None => None,
        };
        Ok(vec![Stmt::Switch {
            subject: subject_expr,
            arms,
            default,
        }])
    }

    fn set(
        &mut self,
        line: usize,
        targets: &[ast::Ref],
        mode: SetMode,
        value: &ast::Expr,
    ) -> R<Vec<Stmt>> {
        let mut out = Vec::new();
        if mode == SetMode::To
            && let ast::Expr::Bool(flag) = value
        {
            for target in targets {
                let Some(Sym::Cond { parent, values }) = self.syms.get(&target.name) else {
                    return skip(
                        Code::CobolUnknown,
                        format!(
                            "SET {} TO TRUE requiere una condición de nivel 88",
                            target.name
                        ),
                    );
                };
                if !flag {
                    return skip(
                        Code::CobolUnknown,
                        format!("SET {} TO FALSE no tiene valor definido", target.name),
                    );
                }
                let parent = parent.clone();
                let first = values.first().map(|(low, _)| low.clone());
                let place = self.cond_target(target, &parent)?;
                let ty = place.ty(&self.program);
                let Some(value) = first.and_then(|low| literal_value(&low, &ty)) else {
                    return skip(
                        Code::CobolUnknown,
                        format!("La condición {} no tiene valor asignable", target.name),
                    );
                };
                let value = self.fit(place.var, value);
                out.push(Stmt::Assign {
                    place,
                    value,
                    round: Round::Truncate,
                });
            }
            self.tracker.translated(Rule::CobolMove, line);
            return Ok(out);
        }
        let amount = self.expr(value, Ctx::Value)?;
        for target in targets {
            let place = self.place(target)?;
            let value = match mode {
                SetMode::To => {
                    let ty = place.ty(&self.program);
                    let value = self.adapt(amount.clone(), &ty);
                    self.fit(place.var, value)
                }
                SetMode::Up => Expr::binary(BinOp::Add, place.as_expr(), amount.clone()),
                SetMode::Down => Expr::binary(BinOp::Sub, place.as_expr(), amount.clone()),
            };
            out.push(Stmt::Assign {
                place,
                value,
                round: Round::Truncate,
            });
        }
        let rule = if mode == SetMode::To {
            Rule::CobolMove
        } else {
            Rule::CobolArith
        };
        self.tracker.translated(rule, line);
        Ok(out)
    }

    fn initialize(&mut self, reference: &ast::Ref) -> R<Vec<Stmt>> {
        let names = self
            .groups
            .get(&reference.name)
            .cloned()
            .unwrap_or_else(|| vec![reference.name.clone()]);
        let mut fields = Vec::new();
        for name in names {
            let (var, array) = self.field(&name)?;
            fields.push((name, var, array));
        }
        if reference.subscripts.is_empty() {
            if reference.refmod {
                return skip(
                    Code::CobolUnknown,
                    format!(
                        "La modificación de referencia sobre {} no se traduce",
                        reference.name
                    ),
                );
            }
            if let Some((name, _, _)) = fields
                .iter()
                .find(|(_, var, _)| self.variable_tables.contains(var))
            {
                return skip(
                    Code::CobolOccurs,
                    format!(
                        "INITIALIZE alcanza a {name}, con OCCURS DEPENDING ON: GnuCOBOL solo inicializa los elementos activos y no se traduce"
                    ),
                );
            }
            return Ok(self.initialize_all(fields.iter().map(|(_, var, _)| *var)));
        }
        let mut out = Vec::new();
        if let Some((name, _, _)) = fields.iter().find(|(_, _, array)| !array) {
            return skip(
                Code::CobolOccurs,
                format!(
                    "INITIALIZE de {} con subíndice alcanza a {name}, que no es un arreglo",
                    reference.name
                ),
            );
        }
        let mut index = self.subscript(reference, true)?;
        if let Some(expr) = &index
            && fields.iter().any(|(_, var, _)| expr.mentions(*var))
        {
            let cursor = self.temp("L2M-SUBINDICE", Type::Int);
            out.push(Stmt::Assign {
                place: Place::scalar(cursor),
                value: (**expr).clone(),
                round: Round::Truncate,
            });
            index = Some(Box::new(Expr::Var(cursor)));
        }
        for (_, var, _) in fields {
            let element = self.program.var(var).ty.element().clone();
            out.push(Stmt::Assign {
                place: Place {
                    var,
                    index: index.clone(),
                },
                value: self.fit(var, default_value(&element)),
                round: Round::Truncate,
            });
        }
        Ok(out)
    }

    fn initialize_all(&mut self, fields: impl Iterator<Item = VarId>) -> Vec<Stmt> {
        let mut out = Vec::new();
        let mut loops: Vec<(usize, Vec<VarId>)> = Vec::new();
        for var in fields {
            let ty = self.program.var(var).ty.clone();
            let Type::Array(_, count) = ty else {
                if self.edited_view(var) {
                    out.push(self.move_to(Place::scalar(var), Expr::Int(0)));
                    continue;
                }
                let value = self.fit(var, default_value(&ty));
                out.push(Stmt::Assign {
                    place: Place::scalar(var),
                    value,
                    round: Round::Truncate,
                });
                continue;
            };
            match loops.iter_mut().find(|(size, _)| *size == count) {
                Some((_, vars)) => vars.push(var),
                None => loops.push((count, vec![var])),
            }
        }
        for (count, vars) in loops {
            let cursor = self.temp("L2M-INDICE", Type::Int);
            let body = vars
                .into_iter()
                .map(|var| {
                    let element = self.program.var(var).ty.element().clone();
                    Stmt::Assign {
                        place: Place {
                            var,
                            index: Some(Box::new(Expr::Var(cursor))),
                        },
                        value: self.fit(var, default_value(&element)),
                        round: Round::Truncate,
                    }
                })
                .collect();
            out.push(Stmt::For {
                var: cursor,
                from: Expr::Int(0),
                to: Expr::Int(count as i64 - 1),
                step: 1,
                body,
            });
        }
        out
    }
}
