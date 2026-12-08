use std::collections::HashSet;

use super::ast::{
    Advance, ArithOp, Assign, Bounds, Call, CallArg, ClassTest, DataItem, Delimiter, DivideMode,
    ExitKind, Expr, Fig, FileDesc, FileSelect, GoToTarget, Handlers, Issue, IssueKind, Literal,
    Loop, Object, OpenMode, Passing, Program, Read, RecordSize, Ref, RelOp, Section, SetMode, Sign,
    Stmt, StmtKind, StringInto, Subject, Target, Unit, Unstring, Varying, When, Write,
};
use super::lexer::{Kind, Token};
use crate::engine::{Budget, EngineError, MAX_DEPTH, MAX_TERMS};

const VERBS: &[&str] = &[
    "ACCEPT",
    "ADD",
    "ALTER",
    "CALL",
    "CANCEL",
    "CLOSE",
    "COMPUTE",
    "CONTINUE",
    "COPY",
    "DELETE",
    "DISPLAY",
    "DIVIDE",
    "ENTRY",
    "EVALUATE",
    "EXIT",
    "GO",
    "GOBACK",
    "IF",
    "INITIALIZE",
    "INSPECT",
    "INVOKE",
    "MERGE",
    "MOVE",
    "MULTIPLY",
    "NEXT",
    "OPEN",
    "PERFORM",
    "READ",
    "RELEASE",
    "RETURN",
    "REWRITE",
    "SEARCH",
    "SET",
    "SORT",
    "START",
    "STOP",
    "STRING",
    "SUBTRACT",
    "UNSTRING",
    "WRITE",
    "EXEC",
    "EXECUTE",
];

const FILE_VERBS: &[&str] = &[
    "OPEN", "CLOSE", "READ", "WRITE", "REWRITE", "DELETE", "START",
];

const KEYWORDS: &[&str] = &[
    "TO",
    "FROM",
    "BY",
    "GIVING",
    "ROUNDED",
    "ELSE",
    "WHEN",
    "THEN",
    "NOT",
    "AND",
    "OR",
    "UNTIL",
    "VARYING",
    "TIMES",
    "THRU",
    "THROUGH",
    "OTHER",
    "ALSO",
    "UPON",
    "WITH",
    "ON",
    "SIZE",
    "ERROR",
    "END",
    "AT",
    "INTO",
    "REMAINDER",
    "OF",
    "IN",
    "IS",
    "ARE",
    "TEST",
    "BEFORE",
    "AFTER",
    "CORRESPONDING",
    "CORR",
    "ADVANCING",
    "NO",
    "GREATER",
    "LESS",
    "EQUAL",
    "EQUALS",
    "THAN",
    "TRUE",
    "FALSE",
    "ANY",
    "SECTION",
    "DIVISION",
    "USING",
    "RETURNING",
    "FUNCTION",
    "ALL",
    "UP",
    "DOWN",
    "FOREVER",
    "POSITIVE",
    "NEGATIVE",
    "NUMERIC",
    "ALPHABETIC",
    "ALPHABETIC-UPPER",
    "ALPHABETIC-LOWER",
    "REPLACING",
    "PROGRAM",
    "RUN",
    "SENTENCE",
    "INVALID",
    "KEY",
    "EXCEPTION",
    "OVERFLOW",
    "DEPENDING",
];

fn text_literal(token: Token) -> Literal {
    if token.raw.starts_with(['X', 'x'])
        && token
            .raw
            .get(2..token.raw.len().saturating_sub(1))
            .is_some_and(|body| {
                body.chars()
                    .filter(|ch| !ch.is_whitespace())
                    .count()
                    .is_multiple_of(2)
                    && body
                        .chars()
                        .all(|ch| ch.is_whitespace() || ch.is_ascii_hexdigit())
            })
    {
        Literal::Hex(token.text)
    } else {
        Literal::Str(token.text)
    }
}

fn figurative(word: &str) -> Option<Fig> {
    Some(match word {
        "ZERO" | "ZEROS" | "ZEROES" => Fig::Zero,
        "SPACE" | "SPACES" => Fig::Space,
        "HIGH-VALUE" | "HIGH-VALUES" => Fig::HighValue,
        "LOW-VALUE" | "LOW-VALUES" => Fig::LowValue,
        "QUOTE" | "QUOTES" => Fig::Quote,
        "NULL" | "NULLS" => Fig::Null,
        _ => return None,
    })
}

pub fn is_verb(word: &str) -> bool {
    VERBS.contains(&word)
}

const SCOPE_TERMINATORS: &[&str] = &[
    "END-ACCEPT",
    "END-ADD",
    "END-CALL",
    "END-COMPUTE",
    "END-DELETE",
    "END-DISPLAY",
    "END-DIVIDE",
    "END-EVALUATE",
    "END-EXEC",
    "END-IF",
    "END-INVOKE",
    "END-JSON",
    "END-MULTIPLY",
    "END-PERFORM",
    "END-READ",
    "END-RECEIVE",
    "END-RETURN",
    "END-REWRITE",
    "END-SEARCH",
    "END-START",
    "END-STRING",
    "END-SUBTRACT",
    "END-UNSTRING",
    "END-WRITE",
    "END-XML",
];

fn is_terminator(word: &str) -> bool {
    word == "ELSE" || word == "WHEN" || word == "END" || SCOPE_TERMINATORS.contains(&word)
}

fn is_reserved(word: &str) -> bool {
    is_verb(word) || KEYWORDS.contains(&word) || is_terminator(word) || figurative(word).is_some()
}

fn is_screen_clause(word: &str) -> bool {
    matches!(
        word,
        "LINE"
            | "COLUMN"
            | "COL"
            | "POSITION"
            | "POS"
            | "BACKGROUND-COLOR"
            | "BACKGROUND-COLOUR"
            | "FOREGROUND-COLOR"
            | "FOREGROUND-COLOUR"
            | "BELL"
            | "BEEP"
            | "BLANK"
            | "BLINK"
            | "ERASE"
            | "HIGHLIGHT"
            | "LOWLIGHT"
            | "OVERLINE"
            | "REVERSE-VIDEO"
            | "SCROLL"
            | "UNDERLINE"
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Start,
    Ident,
    Env,
    Data,
    Proc,
}

fn using_names(tokens: &[Token]) -> Vec<String> {
    let mut out = Vec::new();
    let mut active = false;
    for token in tokens {
        if token.is_word("USING") {
            active = true;
            continue;
        }
        if token.is_word("RETURNING") {
            break;
        }
        if !active || token.kind != Kind::Word {
            continue;
        }
        if matches!(
            token.text.as_str(),
            "BY" | "REFERENCE" | "CONTENT" | "VALUE" | "ADDRESS" | "OF" | "OPTIONAL"
        ) {
            continue;
        }
        out.push(token.text.clone());
    }
    out
}

fn call_info(tokens: &[Token]) -> Call {
    let mut call = Call {
        program: None,
        dynamic: None,
        args: Vec::new(),
        returning: false,
        handlers: false,
    };
    let mut index = 1;
    match tokens.get(index) {
        Some(token) if token.kind == Kind::Str => {
            call.program = Some(token.text.trim().to_ascii_uppercase());
            index += 1;
        }
        Some(token) if token.kind == Kind::Word && !is_reserved(&token.text) => {
            call.dynamic = Some(token.text.clone());
            index += 1;
        }
        _ => {}
    }
    let mut passing = Passing::Reference;
    let mut using = false;
    let mut depth = 0usize;
    while let Some(token) = tokens.get(index) {
        index += 1;
        match token.kind {
            Kind::LParen => {
                depth += 1;
                if let Some(CallArg::Name { subscripted, .. }) = call.args.last_mut() {
                    *subscripted = true;
                }
                continue;
            }
            Kind::RParen => {
                depth = depth.saturating_sub(1);
                continue;
            }
            _ if depth > 0 => continue,
            _ => {}
        }
        if token.kind == Kind::Word {
            match token.text.as_str() {
                "USING" => {
                    using = true;
                    continue;
                }
                "BY" => continue,
                "REFERENCE" => {
                    passing = Passing::Reference;
                    continue;
                }
                "CONTENT" => {
                    passing = Passing::Content;
                    continue;
                }
                "VALUE" => {
                    passing = Passing::Value;
                    continue;
                }
                "ADDRESS" | "OF" | "LENGTH" => continue,
                "OMITTED" if using => {
                    call.args.push(CallArg::Omitted);
                    continue;
                }
                "RETURNING" | "GIVING" => {
                    call.returning = true;
                    break;
                }
                "ON" | "EXCEPTION" | "OVERFLOW" | "NOT" | "END-CALL" => {
                    if token.text != "END-CALL" {
                        call.handlers = true;
                    }
                    break;
                }
                _ => {}
            }
        }
        if !using {
            continue;
        }
        match token.kind {
            Kind::Word if figurative(&token.text).is_some() => {
                call.args.push(CallArg::Literal(passing))
            }
            Kind::Word if !is_reserved(&token.text) => call.args.push(CallArg::Name {
                name: token.text.clone(),
                passing,
                subscripted: false,
            }),
            Kind::Str | Kind::Num => call.args.push(CallArg::Literal(passing)),
            _ => {}
        }
    }
    call
}

pub struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    budget: &'a Budget,
    depth: usize,
    conditions: HashSet<String>,
    arrays: HashSet<String>,
    data_names: HashSet<String>,
    screen_names: HashSet<String>,
    paragraphs: HashSet<String>,
    last_rel: Option<(Expr, RelOp, bool)>,
}

pub fn parse(tokens: &[Token], budget: &Budget) -> Result<Program, EngineError> {
    let mut parser = Parser {
        toks: tokens,
        pos: 0,
        budget,
        depth: 0,
        conditions: HashSet::new(),
        arrays: HashSet::new(),
        data_names: HashSet::new(),
        screen_names: HashSet::new(),
        paragraphs: HashSet::new(),
        last_rel: None,
    };
    parser.program()
}

