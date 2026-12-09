#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Delphi,
    ObjFpc,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeRef {
    Named(String),
    Generic(String, Vec<TypeRef>),
    Array {
        low: Expr,
        high: Expr,
        elem: Box<TypeRef>,
    },
    Dynamic(Box<TypeRef>),
    Pointer(Box<TypeRef>),
    Text,
    Unsupported(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vis {
    Private,
    Protected,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutineKind {
    Procedure,
    Function,
    Constructor,
    Destructor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDecl {
    pub names: Vec<String>,
    pub ty: TypeRef,
    pub vis: Vis,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodDecl {
    pub name: String,
    pub kind: RoutineKind,
    pub params: Vec<Param>,
    pub returns: Option<TypeRef>,
    pub is_virtual: bool,
    pub is_override: bool,
    pub is_abstract: bool,
    pub is_overload: bool,
    pub class_method: bool,
    pub generic: bool,
    pub vis: Vis,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropDecl {
    pub name: String,
    pub ty: Option<TypeRef>,
    pub read: Option<String>,
    pub write: Option<String>,
    pub indexed: bool,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Member {
    Field(FieldDecl),
    Method(MethodDecl),
    Property(PropDecl),
    ClassVar(FieldDecl),
    ClassProperty(PropDecl),
    Nested(Vec<Decl>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassDef {
    pub base: Option<String>,
    pub interfaces: Vec<String>,
    pub members: Vec<Member>,
    pub interface: bool,
    pub record: bool,
    pub params: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeDef {
    Alias(TypeRef),
    Enum(Vec<(String, Option<Expr>)>),
    Structured(String),
    Class(ClassDef),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decl {
    Var {
        names: Vec<String>,
        ty: TypeRef,
        init: Option<Expr>,
        line: usize,
        text: String,
    },
    Const {
        name: String,
        ty: Option<TypeRef>,
        value: Expr,
        line: usize,
        text: String,
    },
    Type {
        name: String,
        def: TypeDef,
        line: usize,
        text: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamMode {
    Value,
    Const,
    Var,
    Out,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub names: Vec<String>,
    pub ty: Option<TypeRef>,
    pub mode: ParamMode,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    Block(Vec<Stmt>),
    Asm(String),
    Forward,
    External,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Routine {
    pub name: String,
    pub owner: Option<String>,
    pub kind: RoutineKind,
    pub class_method: bool,
    pub qualified: bool,
    pub generic: Vec<String>,
    pub function: bool,
    pub params: Vec<Param>,
    pub returns: Option<TypeRef>,
    pub decls: Vec<Decl>,
    pub nested: Vec<Routine>,
    pub body: Body,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    IntDiv,
    Mod,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    Is,
    As,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Plus,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SetItem {
    Value(Expr),
    Range(Expr, Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(String),
    Real(String),
    Str(String),
    Name(String),
    Call(Box<Expr>, Vec<Expr>),
    Index(Box<Expr>, Vec<Expr>),
    Field(Box<Expr>, String),
    Deref(Box<Expr>),
    AddrOf(Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Set(Vec<SetItem>),
    Width(Box<Expr>, Box<Expr>, Option<Box<Expr>>),
    Inherited(Option<Box<Expr>>),
    Todo(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum CaseLabel {
    Value(Expr),
    Range(Expr, Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CaseArm {
    pub labels: Vec<CaseLabel>,
    pub body: Box<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    pub var: Option<String>,
    pub class: String,
    pub body: Box<Stmt>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Except {
    pub handlers: Vec<Handler>,
    pub otherwise: Option<Vec<Stmt>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Empty,
    Assign {
        target: Expr,
        value: Expr,
    },
    Call(Expr),
    Compound(Vec<Stmt>),
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    For {
        var: String,
        from: Expr,
        to: Expr,
        down: bool,
        body: Box<Stmt>,
    },
    ForIn {
        var: String,
        collection: Expr,
        body: Box<Stmt>,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
    },
    Repeat {
        body: Vec<Stmt>,
        until: Expr,
    },
    Case {
        subject: Expr,
        arms: Vec<CaseArm>,
        default: Option<Vec<Stmt>>,
    },
    With(Box<Stmt>),
    Goto,
    Labeled(Box<Stmt>),
    Asm,
    Try {
        body: Vec<Stmt>,
        except: Option<Except>,
        finally: Option<Vec<Stmt>>,
    },
    Raise(Option<Expr>),
    Inherited(Option<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
    pub text: String,
}

impl Stmt {
    pub fn nested(&self) -> Vec<&Stmt> {
        match &self.kind {
            StmtKind::Compound(list) | StmtKind::Repeat { body: list, .. } => list.iter().collect(),
            StmtKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                let mut out = vec![then_branch.as_ref()];
                if let Some(else_branch) = else_branch {
                    out.push(else_branch);
                }
                out
            }
            StmtKind::For { body, .. }
            | StmtKind::ForIn { body, .. }
            | StmtKind::While { body, .. } => vec![body.as_ref()],
            StmtKind::Labeled(inner) | StmtKind::With(inner) => vec![inner.as_ref()],
            StmtKind::Case { arms, default, .. } => {
                let mut out: Vec<&Stmt> = arms.iter().map(|arm| arm.body.as_ref()).collect();
                if let Some(default) = default {
                    out.extend(default.iter());
                }
                out
            }
            StmtKind::Try {
                body,
                except,
                finally,
            } => {
                let mut out: Vec<&Stmt> = body.iter().collect();
                if let Some(except) = except {
                    out.extend(except.handlers.iter().map(|handler| handler.body.as_ref()));
                    if let Some(otherwise) = &except.otherwise {
                        out.extend(otherwise.iter());
                    }
                }
                if let Some(finally) = finally {
                    out.extend(finally.iter());
                }
                out
            }
            _ => Vec::new(),
        }
    }

    pub fn count(&self) -> u64 {
        let own = match self.kind {
            StmtKind::Empty | StmtKind::Compound(_) | StmtKind::Labeled(_) => 0,
            _ => 1,
        };
        own + self.nested().iter().map(|stmt| stmt.count()).sum::<u64>()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub mode: Mode,
    pub name: Option<String>,
    pub uses: Vec<(String, usize)>,
    pub implementation_uses: Vec<(String, usize)>,
    pub header_line: usize,
    pub unit: bool,
    pub decls: Vec<Decl>,
    pub interface_decls: usize,
    pub routines: Vec<Routine>,
    pub interface: Vec<String>,
    pub public_types: Vec<String>,
    pub public_values: Vec<String>,
    pub body: Option<Vec<Stmt>>,
    pub initialization: Option<Vec<Stmt>>,
    pub notes: Vec<(usize, String)>,
}
