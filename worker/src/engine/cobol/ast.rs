#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fig {
    Zero,
    Space,
    HighValue,
    LowValue,
    Quote,
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Num(String),
    Str(String),
    Hex(String),
    Fig(Fig),
    All(String),
    AllHex(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    File,
    Working,
    Local,
    Linkage,
    Other,
}

#[derive(Debug, Clone, Copy)]
pub struct Sign {
    pub leading: bool,
    pub separate: bool,
}

#[derive(Debug, Clone)]
pub struct DataItem {
    pub level: u32,
    pub name: Option<String>,
    pub picture: Option<String>,
    pub usage: Option<String>,
    pub sign: Option<Sign>,
    pub synchronized: bool,
    pub value: Option<Literal>,
    pub conditions: Vec<(Literal, Option<Literal>)>,
    pub occurs: Option<u32>,
    pub depending: bool,
    pub indexes: Vec<String>,
    pub redefines: Option<String>,
    pub renames: bool,
    pub constant: bool,
    pub section: Section,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueKind {
    Copy,
    FileDescription,
    ExecSql,
    Screen,
    Declaratives,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Issue {
    pub kind: IssueKind,
    pub line: usize,
    pub text: String,
}

pub type Bounds = Box<(Expr, Option<Expr>)>;

#[derive(Debug, Clone, PartialEq)]
pub struct Ref {
    pub name: String,
    pub qualifiers: Vec<String>,
    pub subscripts: Vec<Expr>,
    pub refmod: bool,
    pub slice: Option<Bounds>,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassTest {
    Positive,
    Negative,
    Zero,
    Numeric,
    Alphabetic,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Lit(Literal),
    Ref(Ref),
    Func(String, Vec<Expr>),
    Slice(Box<Expr>, Bounds),
    Neg(Box<Expr>),
    Arith(ArithOp, Box<Expr>, Box<Expr>),
    Rel(RelOp, Box<Expr>, Box<Expr>),
    Class(ClassTest, Box<Expr>, bool),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub operand: Expr,
    pub rounded: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Handlers {
    pub on_error: Option<Vec<Stmt>>,
    pub not_on_error: Option<Vec<Stmt>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Varying {
    pub var: Ref,
    pub from: Expr,
    pub by: Expr,
    pub until: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Loop {
    Once,
    Times(Expr),
    Until(Expr),
    Varying(Vec<Varying>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Subject {
    True,
    False,
    Value(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Any,
    True,
    False,
    Value {
        value: Expr,
        thru: Option<Expr>,
        negated: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct When {
    pub objects: Vec<Vec<Object>>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivideMode {
    Into,
    By,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitKind {
    Plain,
    Paragraph,
    Section,
    Program,
    Perform,
    Cycle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetMode {
    To,
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Move {
        from: Expr,
        to: Vec<Ref>,
        corresponding: bool,
    },
    Accept(Ref),
    Display {
        items: Vec<Expr>,
        newline: bool,
    },
    DisplayScreen,
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    Compute {
        targets: Vec<Target>,
        value: Expr,
        handlers: Handlers,
    },
    Add {
        values: Vec<Expr>,
        to: Vec<Target>,
        giving: Vec<Target>,
        handlers: Handlers,
    },
    Subtract {
        values: Vec<Expr>,
        from: Vec<Target>,
        giving: Vec<Target>,
        handlers: Handlers,
    },
    Multiply {
        value: Expr,
        by: Vec<Target>,
        giving: Vec<Target>,
        handlers: Handlers,
    },
    Divide {
        value: Expr,
        mode: DivideMode,
        other: Vec<Target>,
        giving: Vec<Target>,
        remainder: Option<Ref>,
        handlers: Handlers,
    },
    Perform {
        target: Option<(String, Option<String>)>,
        looping: Loop,
        test_after: bool,
        body: Option<Vec<Stmt>>,
    },
    Evaluate {
        subjects: Vec<Subject>,
        whens: Vec<When>,
        other: Option<Vec<Stmt>>,
    },
    Stop,
    Exit(ExitKind),
    Continue,
    GoTo {
        targets: Vec<GoToTarget>,
        depending: bool,
    },
    Set {
        targets: Vec<Ref>,
        mode: SetMode,
        value: Expr,
    },
    Initialize(Vec<Ref>),
    Exec,
    Copy,
    FileIo(String),
    Open(Vec<(OpenMode, Vec<String>)>),
    Close(Vec<String>),
    Read(Read),
    Write(Write),
    Call(Call),
    StringInto(StringInto),
    Unstring(Unstring),
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GoToTarget {
    pub name: String,
    pub section: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    Input,
    Output,
    Extend,
    InputOutput,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    pub file: String,
    pub into: Option<Ref>,
    pub at_end: Option<Vec<Stmt>>,
    pub not_at_end: Option<Vec<Stmt>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Advance {
    Lines(Expr),
    Page,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Write {
    pub record: String,
    pub from: Option<Expr>,
    pub advancing: Option<(bool, Advance)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Assign {
    Literal(String),
    Name(String),
    Device(String),
}

#[derive(Debug, Clone)]
pub struct FileSelect {
    pub name: String,
    pub optional: bool,
    pub assign: Option<Assign>,
    pub organization: Option<String>,
    pub access: Option<String>,
    pub status: Option<String>,
    pub ignored: Vec<String>,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct FileDesc {
    pub name: String,
    pub records: Vec<String>,
    pub recording_mode: Option<String>,
    pub record_size: Option<RecordSize>,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone, Copy)]
pub enum RecordSize {
    Fixed(u32),
    Varying,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Delimiter {
    Size,
    Value(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StringInto {
    pub parts: Vec<(Expr, Delimiter)>,
    pub into: Ref,
    pub pointer: Option<Ref>,
    pub handlers: Handlers,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unstring {
    pub source: Ref,
    pub delimiters: Vec<Expr>,
    pub all: bool,
    pub into: Vec<Ref>,
    pub extra: Option<String>,
    pub handlers: Handlers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Passing {
    Reference,
    Content,
    Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CallArg {
    Name {
        name: String,
        passing: Passing,
        subscripted: bool,
    },
    Literal(Passing),
    Omitted,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub program: Option<String>,
    pub dynamic: Option<String>,
    pub args: Vec<CallArg>,
    pub returning: bool,
    pub handlers: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Unit {
    pub name: String,
    pub section: bool,
    pub line: usize,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub program_id: Option<String>,
    pub using: Vec<String>,
    pub has_data_division: bool,
    pub items: Vec<DataItem>,
    pub issues: Vec<Issue>,
    pub selects: Vec<FileSelect>,
    pub files: Vec<FileDesc>,
    pub leading: Vec<Stmt>,
    pub units: Vec<Unit>,
}

impl Stmt {
    pub fn nested(&self) -> Vec<&Vec<Stmt>> {
        let mut out = Vec::new();
        match &self.kind {
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                out.push(then_body);
                if let Some(else_body) = else_body {
                    out.push(else_body);
                }
            }
            StmtKind::Perform {
                body: Some(body), ..
            } => out.push(body),
            StmtKind::Evaluate { whens, other, .. } => {
                for when in whens {
                    out.push(&when.body);
                }
                if let Some(other) = other {
                    out.push(other);
                }
            }
            StmtKind::Read(read) => {
                if let Some(body) = &read.at_end {
                    out.push(body);
                }
                if let Some(body) = &read.not_at_end {
                    out.push(body);
                }
            }
            StmtKind::Compute { handlers, .. }
            | StmtKind::Add { handlers, .. }
            | StmtKind::Subtract { handlers, .. }
            | StmtKind::Multiply { handlers, .. }
            | StmtKind::Divide { handlers, .. }
            | StmtKind::StringInto(StringInto { handlers, .. })
            | StmtKind::Unstring(Unstring { handlers, .. }) => {
                if let Some(body) = &handlers.on_error {
                    out.push(body);
                }
                if let Some(body) = &handlers.not_on_error {
                    out.push(body);
                }
            }
            _ => {}
        }
        out
    }

    pub fn count(&self) -> u64 {
        1 + self
            .nested()
            .iter()
            .flat_map(|body| body.iter())
            .map(Stmt::count)
            .sum::<u64>()
    }
}