type Res<T> = Result<T, EngineError>;

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.toks.get(self.pos)
    }

    fn peek_at(&self, offset: usize) -> Option<&'a Token> {
        self.toks.get(self.pos + offset)
    }

    fn at_word(&self, word: &str) -> bool {
        self.peek().is_some_and(|token| token.is_word(word))
    }

    fn at_kind(&self, kind: Kind) -> bool {
        self.peek().is_some_and(|token| token.kind == kind)
    }

    fn eat_word(&mut self, word: &str) -> bool {
        if self.at_word(word) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.toks.len()
    }

    fn error(&self, message: impl Into<String>) -> EngineError {
        let token = self.peek().or_else(|| self.toks.last());
        let (line, col) = token.map(|t| (t.line, t.col)).unwrap_or((1, 1));
        EngineError::syntax(line, col, message)
    }

    fn describe(&self) -> String {
        match self.peek() {
            Some(token) => format!("'{}'", token.raw.chars().take(30).collect::<String>()),
            None => "el fin del código".to_string(),
        }
    }

    fn enter(&mut self) -> Res<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            let token = self.peek().or_else(|| self.toks.last());
            let (line, column) = token.map(|t| (t.line, t.col)).unwrap_or((1, 1));
            return Err(EngineError::TooDeep { line, column });
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn text(&self, start: usize) -> String {
        let mut out = String::new();
        for token in &self.toks[start..self.pos.min(self.toks.len())] {
            if !out.is_empty() && token.kind != Kind::Period {
                out.push(' ');
            }
            out.push_str(&token.raw);
        }
        out
    }

    fn is_identifier(&self, token: &Token) -> bool {
        token.kind == Kind::Word && !is_reserved(&token.text)
    }

    fn at_identifier(&self) -> bool {
        self.peek().is_some_and(|token| self.is_identifier(token))
    }

    fn skip_through_period(&mut self) {
        while let Some(token) = self.peek() {
            self.pos += 1;
            if token.kind == Kind::Period {
                break;
            }
        }
    }

    fn skip_to_period(&mut self) {
        while let Some(token) = self.peek() {
            if token.kind == Kind::Period {
                break;
            }
            self.pos += 1;
        }
    }

    fn division(&self) -> Option<String> {
        let token = self.peek()?;
        let next = self.peek_at(1)?;
        (token.kind == Kind::Word
            && matches!(
                token.text.as_str(),
                "IDENTIFICATION" | "ID" | "ENVIRONMENT" | "DATA" | "PROCEDURE"
            )
            && next.is_word("DIVISION"))
        .then(|| token.text.clone())
    }

    fn next_division(&self) -> Option<usize> {
        (self.pos..self.toks.len().saturating_sub(1)).find(|&index| {
            let token = &self.toks[index];
            token.kind == Kind::Word
                && matches!(
                    token.text.as_str(),
                    "IDENTIFICATION" | "ID" | "ENVIRONMENT" | "DATA" | "PROCEDURE"
                )
                && self.toks[index + 1].is_word("DIVISION")
        })
    }

    fn program(&mut self) -> Res<Program> {
        let mut program = Program::default();
        let mut mode = Mode::Start;
        let mut section = Section::Working;
        while !self.eof() {
            self.budget.tick()?;
            if let Some(division) = self.division() {
                self.pos += 2;
                mode = match division.as_str() {
                    "IDENTIFICATION" | "ID" => Mode::Ident,
                    "ENVIRONMENT" => Mode::Env,
                    "DATA" => {
                        program.has_data_division = true;
                        Mode::Data
                    }
                    _ => {
                        let start = self.pos;
                        self.skip_to_period();
                        program.using = using_names(&self.toks[start..self.pos]);
                        Mode::Proc
                    }
                };
                if self.at_kind(Kind::Period) {
                    self.pos += 1;
                }
                continue;
            }
            match mode {
                Mode::Start => {
                    let data_start = self.peek().is_some_and(|token| {
                        (token.kind == Kind::Num
                            && self.peek_at(1).is_some_and(|next| next.kind == Kind::Word))
                            || (matches!(
                                token.text.as_str(),
                                "WORKING-STORAGE" | "LOCAL-STORAGE" | "LINKAGE" | "FILE" | "SCREEN"
                            ) && self.peek_at(1).is_some_and(|next| next.is_word("SECTION")))
                    });
                    if data_start {
                        mode = Mode::Data;
                    } else if let Some(next) = self.next_division() {
                        let start = self.pos;
                        let line = self.toks[start].line;
                        self.pos = next;
                        program.issues.push(Issue {
                            kind: IssueKind::Unknown,
                            line,
                            text: self.text(start),
                        });
                    } else {
                        mode = Mode::Proc;
                    }
                }
                Mode::Ident => {
                    if self.eat_word("PROGRAM-ID") {
                        if self.at_kind(Kind::Period) {
                            self.pos += 1;
                        }
                        if let Some(token) = self.peek()
                            && matches!(token.kind, Kind::Word | Kind::Str)
                        {
                            program.program_id = Some(token.text.clone());
                        }
                        self.skip_through_period();
                    } else {
                        self.pos += 1;
                    }
                }
                Mode::Env => {
                    if self.at_word("SELECT") {
                        self.select(&mut program);
                    } else {
                        self.pos += 1;
                    }
                }
                Mode::Data => {
                    if self.data(&mut program, &mut section)? {
                        mode = Mode::Proc;
                    }
                }
                Mode::Proc => {
                    self.procedure(&mut program)?;
                    break;
                }
            }
        }
        Ok(program)
    }

    fn literal(&mut self) -> Option<Literal> {
        let token = self.peek()?.clone();
        match token.kind {
            Kind::Num => {
                self.pos += 1;
                Some(Literal::Num(token.text))
            }
            Kind::Str => {
                self.pos += 1;
                Some(text_literal(token))
            }
            Kind::Op if (token.text == "-" || token.text == "+") => {
                let next = self.peek_at(1)?.clone();
                if next.kind != Kind::Num {
                    return None;
                }
                self.pos += 2;
                let sign = if token.text == "-" { "-" } else { "" };
                Some(Literal::Num(format!("{sign}{}", next.text)))
            }
            Kind::Word => {
                if let Some(fig) = figurative(&token.text) {
                    self.pos += 1;
                    return Some(Literal::Fig(fig));
                }
                if token.text == "ALL" {
                    self.pos += 1;
                    let inner = self.literal()?;
                    return Some(match inner {
                        Literal::Str(text) | Literal::Num(text) => Literal::All(text),
                        Literal::Hex(text) => Literal::AllHex(text),
                        other => other,
                    });
                }
                None
            }
            _ => None,
        }
    }

    fn data(&mut self, program: &mut Program, section: &mut Section) -> Res<bool> {
        let Some(token) = self.peek().cloned() else {
            return Ok(false);
        };
        let start = self.pos;
        match token.kind {
            Kind::Period => {
                self.pos += 1;
            }
            Kind::Exec => {
                self.pos += 1;
                if self.at_kind(Kind::Period) {
                    self.pos += 1;
                }
                program.issues.push(Issue {
                    kind: IssueKind::ExecSql,
                    line: token.line,
                    text: token.raw.clone(),
                });
            }
            Kind::Num => {
                self.item(program, *section)?;
                if *section == Section::File
                    && let Some(item) = program.items.last()
                    && item.level == 1
                    && let Some(name) = &item.name
                    && let Some(file) = program.files.last_mut()
                {
                    file.records.push(name.clone());
                }
            }
            Kind::Word if self.peek_at(1).is_some_and(|next| next.is_word("SECTION")) => {
                *section = match token.text.as_str() {
                    "FILE" => Section::File,
                    "WORKING-STORAGE" => Section::Working,
                    "LOCAL-STORAGE" => Section::Local,
                    "LINKAGE" => Section::Linkage,
                    _ => Section::Other,
                };
                self.pos += 2;
                if self.at_kind(Kind::Period) {
                    self.pos += 1;
                }
                if token.is_word("SCREEN") {
                    program.issues.push(Issue {
                        kind: IssueKind::Screen,
                        line: token.line,
                        text: self.text(start),
                    });
                    self.screen_section()?;
                }
            }
            Kind::Word
                if token.text == "FD"
                    && *section == Section::File
                    && self.peek_at(1).is_some_and(|next| next.kind == Kind::Word) =>
            {
                program.files.push(self.file_desc());
            }
            Kind::Word if matches!(token.text.as_str(), "FD" | "SD" | "RD") => {
                self.skip_through_period();
                if *section == Section::File {
                    program.files.push(FileDesc {
                        name: String::new(),
                        records: Vec::new(),
                        recording_mode: None,
                        record_size: None,
                        line: token.line,
                        text: String::new(),
                    });
                }
                program.issues.push(Issue {
                    kind: IssueKind::FileDescription,
                    line: token.line,
                    text: self.text(start),
                });
            }
            Kind::Word if token.text == "COPY" => {
                self.skip_through_period();
                program.issues.push(Issue {
                    kind: IssueKind::Copy,
                    line: token.line,
                    text: self.text(start),
                });
            }
            Kind::Word if is_verb(&token.text) => return Ok(true),
            Kind::Bad => {
                return Err(self.error(format!(
                    "no se esperaba {} en DATA DIVISION",
                    self.describe()
                )));
            }
            _ => {
                self.skip_through_period();
                program.issues.push(Issue {
                    kind: IssueKind::Unknown,
                    line: token.line,
                    text: self.text(start),
                });
            }
        }
        Ok(false)
    }

    fn screen_section(&mut self) -> Res<()> {
        let start = self.pos;
        while let Some(token) = self.peek() {
            self.budget.tick()?;
            if self.division().is_some()
                || (token.kind == Kind::Word
                    && self.peek_at(1).is_some_and(|next| next.is_word("SECTION")))
            {
                break;
            }
            if self.pos == start || self.toks[self.pos - 1].kind == Kind::Period {
                if token.kind == Kind::Word && is_verb(&token.text) && !token.is_word("COPY") {
                    break;
                }
                if token.kind == Kind::Num
                    && let Some(name) = self.peek_at(1)
                    && self.is_identifier(name)
                    && !is_screen_clause(&name.text)
                    && !matches!(name.text.as_str(), "FILLER" | "PIC" | "PICTURE" | "VALUE")
                {
                    self.screen_names.insert(name.text.clone());
                }
            }
            self.pos += 1;
        }
        Ok(())
    }

    fn file_desc(&mut self) -> FileDesc {
        let start = self.pos;
        let name = self.toks[start + 1].text.clone();
        let line = self.toks[start].line;
        self.skip_through_period();
        let mut recording_mode = None;
        let mut record_size = None;
        for (at, token) in self.toks[start + 2..self.pos].iter().enumerate() {
            let mut tail = self.toks[start + 3 + at..self.pos].iter().peekable();
            if token.is_word("RECORDING") {
                tail.next_if(|next| next.is_word("MODE"));
                tail.next_if(|next| next.is_word("IS"));
                recording_mode = tail
                    .next()
                    .filter(|next| next.kind == Kind::Word)
                    .map(|next| next.text.clone());
            } else if token.is_word("RECORD") {
                tail.next_if(|next| next.is_word("IS"));
                tail.next_if(|next| next.is_word("CONTAINS"));
                if let Some(size) = tail.next() {
                    if size.is_word("VARYING") {
                        record_size = Some(RecordSize::Varying);
                    } else if size.kind == Kind::Num
                        && let Ok(width) = size.text.parse()
                    {
                        record_size = Some(if tail.next_if(|next| next.is_word("TO")).is_some() {
                            RecordSize::Varying
                        } else {
                            RecordSize::Fixed(width)
                        });
                    }
                }
            }
        }
        FileDesc {
            name,
            records: Vec::new(),
            recording_mode,
            record_size,
            line,
            text: self.text(start),
        }
    }

    fn item(&mut self, program: &mut Program, section: Section) -> Res<()> {
        let start = self.pos;
        let Some(token) = self.peek().cloned() else {
            return Ok(());
        };
        let Ok(level) = token.text.parse::<u32>() else {
            self.skip_through_period();
            program.issues.push(Issue {
                kind: IssueKind::Unknown,
                line: token.line,
                text: self.text(start),
            });
            return Ok(());
        };
        self.pos += 1;
        let mut item = DataItem {
            level,
            name: None,
            picture: None,
            usage: None,
            sign: None,
            synchronized: false,
            value: None,
            conditions: Vec::new(),
            occurs: None,
            depending: false,
            indexes: Vec::new(),
            redefines: None,
            renames: false,
            constant: level == 78,
            section,
            line: token.line,
            text: String::new(),
        };
        if self.eat_word("FILLER") {
        } else if let Some(next) = self.peek()
            && next.kind == Kind::Word
            && !KEYWORDS.contains(&next.text.as_str())
            && !matches!(
                next.text.as_str(),
                "PIC" | "PICTURE" | "VALUE" | "VALUES" | "REDEFINES" | "OCCURS" | "USAGE"
            )
        {
            item.name = Some(next.text.clone());
            self.pos += 1;
        }
        while let Some(token) = self.peek().cloned() {
            self.budget.tick()?;
            if token.kind == Kind::Period {
                break;
            }
            if token.kind == Kind::Num && self.toks[self.pos - 1].line != token.line {
                break;
            }
            self.pos += 1;
            if token.kind != Kind::Word {
                continue;
            }
            match token.text.as_str() {
                "REDEFINES" => {
                    if let Some(target) = self.peek().filter(|target| self.is_identifier(target)) {
                        item.redefines = Some(target.text.clone());
                        self.pos += 1;
                    } else {
                        item.redefines = Some(String::new());
                    }
                }
                "RENAMES" => item.renames = true,
                "PIC" | "PICTURE" => {
                    if self.at_kind(Kind::Pic) {
                        item.picture = self.peek().map(|t| t.text.clone());
                        self.pos += 1;
                    }
                }
                "USAGE" => {
                    self.eat_word("IS");
                    item.usage = self.peek().map(|t| t.text.clone());
                    self.pos += 1;
                }
                "SIGN" => {
                    self.eat_word("IS");
                    let leading = self.eat_word("LEADING");
                    if !leading {
                        self.eat_word("TRAILING");
                    }
                    let separate = self.eat_word("SEPARATE");
                    if separate {
                        self.eat_word("CHARACTER");
                    }
                    item.sign = Some(Sign { leading, separate });
                }
                "SYNC" | "SYNCHRONIZED" => item.synchronized = true,
                "DISPLAY" | "COMP" | "COMP-1" | "COMP-2" | "COMP-3" | "COMP-4" | "COMP-5"
                | "COMPUTATIONAL" | "COMPUTATIONAL-1" | "COMPUTATIONAL-2" | "COMPUTATIONAL-3"
                | "COMPUTATIONAL-4" | "COMPUTATIONAL-5" | "BINARY" | "PACKED-DECIMAL" | "INDEX" => {
                    item.usage = Some(token.text.clone())
                }
                "VALUE" | "VALUES" => {
                    self.eat_word("IS");
                    self.eat_word("ARE");
                    if item.level == 88 {
                        while let Some(low) = self.literal() {
                            let high = if self.eat_word("THRU") || self.eat_word("THROUGH") {
                                self.literal()
                            } else {
                                None
                            };
                            item.conditions.push((low, high));
                        }
                    } else {
                        item.value = self.literal();
                    }
                }
                "CONSTANT" => {
                    item.constant = true;
                    self.eat_word("AS");
                    item.value = self.literal();
                }
                "OCCURS" => {
                    if let Some(count) = self.peek().and_then(|t| t.text.parse::<u32>().ok()) {
                        item.occurs = Some(count);
                        self.pos += 1;
                    }
                    if self.eat_word("TO") {
                        if let Some(max) = self.peek().and_then(|t| t.text.parse::<u32>().ok()) {
                            item.occurs = Some(max);
                            self.pos += 1;
                        }
                        item.depending = true;
                    }
                    self.eat_word("TIMES");
                }
                "DEPENDING" => {
                    item.depending = true;
                    self.eat_word("ON");
                    self.pos += 1;
                }
                "INDEXED" => {
                    self.eat_word("BY");
                    while self.at_identifier() {
                        if let Some(name) = self.peek().map(|t| t.text.clone()) {
                            item.indexes.push(name);
                        }
                        self.pos += 1;
                    }
                }
                _ => {}
            }
        }
        if self.at_kind(Kind::Period) {
            self.pos += 1;
        }
        item.text = self.text(start);
        program.items.push(item);
        Ok(())
    }

    fn collect_symbols(&mut self, program: &Program) {
        let mut stack: Vec<(u32, bool)> = Vec::new();
        for item in &program.items {
            if item.level == 88 {
                if let Some(name) = &item.name {
                    self.conditions.insert(name.clone());
                }
                continue;
            }
            if (1..=49).contains(&item.level) {
                while stack.last().is_some_and(|(level, _)| *level >= item.level) {
                    stack.pop();
                }
            } else {
                stack.clear();
            }
            let inherited = stack.iter().any(|(_, occurs)| *occurs);
            if let Some(name) = &item.name {
                self.data_names.insert(name.clone());
                if inherited || item.occurs.is_some() {
                    self.arrays.insert(name.clone());
                }
            }
            for index in &item.indexes {
                self.data_names.insert(index.clone());
            }
            if (1..=49).contains(&item.level) {
                stack.push((item.level, item.occurs.is_some()));
            }
        }
    }

    fn scan_paragraphs(&mut self) {
        for index in self.pos..self.toks.len() {
            let token = &self.toks[index];
            let previous_is_period = index == self.pos || self.toks[index - 1].kind == Kind::Period;
            if !previous_is_period || !matches!(token.kind, Kind::Word | Kind::Num) {
                continue;
            }
            let next = self.toks.get(index + 1);
            let header = next.is_some_and(|next| next.kind == Kind::Period)
                || (next.is_some_and(|next| next.is_word("SECTION"))
                    && self
                        .toks
                        .get(index + 2)
                        .is_some_and(|after| after.kind == Kind::Period));
            if header && !is_verb(&token.text) {
                self.paragraphs.insert(token.text.clone());
            }
        }
    }

    fn header(&self) -> Option<(String, bool, usize)> {
        let token = self.peek()?;
        let next = self.peek_at(1);
        if !matches!(token.kind, Kind::Word | Kind::Num) || is_verb(&token.text) {
            return None;
        }
        if token.kind == Kind::Word && is_terminator(&token.text) {
            return None;
        }
        let previous_is_period = self.pos == 0 || self.toks[self.pos - 1].kind == Kind::Period;
        if next.is_some_and(|next| next.kind == Kind::Period)
            && (token.kind == Kind::Word || previous_is_period)
            && (token.kind == Kind::Num || !is_reserved(&token.text))
        {
            return Some((token.text.clone(), false, token.line));
        }
        if next.is_some_and(|next| next.is_word("SECTION"))
            && self
                .peek_at(2)
                .is_some_and(|after| after.kind == Kind::Period)
        {
            return Some((token.text.clone(), true, token.line));
        }
        None
    }

    fn procedure(&mut self, program: &mut Program) -> Res<()> {
        self.collect_symbols(program);
        self.scan_paragraphs();
        let mut current: Option<super::ast::Unit> = None;
        while let Some(token) = self.peek().cloned() {
            self.budget.tick()?;
            if token.kind == Kind::Period {
                self.pos += 1;
                continue;
            }
            if token.is_word("END") && self.peek_at(1).is_some_and(|n| n.is_word("PROGRAM")) {
                break;
            }
            if token.is_word("DECLARATIVES") {
                let start = self.pos;
                while let Some(token) = self.peek() {
                    if token.is_word("END")
                        && self.peek_at(1).is_some_and(|n| n.is_word("DECLARATIVES"))
                    {
                        self.pos += 2;
                        break;
                    }
                    self.pos += 1;
                }
                program.issues.push(Issue {
                    kind: IssueKind::Declaratives,
                    line: token.line,
                    text: self.text(start),
                });
                continue;
            }
            if let Some((name, section, line)) = self.header() {
                self.pos += if section { 3 } else { 2 };
                if let Some(unit) = current.take() {
                    program.units.push(unit);
                }
                current = Some(Unit {
                    name,
                    section,
                    line,
                    body: Vec::new(),
                });
                continue;
            }
            if token.kind == Kind::Word && is_terminator(&token.text) {
                return Err(
                    self.error(format!("{} no cierra ninguna sentencia abierta", token.raw))
                );
            }
            let stmt = self.statement()?;
            match current.as_mut() {
                Some(unit) => unit.body.push(stmt),
                None => program.leading.push(stmt),
            }
        }
        if let Some(unit) = current.take() {
            program.units.push(unit);
        }
        Ok(())
    }

    fn at_block_end(&self) -> bool {
        match self.peek() {
            None => true,
            Some(token) if token.kind == Kind::Period => true,
            Some(token)
                if token.kind == Kind::Word
                    && (is_terminator(&token.text) || token.text == "NOT") =>
            {
                true
            }
            _ => self.header().is_some(),
        }
    }

    fn block(&mut self) -> Res<Vec<Stmt>> {
        let mut out = Vec::new();
        while !self.at_block_end() {
            self.budget.tick()?;
            out.push(self.statement()?);
        }
        Ok(out)
    }

    fn statement(&mut self) -> Res<Stmt> {
        let start = self.pos;
        let Some(token) = self.peek().cloned() else {
            return Err(self.error("se esperaba una sentencia"));
        };
        self.enter()?;
        let kind = match token.kind {
            Kind::Exec => {
                self.pos += 1;
                StmtKind::Exec
            }
            Kind::Bad => {
                let message = if matches!(token.raw.chars().next(), Some('"' | '\'')) {
                    "literal sin cerrar".to_string()
                } else {
                    format!("carácter inesperado {}", self.describe())
                };
                return Err(self.error(message));
            }
            Kind::Word => match token.text.as_str() {
                "IF" => self.if_stmt()?,
                "EVALUATE" => self.evaluate()?,
                "PERFORM" => self.perform()?,
                "MOVE" => self.move_stmt()?,
                "ACCEPT" => self.accept()?,
                "DISPLAY" => self.display()?,
                "COMPUTE" => self.compute()?,
                "ADD" => self.add()?,
                "SUBTRACT" => self.subtract()?,
                "MULTIPLY" => self.multiply()?,
                "DIVIDE" => self.divide()?,
                "STOP" => {
                    self.pos += 1;
                    if self.eat_word("RUN") {
                        StmtKind::Stop
                    } else {
                        if self.literal().is_none() {
                            self.pos += 1;
                        }
                        StmtKind::Unsupported("STOP con literal".into())
                    }
                }
                "GOBACK" => {
                    self.pos += 1;
                    StmtKind::Stop
                }
                "EXIT" => {
                    self.pos += 1;
                    if self.eat_word("PROGRAM") {
                        StmtKind::Exit(ExitKind::Program)
                    } else if self.eat_word("PARAGRAPH") {
                        StmtKind::Exit(ExitKind::Paragraph)
                    } else if self.eat_word("SECTION") {
                        StmtKind::Exit(ExitKind::Section)
                    } else if self.eat_word("PERFORM") {
                        if self.eat_word("CYCLE") {
                            StmtKind::Exit(ExitKind::Cycle)
                        } else {
                            StmtKind::Exit(ExitKind::Perform)
                        }
                    } else {
                        StmtKind::Exit(ExitKind::Plain)
                    }
                }
                "CONTINUE" => {
                    self.pos += 1;
                    StmtKind::Continue
                }
                "GO" => {
                    self.pos += 1;
                    self.eat_word("TO");
                    let mut targets = Vec::new();
                    while self.peek().is_some_and(|t| {
                        (self.is_identifier(t)
                            || t.kind == Kind::Num
                            || (t.kind == Kind::Word
                                && !is_verb(&t.text)
                                && !is_terminator(&t.text)
                                && self.paragraphs.contains(&t.text)))
                            && !t.is_word("DEPENDING")
                    }) {
                        let name = self.toks[self.pos].text.clone();
                        self.pos += 1;
                        let section = if self.eat_word("OF") || self.eat_word("IN") {
                            if self.peek().is_some_and(|t| {
                                self.is_identifier(t)
                                    || t.kind == Kind::Num
                                    || (t.kind == Kind::Word && self.paragraphs.contains(&t.text))
                            }) {
                                let qualifier = self.toks[self.pos].text.clone();
                                self.pos += 1;
                                Some(qualifier)
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        targets.push(GoToTarget { name, section });
                    }
                    let depending = if self.eat_word("DEPENDING") {
                        self.eat_word("ON");
                        if self.at_identifier() {
                            self.reference()?;
                        }
                        true
                    } else {
                        false
                    };
                    StmtKind::GoTo { targets, depending }
                }
                "SET" => self.set()?,
                "INITIALIZE" => {
                    self.pos += 1;
                    let mut refs = Vec::new();
                    while self.at_identifier() {
                        refs.push(self.reference()?);
                    }
                    if self.at_word("REPLACING") {
                        self.skip_unknown();
                        StmtKind::Unsupported("INITIALIZE REPLACING".into())
                    } else {
                        StmtKind::Initialize(refs)
                    }
                }
                "COPY" => {
                    self.skip_to_period();
                    StmtKind::Copy
                }
                "NEXT" => {
                    self.pos += 1;
                    self.eat_word("SENTENCE");
                    StmtKind::Unsupported("NEXT SENTENCE".into())
                }
                "STRING" | "UNSTRING" => {
                    let verb = token.text.clone();
                    let start = self.pos;
                    let depth = self.depth;
                    let parsed = if verb == "STRING" {
                        self.string_into()
                    } else {
                        self.unstring()
                    };
                    match parsed {
                        Ok(Some(kind)) => kind,
                        Ok(None) | Err(EngineError::Syntax { .. }) => {
                            self.pos = start;
                            self.depth = depth;
                            self.skip_statement(&verb);
                            StmtKind::Unsupported(verb)
                        }
                        Err(other) => return Err(other),
                    }
                }
                "CALL" => {
                    let start = self.pos;
                    self.skip_statement("CALL");
                    StmtKind::Call(call_info(&self.toks[start..self.pos]))
                }
                "OPEN" | "CLOSE" | "READ" | "WRITE" => {
                    let verb = token.text.clone();
                    let start = self.pos;
                    let depth = self.depth;
                    let parsed = match verb.as_str() {
                        "OPEN" => self.open_stmt(),
                        "CLOSE" => self.close_stmt(),
                        "READ" => self.read_stmt(),
                        _ => self.write_stmt(),
                    };
                    match parsed {
                        Ok(Some(kind)) => kind,
                        Ok(None) | Err(EngineError::Syntax { .. }) => {
                            self.pos = start;
                            self.depth = depth;
                            self.skip_statement(&verb);
                            StmtKind::FileIo(verb)
                        }
                        Err(other) => return Err(other),
                    }
                }
                verb if FILE_VERBS.contains(&verb) => {
                    let verb = verb.to_string();
                    self.skip_statement(&verb);
                    StmtKind::FileIo(verb)
                }
                verb if is_verb(verb) => {
                    let verb = verb.to_string();
                    self.skip_statement(&verb);
                    StmtKind::Unsupported(verb)
                }
                other => {
                    let other = other.to_string();
                    self.skip_unknown();
                    StmtKind::Unsupported(other)
                }
            },
            _ => {
                self.skip_unknown();
                StmtKind::Unsupported(token.raw.clone())
            }
        };
        self.leave();
        Ok(Stmt {
            kind,
            line: token.line,
            text: self.text(start),
        })
    }

    fn skip_unknown(&mut self) {
        self.pos += 1;
        while let Some(token) = self.peek() {
            if matches!(token.kind, Kind::Period | Kind::Exec) {
                break;
            }
            if token.kind == Kind::Word && (is_verb(&token.text) || is_terminator(&token.text)) {
                break;
            }
            if self.header().is_some() {
                break;
            }
            self.pos += 1;
        }
    }

    fn skip_statement(&mut self, verb: &str) {
        let end_word = format!("END-{verb}");
        let mut nesting = 0;
        let mut index = self.pos + 1;
        while let Some(token) = self.toks.get(index) {
            if token.kind == Kind::Period {
                break;
            }
            if token.is_word(verb) {
                nesting += 1;
            }
            if token.is_word(&end_word) {
                if nesting == 0 {
                    self.pos = index + 1;
                    return;
                }
                nesting -= 1;
            }
            index += 1;
        }
        self.pos += 1;
        while let Some(token) = self.peek() {
            if matches!(token.kind, Kind::Period | Kind::Exec) {
                break;
            }
            if token.kind == Kind::Word {
                if matches!(
                    token.text.as_str(),
                    "AT" | "INVALID" | "EXCEPTION" | "OVERFLOW" | "SIZE"
                ) {
                    self.skip_to_period();
                    return;
                }
                if is_verb(&token.text) || is_terminator(&token.text) {
                    return;
                }
            }
            self.pos += 1;
        }
    }

    fn if_stmt(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let cond = self.condition()?;
        self.eat_word("THEN");
        let then_body = self.block()?;
        let else_body = if self.eat_word("ELSE") {
            Some(self.block()?)
        } else {
            None
        };
        self.eat_word("END-IF");
        Ok(StmtKind::If {
            cond,
            then_body,
            else_body,
        })
    }

    fn subject(&mut self) -> Res<Subject> {
        if self.eat_word("TRUE") {
            return Ok(Subject::True);
        }
        if self.eat_word("FALSE") {
            return Ok(Subject::False);
        }
        Ok(Subject::Value(self.condition()?))
    }

    fn object(&mut self) -> Res<Object> {
        if self.eat_word("ANY") {
            return Ok(Object::Any);
        }
        if self.at_word("TRUE") && !self.peek_at(1).is_some_and(|t| t.kind == Kind::Op) {
            self.pos += 1;
            return Ok(Object::True);
        }
        if self.at_word("FALSE") {
            self.pos += 1;
            return Ok(Object::False);
        }
        let negated = self.at_word("NOT")
            && !self
                .peek_at(1)
                .is_some_and(|t| t.kind == Kind::Op || t.is_word("EQUAL"));
        if negated {
            self.pos += 1;
        }
        let value = self.condition()?;
        let thru = if self.eat_word("THRU") || self.eat_word("THROUGH") {
            Some(self.arith()?)
        } else {
            None
        };
        Ok(Object::Value {
            value,
            thru,
            negated,
        })
    }

    fn evaluate(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let mut subjects = vec![self.subject()?];
        while self.eat_word("ALSO") {
            subjects.push(self.subject()?);
        }
        let mut whens: Vec<When> = Vec::new();
        let mut pending: Vec<Vec<super::ast::Object>> = Vec::new();
        let mut other = None;
        while self.at_word("WHEN") {
            self.budget.tick()?;
            self.pos += 1;
            if self.eat_word("OTHER") {
                other = Some(self.block()?);
                continue;
            }
            let mut objects = vec![self.object()?];
            while self.eat_word("ALSO") {
                objects.push(self.object()?);
            }
            pending.push(objects);
            if self.at_word("WHEN") {
                continue;
            }
            let body = self.block()?;
            whens.push(When {
                objects: std::mem::take(&mut pending),
                body,
            });
        }
        if !pending.is_empty() {
            whens.push(When {
                objects: pending,
                body: Vec::new(),
            });
        }
        self.eat_word("END-EVALUATE");
        Ok(StmtKind::Evaluate {
            subjects,
            whens,
            other,
        })
    }

    fn varying(&mut self) -> Res<Varying> {
        if !self.at_identifier() {
            return Err(self.error(format!(
                "se esperaba la variable de control y llegó {}",
                self.describe()
            )));
        }
        let var = self.reference()?;
        let from = if self.eat_word("FROM") {
            self.arith()?
        } else {
            Expr::Lit(Literal::Num("1".into()))
        };
        let by = if self.eat_word("BY") {
            self.arith()?
        } else {
            Expr::Lit(Literal::Num("1".into()))
        };
        if !self.eat_word("UNTIL") {
            return Err(self.error(format!("se esperaba UNTIL y llegó {}", self.describe())));
        }
        let until = self.condition()?;
        Ok(Varying {
            var,
            from,
            by,
            until,
        })
    }

    fn perform(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let mut target = None;
        if let Some(token) = self.peek().cloned()
            && matches!(token.kind, Kind::Word | Kind::Num)
        {
            let next = self.peek_at(1);
            let thru = next.is_some_and(|n| n.is_word("THRU") || n.is_word("THROUGH"));
            let times = next.is_some_and(|n| n.is_word("TIMES"));
            let paragraph = self.paragraphs.contains(&token.text)
                || thru
                || (token.kind == Kind::Word
                    && !is_reserved(&token.text)
                    && !self.data_names.contains(&token.text)
                    && !times);
            if paragraph {
                self.pos += 1;
                let mut last = None;
                if self.eat_word("THRU") || self.eat_word("THROUGH") {
                    last = self.peek().map(|t| t.text.clone());
                    self.pos += 1;
                }
                target = Some((token.text.clone(), last));
            }
        }
        let mut test_after = false;
        if self.at_word("WITH") || self.at_word("TEST") {
            self.eat_word("WITH");
            self.eat_word("TEST");
            if self.eat_word("AFTER") {
                test_after = true;
            } else {
                self.eat_word("BEFORE");
            }
        }
        let looping = if self.eat_word("UNTIL") {
            if self.eat_word("EXIT") {
                Loop::Until(Expr::Bool(false))
            } else {
                Loop::Until(self.condition()?)
            }
        } else if self.eat_word("VARYING") {
            let mut list = vec![self.varying()?];
            while self.eat_word("AFTER") {
                list.push(self.varying()?);
            }
            Loop::Varying(list)
        } else if self.eat_word("FOREVER") {
            Loop::Until(Expr::Bool(false))
        } else if self
            .peek()
            .is_some_and(|t| t.kind == Kind::Num || self.is_identifier(t))
            && self.peek_at(1).is_some_and(|t| t.is_word("TIMES"))
        {
            let count = self.arith()?;
            self.eat_word("TIMES");
            Loop::Times(count)
        } else {
            Loop::Once
        };
        let body = if target.is_none() {
            let body = self.block()?;
            if !self.eat_word("END-PERFORM") {
                return Err(self.error(format!(
                    "se esperaba END-PERFORM y llegó {}",
                    self.describe()
                )));
            }
            Some(body)
        } else {
            None
        };
        Ok(StmtKind::Perform {
            target,
            looping,
            test_after,
            body,
        })
    }

    fn move_stmt(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let corresponding = self.eat_word("CORRESPONDING") || self.eat_word("CORR");
        let from = self.arith()?;
        if !self.eat_word("TO") {
            return Err(self.error(format!("se esperaba TO y llegó {}", self.describe())));
        }
        let mut to = Vec::new();
        while self.at_identifier() {
            to.push(self.reference()?);
        }
        if to.is_empty() {
            return Err(self.error(format!(
                "se esperaba un campo destino y llegó {}",
                self.describe()
            )));
        }
        Ok(StmtKind::Move {
            from,
            to,
            corresponding,
        })
    }

    fn accept(&mut self) -> Res<StmtKind> {
        let start = self.pos;
        self.pos += 1;
        let mut form = "ACCEPT".to_string();
        if self.at_identifier() {
            let target = self.reference()?;
            if self.peek().is_none_or(|token| {
                matches!(token.kind, Kind::Period | Kind::Exec)
                    || token.kind == Kind::Word
                        && (is_verb(&token.text) || is_terminator(&token.text))
            }) {
                self.eat_word("END-ACCEPT");
                return Ok(StmtKind::Accept(target));
            }
            if self.eat_word("FROM")
                && let Some(source) = self.peek().filter(|token| token.kind == Kind::Word)
            {
                form = format!("ACCEPT FROM {}", source.text);
            }
        }
        self.pos = start;
        self.skip_statement("ACCEPT");
        Ok(StmtKind::Unsupported(form))
    }

    fn operand_start(&self) -> bool {
        self.peek().is_some_and(|token| match token.kind {
            Kind::Num | Kind::Str => true,
            Kind::Word => {
                self.is_identifier(token)
                    || figurative(&token.text).is_some()
                    || token.text == "FUNCTION"
                    || token.text == "ALL"
            }
            Kind::Op => {
                (token.text == "-" || token.text == "+")
                    && self.peek_at(1).is_some_and(|next| next.kind == Kind::Num)
            }
            _ => false,
        })
    }

    fn display(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let mut items = Vec::new();
        while self.operand_start() && !self.at_display_screen() {
            self.budget.tick()?;
            items.push(self.primary()?);
        }
        if self.at_display_screen() {
            return self.display_screen();
        }
        if self.eat_word("UPON") {
            if self.at_word("CRT") {
                return self.display_screen();
            }
            self.pos += 1;
        }
        self.eat_word("WITH");
        let mut newline = true;
        if self.eat_word("NO") {
            self.eat_word("ADVANCING");
            newline = false;
        }
        if self.at_display_screen() {
            return self.display_screen();
        }
        self.eat_word("END-DISPLAY");
        Ok(StmtKind::Display { items, newline })
    }

    fn at_display_screen(&self) -> bool {
        self.at_display_position()
            || self.peek().is_some_and(|token| {
                token.kind == Kind::Word
                    && !self.data_names.contains(&token.text)
                    && (is_screen_clause(&token.text) || self.screen_names.contains(&token.text))
            })
    }

    fn at_display_position(&self) -> bool {
        self.at_word("AT") && !self.peek_at(1).is_some_and(|token| token.is_word("END"))
    }

    fn display_screen(&mut self) -> Res<StmtKind> {
        while let Some(token) = self.peek() {
            match token.kind {
                Kind::Period | Kind::Exec | Kind::Bad => break,
                Kind::Word
                    if token.is_word("END")
                        && self.peek_at(1).is_some_and(|next| next.is_word("OF")) => {}
                Kind::Word
                    if is_verb(&token.text)
                        || is_terminator(&token.text)
                        || matches!(
                            token.text.as_str(),
                            "NOT" | "ON" | "EXCEPTION" | "INVALID"
                        )
                        || (token.is_word("AT") && !self.at_display_position()) =>
                {
                    break;
                }
                _ => {}
            }
            self.budget.tick()?;
            self.pos += 1;
        }
        loop {
            let negated = usize::from(self.at_word("NOT"));
            let on = usize::from(
                self.peek_at(negated)
                    .is_some_and(|token| token.is_word("ON")),
            );
            let offset = negated + on;
            if !self
                .peek_at(offset)
                .is_some_and(|token| token.is_word("EXCEPTION"))
            {
                break;
            }
            self.pos += offset + 1;
            self.block()?;
        }
        self.eat_word("END-DISPLAY");
        Ok(StmtKind::DisplayScreen)
    }

    fn targets(&mut self) -> Res<Vec<Target>> {
        let mut out = Vec::new();
        while self.operand_start() {
            self.budget.tick()?;
            let operand = self.primary()?;
            let rounded = self.eat_word("ROUNDED");
            out.push(Target { operand, rounded });
        }
        Ok(out)
    }

    fn handlers(&mut self, end_word: &str) -> Res<Handlers> {
        let mut handlers = Handlers {
            on_error: None,
            not_on_error: None,
        };
        loop {
            let negated = self.at_word("NOT");
            let offset = usize::from(negated);
            let on = self.peek_at(offset).is_some_and(|t| t.is_word("ON"));
            let size_at = offset + usize::from(on);
            if !self.peek_at(size_at).is_some_and(|t| t.is_word("SIZE")) {
                break;
            }
            self.pos += size_at + 1;
            self.eat_word("ERROR");
            let body = self.block()?;
            if negated {
                handlers.not_on_error = Some(body);
            } else {
                handlers.on_error = Some(body);
            }
        }
        self.eat_word(end_word);
        Ok(handlers)
    }

    fn overflow(&mut self, end_word: &str) -> Res<Handlers> {
        let mut handlers = Handlers {
            on_error: None,
            not_on_error: None,
        };
        loop {
            let negated = self.at_word("NOT");
            let offset = usize::from(negated);
            let on = self.peek_at(offset).is_some_and(|t| t.is_word("ON"));
            let at = offset + usize::from(on);
            if !self.peek_at(at).is_some_and(|t| t.is_word("OVERFLOW")) {
                break;
            }
            self.pos += at + 1;
            let body = self.block()?;
            if negated {
                handlers.not_on_error = Some(body);
            } else {
                handlers.on_error = Some(body);
            }
        }
        self.eat_word(end_word);
        Ok(handlers)
    }

    fn select(&mut self, program: &mut Program) {
        let start = self.pos;
        let line = self.toks[start].line;
        self.pos += 1;
        let optional = self.eat_word("OPTIONAL");
        let Some(name) = self
            .peek()
            .filter(|token| token.kind == Kind::Word)
            .map(|token| token.text.clone())
        else {
            self.skip_through_period();
            return;
        };
        self.pos += 1;
        let mut select = FileSelect {
            name,
            optional,
            assign: None,
            organization: None,
            access: None,
            status: None,
            ignored: Vec::new(),
            line,
            text: String::new(),
        };
        while let Some(token) = self.peek() {
            if token.kind == Kind::Period {
                self.pos += 1;
                break;
            }
            if token.is_word("SELECT") || self.division().is_some() {
                break;
            }
            let next_is = |word: &str| self.peek_at(1).is_some_and(|next| next.is_word(word));
            let word = if token.kind == Kind::Word {
                token.text.as_str()
            } else {
                ""
            };
            match word {
                "ASSIGN" => {
                    self.pos += 1;
                    self.eat_word("TO");
                    self.eat_word("USING");
                    self.eat_word("EXTERNAL");
                    self.eat_word("DYNAMIC");
                    select.assign = match self.peek() {
                        Some(token) if token.kind == Kind::Str => {
                            Some(Assign::Literal(token.text.clone()))
                        }
                        Some(token) if token.kind == Kind::Word => Some(
                            if matches!(
                                token.text.as_str(),
                                "DISK"
                                    | "PRINTER"
                                    | "PRINT"
                                    | "KEYBOARD"
                                    | "DISPLAY"
                                    | "CARD-READER"
                                    | "CARD-PUNCH"
                                    | "SYSIN"
                                    | "SYSOUT"
                                    | "SYSERR"
                            ) {
                                Assign::Device(token.text.clone())
                            } else {
                                Assign::Name(token.text.clone())
                            },
                        ),
                        _ => None,
                    };
                    if select.assign.is_some() {
                        self.pos += 1;
                    }
                }
                "ORGANIZATION" | "ORGANISATION" => {
                    self.pos += 1;
                    self.eat_word("IS");
                }
                "LINE" | "RECORD" if next_is("SEQUENTIAL") => {
                    select.organization = Some(format!("{word} SEQUENTIAL"));
                    self.pos += 2;
                }
                "SEQUENTIAL" | "INDEXED" | "RELATIVE"
                    if select.organization.is_none() && !next_is("KEY") =>
                {
                    select.organization = Some(word.to_string());
                    self.pos += 1;
                }
                "ACCESS" => {
                    self.pos += 1;
                    self.eat_word("MODE");
                    self.eat_word("IS");
                    if let Some(token) = self.peek().filter(|token| token.kind == Kind::Word) {
                        select.access = Some(token.text.clone());
                        self.pos += 1;
                    }
                }
                "FILE" | "STATUS" if word == "STATUS" || next_is("STATUS") => {
                    self.pos += if word == "FILE" { 2 } else { 1 };
                    self.eat_word("IS");
                    if let Some(token) = self.peek().filter(|token| token.kind == Kind::Word) {
                        select.status = Some(token.text.clone());
                        self.pos += 1;
                    }
                }
                _ => {
                    select.ignored.push(token.raw.clone());
                    self.pos += 1;
                }
            }
        }
        select.text = self.text(start);
        program.selects.push(select);
    }

    fn file_name(&mut self) -> Option<String> {
        let token = self.peek().filter(|token| self.is_identifier(token))?;
        let name = token.text.clone();
        self.pos += 1;
        Some(name)
    }

    fn open_stmt(&mut self) -> Res<Option<StmtKind>> {
        self.pos += 1;
        let mut groups = Vec::new();
        loop {
            let mode = match self.peek().map(|token| token.text.as_str()) {
                Some("INPUT") => OpenMode::Input,
                Some("OUTPUT") => OpenMode::Output,
                Some("EXTEND") => OpenMode::Extend,
                Some("I-O") => OpenMode::InputOutput,
                _ => break,
            };
            self.pos += 1;
            let mut files = Vec::new();
            while !["INPUT", "OUTPUT", "EXTEND", "I-O"]
                .iter()
                .any(|mode| self.at_word(mode))
            {
                let Some(name) = self.file_name() else {
                    break;
                };
                files.push(name);
            }
            if files.is_empty() || self.at_word("WITH") || self.at_word("REVERSED") {
                return Ok(None);
            }
            groups.push((mode, files));
        }
        if groups.is_empty() || !self.at_statement_end() {
            return Ok(None);
        }
        Ok(Some(StmtKind::Open(groups)))
    }

    fn close_stmt(&mut self) -> Res<Option<StmtKind>> {
        self.pos += 1;
        let mut files = Vec::new();
        while let Some(name) = self.file_name() {
            files.push(name);
        }
        if files.is_empty() || !self.at_statement_end() {
            return Ok(None);
        }
        Ok(Some(StmtKind::Close(files)))
    }

    fn read_stmt(&mut self) -> Res<Option<StmtKind>> {
        self.pos += 1;
        let Some(file) = self.file_name() else {
            return Ok(None);
        };
        self.eat_word("NEXT");
        self.eat_word("RECORD");
        let into = if self.eat_word("INTO") {
            if !self.at_identifier() {
                return Ok(None);
            }
            Some(self.reference()?)
        } else {
            None
        };
        let mut read = Read {
            file,
            into,
            at_end: None,
            not_at_end: None,
        };
        loop {
            let negated = self.at_word("NOT");
            let offset = usize::from(negated);
            let at = self.peek_at(offset).is_some_and(|t| t.is_word("AT"));
            let end_at = offset + usize::from(at);
            if !self.peek_at(end_at).is_some_and(|t| t.is_word("END")) {
                break;
            }
            self.pos += end_at + 1;
            let body = self.block()?;
            let slot = if negated {
                &mut read.not_at_end
            } else {
                &mut read.at_end
            };
            if slot.is_some() {
                return Ok(None);
            }
            *slot = Some(body);
        }
        if !self.eat_word("END-READ") && !self.at_statement_end() {
            return Ok(None);
        }
        Ok(Some(StmtKind::Read(read)))
    }

    fn write_stmt(&mut self) -> Res<Option<StmtKind>> {
        self.pos += 1;
        let Some(record) = self.file_name() else {
            return Ok(None);
        };
        let from = if self.eat_word("FROM") {
            if !self.operand_start() {
                return Ok(None);
            }
            Some(self.primary()?)
        } else {
            None
        };
        let mut advancing = None;
        if self.at_word("BEFORE") || self.at_word("AFTER") {
            let before = self.at_word("BEFORE");
            self.pos += 1;
            self.eat_word("ADVANCING");
            let advance = if self.eat_word("PAGE") {
                Advance::Page
            } else if self.at_kind(Kind::Num) || self.at_identifier() {
                let lines = self.primary()?;
                if !self.eat_word("LINES") {
                    self.eat_word("LINE");
                }
                Advance::Lines(lines)
            } else {
                return Ok(None);
            };
            advancing = Some((before, advance));
        }
        if !self.eat_word("END-WRITE") && !self.at_statement_end() {
            return Ok(None);
        }
        Ok(Some(StmtKind::Write(Write {
            record,
            from,
            advancing,
        })))
    }

    fn at_statement_end(&self) -> bool {
        match self.peek() {
            None => true,
            Some(token) if matches!(token.kind, Kind::Period | Kind::Exec) => true,
            Some(token) if token.kind == Kind::Word => {
                is_verb(&token.text) || is_terminator(&token.text) || self.header().is_some()
            }
            _ => self.header().is_some(),
        }
    }

    fn string_into(&mut self) -> Res<Option<StmtKind>> {
        self.pos += 1;
        let mut parts = Vec::new();
        let mut pending = Vec::new();
        loop {
            self.budget.tick()?;
            if self.at_word("INTO") {
                break;
            }
            if self.eat_word("DELIMITED") {
                self.eat_word("BY");
                let delimiter = if self.eat_word("SIZE") {
                    Delimiter::Size
                } else if self.operand_start() {
                    Delimiter::Value(self.primary()?)
                } else {
                    return Ok(None);
                };
                if pending.is_empty() {
                    return Ok(None);
                }
                for source in pending.drain(..) {
                    parts.push((source, delimiter.clone()));
                }
                continue;
            }
            if self.operand_start() {
                pending.push(self.primary()?);
                continue;
            }
            return Ok(None);
        }
        for source in pending.drain(..) {
            parts.push((source, Delimiter::Size));
        }
        self.pos += 1;
        if parts.is_empty() || !self.at_identifier() {
            return Ok(None);
        }
        let into = self.reference()?;
        self.eat_word("WITH");
        let pointer = if self.eat_word("POINTER") {
            if !self.at_identifier() {
                return Ok(None);
            }
            Some(self.reference()?)
        } else {
            None
        };
        let handlers = self.overflow("END-STRING")?;
        Ok(Some(StmtKind::StringInto(StringInto {
            parts,
            into,
            pointer,
            handlers,
        })))
    }

    fn unstring(&mut self) -> Res<Option<StmtKind>> {
        self.pos += 1;
        if !self.at_identifier() {
            return Ok(None);
        }
        let source = self.reference()?;
        let mut delimiters = Vec::new();
        let mut all = false;
        let mut extra = None;
        if self.eat_word("DELIMITED") {
            self.eat_word("BY");
            loop {
                if self.eat_word("ALL") {
                    all = true;
                }
                if !self.operand_start() {
                    return Ok(None);
                }
                delimiters.push(self.primary()?);
                if !self.eat_word("OR") {
                    break;
                }
            }
        } else {
            extra = Some("UNSTRING sin DELIMITED BY".to_string());
        }
        if !self.eat_word("INTO") {
            return Ok(None);
        }
        let mut into = Vec::new();
        while self.at_identifier() {
            self.budget.tick()?;
            into.push(self.reference()?);
            for word in ["DELIMITER", "COUNT"] {
                if self.eat_word(word) {
                    self.eat_word("IN");
                    if !self.at_identifier() {
                        return Ok(None);
                    }
                    self.reference()?;
                    extra = Some(format!("UNSTRING con {word} IN"));
                }
            }
        }
        if into.is_empty() {
            return Ok(None);
        }
        self.eat_word("WITH");
        if self.eat_word("POINTER") {
            if !self.at_identifier() {
                return Ok(None);
            }
            self.reference()?;
            extra = Some("UNSTRING con POINTER".to_string());
        }
        if self.eat_word("TALLYING") {
            self.eat_word("IN");
            if !self.at_identifier() {
                return Ok(None);
            }
            self.reference()?;
            extra = Some("UNSTRING con TALLYING".to_string());
        }
        let handlers = self.overflow("END-UNSTRING")?;
        Ok(Some(StmtKind::Unstring(Unstring {
            source,
            delimiters,
            all,
            into,
            extra,
            handlers,
        })))
    }

    fn compute(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let mut targets = Vec::new();
        while self.at_identifier() {
            let operand = Expr::Ref(self.reference()?);
            let rounded = self.eat_word("ROUNDED");
            targets.push(Target { operand, rounded });
        }
        if targets.is_empty() {
            return Err(self.error(format!(
                "se esperaba un campo destino y llegó {}",
                self.describe()
            )));
        }
        let equals = self.peek().is_some_and(|t| t.is_op("=")) || self.at_word("EQUAL");
        if !equals {
            return Err(self.error(format!("se esperaba '=' y llegó {}", self.describe())));
        }
        self.pos += 1;
        let value = self.arith()?;
        let handlers = self.handlers("END-COMPUTE")?;
        Ok(StmtKind::Compute {
            targets,
            value,
            handlers,
        })
    }

    fn values_until(&mut self, stops: &[&str]) -> Res<Vec<Expr>> {
        let mut out = Vec::new();
        while self.operand_start() && !stops.iter().any(|stop| self.at_word(stop)) {
            self.budget.tick()?;
            out.push(self.primary()?);
        }
        Ok(out)
    }

    fn add(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        if self.eat_word("CORRESPONDING") || self.eat_word("CORR") {
            self.skip_statement("ADD");
            return Ok(StmtKind::Unsupported("ADD CORRESPONDING".into()));
        }
        let values = self.values_until(&["TO", "GIVING"])?;
        let to = if self.eat_word("TO") {
            self.targets()?
        } else {
            Vec::new()
        };
        let giving = if self.eat_word("GIVING") {
            self.targets()?
        } else {
            Vec::new()
        };
        if values.is_empty() || (to.is_empty() && giving.is_empty()) {
            return Err(self.error(format!(
                "ADD incompleto: se esperaba TO o GIVING y llegó {}",
                self.describe()
            )));
        }
        let handlers = self.handlers("END-ADD")?;
        Ok(StmtKind::Add {
            values,
            to,
            giving,
            handlers,
        })
    }

    fn subtract(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let values = self.values_until(&["FROM"])?;
        if !self.eat_word("FROM") {
            return Err(self.error(format!("se esperaba FROM y llegó {}", self.describe())));
        }
        let from = self.targets()?;
        let giving = if self.eat_word("GIVING") {
            self.targets()?
        } else {
            Vec::new()
        };
        if values.is_empty() || from.is_empty() {
            return Err(self.error("SUBTRACT incompleto"));
        }
        let handlers = self.handlers("END-SUBTRACT")?;
        Ok(StmtKind::Subtract {
            values,
            from,
            giving,
            handlers,
        })
    }

    fn multiply(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        if !self.operand_start() {
            return Err(self.error(format!(
                "se esperaba un operando y llegó {}",
                self.describe()
            )));
        }
        let value = self.primary()?;
        if !self.eat_word("BY") {
            return Err(self.error(format!("se esperaba BY y llegó {}", self.describe())));
        }
        let by = self.targets()?;
        let giving = if self.eat_word("GIVING") {
            self.targets()?
        } else {
            Vec::new()
        };
        if by.is_empty() {
            return Err(self.error("MULTIPLY incompleto"));
        }
        let handlers = self.handlers("END-MULTIPLY")?;
        Ok(StmtKind::Multiply {
            value,
            by,
            giving,
            handlers,
        })
    }

    fn divide(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        if !self.operand_start() {
            return Err(self.error(format!(
                "se esperaba un operando y llegó {}",
                self.describe()
            )));
        }
        let value = self.primary()?;
        let mode = if self.eat_word("INTO") {
            DivideMode::Into
        } else if self.eat_word("BY") {
            DivideMode::By
        } else {
            return Err(self.error(format!("se esperaba INTO o BY y llegó {}", self.describe())));
        };
        let other = self.targets()?;
        let giving = if self.eat_word("GIVING") {
            self.targets()?
        } else {
            Vec::new()
        };
        let remainder = if self.eat_word("REMAINDER") && self.at_identifier() {
            Some(self.reference()?)
        } else {
            None
        };
        if other.is_empty() || (mode == DivideMode::By && giving.is_empty()) {
            return Err(self.error("DIVIDE incompleto"));
        }
        let handlers = self.handlers("END-DIVIDE")?;
        Ok(StmtKind::Divide {
            value,
            mode,
            other,
            giving,
            remainder,
            handlers,
        })
    }

    fn set(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let mut targets = Vec::new();
        while self.at_identifier() {
            targets.push(self.reference()?);
        }
        let mode = if self.eat_word("TO") {
            SetMode::To
        } else if self.eat_word("UP") {
            self.eat_word("BY");
            SetMode::Up
        } else if self.eat_word("DOWN") {
            self.eat_word("BY");
            SetMode::Down
        } else {
            return Err(self.error(format!(
                "se esperaba TO, UP o DOWN y llegó {}",
                self.describe()
            )));
        };
        if matches!(mode, SetMode::To) && self.eat_word("ENTRY") {
            if self.literal().is_none() && self.at_identifier() {
                self.reference()?;
            }
            return Ok(StmtKind::Unsupported("SET TO ENTRY".into()));
        }
        let value = if self.eat_word("TRUE") || self.eat_word("ON") {
            Expr::Bool(true)
        } else if self.eat_word("FALSE") || self.eat_word("OFF") {
            Expr::Bool(false)
        } else {
            self.arith()?
        };
        if targets.is_empty() {
            return Err(self.error("SET sin campos destino"));
        }
        Ok(StmtKind::Set {
            targets,
            mode,
            value,
        })
    }

    fn condition(&mut self) -> Res<Expr> {
        self.last_rel = None;
        self.or_expr()
    }

    fn or_expr(&mut self) -> Res<Expr> {
        let mut left = self.and_expr(true)?;
        let mut terms = 0;
        while self.at_word("OR") {
            terms += 1;
            self.check_terms(terms)?;
            self.pos += 1;
            let right = self.and_expr(false)?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn and_expr(&mut self, first: bool) -> Res<Expr> {
        let mut left = if first {
            self.not_expr()?
        } else {
            self.abbreviated()?
        };
        let mut terms = 0;
        while self.at_word("AND") {
            terms += 1;
            self.check_terms(terms)?;
            self.pos += 1;
            let right = self.abbreviated()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn check_terms(&self, terms: usize) -> Res<()> {
        if terms > MAX_TERMS {
            return Err(self.error(format!(
                "la expresión supera {MAX_TERMS} operadores encadenados"
            )));
        }
        Ok(())
    }

    fn is_boolean(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Rel(..)
            | Expr::Class(..)
            | Expr::Not(_)
            | Expr::And(..)
            | Expr::Or(..)
            | Expr::Bool(_) => true,
            Expr::Ref(reference) => self.conditions.contains(&reference.name),
            _ => false,
        }
    }

    fn abbreviated(&mut self) -> Res<Expr> {
        if let Some((subject, _, _)) = self.last_rel.clone() {
            let start = self.pos;
            self.eat_word("IS");
            let negated = self.eat_word("NOT");
            if self.peek().is_some_and(relop_token) {
                let op = self.relop()?;
                let right = self.arith()?;
                self.last_rel = Some((subject.clone(), op, negated));
                let rel = Expr::Rel(op, Box::new(subject), Box::new(right));
                return Ok(if negated {
                    Expr::Not(Box::new(rel))
                } else {
                    rel
                });
            }
            self.pos = start;
        }
        let expr = self.not_expr()?;
        if !self.is_boolean(&expr)
            && let Some((subject, op, negated)) = self.last_rel.clone()
        {
            let rel = Expr::Rel(op, Box::new(subject), Box::new(expr));
            return Ok(if negated {
                Expr::Not(Box::new(rel))
            } else {
                rel
            });
        }
        Ok(expr)
    }

    fn not_expr(&mut self) -> Res<Expr> {
        if self.at_word("NOT") {
            self.pos += 1;
            self.enter()?;
            let inner = self.not_expr();
            self.leave();
            return Ok(Expr::Not(Box::new(inner?)));
        }
        self.relation()
    }

    fn relop(&mut self) -> Res<RelOp> {
        let Some(token) = self.peek().cloned() else {
            return Err(self.error("se esperaba un operador relacional"));
        };
        self.pos += 1;
        if token.kind == Kind::Op {
            return Ok(match token.text.as_str() {
                ">" => RelOp::Gt,
                "<" => RelOp::Lt,
                ">=" => RelOp::Ge,
                "<=" => RelOp::Le,
                "<>" => RelOp::Ne,
                _ => RelOp::Eq,
            });
        }
        let or_equal = |parser: &mut Self| {
            if parser.at_word("OR") && parser.peek_at(1).is_some_and(|t| t.is_word("EQUAL")) {
                parser.pos += 2;
                parser.eat_word("TO");
                true
            } else {
                false
            }
        };
        Ok(match token.text.as_str() {
            "GREATER" => {
                self.eat_word("THAN");
                if or_equal(self) { RelOp::Ge } else { RelOp::Gt }
            }
            "LESS" => {
                self.eat_word("THAN");
                if or_equal(self) { RelOp::Le } else { RelOp::Lt }
            }
            _ => {
                self.eat_word("TO");
                RelOp::Eq
            }
        })
    }

    fn relation(&mut self) -> Res<Expr> {
        let left = self.arith()?;
        let save = self.pos;
        self.eat_word("IS");
        let negated = self.eat_word("NOT");
        if self.peek().is_some_and(relop_token) {
            let op = self.relop()?;
            let right = self.arith()?;
            self.last_rel = Some((left.clone(), op, negated));
            let rel = Expr::Rel(op, Box::new(left), Box::new(right));
            return Ok(if negated {
                Expr::Not(Box::new(rel))
            } else {
                rel
            });
        }
        let class = match self.peek().map(|t| t.text.as_str()) {
            Some("POSITIVE") => Some(ClassTest::Positive),
            Some("NEGATIVE") => Some(ClassTest::Negative),
            Some("ZERO" | "ZEROS" | "ZEROES") => Some(ClassTest::Zero),
            Some("NUMERIC") => Some(ClassTest::Numeric),
            Some("ALPHABETIC" | "ALPHABETIC-UPPER" | "ALPHABETIC-LOWER") => {
                Some(ClassTest::Alphabetic)
            }
            _ => None,
        };
        if let Some(class) = class {
            self.pos += 1;
            return Ok(Expr::Class(class, Box::new(left), negated));
        }
        self.pos = save;
        Ok(left)
    }

    fn arith(&mut self) -> Res<Expr> {
        let mut left = self.term()?;
        let mut terms = 0;
        while let Some(token) = self.peek()
            && token.kind == Kind::Op
            && (token.text == "+" || token.text == "-")
        {
            terms += 1;
            self.check_terms(terms)?;
            let op = if token.text == "+" {
                ArithOp::Add
            } else {
                ArithOp::Sub
            };
            self.pos += 1;
            let right = self.term()?;
            left = Expr::Arith(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn term(&mut self) -> Res<Expr> {
        let mut left = self.factor()?;
        let mut terms = 0;
        while let Some(token) = self.peek()
            && token.kind == Kind::Op
            && (token.text == "*" || token.text == "/")
        {
            terms += 1;
            self.check_terms(terms)?;
            let op = if token.text == "*" {
                ArithOp::Mul
            } else {
                ArithOp::Div
            };
            self.pos += 1;
            let right = self.factor()?;
            left = Expr::Arith(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn factor(&mut self) -> Res<Expr> {
        let base = self.unary()?;
        if self.peek().is_some_and(|t| t.is_op("**")) {
            self.pos += 1;
            self.enter()?;
            let exponent = self.factor();
            self.leave();
            return Ok(Expr::Arith(
                ArithOp::Pow,
                Box::new(base),
                Box::new(exponent?),
            ));
        }
        Ok(base)
    }

    fn unary(&mut self) -> Res<Expr> {
        if let Some(token) = self.peek()
            && token.kind == Kind::Op
            && (token.text == "-" || token.text == "+")
        {
            let negative = token.text == "-";
            self.pos += 1;
            self.enter()?;
            let inner = self.unary();
            self.leave();
            let inner = inner?;
            return Ok(if negative {
                match inner {
                    Expr::Lit(Literal::Num(text)) => Expr::Lit(Literal::Num(format!("-{text}"))),
                    other => Expr::Neg(Box::new(other)),
                }
            } else {
                inner
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> Res<Expr> {
        let Some(token) = self.peek().cloned() else {
            return Err(self.error("se esperaba un operando y terminó el código"));
        };
        match token.kind {
            Kind::Num => {
                self.pos += 1;
                Ok(Expr::Lit(Literal::Num(token.text)))
            }
            Kind::Str => {
                self.pos += 1;
                Ok(Expr::Lit(text_literal(token)))
            }
            Kind::Op if token.text == "-" || token.text == "+" => self.unary(),
            Kind::LParen => {
                self.pos += 1;
                self.enter()?;
                let inner = self.or_expr();
                self.leave();
                let inner = inner?;
                if !self.at_kind(Kind::RParen) {
                    return Err(self.error(format!("se esperaba ')' y llegó {}", self.describe())));
                }
                self.pos += 1;
                Ok(inner)
            }
            Kind::Word => {
                if let Some(literal) = self.literal() {
                    return Ok(Expr::Lit(literal));
                }
                match token.text.as_str() {
                    "FUNCTION" => {
                        self.pos += 1;
                        let Some(name) = self.peek().map(|t| t.text.clone()) else {
                            return Err(self.error("se esperaba el nombre de la función"));
                        };
                        self.pos += 1;
                        let mut name = name;
                        let mut args = Vec::new();
                        if self.at_kind(Kind::LParen) && !self.refmod_ahead() {
                            self.pos += 1;
                            self.enter()?;
                            while !self.at_kind(Kind::RParen) {
                                if self.eof() {
                                    self.leave();
                                    return Err(self.error("se esperaba ')'"));
                                }
                                self.budget.tick()?;
                                if name == "TRIM"
                                    && (self.at_word("LEADING") || self.at_word("TRAILING"))
                                {
                                    let side =
                                        self.peek().map(|t| t.text.clone()).unwrap_or_default();
                                    name = format!("TRIM {side}");
                                    self.pos += 1;
                                    continue;
                                }
                                args.push(self.arith()?);
                            }
                            self.leave();
                            self.pos += 1;
                        }
                        let call = Expr::Func(name, args);
                        if self.refmod_ahead() {
                            return Ok(match self.slice()? {
                                Some(bounds) => Expr::Slice(Box::new(call), bounds),
                                None => Expr::Func("REFMOD".into(), Vec::new()),
                            });
                        }
                        Ok(call)
                    }
                    "TRUE" => {
                        self.pos += 1;
                        Ok(Expr::Bool(true))
                    }
                    "FALSE" => {
                        self.pos += 1;
                        Ok(Expr::Bool(false))
                    }
                    word if !is_reserved(word) => Ok(Expr::Ref(self.reference()?)),
                    _ => Err(self.error(format!(
                        "se esperaba un operando y llegó {}",
                        self.describe()
                    ))),
                }
            }
            Kind::Bad => Err(
                self.error(if matches!(token.raw.chars().next(), Some('"' | '\'')) {
                    "literal sin cerrar".to_string()
                } else {
                    format!("carácter inesperado {}", self.describe())
                }),
            ),
            _ => Err(self.error(format!(
                "se esperaba un operando y llegó {}",
                self.describe()
            ))),
        }
    }

    fn reference(&mut self) -> Res<Ref> {
        let Some(token) = self.peek().cloned() else {
            return Err(self.error("se esperaba un nombre de campo"));
        };
        self.pos += 1;
        let mut qualifiers = Vec::new();
        while (self.at_word("OF") || self.at_word("IN"))
            && let Some(qualifier) = self.peek_at(1).filter(|t| t.kind == Kind::Word)
        {
            qualifiers.push(qualifier.text.clone());
            self.pos += 2;
        }
        let mut reference = Ref {
            name: token.text.clone(),
            qualifiers,
            subscripts: Vec::new(),
            refmod: false,
            slice: None,
            line: token.line,
        };
        let last = &self.toks[self.pos - 1];
        let adjacent = self.peek().is_some_and(|next| {
            next.kind == Kind::LParen && next.line == last.line && next.col == last.end_col + 1
        });
        let colon = self.refmod_ahead();
        let unknown =
            !self.data_names.contains(&token.text) && !self.conditions.contains(&token.text);
        if self.at_kind(Kind::LParen)
            && (self.arrays.contains(&token.text) || adjacent || colon || unknown)
        {
            if colon {
                reference.refmod = true;
                reference.slice = self.slice()?;
            } else {
                self.pos += 1;
                self.enter()?;
                while !self.at_kind(Kind::RParen) {
                    if self.eof() || self.at_kind(Kind::Period) {
                        self.leave();
                        return Err(self.error("se esperaba ')' al cerrar el subíndice"));
                    }
                    self.budget.tick()?;
                    reference.subscripts.push(self.arith()?);
                }
                self.pos += 1;
                self.leave();
                if self.refmod_ahead() {
                    reference.refmod = true;
                    reference.slice = self.slice()?;
                }
            }
        }
        Ok(reference)
    }

    fn refmod_ahead(&self) -> bool {
        if !self.at_kind(Kind::LParen) {
            return false;
        }
        let mut depth = 0;
        for ahead in &self.toks[self.pos..] {
            match ahead.kind {
                Kind::LParen => depth += 1,
                Kind::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                Kind::Colon if depth == 1 => return true,
                Kind::Period => return false,
                _ => {}
            }
        }
        false
    }

    fn slice(&mut self) -> Res<Option<Bounds>> {
        let start = self.pos;
        self.pos += 1;
        self.enter()?;
        let parsed = self.slice_bounds();
        self.leave();
        match parsed {
            Ok(bounds) => Ok(Some(Box::new(bounds))),
            Err(EngineError::Syntax { .. }) => {
                self.pos = start;
                let mut depth = 0;
                while let Some(ahead) = self.peek() {
                    match ahead.kind {
                        Kind::LParen => depth += 1,
                        Kind::RParen => depth -= 1,
                        Kind::Period => break,
                        _ => {}
                    }
                    self.pos += 1;
                    if depth == 0 {
                        break;
                    }
                }
                Ok(None)
            }
            Err(other) => Err(other),
        }
    }

    fn slice_bounds(&mut self) -> Res<(Expr, Option<Expr>)> {
        let first = self.arith()?;
        if !self.at_kind(Kind::Colon) {
            return Err(self.error("se esperaba ':'"));
        }
        self.pos += 1;
        let length = if self.at_kind(Kind::RParen) {
            None
        } else {
            Some(self.arith()?)
        };
        if !self.at_kind(Kind::RParen) {
            return Err(self.error("se esperaba ')'"));
        }
        self.pos += 1;
        Ok((first, length))
    }
}

fn relop_token(token: &Token) -> bool {
    (token.kind == Kind::Op && matches!(token.text.as_str(), ">" | "<" | "=" | ">=" | "<=" | "<>"))
        || (token.kind == Kind::Word
            && matches!(token.text.as_str(), "GREATER" | "LESS" | "EQUAL" | "EQUALS"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cobol::lexer::lex;

    fn program(code: &str) -> Result<Program, EngineError> {
        let budget = Budget::unlimited();
        let tokens = lex(code, &budget)?;
        parse(&tokens, &budget)
    }

    #[test]
    fn parses_snippet_with_nested_if() {
        let parsed = program(
            "IF A > 0\n  IF B = 1 DISPLAY 'X' ELSE DISPLAY 'Y' END-IF\nELSE\n  DISPLAY 'Z'\nEND-IF",
        )
        .expect("parse");
        assert_eq!(parsed.leading.len(), 1);
        let StmtKind::If {
            then_body,
            else_body,
            ..
        } = &parsed.leading[0].kind
        else {
            panic!("expected IF");
        };
        assert_eq!(then_body.len(), 1);
        assert_eq!(else_body.as_ref().map(Vec::len), Some(1));
    }

    #[test]
    fn parses_word_relations_and_abbreviations() {
        let parsed =
            program("IF A IS NOT GREATER THAN OR EQUAL TO 5 AND < 10 OR = 20 DISPLAY 'OK'.")
                .expect("parse");
        let StmtKind::If { cond, .. } = &parsed.leading[0].kind else {
            panic!("expected IF");
        };
        let Expr::Or(left, right) = cond else {
            panic!("expected OR, got {cond:?}");
        };
        assert!(matches!(left.as_ref(), Expr::And(..)));
        assert!(matches!(right.as_ref(), Expr::Rel(RelOp::Eq, ..)));
    }

    #[test]
    fn abbreviated_relation_accepts_is_after_and() {
        let parsed = program(
            "IF A(1:1) IS EQUAL TO B(1:1) AND IS EQUAL TO 1 DISPLAY 'OK' END-DISPLAY END-IF",
        )
        .expect("parse");
        let StmtKind::If { cond, .. } = &parsed.leading[0].kind else {
            panic!("expected IF");
        };
        let Expr::And(left, right) = cond else {
            panic!("expected AND, got {cond:?}");
        };
        let (Expr::Rel(RelOp::Eq, subject, _), Expr::Rel(RelOp::Eq, repeated, value)) =
            (left.as_ref(), right.as_ref())
        else {
            panic!("expected two equalities, got {cond:?}");
        };
        assert_eq!(repeated, subject);
        assert_eq!(value.as_ref(), &Expr::Lit(Literal::Num("1".into())));
    }

    #[test]
    fn period_closes_open_scopes() {
        let parsed = program("MAIN.\n  IF A > 1 DISPLAY 'A'\n  DISPLAY 'B'.\n  DISPLAY 'C'.")
            .expect("parse");
        assert_eq!(parsed.units.len(), 1);
        assert_eq!(parsed.units[0].body.len(), 2);
    }

    #[test]
    fn user_names_may_start_with_end() {
        let parsed = program(
            "DATA DIVISION.\nWORKING-STORAGE SECTION.\n01 END-OF-FILE PIC X.\nPROCEDURE DIVISION.\nMAIN-PARA.\n    PERFORM UNTIL END-OF-FILE = 'Y'\n        MOVE 'Y' TO END-OF-FILE\n    END-PERFORM.\n    PERFORM END-ROUTINE.\n    STOP RUN.\nEND-ROUTINE.\n    DISPLAY END-OF-FILE.",
        )
        .expect("parse");
        assert!(parsed.units.iter().any(|unit| unit.name == "END-ROUTINE"));
    }

    #[test]
    fn reports_dangling_end_if_with_position() {
        let error = program("DISPLAY 'A'\nEND-IF").expect_err("should fail");
        assert_eq!(
            error,
            EngineError::syntax(2, 1, "END-IF no cierra ninguna sentencia abierta")
        );
    }

    #[test]
    fn reports_missing_end_perform() {
        let error = program("PERFORM UNTIL A > 1\n DISPLAY 'X'.").expect_err("should fail");
        assert!(matches!(error, EngineError::Syntax { line: 2, .. }));
    }

    #[test]
    fn rejects_excessive_nesting() {
        let mut code = String::new();
        for _ in 0..70 {
            code.push_str("IF A > 1 ");
        }
        code.push_str("DISPLAY 'X'.");
        assert!(matches!(program(&code), Err(EngineError::TooDeep { .. })));
    }

    #[test]
    fn skips_stray_text_before_the_first_division() {
        let parsed = program(
            "$SET SOURCEFORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 WS-A PIC 9 VALUE 1.\nPROCEDURE DIVISION.\nMAIN.\n    DISPLAY WS-A.\n    STOP RUN.",
        )
        .expect("parse");
        assert_eq!(parsed.program_id.as_deref(), Some("DEMO"));
        assert!(parsed.has_data_division);
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.units.len(), 1);
        assert_eq!(parsed.units[0].name, "MAIN");
        assert_eq!(parsed.issues.len(), 1);
        assert_eq!(parsed.issues[0].line, 1);
        assert!(matches!(parsed.issues[0].kind, IssueKind::Unknown));
    }

    #[test]
    fn source_format_directive_does_not_hide_the_data_division() {
        let parsed = program(
            ">>SOURCE FORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 WS-TABLA.\n   05 WS-VAL PIC 9(3) OCCURS 3 TIMES.\n01 WS-FLAG PIC X VALUE 'N'.\n   88 WS-LISTO VALUE 'S'.\nPROCEDURE DIVISION.\nMAIN.\n    STOP RUN.",
        )
        .expect("parse");
        assert!(parsed.issues.is_empty());
        assert_eq!(parsed.items.len(), 4);
        assert_eq!(parsed.items[1].occurs, Some(3));
        assert_eq!(parsed.items[3].level, 88);
        assert_eq!(parsed.items[3].conditions.len(), 1);
        assert_eq!(parsed.units.len(), 1);
    }

    #[test]
    fn parses_data_items_with_conditions() {
        let parsed = program(
            "WORKING-STORAGE SECTION.\n01 WS-FLAG PIC X VALUE 'N'.\n   88 WS-DONE VALUE 'S' 'Y'.\n01 WS-TABLE.\n   05 WS-ITEM PIC 9(3) OCCURS 5 TIMES.",
        )
        .expect("parse");
        assert_eq!(parsed.items.len(), 4);
        assert_eq!(parsed.items[1].conditions.len(), 2);
        assert_eq!(parsed.items[3].occurs, Some(5));
    }

    #[test]
    fn accept_from_source_falls_back_to_unsupported_form() {
        let parsed = program("ACCEPT WS-X FROM DATE DISPLAY 'A' END-DISPLAY").expect("parse");
        assert_eq!(parsed.leading.len(), 2);
        assert!(matches!(
            &parsed.leading[0].kind,
            StmtKind::Unsupported(form) if form == "ACCEPT FROM DATE"
        ));
    }

    #[test]
    fn display_upon_and_screen_clauses_after_options() {
        let upon_crt = program("DISPLAY 'A' UPON CRT").expect("parse");
        assert!(matches!(upon_crt.leading[0].kind, StmtKind::DisplayScreen));
        let upon_sysout = program("DISPLAY 'A' UPON SYSOUT").expect("parse");
        assert!(matches!(
            upon_sysout.leading[0].kind,
            StmtKind::Display { .. }
        ));
        let advancing = program("DISPLAY 'A' WITH NO ADVANCING LINE 3").expect("parse");
        assert!(matches!(advancing.leading[0].kind, StmtKind::DisplayScreen));
    }

    #[test]
    fn sort_description_in_file_section_is_recorded_without_name() {
        let parsed = program(
            "IDENTIFICATION DIVISION.\nPROGRAM-ID. DEMO.\nDATA DIVISION.\nFILE SECTION.\nSD SORTF.\nWORKING-STORAGE SECTION.\n01 WS-X PIC 9.\nPROCEDURE DIVISION.\nMAIN.\n    STOP RUN.",
        )
        .expect("parse");
        assert_eq!(parsed.files.len(), 1);
        assert!(parsed.files[0].name.is_empty());
        assert!(
            parsed
                .issues
                .iter()
                .any(|issue| matches!(issue.kind, IssueKind::FileDescription))
        );
    }

    #[test]
    fn parses_goto_targets_qualifiers_and_depending() {
        let parsed = program(
            "PROCEDURE DIVISION.\nSEC-A SECTION.\nP1.\n    GO TO P2\n    GO TO P2 OF SEC-A\n    GO TO 100\n    GO TO P1 P2 DEPENDING ON WS-N\n    GO TO.\nP2.\n    EXIT.\n100.\n    EXIT.",
        )
        .expect("parse");
        let body = &parsed.units[1].body;
        assert_eq!(
            body[0].kind,
            StmtKind::GoTo {
                targets: vec![GoToTarget {
                    name: "P2".into(),
                    section: None,
                }],
                depending: false,
            }
        );
        assert_eq!(
            body[1].kind,
            StmtKind::GoTo {
                targets: vec![GoToTarget {
                    name: "P2".into(),
                    section: Some("SEC-A".into()),
                }],
                depending: false,
            }
        );
        assert_eq!(
            body[2].kind,
            StmtKind::GoTo {
                targets: vec![GoToTarget {
                    name: "100".into(),
                    section: None,
                }],
                depending: false,
            }
        );
        assert_eq!(
            body[3].kind,
            StmtKind::GoTo {
                targets: vec![
                    GoToTarget {
                        name: "P1".into(),
                        section: None,
                    },
                    GoToTarget {
                        name: "P2".into(),
                        section: None,
                    },
                ],
                depending: true,
            }
        );
        assert_eq!(
            body[4].kind,
            StmtKind::GoTo {
                targets: Vec::new(),
                depending: false,
            }
        );
    }
}
