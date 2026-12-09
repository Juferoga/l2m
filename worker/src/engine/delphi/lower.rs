use std::collections::{BTreeMap, HashMap, HashSet};

use super::ast::{
    self, BinOp as DBin, Body, CaseLabel, Decl, Member, ParamMode, RoutineKind, SetItem, StmtKind,
    TypeDef, TypeRef, UnOp as DUn, Vis,
};
use super::parser::is_reserved;
use super::rtl;
use crate::engine::emit::rust::flujo::{self, routine_access};
use crate::engine::ir::{
    Arm, BinOp, Builtin, Class, ClassId, Dispatch, Expr, Extern, Label, Method, MethodKind, Part,
    Place, Program, ProgramKind, Round, Routine, RoutineId, Spec, Stmt, Todo, Type, UnOp, Var,
    VarId, VarKind, Visibility, negate,
};
use crate::engine::rules::{Code, Rule, Tracker};
use crate::engine::{Budget, EngineError};
use crate::model::{DisplayMode, SourceLanguage};

mod bits;
mod classes;
mod dynamic;
mod exceptions;
mod fechas;
mod herencia;
mod units;
pub(crate) use units::lower_linked;
mod opaque;
mod records;
pub(super) mod rtl_clases;

#[derive(Clone)]
enum Access {
    Field(VarId),
    Method(RoutineId),
}

#[derive(Clone)]
struct Prop {
    read: Option<Access>,
    write: Option<Access>,
}

#[derive(Clone)]
enum MemberSym {
    Field(VarId),
    Method(RoutineId),
    Prop(Prop),
    Static(RoutineId),
    Const(VarId),
    Broken(Code, String),
}

struct ClassInfo {
    members: HashMap<String, MemberSym>,
    foreign: Option<String>,
    foreign_class: Option<String>,
    ready: bool,
}

#[derive(Clone)]
enum Sym {
    Var(VarId),
    Routine(RoutineId, usize),
    Broken(Code, String),
    Member(MemberSym),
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

type TypeResult = Result<Type, (Code, String)>;

struct Frame {
    names: HashMap<String, Sym>,
    result: Option<VarId>,
    own: Option<String>,
    function: bool,
    class: Option<ClassId>,
    method: Option<RoutineId>,
}

struct Lower<'a> {
    budget: &'a Budget,
    program: Program,
    tracker: Tracker,
    globals: HashMap<String, Sym>,
    types: HashMap<String, TypeResult>,
    lows: HashMap<VarId, i64>,
    type_lows: HashMap<String, i64>,
    unsigned: HashMap<VarId, u32>,
    typed: HashSet<VarId>,
    infos: Vec<ClassInfo>,
    class_keys: HashMap<String, ClassId>,
    frame: Option<Frame>,
    snippet: bool,
    strings: bool,
    opaque: HashMap<String, String>,
    opaque_noted: HashSet<String>,
    opaque_pending: Vec<String>,
    herencia: herencia::Herencia,
    records: records::RecordState,
    dynamic: dynamic::DynamicState,
    exceptions: exceptions::ExceptionState,
    date: fechas::DateState,
    stateful: HashMap<RoutineId, (String, Vec<String>)>,
    pending_calls: Vec<(RoutineId, String)>,
    method_calls: Vec<(RoutineId, String, usize)>,
}

#[derive(Debug, Clone, Default)]
pub struct Env {
    pub project: bool,
    pub display: DisplayMode,
    pub units: HashMap<String, UnitExport>,
    pub standard: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct UnitExport {
    pub module: String,
    pub routines: Vec<ExportedRoutine>,
    pub consts: Vec<(String, Type, Expr)>,
    pub globals: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ExportedRoutine {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub returns: Option<Type>,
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
    let mut lower = Lower::new(budget, ast, name, env.display);
    if env.project {
        lower.imports(ast, env);
    }
    lower.synthesize_exceptions(&[ast]);
    lower.source(ast)?;
    lower.flush_method_calls();
    Ok((lower.program, lower.tracker))
}

impl<'a> Lower<'a> {
    fn new(
        budget: &'a Budget,
        ast: &ast::Program,
        name: Option<&str>,
        display: DisplayMode,
    ) -> Self {
        let mut lower = Self {
            budget,
            program: Program::new(SourceLanguage::Delphi),
            tracker: Tracker::default(),
            globals: HashMap::new(),
            types: HashMap::new(),
            lows: HashMap::new(),
            type_lows: HashMap::new(),
            unsigned: HashMap::new(),
            typed: HashSet::new(),
            infos: Vec::new(),
            class_keys: HashMap::new(),
            frame: None,
            snippet: ast.name.is_none(),
            strings: false,
            opaque: HashMap::new(),
            opaque_noted: HashSet::new(),
            opaque_pending: Vec::new(),
            herencia: herencia::Herencia::default(),
            records: records::RecordState::default(),
            dynamic: dynamic::DynamicState::default(),
            exceptions: exceptions::ExceptionState::default(),
            date: fechas::DateState::default(),
            stateful: HashMap::new(),
            pending_calls: Vec::new(),
            method_calls: Vec::new(),
        };
        lower.program.name = name
            .map(str::to_string)
            .or_else(|| ast.name.as_ref().map(|name| name.replace('.', "")))
            .unwrap_or_else(|| "LegacyProgram".to_string());
        lower.program.display = display;
        if ast.unit {
            lower.program.kind = ProgramKind::Library;
        }
        lower
    }

    fn source(&mut self, ast: &ast::Program) -> Result<Option<RoutineId>, EngineError> {
        self.interface_part(ast)?;
        let declared = self.implementation_part(ast)?;
        self.bodies(ast, declared)
    }

    fn interface_part(&mut self, ast: &ast::Program) -> Result<(), EngineError> {
        if ast.name.is_some() {
            self.tracker.apply(Rule::DelphiProgram, ast.header_line);
        }
        self.decls(&ast.decls[..ast.interface_decls], true)?;
        Ok(())
    }

    fn implementation_part(
        &mut self,
        ast: &ast::Program,
    ) -> Result<Vec<Option<RoutineId>>, EngineError> {
        self.decls(&ast.decls[ast.interface_decls..], true)?;
        let mut routines = Vec::new();
        self.flatten(&ast.routines, &mut routines);
        let declared = self.declare_routines(&routines, &ast.interface, ast.unit)?;
        if self.snippet {
            self.implicit(ast)?;
        }
        Ok(declared)
    }

    fn bodies(
        &mut self,
        ast: &ast::Program,
        declared: Vec<Option<RoutineId>>,
    ) -> Result<Option<RoutineId>, EngineError> {
        let mut routines = Vec::new();
        self.flatten(&ast.routines, &mut routines);
        for (routine, id) in routines.iter().zip(declared) {
            if let Some(id) = id {
                self.routine_body(routine, id)?;
            }
        }
        if let Some(body) = &ast.body {
            self.program.entry = self.block(body)?;
            let handlers = self.take_handler_vars();
            self.program.globals.extend(handlers);
        }
        let mut initializer = None;
        if let Some(body) = &ast.initialization {
            let stmts = self.block(body)?;
            let handlers = self.take_handler_vars();
            self.program.globals.extend(handlers);
            initializer = Some(RoutineId(self.program.routines.len()));
            self.program.routines.push(Routine {
                display: "Initialize".into(),
                params: Vec::new(),
                locals: Vec::new(),
                returns: None,
                result: None,
                body: stmts,
                public: true,
                ends_program: false,
                line: body.first().map(|stmt| stmt.line).unwrap_or(1),
            });
        }
        self.finish_records();
        if self.snippet
            && self.tracker.translated == 0
            && ast.decls.is_empty()
            && ast.routines.is_empty()
            && self.tracker.statements > 0
        {
            return Err(EngineError::NotRecognized("Delphi"));
        }
        Ok(initializer)
    }
}

fn base_type(name: &str) -> Option<Type> {
    Some(match name {
        "integer" | "longint" | "smallint" | "shortint" | "byte" | "word" | "cardinal"
        | "longword" | "dword" | "nativeint" | "nativeuint" | "fixedint" | "fixeduint" | "int8"
        | "uint8" | "int16" | "uint16" | "int32" | "uint32" => Type::Int,
        "int64" | "uint64" | "qword" | "ptrint" | "ptruint" | "sizeint" | "sizeuint" => Type::Long,
        "double" | "single" | "real" | "extended" | "real48" | "comp" => Type::Float,
        "currency" => Type::Decimal(4),
        "string" | "char" | "ansichar" | "widechar" | "unicodechar" | "ucs4char"
        | "shortstring" | "ansistring" | "widestring" | "unicodestring" | "rawbytestring"
        | "utf8string" | "pchar" => Type::Str,
        "boolean" | "bytebool" | "wordbool" | "longbool" | "qwordbool" => Type::Bool,
        _ => return None,
    })
}

fn through_pointer(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::Deref(_) | ast::Expr::AddrOf(_) => true,
        ast::Expr::Field(inner, _) | ast::Expr::Index(inner, _) | ast::Expr::Call(inner, _) => {
            through_pointer(inner)
        }
        _ => false,
    }
}

fn placeholders(pattern: &str) -> Vec<char> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '%' {
            if chars.get(index + 1) == Some(&'%') {
                index += 2;
                continue;
            }
            let mut end = index + 1;
            while end < chars.len()
                && (chars[end].is_ascii_digit() || matches!(chars[end], '.' | '-'))
            {
                end += 1;
            }
            if let Some(kind) = chars.get(end) {
                out.push(kind.to_ascii_lowercase());
            }
            index = end + 1;
        } else {
            index += 1;
        }
    }
    out
}

