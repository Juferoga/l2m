use std::collections::BTreeMap;

use super::colecciones::{Collection, CollectionOp};
use super::rtl::Rtl;
use crate::model::{DisplayMode, SourceLanguage};

pub const UNBOUNDED_SCALE: u32 = 99;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Long,
    Decimal(u32),
    Float,
    Str,
    Bool,
    Array(Box<Type>, usize),
    Dynamic(Box<Type>),
    Object(ClassId),
    Opaque(String),
    Collection(Box<Collection>),
    Unknown,
}

impl Type {
    pub fn has_object(&self) -> bool {
        match self {
            Self::Object(_) => true,
            Self::Array(inner, _) | Self::Dynamic(inner) => inner.has_object(),
            _ => false,
        }
    }

    pub fn dynamic_element(&self) -> Option<&Type> {
        match self {
            Self::Dynamic(inner) => Some(inner),
            _ => None,
        }
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::Int | Self::Long | Self::Decimal(_) | Self::Float
        )
    }

    pub fn is_integral(&self) -> bool {
        matches!(self, Self::Int | Self::Long)
    }

    pub fn is_fractional(&self) -> bool {
        matches!(self, Self::Decimal(_) | Self::Float)
    }

    pub fn scale(&self) -> u32 {
        match self {
            Self::Decimal(scale) => *scale,
            _ => 0,
        }
    }

    pub fn element(&self) -> &Type {
        match self {
            Self::Array(inner, _) => inner,
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VarId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RoutineId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Global,
    Const,
    Param,
    Local,
    Result,
    Field,
}

#[derive(Debug, Clone)]
pub struct Var {
    pub display: String,
    pub ty: Type,
    pub kind: VarKind,
    pub init: Option<Expr>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Routine {
    pub display: String,
    pub params: Vec<VarId>,
    pub locals: Vec<VarId>,
    pub returns: Option<Type>,
    pub result: Option<VarId>,
    pub body: Vec<Stmt>,
    pub public: bool,
    pub ends_program: bool,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramKind {
    Program,
    Library,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Private,
    Protected,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodKind {
    Plain,
    Constructor,
    Destructor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dispatch {
    Static,
    Virtual,
    Override,
}

#[derive(Debug, Clone)]
pub struct Method {
    pub class: ClassId,
    pub kind: MethodKind,
    pub dispatch: Dispatch,
    pub is_abstract: bool,
    pub overrides: Option<RoutineId>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone)]
pub struct Class {
    pub display: String,
    pub base: Option<ClassId>,
    pub interface: bool,
    pub record: bool,
    pub exception: bool,
    pub fields: Vec<VarId>,
    pub field_visibility: Vec<Visibility>,
    pub methods: Vec<RoutineId>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Todo {
    pub code: &'static str,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub source: SourceLanguage,
    pub kind: ProgramKind,
    pub vars: Vec<Var>,
    pub globals: Vec<VarId>,
    pub routines: Vec<Routine>,
    pub entry: Vec<Stmt>,
    pub notes: Vec<Todo>,
    pub note_lines: Vec<usize>,
    pub by_ref: std::collections::BTreeSet<VarId>,
    pub pictures: BTreeMap<VarId, Picture>,
    pub storage: Vec<Vec<u8>>,
    pub views: BTreeMap<VarId, StorageView>,
    pub link: Link,
    pub classes: Vec<Class>,
    pub methods: BTreeMap<RoutineId, Method>,
    pub display: DisplayMode,
}

#[derive(Debug, Clone, Default)]
pub struct Link {
    pub module: Option<Module>,
    pub holders: Vec<Holder>,
    pub entry_params: Vec<EntryParam>,
    pub externs: BTreeMap<RoutineId, Extern>,
    pub deps: Vec<Dependency>,
    pub var_names: BTreeMap<VarId, String>,
    pub routine_names: BTreeMap<RoutineId, String>,
    pub taken: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Module {
    pub called: bool,
    pub package: String,
    pub entry_name: String,
}

#[derive(Debug, Clone)]
pub struct Holder {
    pub var: VarId,
    pub key: String,
    pub type_name: String,
    pub import: String,
    pub linkage: bool,
    pub fields: Vec<VarId>,
}

#[derive(Debug, Clone)]
pub struct EntryParam {
    pub holder: VarId,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct Extern {
    pub module: String,
    pub by_content: Vec<bool>,
}

#[derive(Debug, Clone)]
pub struct Dependency {
    pub module: String,
    pub instance: String,
    pub class: String,
    pub import: String,
}

#[derive(Debug, Clone)]
pub struct RecordDef {
    pub type_name: String,
    pub package: String,
    pub fields: Vec<VarId>,
}

impl Link {
    pub fn active(&self) -> bool {
        self.module.is_some()
    }

    pub fn called(&self) -> bool {
        self.module.as_ref().is_some_and(|module| module.called)
    }

    pub fn is_extern(&self, id: RoutineId) -> bool {
        self.externs.contains_key(&id)
    }

    pub fn by_content(&self, id: RoutineId, position: usize) -> bool {
        self.externs
            .get(&id)
            .and_then(|call| call.by_content.get(position))
            .copied()
            .unwrap_or(false)
    }

    pub fn holder(&self, var: VarId) -> Option<&Holder> {
        self.holders.iter().find(|holder| holder.var == var)
    }
}

impl Program {
    pub fn new(source: SourceLanguage) -> Self {
        Self {
            name: String::new(),
            source,
            kind: ProgramKind::Program,
            vars: Vec::new(),
            globals: Vec::new(),
            routines: Vec::new(),
            entry: Vec::new(),
            notes: Vec::new(),
            note_lines: Vec::new(),
            by_ref: std::collections::BTreeSet::new(),
            pictures: BTreeMap::new(),
            storage: Vec::new(),
            views: BTreeMap::new(),
            link: Link::default(),
            classes: Vec::new(),
            methods: BTreeMap::new(),
            display: DisplayMode::default(),
        }
    }

    pub fn class(&self, id: ClassId) -> &Class {
        &self.classes[id.0]
    }

    pub fn method(&self, id: RoutineId) -> Option<&Method> {
        self.methods.get(&id)
    }

    pub fn is_method(&self, id: RoutineId) -> bool {
        self.methods.contains_key(&id)
    }

    pub fn record_class(&self, ty: &Type) -> Option<ClassId> {
        match ty {
            Type::Object(id) if self.class(*id).record => Some(*id),
            _ => None,
        }
    }

    pub fn is_record(&self, ty: &Type) -> bool {
        self.record_class(ty).is_some()
    }

    pub fn record_elements(&self, ty: &Type) -> Option<ClassId> {
        match ty {
            Type::Array(inner, _) => self.record_class(inner),
            _ => None,
        }
    }

    pub fn dynamic_records(&self, ty: &Type) -> Option<ClassId> {
        match ty {
            Type::Dynamic(inner) => self.record_class(inner),
            _ => None,
        }
    }

    pub fn is_exception(&self, id: ClassId) -> bool {
        self.class(self.root_class(id)).exception
    }

    pub fn exception_root(&self) -> Option<ClassId> {
        self.classes
            .iter()
            .position(|class| class.exception)
            .map(ClassId)
    }

    pub fn has_exceptions(&self) -> bool {
        self.classes.iter().any(|class| class.exception)
    }

    pub fn exception_family(&self, id: ClassId) -> Vec<ClassId> {
        (0..self.classes.len())
            .map(ClassId)
            .filter(|candidate| self.is_subclass(*candidate, id))
            .collect()
    }

    pub fn root_class(&self, mut id: ClassId) -> ClassId {
        while let Some(base) = self.class(id).base {
            id = base;
        }
        id
    }

    pub fn is_subclass(&self, mut id: ClassId, of: ClassId) -> bool {
        loop {
            if id == of {
                return true;
            }
            match self.class(id).base {
                Some(base) => id = base,
                None => return false,
            }
        }
    }

    pub fn ancestors(&self, id: ClassId) -> Vec<ClassId> {
        let mut out = vec![id];
        let mut current = id;
        while let Some(base) = self.class(current).base {
            out.push(base);
            current = base;
        }
        out.reverse();
        out
    }

    pub fn all_fields(&self, id: ClassId) -> Vec<VarId> {
        self.ancestors(id)
            .into_iter()
            .flat_map(|class| self.class(class).fields.iter().copied())
            .collect()
    }

    pub fn is_virtual(&self, id: RoutineId) -> bool {
        self.method(id)
            .is_some_and(|method| method.dispatch != Dispatch::Static)
    }

    pub fn root_method(&self, mut id: RoutineId) -> RoutineId {
        while let Some(next) = self.method(id).and_then(|method| method.overrides) {
            id = next;
        }
        id
    }

    pub fn add_var(&mut self, var: Var) -> VarId {
        self.vars.push(var);
        VarId(self.vars.len() - 1)
    }

    pub fn var(&self, id: VarId) -> &Var {
        &self.vars[id.0]
    }

    pub fn routine(&self, id: RoutineId) -> &Routine {
        &self.routines[id.0]
    }

    pub fn ty(&self, expr: &Expr) -> Type {
        expr.ty(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    Truncate,
    HalfUp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub var: VarId,
    pub index: Option<Box<Expr>>,
}

impl Place {
    pub fn scalar(var: VarId) -> Self {
        Self { var, index: None }
    }

    pub fn as_expr(&self) -> Expr {
        match &self.index {
            Some(index) => Expr::Index(self.var, index.clone()),
            None => Expr::Var(self.var),
        }
    }

    pub fn ty(&self, program: &Program) -> Type {
        let ty = &program.var(self.var).ty;
        match &self.index {
            Some(_) => ty.element().clone(),
            None => ty.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Label {
    Value(Expr),
    Range(Expr, Expr),
    Cond(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    pub labels: Vec<Label>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    pub class: Option<ClassId>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    TryExcept {
        body: Vec<Stmt>,
        handlers: Vec<Handler>,
    },
    TryFinally {
        body: Vec<Stmt>,
        finally: Vec<Stmt>,
    },
    Raise(Expr),
    Reraise,
    Assign {
        place: Place,
        value: Expr,
        round: Round,
    },
    SetField {
        object: Expr,
        field: VarId,
        value: Expr,
        round: Round,
    },
    SetElem {
        array: Expr,
        index: Expr,
        value: Expr,
        round: Round,
    },
    CallMethod {
        object: Expr,
        routine: RoutineId,
        args: Vec<Expr>,
    },
    CallSuper {
        routine: RoutineId,
        args: Vec<Expr>,
    },
    Log {
        parts: Vec<Expr>,
        newline: bool,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Switch {
        subject: Option<Expr>,
        arms: Vec<Arm>,
        default: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    DoUntil {
        body: Vec<Stmt>,
        until: Expr,
    },
    For {
        var: VarId,
        from: Expr,
        to: Expr,
        step: i64,
        body: Vec<Stmt>,
    },
    Times {
        count: Expr,
        body: Vec<Stmt>,
    },
    Call {
        routine: RoutineId,
        args: Vec<Expr>,
    },
    Return(Option<Expr>),
    Halt,
    Break,
    Continue,
    Todo(Todo),
    TodoAt(Todo, usize),
    Sql(Box<Sql>),
    Fail(String),
    Eval(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum SqlAction {
    Query,
    Update,
    Commit,
    Rollback,
    Open(String),
    Fetch(String),
    Close(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SqlInto {
    pub place: Place,
    pub width: u32,
    pub indicator: Option<Place>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sql {
    pub action: SqlAction,
    pub text: String,
    pub params: Vec<Expr>,
    pub into: Vec<SqlInto>,
    pub code: Option<Place>,
    pub state: Option<Place>,
}

impl Sql {
    pub fn places(&self) -> Vec<&Place> {
        let mut out: Vec<&Place> = Vec::new();
        for target in &self.into {
            out.push(&target.place);
            if let Some(indicator) = &target.indicator {
                out.push(indicator);
            }
        }
        out.extend(self.code.iter());
        out.extend(self.state.iter());
        out
    }

    pub fn cursor(&self) -> Option<&str> {
        match &self.action {
            SqlAction::Open(name) | SqlAction::Fetch(name) | SqlAction::Close(name) => Some(name),
            _ => None,
        }
    }
}

pub fn has_sql(program: &Program) -> bool {
    let mut found = false;
    let mut visit = |stmt: &Stmt| found |= matches!(stmt, Stmt::Sql(_));
    walk_stmts(&program.entry, &mut visit);
    for routine in &program.routines {
        walk_stmts(&routine.body, &mut visit);
    }
    found
}

pub fn has_files(program: &Program) -> bool {
    has_builtin(program, |builtin| {
        matches!(
            builtin,
            Builtin::FileOpen(..)
                | Builtin::FileClose
                | Builtin::FileRead
                | Builtin::FileRecord
                | Builtin::FileWrite
        )
    })
}

pub fn reads_stdin(program: &Program) -> bool {
    has_builtin(program, |builtin| builtin == Builtin::ReadLine)
}

fn has_builtin(program: &Program, check: impl Fn(Builtin) -> bool) -> bool {
    let mut found = false;
    let mut visit = |stmt: &Stmt| {
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| {
                found |= matches!(inner, Expr::Builtin(builtin, _) if check(*builtin));
            });
        }
    };
    walk_stmts(&program.entry, &mut visit);
    for routine in &program.routines {
        walk_stmts(&routine.body, &mut visit);
    }
    found
}

pub fn has_cursor(program: &Program) -> bool {
    let mut found = false;
    let mut visit = |stmt: &Stmt| {
        if let Stmt::Sql(sql) = stmt {
            found |= sql.cursor().is_some();
        }
    };
    walk_stmts(&program.entry, &mut visit);
    for routine in &program.routines {
        walk_stmts(&routine.body, &mut visit);
    }
    found
}

impl PartialEq for Todo {
    fn eq(&self, other: &Self) -> bool {
        self.code == other.code && self.text == other.text
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    IntDiv,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl BinOp {
    pub fn is_comparison(self) -> bool {
        matches!(
            self,
            Self::Eq | Self::Ne | Self::Lt | Self::Le | Self::Gt | Self::Ge
        )
    }

    pub fn is_logical(self) -> bool {
        matches!(self, Self::And | Self::Or)
    }

    pub fn inverse(self) -> Option<Self> {
        Some(match self {
            Self::Eq => Self::Ne,
            Self::Ne => Self::Eq,
            Self::Lt => Self::Ge,
            Self::Le => Self::Gt,
            Self::Gt => Self::Le,
            Self::Ge => Self::Lt,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    ToStr,
    ToInt,
    ToFloat,
    Fixed(u32),
    Length,
    Upper,
    Lower,
    Trim,
    Abs,
    Round,
    Trunc,
    Sqrt,
    Substr,
    Pos,
    IsNumeric,
    Picture(Picture),
    Pad(u32),
    TrimStart,
    TrimEnd,
    Reverse,
    Ord,
    Char,
    Floor,
    Max,
    Min,
    CurrentDate,
    ReadLine,
    NumVal,
    TestNumVal,
    FileOpen(FileMode, FileFormat),
    FileClose,
    FileRead,
    FileRecord,
    FileWrite,
    RecordSlice,
    RecordNum(Picture),
    RecordDigits(Picture),
    StorageDisplay,
    StorageNumeric,
    ArrayLength,
    GroupRaw,
    GroupCompare,
    GroupOverpunch(bool),
    Rtl(Rtl),
    Collection(CollectionOp),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    Input,
    Output,
    Extend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    Lines,
    Fixed(u32),
}

impl FileFormat {
    pub fn fixed_width(self) -> u32 {
        match self {
            Self::Lines => 0,
            Self::Fixed(width) => width,
        }
    }
}

impl FileMode {
    pub fn letter(self) -> &'static str {
        match self {
            Self::Input => "I",
            Self::Output => "O",
            Self::Extend => "E",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Picture {
    pub digits: u32,
    pub scale: u32,
    pub signed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageFormat {
    Text,
    Display,
    Overpunch { leading: bool },
    Separate { leading: bool },
    Binary,
    Packed,
}

#[derive(Debug, Clone, Copy)]
pub struct StorageView {
    pub area: usize,
    pub offset: usize,
    pub width: usize,
    pub format: StorageFormat,
    pub picture: Option<Picture>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spec {
    Plain,
    Int,
    Fixed(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Text(String),
    Value(Expr, Spec),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Dec(String),
    Real(String),
    Str(String),
    Bool(bool),
    Var(VarId),
    Index(VarId, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(RoutineId, Vec<Expr>),
    Builtin(Builtin, Vec<Expr>),
    Format(Vec<Part>),
    SelfRef(ClassId),
    Caught(ClassId),
    Nil,
    Field(Box<Expr>, VarId),
    Elem(Box<Expr>, Box<Expr>),
    NewArray {
        elem: Type,
        len: Box<Expr>,
    },
    New {
        class: ClassId,
        ctor: Option<RoutineId>,
        args: Vec<Expr>,
    },
    Method {
        object: Box<Expr>,
        routine: RoutineId,
        args: Vec<Expr>,
    },
    Super {
        routine: RoutineId,
        args: Vec<Expr>,
    },
    NewCollection(Box<Collection>, Vec<Expr>),
}

fn literal_scale(text: &str) -> u32 {
    text.split_once('.')
        .map(|(_, fraction)| fraction.len() as u32)
        .unwrap_or(0)
}

fn rtl_type(op: Rtl, args: &[Expr], program: &Program) -> Type {
    match op {
        Rtl::Slice
        | Rtl::Delete
        | Rtl::Insert
        | Rtl::SetLength
        | Rtl::StringOfChar
        | Rtl::ReplaceAll
        | Rtl::ReplaceFirst
        | Rtl::IntToHex
        | Rtl::NewGuid => Type::Str,
        Rtl::PosEx | Rtl::StrToIntDef => Type::Int,
        Rtl::StrToFloatDef
        | Rtl::Sin
        | Rtl::Cos
        | Rtl::ArcTan
        | Rtl::Ln
        | Rtl::Exp
        | Rtl::Power
        | Rtl::Now => Type::Float,
        Rtl::IfThen => args
            .get(1)
            .map(|arg| arg.ty(program))
            .unwrap_or(Type::Unknown),
    }
}

fn join_numeric(left: Type, right: Type) -> Type {
    match (left, right) {
        (Type::Decimal(a), Type::Decimal(b)) => Type::Decimal(a.max(b)),
        (Type::Decimal(a), _) | (_, Type::Decimal(a)) => Type::Decimal(a),
        (Type::Float, _) | (_, Type::Float) => Type::Float,
        (Type::Long, _) | (_, Type::Long) => Type::Long,
        (Type::Int, _) | (_, Type::Int) => Type::Int,
        _ => Type::Unknown,
    }
}

impl Expr {
    pub fn binary(op: BinOp, left: Expr, right: Expr) -> Expr {
        Expr::Binary(op, Box::new(left), Box::new(right))
    }

    pub fn negated(inner: Expr) -> Expr {
        Expr::Unary(UnOp::Not, Box::new(inner))
    }

    pub fn is_literal(&self) -> bool {
        matches!(
            self,
            Self::Int(_) | Self::Dec(_) | Self::Real(_) | Self::Str(_) | Self::Bool(_)
        )
    }

    pub fn ty(&self, program: &Program) -> Type {
        match self {
            Self::Int(value) => {
                if i32::try_from(*value).is_ok() {
                    Type::Int
                } else {
                    Type::Long
                }
            }
            Self::Dec(text) => Type::Decimal(literal_scale(text)),
            Self::Real(_) => Type::Float,
            Self::Str(_) | Self::Format(_) => Type::Str,
            Self::Bool(_) => Type::Bool,
            Self::Var(id) => program.var(*id).ty.clone(),
            Self::Index(id, _) => program.var(*id).ty.element().clone(),
            Self::SelfRef(class) | Self::Caught(class) | Self::New { class, .. } => {
                Type::Object(*class)
            }
            Self::Nil => Type::Unknown,
            Self::Field(_, field) => program.var(*field).ty.clone(),
            Self::Elem(array, _) => match array.ty(program) {
                Type::Dynamic(inner) => *inner,
                _ => Type::Unknown,
            },
            Self::NewArray { elem, .. } => Type::Dynamic(Box::new(elem.clone())),
            Self::NewCollection(collection, _) => Type::Collection(collection.clone()),
            Self::Method { routine, .. } | Self::Super { routine, .. } => program
                .routine(*routine)
                .returns
                .clone()
                .unwrap_or(Type::Unknown),
            Self::Unary(UnOp::Not, _) => Type::Bool,
            Self::Unary(UnOp::Neg | UnOp::BitNot, inner) => inner.ty(program),
            Self::Binary(op, left, right) => {
                if op.is_comparison() || op.is_logical() {
                    return Type::Bool;
                }
                let lt = left.ty(program);
                let rt = right.ty(program);
                match op {
                    BinOp::Add if lt == Type::Str || rt == Type::Str => Type::Str,
                    BinOp::Add | BinOp::Sub | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
                        join_numeric(lt, rt)
                    }
                    BinOp::Shl | BinOp::Shr => lt,
                    BinOp::Mul => match (&lt, &rt) {
                        (Type::Decimal(_), _) | (_, Type::Decimal(_)) => {
                            Type::Decimal((lt.scale() + rt.scale()).min(UNBOUNDED_SCALE))
                        }
                        _ => join_numeric(lt, rt),
                    },
                    BinOp::Div => {
                        if matches!(lt, Type::Decimal(_)) || matches!(rt, Type::Decimal(_)) {
                            Type::Decimal(UNBOUNDED_SCALE)
                        } else if lt == Type::Float || rt == Type::Float {
                            Type::Float
                        } else if program.source == SourceLanguage::Cobol {
                            Type::Decimal(UNBOUNDED_SCALE)
                        } else {
                            Type::Float
                        }
                    }
                    BinOp::Pow => {
                        if matches!(lt, Type::Decimal(_)) {
                            Type::Decimal(UNBOUNDED_SCALE)
                        } else {
                            Type::Float
                        }
                    }
                    BinOp::IntDiv | BinOp::Mod => {
                        let joined = join_numeric(lt, rt);
                        if joined.is_integral() || op == &BinOp::Mod {
                            joined
                        } else {
                            Type::Int
                        }
                    }
                    _ => Type::Unknown,
                }
            }
            Self::Call(id, _) => program
                .routine(*id)
                .returns
                .clone()
                .unwrap_or(Type::Unknown),
            Self::Builtin(builtin, args) => match builtin {
                Builtin::ToStr
                | Builtin::Fixed(_)
                | Builtin::Upper
                | Builtin::Lower
                | Builtin::Trim
                | Builtin::Substr
                | Builtin::Picture(_)
                | Builtin::Pad(_)
                | Builtin::TrimStart
                | Builtin::TrimEnd
                | Builtin::Reverse
                | Builtin::Char
                | Builtin::CurrentDate
                | Builtin::ReadLine
                | Builtin::FileOpen(..)
                | Builtin::FileClose
                | Builtin::FileRead
                | Builtin::FileRecord
                | Builtin::FileWrite
                | Builtin::RecordSlice
                | Builtin::RecordDigits(_)
                | Builtin::StorageDisplay
                | Builtin::GroupOverpunch(_)
                | Builtin::GroupRaw => Type::Str,
                Builtin::GroupCompare => Type::Int,
                Builtin::Rtl(op) => rtl_type(*op, args, program),
                Builtin::Collection(op) => super::colecciones::result_type(*op, args, program),
                Builtin::RecordNum(picture) => Type::Decimal(picture.scale),
                Builtin::StorageNumeric => Type::Bool,
                Builtin::Ord | Builtin::Floor => Type::Int,
                Builtin::Max | Builtin::Min => args
                    .iter()
                    .map(|arg| arg.ty(program))
                    .reduce(join_numeric)
                    .unwrap_or(Type::Unknown),
                Builtin::ToInt
                | Builtin::Length
                | Builtin::ArrayLength
                | Builtin::Pos
                | Builtin::Round
                | Builtin::Trunc
                | Builtin::TestNumVal => Type::Int,
                Builtin::NumVal => Type::Decimal(UNBOUNDED_SCALE),
                Builtin::ToFloat | Builtin::Sqrt => Type::Float,
                Builtin::IsNumeric => Type::Bool,
                Builtin::Abs => args
                    .first()
                    .map(|arg| arg.ty(program))
                    .unwrap_or(Type::Unknown),
            },
        }
    }

    pub fn walk<'a>(&'a self, visit: &mut dyn FnMut(&'a Expr)) {
        visit(self);
        match self {
            Self::Index(_, inner) | Self::Unary(_, inner) | Self::Field(inner, _) => {
                inner.walk(visit)
            }
            Self::NewArray { len, .. } => len.walk(visit),
            Self::Binary(_, left, right) | Self::Elem(left, right) => {
                left.walk(visit);
                right.walk(visit);
            }
            Self::Call(_, args)
            | Self::Builtin(_, args)
            | Self::New { args, .. }
            | Self::NewCollection(_, args)
            | Self::Super { args, .. } => {
                for arg in args {
                    arg.walk(visit);
                }
            }
            Self::Method { object, args, .. } => {
                object.walk(visit);
                for arg in args {
                    arg.walk(visit);
                }
            }
            Self::Format(parts) => {
                for part in parts {
                    if let Part::Value(expr, _) = part {
                        expr.walk(visit);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn mentions(&self, var: VarId) -> bool {
        let mut found = false;
        self.walk(&mut |expr| {
            if matches!(expr, Expr::Var(id) | Expr::Index(id, _) if *id == var) {
                found = true;
            }
        });
        found
    }
}

pub fn negate(expr: Expr) -> Expr {
    match expr {
        Expr::Binary(op, left, right) if op.is_comparison() => match op.inverse() {
            Some(inverse) => Expr::Binary(inverse, left, right),
            None => Expr::negated(Expr::Binary(op, left, right)),
        },
        Expr::Unary(UnOp::Not, inner) => *inner,
        Expr::Bool(value) => Expr::Bool(!value),
        other => Expr::negated(other),
    }
}

impl Stmt {
    pub fn children(&self) -> Vec<&Vec<Stmt>> {
        match self {
            Self::If {
                then_body,
                else_body,
                ..
            } => vec![then_body, else_body],
            Self::Switch { arms, default, .. } => {
                let mut out: Vec<&Vec<Stmt>> = arms.iter().map(|arm| &arm.body).collect();
                if let Some(default) = default {
                    out.push(default);
                }
                out
            }
            Self::While { body, .. }
            | Self::DoUntil { body, .. }
            | Self::For { body, .. }
            | Self::Times { body, .. } => vec![body],
            Self::TryExcept { body, handlers } => {
                let mut out = vec![body];
                out.extend(handlers.iter().map(|handler| &handler.body));
                out
            }
            Self::TryFinally { body, finally } => vec![body, finally],
            _ => Vec::new(),
        }
    }

    pub fn children_mut(&mut self) -> Vec<&mut Vec<Stmt>> {
        match self {
            Self::If {
                then_body,
                else_body,
                ..
            } => vec![then_body, else_body],
            Self::Switch { arms, default, .. } => {
                let mut out: Vec<&mut Vec<Stmt>> =
                    arms.iter_mut().map(|arm| &mut arm.body).collect();
                if let Some(default) = default {
                    out.push(default);
                }
                out
            }
            Self::While { body, .. }
            | Self::DoUntil { body, .. }
            | Self::For { body, .. }
            | Self::Times { body, .. } => vec![body],
            Self::TryExcept { body, handlers } => {
                let mut out = vec![body];
                out.extend(handlers.iter_mut().map(|handler| &mut handler.body));
                out
            }
            Self::TryFinally { body, finally } => vec![body, finally],
            _ => Vec::new(),
        }
    }

    pub fn exprs(&self) -> Vec<&Expr> {
        match self {
            Self::Assign { place, value, .. } => {
                let mut out = vec![value];
                if let Some(index) = &place.index {
                    out.push(index);
                }
                out
            }
            Self::SetField { object, value, .. } => vec![object, value],
            Self::SetElem {
                array,
                index,
                value,
                ..
            } => vec![array, index, value],
            Self::CallMethod { object, args, .. } => {
                let mut out = vec![object];
                out.extend(args.iter());
                out
            }
            Self::CallSuper { args, .. } => args.iter().collect(),
            Self::Log { parts, .. } => parts.iter().collect(),
            Self::If { cond, .. } | Self::While { cond, .. } => vec![cond],
            Self::DoUntil { until, .. } => vec![until],
            Self::Switch { subject, arms, .. } => {
                let mut out: Vec<&Expr> = subject.iter().collect();
                for arm in arms {
                    for label in &arm.labels {
                        match label {
                            Label::Value(value) | Label::Cond(value) => out.push(value),
                            Label::Range(low, high) => {
                                out.push(low);
                                out.push(high);
                            }
                        }
                    }
                }
                out
            }
            Self::For { from, to, .. } => vec![from, to],
            Self::Times { count, .. } => vec![count],
            Self::Call { args, .. } => args.iter().collect(),
            Self::Return(Some(value)) | Self::Raise(value) | Self::Eval(value) => vec![value],
            Self::Sql(sql) => {
                let mut out: Vec<&Expr> = sql.params.iter().collect();
                for place in sql.places() {
                    if let Some(index) = &place.index {
                        out.push(index);
                    }
                }
                out
            }
            _ => Vec::new(),
        }
    }
}

pub fn walk_stmts<'a>(stmts: &'a [Stmt], visit: &mut dyn FnMut(&'a Stmt)) {
    for stmt in stmts {
        visit(stmt);
        for child in stmt.children() {
            walk_stmts(child, visit);
        }
    }
}

pub fn count_var_uses(stmts: &[Stmt], var: VarId) -> usize {
    let mut count = 0;
    walk_stmts(stmts, &mut |stmt| {
        if let Stmt::Assign { place, .. } = stmt
            && place.var == var
        {
            count += 1;
        }
        if let Stmt::For { var: loop_var, .. } = stmt
            && *loop_var == var
        {
            count += 1;
        }
        if let Stmt::Sql(sql) = stmt {
            count += sql.places().iter().filter(|place| place.var == var).count();
        }
        for expr in stmt.exprs() {
            expr.walk(&mut |inner| {
                if matches!(inner, Expr::Var(id) | Expr::Index(id, _) if *id == var) {
                    count += 1;
                }
            });
        }
    });
    count
}