fn fixed_pattern(pattern: &str) -> Option<u32> {
    let valid = pattern
        .chars()
        .all(|ch| matches!(ch, '#' | '0' | ',' | '.'))
        && pattern.chars().filter(|ch| *ch == '.').count() <= 1
        && !pattern.is_empty();
    if !valid {
        return None;
    }
    Some(
        pattern
            .split_once('.')
            .map(|(_, fraction)| fraction.len() as u32)
            .unwrap_or(0),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Hint {
    Display,
    Text,
    Bool,
    Int,
    Float,
}

impl Lower<'_> {
    fn imports(&mut self, ast: &ast::Program, env: &Env) {
        for (unit, line) in ast.uses.iter().chain(&ast.implementation_uses) {
            self.import_unit(unit, *line, env);
        }
    }

    fn import_unit(&mut self, unit: &str, line: usize, env: &Env) {
        let key = unit.to_ascii_lowercase();
        let Some(export) = env.units.get(&key) else {
            let standard = env.standard.iter().any(|name| {
                name.eq_ignore_ascii_case(unit)
                    || key.starts_with(&format!("{}.", name.to_ascii_lowercase()))
            });
            if !standard {
                self.tracker.warn(
                        Code::DelphiUnitMissing,
                        line,
                        format!("La unit {unit} no está en el proyecto; las rutinas que usa quedan como TODO"),
                    );
                self.note(Code::DelphiUnitMissing, &format!("uses {unit}"));
            }
            return;
        };
        self.tracker.translated(Rule::DelphiUnit, line);
        for (name, ty, value) in &export.consts {
            let id = self.program.add_var(Var {
                display: name.clone(),
                ty: ty.clone(),
                kind: VarKind::Const,
                init: Some(value.clone()),
                line: 0,
            });
            self.program.globals.push(id);
            self.globals.insert(name.to_ascii_lowercase(), Sym::Var(id));
        }
        for routine in &export.routines {
            let mut params = Vec::new();
            for (param, ty) in &routine.params {
                params.push(self.program.add_var(Var {
                    display: param.clone(),
                    ty: ty.clone(),
                    kind: VarKind::Param,
                    init: None,
                    line: 0,
                }));
            }
            let id = RoutineId(self.program.routines.len());
            let arity = params.len();
            self.program.routines.push(Routine {
                display: routine.name.clone(),
                params,
                locals: Vec::new(),
                returns: routine.returns.clone(),
                result: None,
                body: Vec::new(),
                public: false,
                ends_program: false,
                line: 0,
            });
            self.program.link.externs.insert(
                id,
                Extern {
                    module: export.module.clone(),
                    by_content: Vec::new(),
                },
            );
            if !export.globals.is_empty() {
                self.stateful
                    .insert(id, (unit.to_string(), export.globals.clone()));
            }
            self.globals
                .insert(routine.name.to_ascii_lowercase(), Sym::Routine(id, arity));
        }
    }

    fn note_method_call(&mut self, id: RoutineId, name: &str) {
        let in_method = self
            .frame
            .as_ref()
            .is_some_and(|frame| frame.class.is_some());
        if in_method {
            self.pending_calls.push((id, name.to_string()));
        }
    }

    fn flush_method_calls(&mut self) {
        let calls = std::mem::take(&mut self.method_calls);
        if calls.is_empty() {
            return;
        }
        let access = routine_access(&self.program);
        for (id, name, line) in calls {
            let message = if let Some((unit, globals)) = self.stateful.get(&id) {
                format!(
                    "{name} es una rutina de la unit {unit}, que tiene variables globales ({}); en Rust, un método la llama sobre una instancia nueva de esa unit y no comparte esos valores con el resto del programa",
                    globals.join(", ")
                )
            } else if !self.program.link.is_extern(id) && access[id.0] != flujo::Access::None {
                format!(
                    "{name} usa variables globales y se llama desde un método; en Rust el método no tiene acceso a ese estado y la llamada falla al ejecutarse, así que pase el valor por parámetro o guárdelo en un campo"
                )
            } else {
                continue;
            };
            self.tracker.warn(Code::DelphiClass, line, message);
        }
    }

    fn note(&mut self, code: Code, text: &str) {
        self.program.notes.push(Todo {
            code: code.id(),
            text: text.to_string(),
        });
    }

    fn lookup(&self, name: &str) -> Option<Sym> {
        let key = name.to_ascii_lowercase();
        if let Some(frame) = &self.frame {
            if let Some(sym) = frame.names.get(&key) {
                return Some(sym.clone());
            }
            if let Some(class) = frame.class
                && let Some((_, member)) = self.member(class, &key)
            {
                if let MemberSym::Const(id) = member {
                    return Some(Sym::Var(id));
                }
                return Some(Sym::Member(member));
            }
        }
        self.globals.get(&key).cloned()
    }

    fn bind(&mut self, name: &str, sym: Sym) {
        let key = name.to_ascii_lowercase();
        match &mut self.frame {
            Some(frame) => {
                frame.names.insert(key, sym);
            }
            None => {
                self.globals.insert(key, sym);
            }
        }
    }

    fn resolve_type(&mut self, ty: &TypeRef) -> TypeResult {
        if let Some(found) = self.rtl_type(ty) {
            return found;
        }
        match ty {
            TypeRef::Text => Ok(Type::Str),
            TypeRef::Named(name) => {
                let key = name.to_ascii_lowercase();
                if let Some(ty) = base_type(&key) {
                    return Ok(ty);
                }
                if let Some(resolved) = self.types.get(&key) {
                    return resolved.clone();
                }
                if let Some(ty) = rtl::rtl_type(&key) {
                    return Ok(ty);
                }
                if key.starts_with('p') && key.len() > 1 {
                    return Err((
                        Code::DelphiPointer,
                        format!("{name} parece un tipo puntero"),
                    ));
                }
                Err((
                    Code::DelphiClass,
                    format!(
                        "El tipo {name} no se reconoce; probablemente es una clase o un record"
                    ),
                ))
            }
            TypeRef::Pointer(_) => Err((
                Code::DelphiPointer,
                "Los tipos puntero no tienen equivalente seguro".into(),
            )),
            TypeRef::Array { low, high, elem } => {
                let elem = self.resolve_type(elem)?;
                if matches!(elem, Type::Array(..) | Type::Dynamic(_)) {
                    return Err((
                        Code::DelphiUnknown,
                        "Arreglos de varias dimensiones no se traducen".into(),
                    ));
                }
                let bounds = (self.const_int(low), self.const_int(high));
                match bounds {
                    (Some(low), Some(high)) if high >= low && high - low < 1_000_000 => {
                        Ok(Type::Array(Box::new(elem), (high - low + 1) as usize))
                    }
                    _ => Err((
                        Code::DelphiUnknown,
                        "Los límites del arreglo no son constantes enteras".into(),
                    )),
                }
            }
            TypeRef::Dynamic(inner) => self.dynamic_type(inner),
            TypeRef::Unsupported(text) => Err((
                Code::DelphiUnknown,
                format!("El tipo {text} no está soportado"),
            )),
            TypeRef::Generic(..) => Err((
                Code::DelphiUnknown,
                format!("El tipo {} no está soportado", super::generics::spelled(ty)),
            )),
        }
    }

    fn is_opaque_name(&self, name: &str) -> bool {
        let key = name.to_ascii_lowercase();
        base_type(&key).is_none()
            && rtl::rtl_type(&key).is_none()
            && !self.types.contains_key(&key)
            && !self.class_keys.contains_key(&key)
            && !rtl_clases::known_name(&key)
            && !(key.starts_with('p') && key.len() > 1)
    }

    fn has_opaque_signature(&self, params: &[ast::Param], returns: Option<&TypeRef>) -> bool {
        params
            .iter()
            .filter_map(|param| param.ty.as_ref())
            .chain(returns)
            .any(|ty| matches!(ty, TypeRef::Named(name) if self.is_opaque_name(name)))
    }

    fn signature_type(&mut self, ty: &TypeRef, allow: bool) -> TypeResult {
        if let Some(found) = self.rtl_type(ty) {
            return found;
        }
        if allow
            && let TypeRef::Named(name) = ty
            && self.is_opaque_name(name)
        {
            let display = self
                .opaque
                .entry(name.to_ascii_lowercase())
                .or_insert_with(|| name.clone())
                .clone();
            self.opaque_pending.push(display.clone());
            return Ok(Type::Opaque(display));
        }
        self.resolve_type(ty)
    }

    fn settle_opaque(&mut self, translated: bool, line: usize) {
        let pending = std::mem::take(&mut self.opaque_pending);
        if !translated {
            return;
        }
        for display in pending {
            if self.opaque_noted.insert(display.to_ascii_lowercase()) {
                self.tracker.warn(
                    Code::DelphiClass,
                    line,
                    format!(
                        "El tipo {display} no se reconoce; se trató como opaco y lo que use de sus miembros queda como TODO"
                    ),
                );
            }
        }
    }

    fn const_int(&self, expr: &ast::Expr) -> Option<i64> {
        self.constant(expr, true)
    }

    fn constant(&self, expr: &ast::Expr, typed: bool) -> Option<i64> {
        match expr {
            ast::Expr::Int(text) => text.parse().ok(),
            ast::Expr::Unary(DUn::Neg, inner) => self.constant(inner, typed).map(|value| -value),
            ast::Expr::Unary(DUn::Not, inner) => self.constant(inner, typed).map(|value| !value),
            ast::Expr::Name(name) => match self.lookup(name) {
                Some(Sym::Var(id)) if typed || !self.typed.contains(&id) => {
                    let var = self.program.var(id);
                    match (&var.kind, &var.init) {
                        (VarKind::Const, Some(Expr::Int(value))) => Some(*value),
                        _ => None,
                    }
                }
                _ => None,
            },
            ast::Expr::Binary(op, left, right) => {
                let (left, right) = (self.constant(left, typed)?, self.constant(right, typed)?);
                match op {
                    DBin::Add => left.checked_add(right),
                    DBin::Sub => left.checked_sub(right),
                    DBin::Mul => left.checked_mul(right),
                    DBin::IntDiv if right != 0 => Some(left / right),
                    _ => bits::fold_bits(*op, left, right),
                }
            }
            _ => None,
        }
    }

    fn low_of(&self, ty: &TypeRef) -> i64 {
        match ty {
            TypeRef::Array { low, .. } => self.const_int(low).unwrap_or(0),
            TypeRef::Named(name) => self
                .type_lows
                .get(&name.to_ascii_lowercase())
                .copied()
                .unwrap_or(0),
            _ => 0,
        }
    }

    fn decls(&mut self, decls: &[Decl], global: bool) -> Result<Vec<VarId>, EngineError> {
        let mut created = Vec::new();
        let mut waiting = Vec::new();
        if global {
            self.register_classes(decls);
        }
        for decl in decls {
            self.budget.tick()?;
            match decl {
                Decl::Type {
                    name,
                    def,
                    line,
                    text,
                } => {
                    let key = name.to_ascii_lowercase();
                    match def {
                        TypeDef::Enum(values) => {
                            self.types.insert(key, Ok(Type::Int));
                            let mut next = 0i64;
                            for (value, explicit) in values {
                                if let Some(expr) = explicit
                                    && let Some(number) = self.const_int(expr)
                                {
                                    next = number;
                                }
                                let id = self.program.add_var(Var {
                                    display: value.clone(),
                                    ty: Type::Int,
                                    kind: VarKind::Const,
                                    init: Some(Expr::Int(next)),
                                    line: *line,
                                });
                                next = next.saturating_add(1);
                                if global {
                                    self.program.globals.push(id);
                                } else {
                                    created.push(id);
                                }
                                self.bind(value, Sym::Var(id));
                            }
                            self.tracker.translated(Rule::DelphiVar, *line);
                        }
                        TypeDef::Class(def) => match self.class_keys.get(&key).copied() {
                            Some(id) => {
                                waiting.push((id, def, *line));
                                self.flush_classes(&mut waiting, false)?;
                            }
                            None => {
                                let reason = self
                                    .class_base(def)
                                    .err()
                                    .unwrap_or_else(|| "no se pudo registrar".into());
                                self.types.insert(
                                    key,
                                    Err((Code::DelphiClass, format!("{name} {reason}"))),
                                );
                                self.tracker.untranslated(
                                    Code::DelphiClass,
                                    *line,
                                    format!("La clase {name} {reason}; no se traduce"),
                                    1,
                                );
                                self.note(Code::DelphiClass, text);
                            }
                        },
                        TypeDef::Structured(keyword) => {
                            if keyword == "class" && self.class_keys.contains_key(&key) {
                                continue;
                            }
                            let (reason, message) = self.structured_notes(keyword, name);
                            self.types.insert(key, Err((Code::DelphiClass, reason)));
                            self.tracker
                                .untranslated(Code::DelphiClass, *line, message, 1);
                            self.note(Code::DelphiClass, text);
                        }
                        TypeDef::Alias(ty)
                            if self.opaque_alias(ty) && self.is_opaque_name(name) =>
                        {
                            self.tracker.translated(Rule::DelphiVar, *line);
                        }
                        TypeDef::Alias(ty) => {
                            let resolved = self.resolve_type(ty);
                            let low = self.low_of(ty);
                            if low != 0 {
                                self.type_lows.insert(key.clone(), low);
                            }
                            match &resolved {
                                Ok(Type::Object(id)) => {
                                    self.class_keys.insert(key.clone(), *id);
                                    self.tracker.translated(Rule::DelphiVar, *line);
                                }
                                Ok(_) => self.tracker.translated(Rule::DelphiVar, *line),
                                Err((code, reason)) => {
                                    self.tracker.untranslated(*code, *line, reason.clone(), 1);
                                    self.note(*code, text);
                                }
                            }
                            self.types.insert(key, resolved);
                        }
                    }
                }
                Decl::Const {
                    name,
                    ty,
                    value,
                    line,
                    text,
                } => {
                    let declared = ty.as_ref().map(|ty| self.resolve_type(ty));
                    let lowered = match (&declared, self.try_expr(value)) {
                        (Some(Err((code, reason))), _) => Err(Fail::Skip(*code, reason.clone())),
                        (_, Err(fail)) => Err(fail),
                        (declared, Ok(value)) => {
                            let ty = match declared {
                                Some(Ok(ty)) => ty.clone(),
                                _ => self.program.ty(&value),
                            };
                            let value = self.adapt(value, &ty);
                            Ok((value, ty))
                        }
                    };
                    match lowered {
                        Ok((value, resolved)) => {
                            let id = self.program.add_var(Var {
                                display: name.clone(),
                                ty: resolved,
                                kind: VarKind::Const,
                                init: Some(value),
                                line: *line,
                            });
                            if let Some(ty) = ty {
                                self.typed.insert(id);
                                self.mark_unsigned(id, ty);
                            }
                            if global {
                                self.program.globals.push(id);
                            } else {
                                created.push(id);
                            }
                            self.bind(name, Sym::Var(id));
                            self.tracker.translated(Rule::DelphiVar, *line);
                        }
                        Err(Fail::Engine(error)) => return Err(error),
                        Err(Fail::Skip(code, reason)) => {
                            self.tracker.untranslated(code, *line, reason.clone(), 1);
                            self.note(code, text);
                            self.bind(name, Sym::Broken(code, reason));
                        }
                    }
                }
                Decl::Var {
                    names,
                    ty,
                    init,
                    line,
                    text,
                } => {
                    let resolved = self.storage_type(ty, *line);
                    let low = self.low_of(ty);
                    match resolved {
                        Ok(resolved) => {
                            let init = match init {
                                Some(init) => match self.try_expr(init) {
                                    Ok(value) => {
                                        let value = self.adapt(value, &resolved);
                                        self.opaque_init(&resolved, value, *line)
                                    }
                                    Err(Fail::Engine(error)) => return Err(error),
                                    Err(Fail::Skip(code, reason)) => {
                                        self.tracker.warn(
                                            code,
                                            *line,
                                            format!("{reason}; se usó el valor por defecto"),
                                        );
                                        None
                                    }
                                },
                                None => None,
                            };
                            for name in names {
                                let id = self.program.add_var(Var {
                                    display: name.clone(),
                                    ty: resolved.clone(),
                                    kind: if global {
                                        VarKind::Global
                                    } else {
                                        VarKind::Local
                                    },
                                    init: init.clone(),
                                    line: *line,
                                });
                                if low != 0 {
                                    self.lows.insert(id, low);
                                }
                                self.mark_unsigned(id, ty);
                                if global {
                                    self.program.globals.push(id);
                                } else {
                                    created.push(id);
                                }
                                self.bind(name, Sym::Var(id));
                                self.tracker.translated(Rule::DelphiVar, *line);
                            }
                        }
                        Err((code, reason)) => {
                            let reason = format!("{}: {reason}", names.join(", "));
                            self.tracker.untranslated(
                                code,
                                *line,
                                reason.clone(),
                                names.len() as u64,
                            );
                            self.note(code, text);
                            for name in names {
                                self.bind(name, Sym::Broken(code, reason.clone()));
                            }
                        }
                    }
                }
            }
        }
        self.flush_classes(&mut waiting, true)?;
        Ok(created)
    }

    fn flatten<'b>(&self, routines: &'b [ast::Routine], out: &mut Vec<&'b ast::Routine>) {
        for routine in routines {
            self.flatten(&routine.nested, out);
            out.push(routine);
        }
    }

    fn declare_routines(
        &mut self,
        routines: &[&ast::Routine],
        interface: &[String],
        unit: bool,
    ) -> Result<Vec<Option<RoutineId>>, EngineError> {
        let mut out = Vec::new();
        let mut seen: HashMap<String, usize> = HashMap::new();
        let plain: HashSet<String> = routines
            .iter()
            .filter(|routine| {
                !routine.qualified
                    && matches!(routine.body, Body::Block(_))
                    && !self.has_opaque_signature(&routine.params, routine.returns.as_ref())
            })
            .map(|routine| routine.name.to_ascii_lowercase())
            .collect();
        for routine in routines {
            self.budget.tick()?;
            let key = routine.name.to_ascii_lowercase();
            let method = match &routine.body {
                Body::Block(_) if routine.qualified => self.method_for_impl(routine),
                _ => None,
            };
            if let Some(Ok(id)) = method {
                self.tracker.apply(Rule::DelphiRoutine, routine.line);
                out.push(Some(id));
                continue;
            }
            let reason = match &routine.body {
                Body::Forward => {
                    out.push(None);
                    continue;
                }
                Body::External => Some((
                    Code::DelphiUnknown,
                    format!("{} es una rutina externa", routine.name),
                )),
                Body::Asm(_) => Some((
                    Code::DelphiAsm,
                    format!("{} está escrita en ensamblador", routine.name),
                )),
                Body::Block(_) if routine.owner.as_deref() == Some("operator") => Some((
                    Code::DelphiUnknown,
                    "La sobrecarga de operadores no se traduce".to_string(),
                )),
                Body::Block(_) if routine.qualified => Some(match method {
                    Some(Err(error)) => error,
                    _ => (
                        Code::DelphiClass,
                        format!(
                            "{} es un método de una clase que no se traduce",
                            routine.name
                        ),
                    ),
                }),
                Body::Block(_) if seen.contains_key(&key) => Some((
                    Code::DelphiUnknown,
                    format!(
                        "{} está sobrecargada; solo se tradujo la primera versión",
                        routine.name
                    ),
                )),
                Body::Block(_) => None,
            };
            let count = match &routine.body {
                Body::Block(body) => 1 + body.iter().map(ast::Stmt::count).sum::<u64>(),
                _ => 1,
            };
            if let Some((code, reason)) = reason {
                self.tracker
                    .untranslated(code, routine.line, reason.clone(), count);
                self.note(code, &routine.text);
                if !seen.contains_key(&key) && !routine.qualified {
                    self.globals.insert(key.clone(), Sym::Broken(code, reason));
                }
                out.push(None);
                continue;
            }
            let allow = !plain.contains(&key);
            let mut params = Vec::new();
            let mut broken = None;
            for param in &routine.params {
                let ty = match &param.ty {
                    Some(ty) => self.signature_type(ty, allow),
                    None => Err((Code::DelphiUnknown, "Parámetro sin tipo".to_string())),
                };
                let ty = match ty {
                    Ok(ty) => ty,
                    Err(error) => {
                        broken = Some(error);
                        break;
                    }
                };
                if matches!(param.mode, ParamMode::Var | ParamMode::Out) && !self.is_record(&ty) {
                    self.tracker.warn(
                        Code::DelphiVarParam,
                        routine.line,
                        format!(
                            "{}: {} se recibe por valor; los cambios no vuelven al llamador",
                            routine.name,
                            param.names.join(", ")
                        ),
                    );
                }
                for name in &param.names {
                    let id = self.program.add_var(Var {
                        display: name.clone(),
                        ty: ty.clone(),
                        kind: VarKind::Param,
                        init: None,
                        line: routine.line,
                    });
                    self.mark_param(id, param.mode, &ty);
                    self.mark_open_array(id, param);
                    if let Some(declared) = &param.ty {
                        self.mark_unsigned(id, declared);
                    }
                    params.push((name.clone(), id));
                }
            }
            let returns = match &routine.returns {
                Some(ty) => match self.signature_type(ty, allow) {
                    Ok(ty) => Some(ty),
                    Err(error) => {
                        broken = Some(error);
                        None
                    }
                },
                None => None,
            };
            self.settle_opaque(broken.is_none(), routine.line);
            if let Some((code, reason)) = broken {
                let reason = format!("{}: {reason}", routine.name);
                self.tracker
                    .untranslated(code, routine.line, reason.clone(), count);
                self.note(code, &routine.text);
                self.globals.insert(key.clone(), Sym::Broken(code, reason));
                out.push(None);
                continue;
            }
            let result = returns.as_ref().map(|ty| {
                self.program.add_var(Var {
                    display: "Result".into(),
                    ty: ty.clone(),
                    kind: VarKind::Result,
                    init: None,
                    line: routine.line,
                })
            });
            let id = RoutineId(self.program.routines.len());
            let public = !unit || interface.contains(&key);
            self.program.routines.push(Routine {
                display: routine.name.clone(),
                params: params.iter().map(|(_, id)| *id).collect(),
                locals: result.into_iter().collect(),
                returns,
                result,
                body: Vec::new(),
                public,
                ends_program: false,
                line: routine.line,
            });
            seen.insert(key.clone(), id.0);
            self.globals.insert(key, Sym::Routine(id, params.len()));
            self.tracker.apply(Rule::DelphiRoutine, routine.line);
            out.push(Some(id));
        }
        Ok(out)
    }

    fn routine_body(&mut self, routine: &ast::Routine, id: RoutineId) -> Result<(), EngineError> {
        let Body::Block(body) = &routine.body else {
            return Ok(());
        };
        let mut names = HashMap::new();
        let ir = &self.program.routines[id.0];
        for param in &ir.params {
            let var = self.program.var(*param);
            names.insert(var.display.to_ascii_lowercase(), Sym::Var(*param));
        }
        let class = self
            .program
            .method(id)
            .map(|method| method.class)
            .or_else(|| self.static_owner(id));
        if class.is_some() {
            let declared: Vec<VarId> = ir.params.clone();
            let written: Vec<&String> = routine
                .params
                .iter()
                .flat_map(|param| param.names.iter())
                .collect();
            if written.len() == declared.len() {
                for (name, param) in written.into_iter().zip(declared) {
                    names.insert(name.to_ascii_lowercase(), Sym::Var(param));
                }
            }
        }
        let ir = &self.program.routines[id.0];
        let result = ir.result;
        if let Some(result) = result {
            names.insert("result".into(), Sym::Var(result));
        }
        self.frame = Some(Frame {
            names,
            result,
            own: Some(routine.name.to_ascii_lowercase()),
            function: routine.function,
            class,
            method: class.map(|_| id),
        });
        let locals = self.decls(&routine.decls, false)?;
        if !routine.nested.is_empty() {
            self.tracker.warn(
                Code::DelphiUnknown,
                routine.line,
                format!(
                    "Las rutinas anidadas de {} se extrajeron al nivel superior",
                    routine.name
                ),
            );
        }
        self.reset_handlers();
        let stmts = self.block(body)?;
        let handlers = self.take_handler_vars();
        self.frame = None;
        let ir = &mut self.program.routines[id.0];
        ir.locals.extend(locals);
        ir.locals.extend(handlers);
        ir.body = stmts;
        Ok(())
    }

    fn guess(&self, expr: &ast::Expr) -> Option<Hint> {
        match expr {
            ast::Expr::Int(_) => Some(Hint::Int),
            ast::Expr::Real(_) => Some(Hint::Float),
            ast::Expr::Str(_) => Some(Hint::Text),
            ast::Expr::Name(name) => match name.to_ascii_lowercase().as_str() {
                "true" | "false" => Some(Hint::Bool),
                _ => match self.lookup(name) {
                    Some(Sym::Var(id)) => match self.program.var(id).ty.element() {
                        Type::Str => Some(Hint::Text),
                        Type::Bool => Some(Hint::Bool),
                        Type::Float | Type::Decimal(_) => Some(Hint::Float),
                        _ => Some(Hint::Int),
                    },
                    _ => None,
                },
            },
            ast::Expr::Call(callee, _) => match callee.as_ref() {
                ast::Expr::Name(name) => match name.to_ascii_lowercase().as_str() {
                    "inttostr" | "floattostr" | "formatfloat" | "format" | "uppercase"
                    | "lowercase" | "trim" | "copy" | "currtostr" => Some(Hint::Text),
                    "strtoint" | "length" | "pos" | "round" | "trunc" => Some(Hint::Int),
                    "strtofloat" | "sqrt" => Some(Hint::Float),
                    _ => None,
                },
                _ => None,
            },
            ast::Expr::Unary(DUn::Not, _) => Some(Hint::Bool),
            ast::Expr::Unary(_, inner) => self.guess(inner),
            ast::Expr::Binary(op, left, right) => match op {
                DBin::Eq | DBin::Ne | DBin::Lt | DBin::Le | DBin::Gt | DBin::Ge | DBin::In => {
                    Some(Hint::Bool)
                }
                DBin::Div => Some(Hint::Float),
                DBin::IntDiv | DBin::Mod | DBin::Shl | DBin::Shr => Some(Hint::Int),
                DBin::And | DBin::Or | DBin::Xor => self.guess(left).or_else(|| self.guess(right)),
                _ => match (self.guess(left), self.guess(right)) {
                    (Some(Hint::Text), _) | (_, Some(Hint::Text)) => Some(Hint::Text),
                    (Some(Hint::Float), _) | (_, Some(Hint::Float)) => Some(Hint::Float),
                    (Some(hint), _) | (None, Some(hint)) => Some(hint),
                    _ => None,
                },
            },
            _ => None,
        }
    }

    fn unknown_name(&self, name: &str) -> bool {
        let key = name.to_ascii_lowercase();
        !is_reserved(&key)
            && !matches!(key.as_str(), "true" | "false" | "nil" | "result" | "pi")
            && !rtl::is_constant(&key)
            && !fechas::is_date_name(&key)
            && self.lookup(name).is_none()
    }

    fn hint(
        &self,
        hints: &mut BTreeMap<String, (String, Hint, usize, usize)>,
        name: &str,
        hint: Hint,
        line: usize,
    ) {
        let key = name.to_ascii_lowercase();
        if !hints.contains_key(&key) && !self.unknown_name(name) {
            return;
        }
        let order = hints.len();
        let entry = hints
            .entry(key)
            .or_insert_with(|| (name.to_string(), hint, line, order));
        if entry.1 == Hint::Display || (entry.1 == Hint::Int && hint == Hint::Float) {
            entry.1 = hint;
        }
    }

    fn hint_expr(
        &self,
        hints: &mut BTreeMap<String, (String, Hint, usize, usize)>,
        expr: &ast::Expr,
        expected: Option<Hint>,
        line: usize,
    ) {
        match expr {
            ast::Expr::Name(name) => {
                if let Some(hint) = expected {
                    self.hint(hints, name, hint, line);
                }
            }
            ast::Expr::Unary(DUn::Not, inner) => {
                self.hint_expr(hints, inner, Some(Hint::Bool), line)
            }
            ast::Expr::Unary(_, inner) => self.hint_expr(hints, inner, Some(Hint::Int), line),
            ast::Expr::Binary(op, left, right) => {
                let relational = matches!(
                    op,
                    DBin::Eq | DBin::Ne | DBin::Lt | DBin::Le | DBin::Gt | DBin::Ge
                );
                let logical = matches!(op, DBin::And | DBin::Or | DBin::Xor);
                let fallback = if logical {
                    expected.or(Some(Hint::Bool))
                } else if relational {
                    Some(Hint::Int)
                } else if *op == DBin::Add {
                    expected
                        .filter(|hint| *hint != Hint::Bool)
                        .or(Some(Hint::Int))
                } else {
                    Some(Hint::Int)
                };
                let left_hint = self.guess(right).filter(|_| !logical).or(fallback);
                let right_hint = self.guess(left).filter(|_| !logical).or(fallback);
                self.hint_expr(hints, left, left_hint, line);
                self.hint_expr(hints, right, right_hint, line);
            }
            ast::Expr::Call(callee, args) => {
                let key = match callee.as_ref() {
                    ast::Expr::Name(name) => name.to_ascii_lowercase(),
                    _ => String::new(),
                };
                if key == "format"
                    && let (Some(ast::Expr::Str(pattern)), Some(ast::Expr::Set(items))) =
                        (args.first(), args.get(1))
                {
                    let kinds = placeholders(pattern);
                    for (position, item) in items.iter().enumerate() {
                        let hint = match kinds.get(position) {
                            Some('d') => Hint::Int,
                            Some('f' | 'n' | 'm') => Hint::Float,
                            _ => Hint::Display,
                        };
                        if let SetItem::Value(value) = item {
                            self.hint_expr(hints, value, Some(hint), line);
                        }
                    }
                    return;
                }
                let params: Vec<Option<Hint>> = match self.lookup(&key) {
                    Some(Sym::Routine(id, _)) => self
                        .program
                        .routine(id)
                        .params
                        .iter()
                        .map(|param| match self.program.var(*param).ty.element() {
                            Type::Opaque(_) => None,
                            Type::Str => Some(Hint::Text),
                            Type::Bool => Some(Hint::Bool),
                            Type::Float | Type::Decimal(_) => Some(Hint::Float),
                            _ => Some(Hint::Int),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let fixed = match key.as_str() {
                    "inttostr" | "abs" | "sqr" | "odd" | "succ" | "pred" => Some(Hint::Int),
                    "floattostr" | "currtostr" | "round" | "trunc" | "sqrt" => Some(Hint::Float),
                    "strtoint" | "strtofloat" | "length" | "uppercase" | "lowercase" | "trim"
                    | "pos" | "upcase" => Some(Hint::Text),
                    _ => None,
                };
                for (position, arg) in args.iter().enumerate() {
                    let hint = match key.as_str() {
                        "copy" if position == 0 => Some(Hint::Text),
                        "copy" => Some(Hint::Int),
                        "formatfloat" if position == 1 => Some(Hint::Float),
                        _ => params.get(position).copied().flatten().or(fixed),
                    };
                    self.hint_expr(hints, arg, hint, line);
                }
            }
            ast::Expr::Set(items) => {
                for item in items {
                    match item {
                        SetItem::Value(value) => self.hint_expr(hints, value, expected, line),
                        SetItem::Range(low, high) => {
                            self.hint_expr(hints, low, expected, line);
                            self.hint_expr(hints, high, expected, line);
                        }
                    }
                }
            }
            ast::Expr::Index(target, args) => {
                for arg in args {
                    self.hint_expr(hints, arg, Some(Hint::Int), line);
                }
                let _ = target;
            }
            ast::Expr::Width(inner, width, decimals) => {
                let hint = if decimals.is_some() {
                    Hint::Float
                } else {
                    Hint::Display
                };
                self.hint_expr(hints, inner, Some(hint), line);
                self.hint_expr(hints, width, Some(Hint::Int), line);
            }
            _ => {}
        }
    }

    fn hint_stmts(
        &self,
        hints: &mut BTreeMap<String, (String, Hint, usize, usize)>,
        stmts: &[ast::Stmt],
    ) -> Result<(), EngineError> {
        for stmt in stmts {
            self.budget.tick()?;
            let line = stmt.line;
            match &stmt.kind {
                StmtKind::Assign { target, value } => {
                    let target_hint = self.guess(target);
                    let value_hint = self.guess(value);
                    if let ast::Expr::Name(name) = target
                        && fechas::is_date_name(&name.to_ascii_lowercase())
                        && self.lookup(name).is_none()
                    {
                        let order = hints.len();
                        hints
                            .entry(name.to_ascii_lowercase())
                            .or_insert_with(|| (name.clone(), Hint::Display, line, order));
                    }
                    self.hint_expr(hints, target, value_hint.or(Some(Hint::Int)), line);
                    self.hint_expr(hints, value, target_hint, line);
                }
                StmtKind::Call(call) => {
                    if let ast::Expr::Call(callee, args) = call
                        && let ast::Expr::Name(name) = callee.as_ref()
                    {
                        let key = name.to_ascii_lowercase();
                        let hint = match key.as_str() {
                            "writeln" | "write" | "showmessage" => Some(Hint::Display),
                            "inc" | "dec" => Some(Hint::Int),
                            _ => None,
                        };
                        if hint.is_some() {
                            for arg in args {
                                self.hint_expr(hints, arg, hint, line);
                            }
                        } else {
                            self.hint_expr(hints, call, None, line);
                        }
                    }
                }
                StmtKind::If { cond, .. } | StmtKind::While { cond, .. } => {
                    self.hint_expr(hints, cond, Some(Hint::Bool), line)
                }
                StmtKind::Repeat { until, .. } => {
                    self.hint_expr(hints, until, Some(Hint::Bool), line)
                }
                StmtKind::For { var, from, to, .. } => {
                    self.hint(hints, var, Hint::Int, line);
                    self.hint_expr(hints, from, Some(Hint::Int), line);
                    self.hint_expr(hints, to, Some(Hint::Int), line);
                }
                StmtKind::Case { subject, arms, .. } => {
                    let hint = arms
                        .iter()
                        .flat_map(|arm| arm.labels.iter())
                        .find_map(|label| match label {
                            CaseLabel::Value(value) | CaseLabel::Range(value, _) => {
                                self.guess(value)
                            }
                        });
                    self.hint_expr(hints, subject, hint.or(Some(Hint::Int)), line);
                }
                _ => {}
            }
            for nested in stmt.nested() {
                self.hint_stmts(hints, std::slice::from_ref(nested))?;
            }
        }
        Ok(())
    }

    fn implicit(&mut self, ast: &ast::Program) -> Result<(), EngineError> {
        let Some(body) = &ast.body else {
            return Ok(());
        };
        let mut hints = BTreeMap::new();
        self.hint_stmts(&mut hints, body)?;
        let mut entries: Vec<(String, String, Hint, usize, usize)> = hints
            .into_iter()
            .map(|(key, (name, hint, line, order))| (key, name, hint, line, order))
            .collect();
        entries.sort_by_key(|entry| entry.4);
        for (_, name, hint, line, _) in entries {
            let ty = match hint {
                Hint::Display | Hint::Text => Type::Str,
                Hint::Bool => Type::Bool,
                Hint::Int => Type::Int,
                Hint::Float => Type::Float,
            };
            let id = self.program.add_var(Var {
                display: name.clone(),
                ty,
                kind: VarKind::Global,
                init: None,
                line,
            });
            self.program.globals.push(id);
            self.globals.insert(name.to_ascii_lowercase(), Sym::Var(id));
        }
        Ok(())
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
        self.strings = false;
        let outer = std::mem::take(&mut self.pending_calls);
        let result = self.try_stmt(stmt);
        let own = std::mem::replace(&mut self.pending_calls, outer);
        match result {
            Ok(out) => {
                for (id, name) in own {
                    self.method_calls.push((id, name, stmt.line));
                }
                Ok(out)
            }
            Err(Fail::Engine(error)) => Err(error),
            Err(Fail::Skip(code, message)) => {
                self.tracker
                    .untranslated(code, stmt.line, message, stmt.count());
                Ok(vec![Stmt::Todo(Todo {
                    code: code.id(),
                    text: stmt.text.clone(),
                })])
            }
        }
    }

    fn done(&mut self, rule: Rule, line: usize) {
        self.tracker.translated(rule, line);
        if self.strings {
            self.tracker.apply(Rule::DelphiString, line);
            self.strings = false;
        }
    }

    fn try_stmt(&mut self, stmt: &ast::Stmt) -> R<Vec<Stmt>> {
        let line = stmt.line;
        match &stmt.kind {
            StmtKind::Empty => Ok(Vec::new()),
            StmtKind::Compound(list) => Ok(self.block(list)?),
            StmtKind::Assign { target, value } => {
                if let Some(out) = self.rtl_assign(target, None, Some(value), line)? {
                    return Ok(out);
                }
                if let Some(out) = self.assign_member(target, None, Some(value), line)? {
                    return Ok(out);
                }
                if let Some(out) = self.dynamic_assign(target, None, Some(value), line)? {
                    return Ok(out);
                }
                let place = self.place(target)?;
                let ty = place.ty(&self.program);
                let value = self.expr_as(value, &ty)?;
                let value = self.adapt(value, &ty);
                self.check_assignable(&ty, &value)?;
                self.done(Rule::DelphiAssign, line);
                if self.is_record(&ty) {
                    let assign = self.record_assign(place.as_expr(), value);
                    return Ok(assign.into_iter().collect());
                }
                Ok(vec![Stmt::Assign {
                    place,
                    value,
                    round: Round::HalfUp,
                }])
            }
            StmtKind::Call(call) => self.call_stmt(call, line),
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let (mut out, cond) = match self.rtl_condition(cond)? {
                    Some(found) => found,
                    None => (Vec::new(), self.condition(cond)?),
                };
                self.done(Rule::DelphiIf, line);
                let then_body = self.stmt(then_branch)?;
                let else_body = match else_branch {
                    Some(branch) => self.stmt(branch)?,
                    None => Vec::new(),
                };
                out.push(Stmt::If {
                    cond,
                    then_body,
                    else_body,
                });
                Ok(out)
            }
            StmtKind::For {
                var,
                from,
                to,
                down,
                body,
            } => {
                let place = self.place(&ast::Expr::Name(var.clone()))?;
                if place.index.is_some() || !place.ty(&self.program).is_integral() {
                    return skip(
                        Code::DelphiUnknown,
                        format!("La variable de control {var} debe ser entera"),
                    );
                }
                let from = self.ordinal(from)?;
                let to = self.ordinal(to)?;
                self.done(Rule::DelphiLoop, line);
                let body = self.stmt(body)?;
                Ok(vec![Stmt::For {
                    var: place.var,
                    from,
                    to,
                    step: if *down { -1 } else { 1 },
                    body,
                }])
            }
            StmtKind::While { cond, body } => {
                let cond = self.condition(cond)?;
                self.done(Rule::DelphiLoop, line);
                let body = self.stmt(body)?;
                Ok(vec![Stmt::While { cond, body }])
            }
            StmtKind::Repeat { body, until } => {
                let until = self.condition(until)?;
                self.done(Rule::DelphiLoop, line);
                let body = self.block(body)?;
                Ok(vec![Stmt::DoUntil { body, until }])
            }
            StmtKind::Case {
                subject,
                arms,
                default,
            } => {
                let subject = self.ordinal(subject)?;
                let mut labels_per_arm = Vec::new();
                for arm in arms {
                    let mut labels = Vec::new();
                    for label in &arm.labels {
                        labels.push(match label {
                            CaseLabel::Value(value) => Label::Value(self.expr(value)?),
                            CaseLabel::Range(low, high) => {
                                Label::Range(self.expr(low)?, self.expr(high)?)
                            }
                        });
                    }
                    labels_per_arm.push(labels);
                }
                self.done(Rule::DelphiCase, line);
                let mut lowered = Vec::new();
                for (arm, labels) in arms.iter().zip(labels_per_arm) {
                    let body = self.stmt(&arm.body)?;
                    lowered.push(Arm { labels, body });
                }
                let default = match default {
                    Some(list) => Some(self.block(list)?),
                    None => None,
                };
                Ok(vec![Stmt::Switch {
                    subject: Some(subject),
                    arms: lowered,
                    default,
                }])
            }
            StmtKind::ForIn {
                var,
                collection,
                body,
            } => self.for_in(var, collection, body, line),
            StmtKind::With(_) => skip(
                Code::DelphiWith,
                "with oculta el alcance de los nombres; reescriba los accesos con el nombre completo",
            ),
            StmtKind::Goto => skip(
                Code::DelphiGoto,
                "goto rompe el flujo estructurado; se dejó como TODO",
            ),
            StmtKind::Labeled(inner) => {
                self.tracker.warn(
                    Code::DelphiGoto,
                    line,
                    "La etiqueta de goto se omitió; la sentencia sí se tradujo".into(),
                );
                Ok(self.stmt(inner)?)
            }
            StmtKind::Asm => skip(
                Code::DelphiAsm,
                "Bloque asm de ensamblador en línea; no se puede traducir",
            ),
            StmtKind::Try {
                body,
                except,
                finally,
            } => self.try_stmt_exceptions(body, except.as_ref(), finally.as_ref(), line),
            StmtKind::Raise(value) => self.raise_stmt(value.as_ref(), line),
            StmtKind::Inherited(call) => self.inherited_stmt(call.as_ref(), line),
        }
    }

    fn check_assignable(&self, ty: &Type, value: &Expr) -> R<()> {
        let value_ty = self.program.ty(value);
        let ok = match self.check_dynamic(ty, &value_ty) {
            Some(ok) => ok,
            None => self.check_scalar(ty, &value_ty),
        };
        if ok {
            Ok(())
        } else if let Some(reason) = rtl_clases::collection_mismatch(ty, &value_ty) {
            skip(Code::DelphiClass, reason)
        } else {
            skip(
                Code::DelphiUnknown,
                "Los tipos de la asignación no son compatibles",
            )
        }
    }

    fn check_scalar(&self, ty: &Type, value_ty: &Type) -> bool {
        match (ty.element(), value_ty) {
            (_, Type::Unknown) => true,
            (Type::Opaque(_), Type::Opaque(_) | Type::Object(_) | Type::Collection(_)) => true,
            (Type::Collection(target), Type::Collection(actual)) => target == actual,
            (Type::Collection(_), _) | (_, Type::Collection(_)) => false,
            (Type::Opaque(_), _) | (_, Type::Opaque(_)) => false,
            (Type::Object(target), Type::Object(actual)) => {
                self.program.is_subclass(*actual, *target)
            }
            (Type::Object(_), _) | (_, Type::Object(_)) => false,
            (Type::Str, other) => *other == Type::Str,
            (Type::Bool, other) => *other == Type::Bool,
            (target, other) if target.is_numeric() => other.is_numeric(),
            _ => true,
        }
    }

    fn call_stmt(&mut self, call: &ast::Expr, line: usize) -> R<Vec<Stmt>> {
        let (name, args): (&str, &[ast::Expr]) = match call {
            ast::Expr::Name(name) => (name, &[]),
            ast::Expr::Call(callee, args) => match callee.as_ref() {
                ast::Expr::Name(name) => (name, args),
                ast::Expr::Field(inner, member) => {
                    return self.object_call_stmt(inner, member, args, line);
                }
                _ => return skip(Code::DelphiUnknown, "Llamada no reconocida"),
            },
            ast::Expr::Field(inner, member) => {
                return self.object_call_stmt(inner, member, &[], line);
            }
            _ => return skip(Code::DelphiUnknown, "Sentencia no reconocida"),
        };
        let key = name.to_ascii_lowercase();
        match key.as_str() {
            "writeln" | "write" | "showmessage" => {
                let mut parts = Vec::new();
                let mut args = args;
                if key != "showmessage"
                    && let Some(ast::Expr::Name(first)) = args.first()
                    && matches!(first.to_ascii_lowercase().as_str(), "output" | "erroutput")
                {
                    args = &args[1..];
                }
                for arg in args {
                    parts.push(self.log_part(arg)?);
                }
                if parts.is_empty() {
                    parts.push(Expr::Str(String::new()));
                }
                let stdout = self.program.display == DisplayMode::Stdout;
                if key == "write" && !stdout {
                    self.tracker.warn(
                        Code::DelphiUnknown,
                        line,
                        "Write sin salto de línea se tradujo como una línea completa de log".into(),
                    );
                }
                self.done(Rule::DelphiWriteln, line);
                Ok(vec![Stmt::Log {
                    parts,
                    newline: key != "write" || !stdout,
                }])
            }
            "readln" | "read" => skip(
                Code::DelphiUnknown,
                "La lectura de consola no se traduce; use parámetros o configuración",
            ),
            "inc" | "dec" => {
                let Some(target) = args.first() else {
                    return skip(Code::DelphiUnknown, format!("{name} sin argumentos"));
                };
                if let Some(out) = self.dynamic_step(target, args.get(1), key == "inc", line)? {
                    return Ok(out);
                }
                let op = if key == "inc" { BinOp::Add } else { BinOp::Sub };
                self.update_target(target, line, |this, current, ty| {
                    if !ty.is_integral() {
                        return skip(
                            Code::DelphiUnknown,
                            format!("{name} sobre un valor no entero"),
                        );
                    }
                    let amount = match args.get(1) {
                        Some(amount) => this.ordinal(amount)?,
                        None => Expr::Int(1),
                    };
                    Ok(Expr::binary(op, current, amount))
                })
            }
            "exit" => {
                let frame = self.frame.as_ref();
                let result = frame.and_then(|frame| frame.result);
                let out = match (args.first(), result) {
                    (Some(value), Some(result)) => {
                        let ty = self.program.var(result).ty.clone();
                        let value = self.expr(value)?;
                        let value = self.adapt(value, &ty);
                        self.check_assignable(&ty, &value)?;
                        vec![Stmt::Return(Some(self.copy_value(value)))]
                    }
                    (None, Some(result)) => vec![Stmt::Return(Some(Expr::Var(result)))],
                    (Some(_), None) => {
                        return skip(Code::DelphiUnknown, "Exit con valor fuera de una función");
                    }
                    (None, None) => vec![Stmt::Return(None)],
                };
                self.done(Rule::DelphiRoutine, line);
                Ok(out)
            }
            "halt" => {
                self.done(Rule::DelphiRoutine, line);
                Ok(vec![Stmt::Halt])
            }
            "break" => {
                self.done(Rule::DelphiLoop, line);
                Ok(vec![Stmt::Break])
            }
            "continue" => {
                self.done(Rule::DelphiLoop, line);
                Ok(vec![Stmt::Continue])
            }
            "new" | "dispose" | "getmem" | "freemem" | "reallocmem" => skip(
                Code::DelphiPointer,
                format!("{name} administra memoria con punteros; no se traduce"),
            ),
            "freeandnil" => self.free_and_nil(args, line),
            "setlength" if self.lookup(name).is_none() => match self.set_length(args, line) {
                Err(Fail::Skip(_, message))
                    if message == "SetLength solo se traduce sobre arreglos dinámicos" =>
                {
                    self.rtl_stmt(&key, name, args, line)
                }
                other => other,
            },
            _ if rtl::is_statement(&key) && self.lookup(name).is_none() => {
                self.rtl_stmt(&key, name, args, line)
            }
            _ if fechas::is_date_statement(&key) && self.lookup(name).is_none() => {
                self.date_stmt(&key, name, args, line)
            }
            _ => match self.lookup(name) {
                Some(Sym::Member(MemberSym::Method(_) | MemberSym::Static(_))) => {
                    let (object, class) = self.implicit_self()?;
                    self.member_stmt(object, class, name, args, line)
                }
                Some(Sym::Member(MemberSym::Broken(code, reason))) => skip(code, reason),
                Some(Sym::Member(_)) => skip(Code::DelphiClass, format!("{name} no es una rutina")),
                Some(Sym::Routine(id, arity)) => {
                    let args = self.call_args(id, arity, args, name)?;
                    self.note_method_call(id, name);
                    self.done(Rule::DelphiRoutine, line);
                    Ok(vec![Stmt::Call { routine: id, args }])
                }
                Some(Sym::Broken(code, reason)) => skip(code, reason),
                Some(Sym::Var(_)) => skip(
                    Code::DelphiUnknown,
                    format!("{name} es una variable, no una rutina"),
                ),
                None => Err(self.undeclared(
                    Code::DelphiUnknown,
                    format!("La rutina {name} no está declarada en el código recibido"),
                    name,
                )),
            },
        }
    }

    fn call_args(
        &mut self,
        id: RoutineId,
        arity: usize,
        args: &[ast::Expr],
        name: &str,
    ) -> R<Vec<Expr>> {
        if args.len() != arity {
            return skip(
                Code::DelphiUnknown,
                format!("{name} espera {arity} argumentos y recibió {}", args.len()),
            );
        }
        let params = self.program.routine(id).params.clone();
        let mut out = Vec::new();
        for (arg, param) in args.iter().zip(params) {
            let ty = self.program.var(param).ty.clone();
            let value = self.expr_as(arg, &ty)?;
            let value = self.adapt(value, &ty);
            self.check_assignable(&ty, &value)?;
            out.push(self.pass_value(param, value));
        }
        Ok(out)
    }

    fn log_part(&mut self, arg: &ast::Expr) -> R<Expr> {
        let part = self.log_value(arg)?;
        if let Type::Opaque(name) = self.program.ty(&part) {
            return skip(
                Code::DelphiClass,
                format!("No se puede mostrar un valor de {name}, un tipo opaco"),
            );
        }
        Ok(part)
    }

    fn log_value(&mut self, arg: &ast::Expr) -> R<Expr> {
        match arg {
            ast::Expr::Width(value, _, Some(decimals)) => {
                let value = self.expr(value)?;
                let Some(digits) = self.const_int(decimals).filter(|d| (0..=18).contains(d)) else {
                    return skip(Code::DelphiUnknown, "Decimales de formato no constantes");
                };
                if !self.program.ty(&value).is_numeric() {
                    return skip(
                        Code::DelphiUnknown,
                        "Formato decimal sobre un valor no numérico",
                    );
                }
                Ok(Expr::Builtin(Builtin::Fixed(digits as u32), vec![value]))
            }
            ast::Expr::Width(value, _, None) => self.boolean_text(value),
            other => self.boolean_text(other),
        }
    }

    fn boolean_text(&mut self, arg: &ast::Expr) -> R<Expr> {
        let value = self.expr(arg)?;
        if self.program.ty(&value) != Type::Bool {
            return Ok(value);
        }
        let text = Expr::Builtin(Builtin::ToStr, vec![value]);
        Ok(Expr::Builtin(Builtin::Upper, vec![text]))
    }

    fn place(&mut self, target: &ast::Expr) -> R<Place> {
        match target {
            ast::Expr::Name(name) => {
                let key = name.to_ascii_lowercase();
                if let Some(frame) = &self.frame
                    && frame.function
                    && frame.own.as_deref() == Some(key.as_str())
                    && let Some(result) = frame.result
                {
                    return Ok(Place::scalar(result));
                }
                match self.lookup(name) {
                    Some(Sym::Member(_)) => skip(
                        Code::DelphiClass,
                        format!("{name} es un miembro de la clase y no un destino válido aquí"),
                    ),
                    Some(Sym::Var(id)) => {
                        self.check_scope(id)?;
                        let var = self.program.var(id);
                        if var.kind == VarKind::Const {
                            return skip(Code::DelphiUnknown, format!("{name} es una constante"));
                        }
                        if matches!(var.ty, Type::Array(..)) {
                            return skip(
                                Code::DelphiUnknown,
                                format!("La asignación del arreglo completo {name} no se traduce"),
                            );
                        }
                        Ok(Place::scalar(id))
                    }
                    Some(Sym::Broken(code, reason)) => skip(code, reason),
                    Some(Sym::Routine(..)) => skip(
                        Code::DelphiUnknown,
                        format!("{name} es una rutina y no se puede asignar"),
                    ),
                    None => Err(self.undeclared(
                        Code::DelphiUnknown,
                        format!("{name} no está declarado"),
                        name,
                    )),
                }
            }
            ast::Expr::Index(inner, args) => {
                if through_pointer(inner) {
                    return skip(
                        Code::DelphiPointer,
                        "Asignación a través de un puntero; no se traduce",
                    );
                }
                let ast::Expr::Name(name) = inner.as_ref() else {
                    return skip(Code::DelphiUnknown, "Índice sobre una expresión compleja");
                };
                let (id, index) = self.indexed(name, args)?;
                Ok(Place {
                    var: id,
                    index: Some(Box::new(index)),
                })
            }
            ast::Expr::Deref(_) | ast::Expr::AddrOf(_) => skip(
                Code::DelphiPointer,
                "Asignación a través de un puntero; no se traduce",
            ),
            ast::Expr::Field(inner, _) if through_pointer(inner) => skip(
                Code::DelphiPointer,
                "Asignación a través de un puntero; no se traduce",
            ),
            ast::Expr::Field(..) => skip(
                Code::DelphiClass,
                "Asignación a un campo de record o a un objeto no traducible",
            ),
            _ => skip(Code::DelphiUnknown, "Destino de asignación no reconocido"),
        }
    }

    fn indexed(&mut self, name: &str, args: &[ast::Expr]) -> R<(VarId, Expr)> {
        let id = match self.lookup(name) {
            Some(Sym::Var(id)) => id,
            Some(Sym::Broken(code, reason)) => return skip(code, reason),
            None => {
                return Err(self.undeclared(
                    Code::DelphiUnknown,
                    format!("{name} no está declarado"),
                    name,
                ));
            }
            _ => return skip(Code::DelphiUnknown, format!("{name} no está declarado")),
        };
        self.check_scope(id)?;
        if !matches!(self.program.var(id).ty, Type::Array(..)) {
            return skip(
                Code::DelphiUnknown,
                format!("El índice sobre {name} no se traduce"),
            );
        }
        if args.len() != 1 {
            return skip(
                Code::DelphiUnknown,
                format!("{name} requiere un solo índice"),
            );
        }
        let index = self.ordinal(&args[0])?;
        let low = self.lows.get(&id).copied().unwrap_or(0);
        let index = if low == 0 {
            index
        } else {
            Expr::binary(BinOp::Sub, index, Expr::Int(low))
        };
        Ok((id, index))
    }

    fn try_expr(&mut self, expr: &ast::Expr) -> R<Expr> {
        self.expr(expr)
    }

    fn ordinal(&mut self, expr: &ast::Expr) -> R<Expr> {
        let value = self.expr(expr)?;
        match self.program.ty(&value) {
            Type::Opaque(name) => skip(
                Code::DelphiClass,
                format!("Un valor de {name}, un tipo opaco, no se usa como número"),
            ),
            _ => Ok(value),
        }
    }

    fn adapt(&self, value: Expr, ty: &Type) -> Expr {
        let value = self.empty_array(value, ty);
        match (ty.element(), value) {
            (Type::Decimal(_), Expr::Real(text)) => Expr::Dec(text),
            (Type::Decimal(_), Expr::Unary(UnOp::Neg, inner))
                if matches!(*inner, Expr::Real(_)) =>
            {
                let Expr::Real(text) = *inner else {
                    unreachable!()
                };
                Expr::Dec(format!("-{text}"))
            }
            (_, value) => value,
        }
    }

    fn condition(&mut self, expr: &ast::Expr) -> R<Expr> {
        let value = self.expr(expr)?;
        if self.program.ty(&value) == Type::Bool {
            Ok(value)
        } else {
            skip(Code::DelphiUnknown, "La condición no es booleana")
        }
    }

    fn name(&mut self, name: &str) -> R<Expr> {
        let key = name.to_ascii_lowercase();
        match key.as_str() {
            "true" => return Ok(Expr::Bool(true)),
            "false" => return Ok(Expr::Bool(false)),
            "nil" => return Ok(Expr::Nil),
            "pi" => return Ok(Expr::Real("3.141592653589793".into())),
            "self"
                if self
                    .frame
                    .as_ref()
                    .is_some_and(|frame| frame.class.is_some()) =>
            {
                return Ok(self.self_ref()?.0);
            }
            _ => {}
        }
        if let Some(value) = rtl::constant(&key).or_else(|| rtl_clases::constant(&key))
            && self.lookup(name).is_none()
        {
            return Ok(value);
        }
        if self.lookup(name).is_none()
            && let Some(value) = self.date_name(&key)?
        {
            return Ok(value);
        }
        match self.lookup(name) {
            Some(Sym::Member(member)) => {
                if let Some(frame) = &self.frame
                    && frame.own.as_deref() == Some(key.as_str())
                    && frame.function
                    && matches!(member, MemberSym::Method(_) | MemberSym::Static(_))
                    && let Some(result) = frame.result
                {
                    return Ok(Expr::Var(result));
                }
                let (object, class) = self.implicit_self()?;
                self.member_expr(object, class, name, &[])
            }
            Some(Sym::Var(id)) => {
                self.check_scope(id)?;
                Ok(Expr::Var(id))
            }
            Some(Sym::Routine(id, 0)) => {
                if let Some(frame) = &self.frame
                    && frame.own.as_deref() == Some(key.as_str())
                    && let Some(result) = frame.result
                {
                    return Ok(Expr::Var(result));
                }
                self.note_method_call(id, name);
                Ok(Expr::Call(id, Vec::new()))
            }
            Some(Sym::Routine(..)) => {
                skip(Code::DelphiUnknown, format!("{name} requiere argumentos"))
            }
            Some(Sym::Broken(code, reason)) => skip(code, reason),
            None => Err(self.undeclared(
                Code::DelphiUnknown,
                format!("{name} no está declarado"),
                name,
            )),
        }
    }

    fn numeric_binary(&self, op: BinOp, left: Expr, right: Expr) -> R<Expr> {
        let lt = self.program.ty(&left);
        let rt = self.program.ty(&right);
        if !lt.is_numeric() || !rt.is_numeric() {
            return skip(
                Code::DelphiUnknown,
                "Operación aritmética sobre valores no numéricos",
            );
        }
        let (left, right) = match (&lt, &rt) {
            (Type::Decimal(_), _) => (left, self.adapt(right, &lt)),
            (_, Type::Decimal(_)) => (self.adapt(left, &rt), right),
            _ => (left, right),
        };
        Ok(Expr::binary(op, left, right))
    }

    fn expr(&mut self, expr: &ast::Expr) -> R<Expr> {
        self.budget.tick()?;
        match expr {
            ast::Expr::Int(text) => match text.parse::<i64>() {
                Ok(value) => Ok(Expr::Int(value)),
                Err(_) => skip(
                    Code::DelphiUnknown,
                    format!("El entero {text} es demasiado grande"),
                ),
            },
            ast::Expr::Real(text) => Ok(Expr::Real(text.clone())),
            ast::Expr::Str(text) => Ok(Expr::Str(text.clone())),
            ast::Expr::Name(name) => self.name(name),
            ast::Expr::Call(callee, args) => match callee.as_ref() {
                ast::Expr::Name(name) => self.call_expr(name, args),
                ast::Expr::Field(inner, member) => self.object_call(inner, member, args),
                _ => skip(Code::DelphiUnknown, "Llamada no reconocida"),
            },
            ast::Expr::Index(inner, args) => {
                if through_pointer(inner) {
                    return skip(
                        Code::DelphiPointer,
                        "Asignación a través de un puntero; no se traduce",
                    );
                }
                if let Some(found) = self.rtl_index(inner, args)? {
                    return Ok(found);
                }
                if let Some(found) = self.dynamic_read(inner, args)? {
                    return Ok(found);
                }
                let ast::Expr::Name(name) = inner.as_ref() else {
                    return skip(Code::DelphiUnknown, "Índice sobre una expresión compleja");
                };
                if let Some(Sym::Var(id)) = self.lookup(name)
                    && self.program.var(id).ty == Type::Str
                    && args.len() == 1
                {
                    let index = self.ordinal(&args[0])?;
                    self.strings = true;
                    return Ok(Expr::Builtin(
                        Builtin::Substr,
                        vec![Expr::Var(id), index, Expr::Int(1)],
                    ));
                }
                let (id, index) = self.indexed(name, args)?;
                Ok(Expr::Index(id, Box::new(index)))
            }
            ast::Expr::Field(inner, member) => self.object_call(inner, member, &[]),
            ast::Expr::Deref(_) | ast::Expr::AddrOf(_) => skip(
                Code::DelphiPointer,
                "Los punteros (^ y @) no tienen equivalente seguro",
            ),
            ast::Expr::Unary(op, inner) => {
                let value = self.expr(inner)?;
                let ty = self.program.ty(&value);
                match op {
                    DUn::Plus if ty.is_numeric() => Ok(value),
                    DUn::Neg if ty.is_numeric() => Ok(match value {
                        Expr::Int(number) => Expr::Int(-number),
                        Expr::Real(text) => Expr::Real(format!("-{text}")),
                        other => Expr::Unary(UnOp::Neg, Box::new(other)),
                    }),
                    DUn::Not if ty == Type::Bool => Ok(negate(value)),
                    DUn::Not if ty.is_integral() => Ok(match self.constant(inner, false) {
                        Some(number) => Expr::Int(!number),
                        None => self.bit_not(value),
                    }),
                    DUn::Not => skip(
                        Code::DelphiUnknown,
                        "not solo se traduce sobre booleanos o enteros",
                    ),
                    _ => skip(Code::DelphiUnknown, "Signo sobre un valor no numérico"),
                }
            }
            ast::Expr::Binary(op, left, right) => self.binary(*op, left, right),
            ast::Expr::Set(_) => skip(
                Code::DelphiUnknown,
                "Los conjuntos solo se traducen dentro de una prueba in",
            ),
            ast::Expr::Width(..) => skip(
                Code::DelphiUnknown,
                "El formato :ancho:decimales solo se traduce dentro de WriteLn",
            ),
            ast::Expr::Inherited(call) => self.inherited_expr(call.as_deref()),
            ast::Expr::Todo(what) => {
                skip(Code::DelphiUnknown, format!("TODO: {what} no se traduce"))
            }
        }
    }

    fn binary(&mut self, op: DBin, left: &ast::Expr, right: &ast::Expr) -> R<Expr> {
        if op == DBin::In {
            let value = self.expr(left)?;
            if let Type::Opaque(name) = self.program.ty(&value) {
                return skip(
                    Code::DelphiClass,
                    format!("in sobre un valor de {name}, un tipo opaco, no se traduce"),
                );
            }
            let ast::Expr::Set(items) = right else {
                return skip(
                    Code::DelphiUnknown,
                    "in solo se traduce con un conjunto literal",
                );
            };
            let mut cond: Option<Expr> = None;
            for item in items {
                let part = match item {
                    SetItem::Value(item) => {
                        Expr::binary(BinOp::Eq, value.clone(), self.expr(item)?)
                    }
                    SetItem::Range(low, high) => Expr::binary(
                        BinOp::And,
                        Expr::binary(BinOp::Ge, value.clone(), self.expr(low)?),
                        Expr::binary(BinOp::Le, value.clone(), self.expr(high)?),
                    ),
                };
                cond = Some(match cond {
                    Some(previous) => Expr::binary(BinOp::Or, previous, part),
                    None => part,
                });
            }
            return Ok(cond.unwrap_or(Expr::Bool(false)));
        }
        if matches!(op, DBin::Is | DBin::As) {
            return skip(Code::DelphiClass, "is / as operan sobre clases");
        }
        if matches!(op, DBin::And | DBin::Or | DBin::Xor | DBin::Shl | DBin::Shr)
            && let (Some(a), Some(b)) = (self.constant(left, false), self.constant(right, false))
            && let Some(folded) = bits::fold_bits(op, a, b)
        {
            return Ok(Expr::Int(folded));
        }
        let left = self.expr(left)?;
        let right = self.expr(right)?;
        let lt = self.program.ty(&left);
        let rt = self.program.ty(&right);
        let mapped = match op {
            DBin::Add if lt == Type::Str && rt == Type::Str => {
                self.strings = true;
                return Ok(Expr::binary(BinOp::Add, left, right));
            }
            DBin::Add => BinOp::Add,
            DBin::Sub => BinOp::Sub,
            DBin::Mul => BinOp::Mul,
            DBin::Div => BinOp::Div,
            DBin::Pow => {
                return skip(Code::DelphiUnknown, "La potencia ** no se traduce");
            }
            DBin::IntDiv | DBin::Mod if lt.is_integral() && rt.is_integral() => {
                let op = if op == DBin::IntDiv {
                    BinOp::IntDiv
                } else {
                    BinOp::Mod
                };
                return Ok(Expr::binary(op, left, right));
            }
            DBin::IntDiv | DBin::Mod => {
                return skip(Code::DelphiUnknown, "div y mod requieren enteros");
            }
            DBin::And | DBin::Or | DBin::Xor if lt == Type::Bool && rt == Type::Bool => {
                return Ok(match op {
                    DBin::And => Expr::binary(BinOp::And, left, right),
                    DBin::Or => Expr::binary(BinOp::Or, left, right),
                    _ => Expr::binary(BinOp::Ne, left, right),
                });
            }
            DBin::And | DBin::Or | DBin::Xor | DBin::Shl | DBin::Shr
                if lt.is_integral() && rt.is_integral() =>
            {
                return Ok(self.bitwise(op, left, right));
            }
            DBin::And | DBin::Or | DBin::Xor | DBin::Shl | DBin::Shr => {
                return skip(
                    Code::DelphiUnknown,
                    "and, or, xor, shl y shr solo se traducen sobre booleanos o enteros",
                );
            }
            DBin::Eq | DBin::Ne | DBin::Lt | DBin::Le | DBin::Gt | DBin::Ge => {
                let op = match op {
                    DBin::Eq => BinOp::Eq,
                    DBin::Ne => BinOp::Ne,
                    DBin::Lt => BinOp::Lt,
                    DBin::Le => BinOp::Le,
                    DBin::Gt => BinOp::Gt,
                    _ => BinOp::Ge,
                };
                if let Some(name) = [&lt, &rt].into_iter().find_map(|ty| match ty {
                    Type::Opaque(name) => Some(name.clone()),
                    _ => None,
                }) && (!matches!(op, BinOp::Eq | BinOp::Ne)
                    || !(matches!(left, Expr::Nil)
                        || matches!(right, Expr::Nil)
                        || rtl_clases::plain_objects(&lt, &rt)))
                {
                    return skip(
                        Code::DelphiClass,
                        format!("Un valor de {name}, un tipo opaco, solo se compara con nil"),
                    );
                }
                self.reject_record_compare(&lt, &rt)?;
                if let Some(compared) = self.dynamic_compare(op, &left, &right, &lt, &rt)? {
                    return Ok(compared);
                }
                let objects = matches!(lt, Type::Object(_)) && matches!(rt, Type::Object(_));
                if objects && !matches!(op, BinOp::Eq | BinOp::Ne) {
                    return skip(Code::DelphiClass, "Los objetos solo se comparan con = y <>");
                }
                let compatible = (lt.is_numeric() && rt.is_numeric())
                    || lt == rt
                    || objects
                    || lt == Type::Unknown
                    || rt == Type::Unknown;
                if !compatible {
                    return skip(Code::DelphiUnknown, "Comparación entre tipos distintos");
                }
                if lt.is_numeric() && rt.is_numeric() {
                    return self.numeric_binary(op, left, right);
                }
                return Ok(Expr::binary(op, left, right));
            }
            DBin::In | DBin::Is | DBin::As => unreachable!(),
        };
        self.numeric_binary(mapped, left, right)
    }

    fn call_expr(&mut self, name: &str, args: &[ast::Expr]) -> R<Expr> {
        let key = name.to_ascii_lowercase();
        if let Some(Sym::Member(_)) = self.lookup(name) {
            let (object, class) = self.implicit_self()?;
            return self.member_expr(object, class, name, args);
        }
        if let Some(Sym::Routine(id, arity)) = self.lookup(name) {
            if self.program.routine(id).returns.is_none() {
                return skip(
                    Code::DelphiUnknown,
                    format!("{name} es un procedimiento y no devuelve valor"),
                );
            }
            let args = self.call_args(id, arity, args, name)?;
            self.note_method_call(id, name);
            return Ok(Expr::Call(id, args));
        }
        if let Some(Sym::Broken(code, reason)) = self.lookup(name) {
            return skip(code, reason);
        }
        if self.lookup(name).is_none()
            && let Some(found) = self.date_call(&key, name, args)?
        {
            return Ok(found);
        }
        let mut lowered = Vec::new();
        let format_args = key == "format";
        let replace_args = key == "stringreplace";
        for (position, arg) in args.iter().enumerate() {
            if format_args && position == 1 {
                break;
            }
            if replace_args && position == 3 {
                break;
            }
            lowered.push(self.expr(arg)?);
        }
        let types: Vec<Type> = lowered.iter().map(|arg| self.program.ty(arg)).collect();
        if key != "assigned"
            && let Some(Type::Opaque(opaque)) =
                types.iter().find(|ty| matches!(ty, Type::Opaque(_)))
        {
            return skip(
                Code::DelphiClass,
                format!("{name} no admite un valor de {opaque}, un tipo opaco"),
            );
        }
        let want = |count: usize| -> R<()> {
            if lowered.len() == count {
                Ok(())
            } else {
                skip(
                    Code::DelphiUnknown,
                    format!("{name} con {} argumentos no está soportada", lowered.len()),
                )
            }
        };
        let numeric = |index: usize| types.get(index).is_some_and(Type::is_numeric);
        let text = |index: usize| types.get(index) == Some(&Type::Str);
        if let Some(found) = self.dynamic_call(&key, name, &lowered)? {
            return Ok(found);
        }
        let builtin = match key.as_str() {
            "inttostr" | "floattostr" | "currtostr" => {
                want(1)?;
                if !numeric(0) {
                    return skip(
                        Code::DelphiUnknown,
                        format!("{name} sobre un valor no numérico"),
                    );
                }
                Builtin::ToStr
            }
            "booltostr" => {
                want(1)?;
                Builtin::ToStr
            }
            "assigned" => {
                want(1)?;
                if !matches!(
                    types.first(),
                    Some(Type::Object(_) | Type::Opaque(_) | Type::Collection(_))
                ) || types.first().is_some_and(|ty| self.is_record(ty))
                {
                    return skip(Code::DelphiClass, "Assigned solo se traduce sobre objetos");
                }
                let value = lowered.pop().unwrap_or(Expr::Nil);
                return Ok(Expr::binary(BinOp::Ne, value, Expr::Nil));
            }
            "strtoint" | "strtoint64" => {
                want(1)?;
                Builtin::ToInt
            }
            "strtofloat" | "strtocurr" => {
                want(1)?;
                Builtin::ToFloat
            }
            "formatfloat" => {
                want(2)?;
                let Some(Expr::Str(pattern)) = lowered.first() else {
                    return skip(Code::DelphiUnknown, "FormatFloat con patrón no literal");
                };
                let Some(digits) = fixed_pattern(pattern) else {
                    return skip(
                        Code::DelphiUnknown,
                        format!("El patrón '{pattern}' de FormatFloat no está soportado"),
                    );
                };
                let value = lowered.pop().unwrap_or(Expr::Int(0));
                self.strings = true;
                return Ok(Expr::Builtin(Builtin::Fixed(digits), vec![value]));
            }
            "format" => return self.format(&lowered, args.get(1)),
            "length" => {
                want(1)?;
                if !text(0) {
                    return skip(Code::DelphiUnknown, "Length sobre arreglos no se traduce");
                }
                Builtin::Length
            }
            "copy" => {
                want(3)?;
                Builtin::Substr
            }
            "pos" => {
                want(2)?;
                Builtin::Pos
            }
            "uppercase" | "upcase" | "ansiuppercase" => {
                want(1)?;
                Builtin::Upper
            }
            "lowercase" | "ansilowercase" => {
                want(1)?;
                Builtin::Lower
            }
            "trim" => {
                want(1)?;
                Builtin::Trim
            }
            "abs" => {
                want(1)?;
                Builtin::Abs
            }
            "round" => {
                want(1)?;
                Builtin::Round
            }
            "trunc" => {
                want(1)?;
                Builtin::Trunc
            }
            "sqrt" => {
                want(1)?;
                Builtin::Sqrt
            }
            "sqr" => {
                want(1)?;
                let value = lowered.pop().unwrap_or(Expr::Int(0));
                return self.numeric_binary(BinOp::Mul, value.clone(), value);
            }
            "odd" => {
                want(1)?;
                let value = lowered.pop().unwrap_or(Expr::Int(0));
                return Ok(Expr::binary(
                    BinOp::Ne,
                    Expr::binary(BinOp::Mod, value, Expr::Int(2)),
                    Expr::Int(0),
                ));
            }
            "ord" => {
                want(1)?;
                let value = lowered.pop().unwrap_or(Expr::Int(0));
                if self.program.ty(&value).is_integral() {
                    return Ok(value);
                }
                if self.program.ty(&value) == Type::Str {
                    return Ok(rtl::ord_of_char(value));
                }
                return skip(
                    Code::DelphiUnknown,
                    "Ord solo se traduce sobre enteros, caracteres y enumeraciones",
                );
            }
            "succ" | "pred" => {
                want(1)?;
                let value = lowered.pop().unwrap_or(Expr::Int(0));
                let op = if key == "succ" {
                    BinOp::Add
                } else {
                    BinOp::Sub
                };
                return Ok(Expr::binary(op, value, Expr::Int(1)));
            }
            "high" | "low" => {
                want(1)?;
                if let Some(Expr::Var(id)) = lowered.first()
                    && let Type::Array(_, size) = &self.program.var(*id).ty
                {
                    let low = self.lows.get(id).copied().unwrap_or(0);
                    return Ok(Expr::Int(if key == "low" {
                        low
                    } else {
                        low + *size as i64 - 1
                    }));
                }
                return skip(
                    Code::DelphiUnknown,
                    format!("{name} solo se traduce sobre arreglos estáticos"),
                );
            }
            "stringreplace" => return self.string_replace(&lowered, args.get(3)),
            _ => {
                if let Some(result) = rtl::function(&self.program, &key, &lowered) {
                    return match result {
                        Ok(value) => {
                            self.strings = true;
                            Ok(value)
                        }
                        Err(reason) => skip(Code::DelphiUnknown, reason),
                    };
                }
                return Err(self.undeclared(
                    Code::DelphiUnknown,
                    format!("La función {name} no está soportada o no está declarada"),
                    name,
                ));
            }
        };
        if matches!(
            builtin,
            Builtin::ToStr
                | Builtin::ToInt
                | Builtin::ToFloat
                | Builtin::Length
                | Builtin::Substr
                | Builtin::Pos
                | Builtin::Upper
                | Builtin::Lower
                | Builtin::Trim
        ) {
            self.strings = true;
        }
        Ok(Expr::Builtin(builtin, lowered))
    }

    fn string_replace(&mut self, lowered: &[Expr], flags: Option<&ast::Expr>) -> R<Expr> {
        let [text, from, to] = lowered else {
            return skip(
                Code::DelphiUnknown,
                format!(
                    "StringReplace con {} argumentos no está soportada",
                    lowered.len()
                ),
            );
        };
        let all_text = [text, from, to]
            .iter()
            .all(|arg| self.program.ty(arg) == Type::Str);
        if !all_text {
            return skip(
                Code::DelphiUnknown,
                "StringReplace solo se traduce sobre cadenas",
            );
        }
        let Some(ast::Expr::Set(items)) = flags else {
            return skip(
                Code::DelphiUnknown,
                "StringReplace requiere un conjunto literal de opciones",
            );
        };
        let mut all = false;
        for item in items {
            match item {
                SetItem::Value(ast::Expr::Name(flag))
                    if flag.eq_ignore_ascii_case("rfReplaceAll") =>
                {
                    all = true;
                }
                _ => {
                    return skip(
                        Code::DelphiUnknown,
                        "StringReplace con opciones distintas de rfReplaceAll no se traduce",
                    );
                }
            }
        }
        self.strings = true;
        Ok(rtl::replace(text.clone(), from.clone(), to.clone(), all))
    }

    fn rtl_stmt(&mut self, key: &str, name: &str, args: &[ast::Expr], line: usize) -> R<Vec<Stmt>> {
        if key == "assert" {
            let Some(first) = args.first() else {
                return skip(Code::DelphiUnknown, "Assert sin argumentos");
            };
            let condition = self.condition(first)?;
            let message = match args.get(1) {
                Some(ast::Expr::Str(text)) => Some(text.as_str()),
                _ => None,
            };
            let (negated, text) = rtl::assertion(condition, message);
            self.done(Rule::DelphiRoutine, line);
            return Ok(vec![Stmt::If {
                cond: negated,
                then_body: vec![Stmt::Fail(text)],
                else_body: Vec::new(),
            }]);
        }
        let (wanted, target_at) = match key {
            "delete" => (3, 0),
            "insert" => (3, 1),
            _ => (2, 0),
        };
        if args.len() != wanted {
            return skip(
                Code::DelphiUnknown,
                format!("{name} con {} argumentos no está soportada", args.len()),
            );
        }
        let target = &args[target_at];
        let mut others = Vec::new();
        for (position, arg) in args.iter().enumerate() {
            if position != target_at {
                let value = self.expr(arg)?;
                others.push(value);
            }
        }
        let build = |current: Expr, others: Vec<Expr>| -> R<Expr> {
            let mut others = others.into_iter();
            let mut next = || others.next().unwrap_or(Expr::Int(0));
            Ok(match key {
                "delete" => {
                    let (from, count) = (next(), next());
                    rtl::delete(current, from, count)
                }
                "insert" => {
                    let (piece, at) = (next(), next());
                    rtl::insert(piece, current, at)
                }
                _ => rtl::set_length(current, next()),
            })
        };
        let check = |ty: Type, current: &Expr, others: &[Expr], program: &Program| -> R<()> {
            if !rtl::pure(current) {
                return skip(
                    Code::DelphiUnknown,
                    format!("{name} evalúa dos veces su destino; use una variable"),
                );
            }
            if ty != Type::Str {
                return skip(
                    Code::DelphiUnknown,
                    format!("{name} solo se traduce sobre cadenas"),
                );
            }
            let numbers = match key {
                "insert" => &others[1..],
                "delete" => others,
                _ => others,
            };
            let text_first = key == "insert" && program.ty(&others[0]) != Type::Str;
            if text_first || !numbers.iter().all(|arg| program.ty(arg).is_integral()) {
                return skip(
                    Code::DelphiUnknown,
                    format!("{name} requiere una cadena y enteros"),
                );
            }
            Ok(())
        };
        let out = self.update_target(target, line, |this, current, ty| {
            check(ty, &current, &others, &this.program)?;
            build(current, others.clone())
        })?;
        self.strings = true;
        Ok(out)
    }

    fn update_target(
        &mut self,
        target: &ast::Expr,
        line: usize,
        mut build: impl FnMut(&mut Self, Expr, Type) -> R<Expr>,
    ) -> R<Vec<Stmt>> {
        if let Some(current) = self.member_read(target)? {
            let ty = self.program.ty(&current);
            let value = build(self, current, ty)?;
            if let Some(out) = self.assign_member(target, Some(&value), None, line)? {
                return Ok(out);
            }
        }
        let place = self.place(target)?;
        let ty = place.ty(&self.program);
        let value = build(self, place.as_expr(), ty)?;
        self.done(Rule::DelphiAssign, line);
        Ok(vec![Stmt::Assign {
            value,
            place,
            round: Round::Truncate,
        }])
    }

    fn format(&mut self, lowered: &[Expr], values: Option<&ast::Expr>) -> R<Expr> {
        let Some(Expr::Str(pattern)) = lowered.first() else {
            return skip(Code::DelphiUnknown, "Format con patrón no literal");
        };
        let items: Vec<&ast::Expr> = match values {
            Some(ast::Expr::Set(items)) => {
                let mut out = Vec::new();
                for item in items {
                    match item {
                        SetItem::Value(value) => out.push(value),
                        SetItem::Range(..) => {
                            return skip(Code::DelphiUnknown, "Format con rango de valores");
                        }
                    }
                }
                out
            }
            None => Vec::new(),
            Some(_) => {
                return skip(
                    Code::DelphiUnknown,
                    "Format requiere un arreglo literal [..]",
                );
            }
        };
        let pattern = pattern.clone();
        let chars: Vec<char> = pattern.chars().collect();
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut next = 0;
        let mut index = 0;
        while index < chars.len() {
            let ch = chars[index];
            if ch != '%' {
                text.push(ch);
                index += 1;
                continue;
            }
            if chars.get(index + 1) == Some(&'%') {
                text.push('%');
                index += 2;
                continue;
            }
            let mut end = index + 1;
            let mut precision = None;
            while end < chars.len()
                && (chars[end].is_ascii_digit() || chars[end] == '.' || chars[end] == '-')
            {
                end += 1;
            }
            let spec: String = chars[index + 1..end].iter().collect();
            if let Some((_, digits)) = spec.split_once('.') {
                precision = digits.parse::<u32>().ok();
            }
            let Some(kind) = chars.get(end).map(|c| c.to_ascii_lowercase()) else {
                return skip(Code::DelphiUnknown, "Patrón de Format incompleto");
            };
            let Some(arg) = items.get(next) else {
                return skip(
                    Code::DelphiUnknown,
                    "Format con menos valores que marcadores",
                );
            };
            next += 1;
            let value = self.expr(arg)?;
            let ty = self.program.ty(&value);
            if let Type::Opaque(opaque) = &ty {
                return skip(
                    Code::DelphiClass,
                    format!("Format no admite un valor de {opaque}, un tipo opaco"),
                );
            }
            let spec = match kind {
                's' => Spec::Plain,
                'd' if ty.is_integral() => Spec::Int,
                'f' | 'n' | 'm' if ty.is_numeric() => Spec::Fixed(precision.unwrap_or(2)),
                _ => {
                    return skip(
                        Code::DelphiUnknown,
                        format!("El marcador %{kind} de Format no está soportado para ese valor"),
                    );
                }
            };
            if !text.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut text)));
            }
            parts.push(Part::Value(value, spec));
            index = end + 1;
        }
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        if next != items.len() {
            return skip(Code::DelphiUnknown, "Format con más valores que marcadores");
        }
        self.strings = true;
        Ok(Expr::Format(parts))
    }
}
