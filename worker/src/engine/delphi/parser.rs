use super::ast::{
    BinOp, Body, CaseArm, CaseLabel, ClassDef, Decl, Except, Expr, FieldDecl, Handler, Member,
    MethodDecl, Mode, Param, ParamMode, Program, PropDecl, Routine, RoutineKind, SetItem, Stmt,
    StmtKind, TypeDef, TypeRef, UnOp, Vis,
};
use super::generics;
use super::lexer::{Kind, Token};
use crate::engine::{Budget, EngineError, MAX_DEPTH, MAX_TERMS};

type Res<T> = Result<T, EngineError>;

const RESERVED: &[&str] = &[
    "and",
    "array",
    "as",
    "asm",
    "begin",
    "case",
    "class",
    "const",
    "constructor",
    "destructor",
    "div",
    "do",
    "downto",
    "else",
    "end",
    "except",
    "exports",
    "file",
    "finalization",
    "finally",
    "for",
    "function",
    "goto",
    "if",
    "implementation",
    "in",
    "inherited",
    "initialization",
    "interface",
    "is",
    "label",
    "library",
    "mod",
    "nil",
    "not",
    "object",
    "of",
    "or",
    "packed",
    "procedure",
    "program",
    "property",
    "raise",
    "record",
    "repeat",
    "resourcestring",
    "set",
    "shl",
    "shr",
    "then",
    "threadvar",
    "to",
    "try",
    "type",
    "unit",
    "until",
    "uses",
    "var",
    "while",
    "with",
    "xor",
];

const DIRECTIVES: &[&str] = &[
    "overload",
    "inline",
    "noinline",
    "stdcall",
    "cdecl",
    "register",
    "pascal",
    "safecall",
    "winapi",
    "mwpascal",
    "cppdecl",
    "oldfpccall",
    "softfloat",
    "hardfloat",
    "vectorcall",
    "sysv_abi_default",
    "sysv_abi_cdecl",
    "ms_abi_default",
    "ms_abi_cdecl",
    "virtual",
    "override",
    "abstract",
    "static",
    "dynamic",
    "reintroduce",
    "assembler",
    "platform",
    "deprecated",
    "experimental",
    "unimplemented",
    "export",
    "nostackframe",
    "noreturn",
    "interrupt",
    "iocheck",
    "varargs",
    "far",
    "near",
    "far16",
    "local",
    "cvar",
    "saveregisters",
    "rtlproc",
    "compilerproc",
    "final",
    "sealed",
];

const PROC_TYPE_DIRECTIVES: &[&str] = &[
    "stdcall",
    "cdecl",
    "register",
    "pascal",
    "safecall",
    "winapi",
    "mwpascal",
    "cppdecl",
    "oldfpccall",
    "softfloat",
    "hardfloat",
    "vectorcall",
    "sysv_abi_default",
    "sysv_abi_cdecl",
    "ms_abi_default",
    "ms_abi_cdecl",
    "varargs",
    "far",
    "near",
];

pub fn is_reserved(word: &str) -> bool {
    RESERVED.contains(&word)
}

struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    depth: usize,
    budget: &'a Budget,
    notes: Vec<(usize, String)>,
    noted: Vec<&'static str>,
}

pub fn parse(tokens: &[Token], budget: &Budget) -> Res<Program> {
    parse_mode(tokens, Mode::Delphi, budget)
}

pub fn parse_mode(tokens: &[Token], mode: Mode, budget: &Budget) -> Res<Program> {
    if let Some(bad) = tokens.iter().find(|token| token.kind == Kind::Bad) {
        return Err(EngineError::syntax(
            bad.line,
            bad.col,
            format!("carácter inesperado '{}'", bad.text),
        ));
    }
    let mut parser = Parser {
        toks: tokens,
        pos: 0,
        depth: 0,
        budget,
        notes: Vec::new(),
        noted: Vec::new(),
    };
    let mut program = parser.program()?;
    program.mode = mode;
    if let Some(line) = generics::expand(&mut program) {
        parser.generics_note(true, line);
    }
    program.notes = parser.notes;
    Ok(program)
}

fn join(tokens: &[Token]) -> String {
    let mut out = String::new();
    let mut previous: Option<&Token> = None;
    let mut before: Option<&Token> = None;
    for token in tokens {
        let text = match token.kind {
            Kind::Str => format!("'{}'", token.text.replace('\'', "''")),
            _ => token.raw.clone(),
        };
        let postfix = |token: &Token, before: Option<&Token>| {
            token.is_sym("^")
                && before.is_some_and(|before| {
                    before.kind == Kind::Ident
                        || before.is_sym(")")
                        || before.is_sym("]")
                        || before.is_sym("^")
                })
        };
        if let Some(previous) = previous {
            let tight_before = token.kind == Kind::Sym
                && (matches!(token.text.as_str(), ";" | "," | ")" | "]" | "." | "..")
                    || postfix(token, Some(previous)));
            let tight_after = (previous.kind == Kind::Sym
                && matches!(previous.text.as_str(), "(" | "[" | "." | "@" | ".."))
                || (previous.is_sym("^") && !postfix(previous, before));
            let call =
                token.is_sym("(") && previous.kind == Kind::Ident && !is_reserved(&previous.key);
            let index =
                token.is_sym("[") && previous.kind == Kind::Ident && !is_reserved(&previous.key);
            if !(tight_before || tight_after || call || index) {
                out.push(' ');
            }
        }
        out.push_str(&text);
        before = previous;
        previous = Some(token);
    }
    out
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.toks.get(self.pos)
    }

    fn peek_at(&self, offset: usize) -> Option<&'a Token> {
        self.toks.get(self.pos + offset)
    }

    fn at(&self, keyword: &str) -> bool {
        self.peek().is_some_and(|token| token.is(keyword))
    }

    fn at_sym(&self, symbol: &str) -> bool {
        self.peek().is_some_and(|token| token.is_sym(symbol))
    }

    fn eat(&mut self, keyword: &str) -> bool {
        if self.at(keyword) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn eat_sym(&mut self, symbol: &str) -> bool {
        if self.at_sym(symbol) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn note(&mut self, kind: &'static str, line: usize, message: &str) {
        if !self.noted.contains(&kind) {
            self.noted.push(kind);
            self.notes.push((line, message.to_string()));
        }
    }

    fn skip_attributes(&mut self) -> Res<bool> {
        let mut any = false;
        while self.at_sym("[") {
            let line = self.line();
            let mut level = 0usize;
            loop {
                self.budget.tick()?;
                let Some(token) = self.peek() else {
                    return Err(self.expected("']'"));
                };
                self.pos += 1;
                if token.is_sym("[") {
                    level += 1;
                } else if token.is_sym("]") {
                    level -= 1;
                    if level == 0 {
                        break;
                    }
                }
            }
            any = true;
            self.note(
                "attributes",
                line,
                "Atributos [..] descartados; revisar si el comportamiento depende de ellos",
            );
        }
        Ok(any)
    }

    fn skip_angles(&mut self) -> Res<()> {
        let mut level = 0usize;
        loop {
            self.budget.tick()?;
            let Some(token) = self.peek() else {
                return Err(self.expected("'>'"));
            };
            if token.is("begin") || token.is("end") {
                return Err(self.expected("'>'"));
            }
            self.pos += 1;
            if token.is_sym("<") {
                level += 1;
            } else if token.is_sym(">") {
                level = level.saturating_sub(1);
                if level == 0 {
                    return Ok(());
                }
            }
        }
    }

    fn generic_ahead(&self) -> bool {
        let mut level = 0usize;
        let mut offset = 0;
        while let Some(token) = self.peek_at(offset) {
            offset += 1;
            if offset > 64 {
                return false;
            }
            if token.is_sym("<") {
                level += 1;
            } else if token.is_sym(">") {
                level -= 1;
                if level == 0 {
                    return self.peek_at(offset).is_some_and(|next| {
                        next.kind == Kind::Sym
                            && matches!(next.text.as_str(), "." | "(" | ")" | "," | ";" | "]")
                    });
                }
            } else if !(token.is_sym(".") || token.is_sym(",")) {
                let word = token.kind == Kind::Ident
                    && (!is_reserved(&token.key) || token.key == "string");
                if !word {
                    return false;
                }
            }
        }
        false
    }

    fn line(&self) -> usize {
        self.peek()
            .or_else(|| self.toks.last())
            .map(|token| token.line)
            .unwrap_or(1)
    }

    fn describe(&self) -> String {
        match self.peek() {
            Some(token) => format!("'{}'", token.raw.chars().take(30).collect::<String>()),
            None => "el fin del código".to_string(),
        }
    }

    fn error(&self, message: impl Into<String>) -> EngineError {
        let (line, col) = match self.peek() {
            Some(token) => (token.line, token.col),
            None => self
                .toks
                .last()
                .map(|token| (token.line, token.col + token.raw.chars().count()))
                .unwrap_or((1, 1)),
        };
        EngineError::syntax(line, col, message)
    }

    fn expected(&self, what: &str) -> EngineError {
        self.error(format!(
            "se esperaba {what} y se encontró {}",
            self.describe()
        ))
    }

    fn expect(&mut self, keyword: &str) -> Res<()> {
        if self.eat(keyword) {
            Ok(())
        } else {
            Err(self.expected(&format!("'{keyword}'")))
        }
    }

    fn expect_sym(&mut self, symbol: &str) -> Res<()> {
        if self.eat_sym(symbol) {
            Ok(())
        } else {
            Err(self.expected(&format!("'{symbol}'")))
        }
    }

    fn ident(&mut self) -> Res<String> {
        match self.peek() {
            Some(token) if token.kind == Kind::Ident && !is_reserved(&token.key) => {
                self.pos += 1;
                Ok(token.text.clone())
            }
            Some(token) if token.kind == Kind::Ident && token.key == "string" => {
                self.pos += 1;
                Ok(token.text.clone())
            }
            _ => Err(self.expected("un identificador")),
        }
    }

    fn at_section_end(&self) -> bool {
        self.at_visibility()
            && !self
                .peek_at(1)
                .is_some_and(|token| token.is_sym("=") || token.is_sym(":") || token.is_sym("<"))
    }

    fn at_visibility(&self) -> bool {
        self.at("private")
            || self.at("protected")
            || self.at("public")
            || self.at("published")
            || (self.at("strict")
                && self
                    .peek_at(1)
                    .is_some_and(|token| token.is("private") || token.is("protected")))
    }

    fn at_ident(&self) -> bool {
        self.peek()
            .is_some_and(|token| token.kind == Kind::Ident && !is_reserved(&token.key))
    }

    fn at_hint(&self) -> bool {
        self.at("platform")
            || self.at("deprecated")
            || self.at("experimental")
            || self.at("unimplemented")
            || (self.at("library")
                && self
                    .peek_at(1)
                    .is_some_and(|token| token.is_sym(";") || token.kind == Kind::Str))
    }

    fn at_generic_routine(&self) -> bool {
        self.at("generic")
            && self.peek_at(1).is_some_and(|token| {
                token.is("procedure")
                    || token.is("function")
                    || token.is("constructor")
                    || token.is("destructor")
                    || token.is("class")
            })
    }

    fn at_generic_type(&self) -> bool {
        self.at("generic")
            && self
                .peek_at(1)
                .is_some_and(|token| token.kind == Kind::Ident && !is_reserved(&token.key))
    }

    fn at_operator(&self) -> bool {
        self.at("operator")
            && self
                .peek_at(1)
                .is_some_and(|token| !token.is_sym(":") && !token.is_sym("=") && !token.is_sym(","))
    }

    fn at_specialize(&self) -> bool {
        self.at("specialize")
            && self.peek_at(1).is_some_and(|token| {
                token.kind == Kind::Ident && (!is_reserved(&token.key) || token.key == "string")
            })
    }

    fn at_routine_directive(&self) -> bool {
        let Some(token) = self.peek() else {
            return false;
        };
        if token.kind != Kind::Ident {
            return false;
        }
        DIRECTIVES.contains(&token.key.as_str())
            || matches!(
                token.key.as_str(),
                "forward"
                    | "external"
                    | "weakexternal"
                    | "public"
                    | "alias"
                    | "section"
                    | "message"
                    | "dispid"
                    | "internproc"
                    | "internconst"
            )
            || (token.key == "library"
                && self
                    .peek_at(1)
                    .is_some_and(|next| next.is_sym(";") || next.kind == Kind::Str))
    }

    fn enter(&mut self) -> Res<()> {
        self.depth += 1;
        self.budget.tick()?;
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
        join(&self.toks[start..self.pos.min(self.toks.len())])
    }

    fn program(&mut self) -> Res<Program> {
        let mut program = Program::default();
        if self.at("program") || self.at("library") {
            let is_library = self.at("library");
            program.header_line = self.line();
            self.pos += 1;
            program.name = Some(self.ident()?);
            if self.eat_sym("(") {
                while !self.at_sym(")") && self.peek().is_some() {
                    self.pos += 1;
                }
                self.expect_sym(")")?;
            }
            self.expect_sym(";")?;
            program.uses.extend(self.uses()?);
            self.declarations(&mut program.decls, &mut program.routines, false)?;
            program.interface_decls = program.decls.len();
            if is_library && self.eat("end") {
                self.expect_sym(".")?;
                program.body = Some(Vec::new());
                self.trailing()?;
                return Ok(program);
            }
            self.expect("begin")?;
            let body = self.list(&["end"])?;
            self.expect("end")?;
            self.expect_sym(".")?;
            program.body = Some(body);
            self.trailing()?;
            return Ok(program);
        }
        if self.at("unit") {
            program.unit = true;
            program.header_line = self.line();
            self.pos += 1;
            let mut name = self.ident()?;
            while self.eat_sym(".") {
                name = format!("{name}.{}", self.ident()?);
            }
            program.name = Some(name);
            self.skip_hints();
            self.expect_sym(";")?;
            self.expect("interface")?;
            program.uses.extend(self.uses()?);
            let mut headers = Vec::new();
            self.declarations(&mut program.decls, &mut headers, true)?;
            program.interface_decls = program.decls.len();
            for decl in &program.decls {
                match decl {
                    Decl::Type { name, def, .. } => {
                        program.public_types.push(name.to_ascii_lowercase());
                        if let TypeDef::Enum(values) = def {
                            program
                                .public_values
                                .extend(values.iter().map(|(name, _)| name.to_ascii_lowercase()));
                        }
                    }
                    Decl::Const { name, .. } => {
                        program.public_values.push(name.to_ascii_lowercase())
                    }
                    Decl::Var { names, .. } => program
                        .public_values
                        .extend(names.iter().map(|name| name.to_ascii_lowercase())),
                }
            }
            program.interface = headers
                .iter()
                .map(|routine| routine.name.to_ascii_lowercase())
                .collect();
            self.expect("implementation")?;
            program.implementation_uses.extend(self.uses()?);
            self.declarations(&mut program.decls, &mut program.routines, false)?;
            if self.eat("initialization") || self.eat("begin") {
                let body = self.list(&["end", "finalization"])?;
                if self.eat("finalization") {
                    let _ = self.list(&["end"])?;
                }
                program.initialization = Some(body);
            } else if self.eat("finalization") {
                let _ = self.list(&["end"])?;
            }
            self.expect("end")?;
            self.expect_sym(".")?;
            self.trailing()?;
            return Ok(program);
        }
        self.declarations(&mut program.decls, &mut program.routines, false)?;
        program.interface_decls = program.decls.len();
        if self.peek().is_none() {
            return Ok(program);
        }
        let mut body = self.list(&[])?;
        if self.eat_sym(".") {
            self.trailing()?;
        }
        if self.peek().is_some() {
            return Err(self.expected("';' o el fin de la sentencia"));
        }
        if body.len() == 1
            && let StmtKind::Compound(inner) = &body[0].kind
        {
            body = inner.clone();
        }
        program.body = Some(body);
        Ok(program)
    }

    fn trailing(&self) -> Res<()> {
        match self.peek() {
            None => Ok(()),
            Some(_) => Err(self.error(format!(
                "código después del final del programa: {}",
                self.describe()
            ))),
        }
    }

    fn uses(&mut self) -> Res<Vec<(String, usize)>> {
        let mut out = Vec::new();
        if self.eat("uses") {
            loop {
                let line = self.line();
                let mut name = self.ident()?;
                while self.eat_sym(".") {
                    name = format!("{name}.{}", self.ident()?);
                }
                out.push((name, line));
                if self.eat("in") {
                    match self.peek() {
                        Some(token) if token.kind == Kind::Str => self.pos += 1,
                        _ => return Err(self.expected("una ruta de unidad")),
                    }
                }
                if !self.eat_sym(",") {
                    break;
                }
            }
            self.expect_sym(";")?;
        }
        Ok(out)
    }

    fn declarations(
        &mut self,
        decls: &mut Vec<Decl>,
        routines: &mut Vec<Routine>,
        headers_only: bool,
    ) -> Res<()> {
        loop {
            self.budget.tick()?;
            if self.at_sym("[") {
                self.skip_attributes()?;
            } else if self.eat("exports") {
                while !self.at_sym(";") && self.peek().is_some() {
                    self.pos += 1;
                }
                self.expect_sym(";")?;
            } else if self.eat("var") || self.eat("threadvar") {
                self.var_section(decls)?;
            } else if self.eat("const") || self.eat("resourcestring") {
                self.const_section(decls)?;
            } else if self.eat("type") {
                self.type_section(decls)?;
            } else if self.eat("label") {
                loop {
                    match self.peek() {
                        Some(token) if matches!(token.kind, Kind::Ident | Kind::Int) => {
                            self.pos += 1
                        }
                        _ => return Err(self.expected("una etiqueta")),
                    }
                    if !self.eat_sym(",") {
                        break;
                    }
                }
                self.expect_sym(";")?;
            } else if self.at("property") {
                let _ = self.prop_decl()?;
            } else if self.at_operator() {
                let routine = self.operator_decl(headers_only)?;
                routines.push(routine);
            } else if self.at("procedure")
                || self.at("function")
                || self.at("constructor")
                || self.at("destructor")
                || self.at_generic_routine()
                || (self.at("class")
                    && self.peek_at(1).is_some_and(|token| {
                        token.is("procedure")
                            || token.is("function")
                            || token.is("constructor")
                            || token.is("destructor")
                            || token.is("generic")
                            || token.is("operator")
                    }))
            {
                let routine = self.routine(headers_only)?;
                routines.push(routine);
            } else {
                return Ok(());
            }
        }
    }

    fn var_section(&mut self, decls: &mut Vec<Decl>) -> Res<()> {
        while (self.at_ident() || self.at_sym("["))
            && !self.at_generic_routine()
            && !self.at_operator()
        {
            if self.skip_attributes()? {
                continue;
            }
            let start = self.pos;
            let line = self.line();
            let mut names = vec![self.ident()?];
            while self.eat_sym(",") {
                names.push(self.ident()?);
            }
            self.expect_sym(":")?;
            let ty = self.type_ref()?;
            let init = if self.eat("absolute") {
                let _ = self.expr()?;
                None
            } else if self.eat_sym("=") {
                if self.at_sym("(") {
                    let saved = (self.pos, self.notes.len(), self.noted.len(), self.depth);
                    match self.expr() {
                        Ok(expr) if self.at_sym(";") || self.at_hint() => Some(expr),
                        Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                            return Err(error);
                        }
                        _ => {
                            self.pos = saved.0;
                            self.notes.truncate(saved.1);
                            self.noted.truncate(saved.2);
                            self.depth = saved.3;
                            let begin = self.pos;
                            self.skip_balanced()?;
                            Some(Expr::Name(format!("({})", self.text(begin))))
                        }
                    }
                } else {
                    Some(self.expr()?)
                }
            } else {
                None
            };
            self.skip_hints();
            self.expect_sym(";")?;
            loop {
                if self.at("cvar") || self.at("export") {
                    self.pos += 1;
                    self.eat_sym(";");
                } else if self.at("external") {
                    self.pos += 1;
                    while !self.at_sym(";") && self.peek().is_some() {
                        self.pos += 1;
                    }
                    self.eat_sym(";");
                } else if self.at("public")
                    && self
                        .peek_at(1)
                        .is_some_and(|token| token.is("name") || token.is("alias"))
                {
                    self.pos += 2;
                    self.eat_sym(":");
                    let _ = self.expr()?;
                    self.eat_sym(";");
                } else {
                    break;
                }
            }
            decls.push(Decl::Var {
                names,
                ty,
                init,
                line,
                text: self.text(start),
            });
        }
        Ok(())
    }

    fn const_section(&mut self, decls: &mut Vec<Decl>) -> Res<()> {
        while (self.at_ident() || self.at_sym("["))
            && !self.at_generic_routine()
            && !self.at_operator()
            && !self.at_section_end()
        {
            if self.skip_attributes()? {
                continue;
            }
            let start = self.pos;
            let line = self.line();
            let name = self.ident()?;
            let ty = if self.eat_sym(":") {
                Some(self.type_ref()?)
            } else {
                None
            };
            self.expect_sym("=")?;
            let value = if self.at_sym("(") && ty.is_some() {
                let begin = self.pos;
                self.skip_balanced()?;
                Expr::Name(format!("({})", self.text(begin)))
            } else {
                self.expr()?
            };
            self.skip_hints();
            self.expect_sym(";")?;
            decls.push(Decl::Const {
                name,
                ty,
                value,
                line,
                text: self.text(start),
            });
        }
        Ok(())
    }

    fn skip_hints(&mut self) {
        while self.at_hint() {
            self.pos += 1;
            if self.peek().is_some_and(|token| token.kind == Kind::Str) {
                self.pos += 1;
            }
        }
    }

    fn skip_balanced(&mut self) -> Res<()> {
        let mut level = 0usize;
        loop {
            let Some(token) = self.peek() else {
                return Err(self.expected("')'"));
            };
            self.pos += 1;
            if token.is_sym("(") {
                level += 1;
            } else if token.is_sym(")") {
                level = level.saturating_sub(1);
                if level == 0 {
                    return Ok(());
                }
            }
        }
    }

    fn type_section(&mut self, decls: &mut Vec<Decl>) -> Res<()> {
        while (self.at_ident() || self.at_sym("["))
            && !self.at_generic_routine()
            && !self.at_operator()
            && !self.at_section_end()
        {
            if self.skip_attributes()? {
                continue;
            }
            let start = self.pos;
            let line = self.line();
            if self.at_generic_type() {
                self.pos += 1;
            }
            let name = self.ident()?;
            let params = if self.at_sym("<") {
                self.generic_params()?
            } else {
                Vec::new()
            };
            let generic = !params.is_empty();
            self.expect_sym("=")?;
            self.eat("type");
            let packed_structured = (self.at("packed") || self.at("bitpacked"))
                && self.peek_at(1).is_some_and(|token| {
                    token.is("record")
                        || token.is("class")
                        || token.is("object")
                        || token.is("interface")
                        || token.is("dispinterface")
                });
            let def = if self.at_sym("(") {
                self.pos += 1;
                let mut values = Vec::new();
                loop {
                    let item = self.ident()?;
                    let value = if self.eat_sym("=") || self.eat_sym(":=") {
                        Some(self.expr()?)
                    } else {
                        None
                    };
                    values.push((item, value));
                    if !self.eat_sym(",") {
                        break;
                    }
                }
                self.expect_sym(")")?;
                TypeDef::Enum(values)
            } else if self.at("helper") {
                self.generics_note(generic, line);
                self.structured()?;
                TypeDef::Structured("helper".into())
            } else if packed_structured
                || self.at("record")
                || self.at("class")
                || self.at("object")
                || self.at("interface")
                || self.at("dispinterface")
            {
                if packed_structured {
                    self.pos += 1;
                }
                let keyword = self
                    .peek()
                    .map(|token| token.key.clone())
                    .unwrap_or_default();
                match keyword.as_str() {
                    "class" => self.class_or_structured(params, line)?,
                    "interface" if !generic => self.interface_or_structured()?,
                    "record" if !generic => self.record_or_structured()?,
                    _ => {
                        self.generics_note(generic, line);
                        self.structured()?;
                        TypeDef::Structured(keyword)
                    }
                }
            } else {
                self.generics_note(generic, line);
                TypeDef::Alias(self.type_ref()?)
            };
            self.skip_hints();
            self.expect_sym(";")?;
            decls.push(Decl::Type {
                name,
                def,
                line,
                text: self.text(start),
            });
        }
        Ok(())
    }

    fn generics_note(&mut self, generic: bool, line: usize) {
        if generic {
            self.note(
                "generics",
                line,
                "Tipos genéricos reconocidos pero no traducidos",
            );
        }
    }

    fn generic_params(&mut self) -> Res<Vec<String>> {
        self.expect_sym("<")?;
        let mut names = Vec::new();
        let mut expecting = true;
        let mut level = 1usize;
        loop {
            self.budget.tick()?;
            let Some(token) = self.peek() else {
                return Err(self.expected("'>'"));
            };
            if token.is("begin") || token.is("end") {
                return Err(self.expected("'>'"));
            }
            self.pos += 1;
            if token.is_sym("<") {
                level += 1;
            } else if token.is_sym(">") {
                level -= 1;
                if level == 0 {
                    return Ok(names);
                }
            } else if level == 1 && token.is_sym(":") {
                expecting = false;
            } else if level == 1 && token.is_sym(";") {
                expecting = true;
            } else if level == 1 && token.is_sym(",") {
                continue;
            } else if expecting && level == 1 && token.kind == Kind::Ident {
                names.push(token.text.clone());
            }
        }
    }

    fn generic_args(&mut self) -> Res<Vec<TypeRef>> {
        self.expect_sym("<")?;
        let mut args = vec![self.type_ref()?];
        while self.eat_sym(",") {
            args.push(self.type_ref()?);
        }
        self.expect_sym(">")?;
        Ok(args)
    }

    fn interface_or_structured(&mut self) -> Res<TypeDef> {
        let saved = (self.pos, self.notes.len(), self.noted.len(), self.depth);
        let forward = self.peek_at(1).is_some_and(|token| token.is_sym(";"));
        if !forward {
            match self.interface_def() {
                Ok(def) => return Ok(TypeDef::Class(def)),
                Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                    return Err(error);
                }
                Err(_) => {
                    self.pos = saved.0;
                    self.notes.truncate(saved.1);
                    self.noted.truncate(saved.2);
                    self.depth = saved.3;
                }
            }
        }
        self.structured()?;
        Ok(TypeDef::Structured("interface".into()))
    }

    fn record_or_structured(&mut self) -> Res<TypeDef> {
        let saved = (self.pos, self.notes.len(), self.noted.len(), self.depth);
        let mut variant = false;
        match self.record_def() {
            Ok(Some(def)) => return Ok(TypeDef::Class(def)),
            Ok(None) => variant = true,
            Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                return Err(error);
            }
            Err(_) => {}
        }
        self.pos = saved.0;
        self.notes.truncate(saved.1);
        self.noted.truncate(saved.2);
        self.depth = saved.3;
        self.structured()?;
        Ok(TypeDef::Structured(
            if variant { "record variant" } else { "record" }.into(),
        ))
    }

    fn record_def(&mut self) -> Res<Option<ClassDef>> {
        self.expect("record")?;
        let Some(members) = self.member_list(true)? else {
            return Ok(None);
        };
        Ok(Some(ClassDef {
            base: None,
            interfaces: Vec::new(),
            members,
            interface: false,
            record: true,
            params: Vec::new(),
        }))
    }

    fn interface_def(&mut self) -> Res<ClassDef> {
        self.expect("interface")?;
        let mut base = None;
        if self.eat_sym("(") {
            base = Some(self.dotted()?);
            self.expect_sym(")")?;
        }
        if self.at_sym("[") {
            self.pos += 1;
            while !self.at_sym("]") && self.peek().is_some() {
                self.pos += 1;
            }
            self.expect_sym("]")?;
        }
        let mut members = Vec::new();
        loop {
            self.budget.tick()?;
            if self.eat("end") {
                break;
            }
            if self.at_sym("[") {
                self.skip_attributes()?;
                continue;
            }
            if self.at("procedure") || self.at("function") {
                let mut decl = self.method_decl(Vis::Public, false)?;
                decl.is_virtual = true;
                decl.is_abstract = true;
                members.push(Member::Method(decl));
            } else if self.at("property") {
                members.push(Member::Property(self.prop_decl()?));
            } else {
                return Err(self.expected("un método de la interfaz"));
            }
        }
        Ok(ClassDef {
            base,
            interfaces: Vec::new(),
            members,
            interface: true,
            record: false,
            params: Vec::new(),
        })
    }

    fn class_or_structured(&mut self, params: Vec<String>, line: usize) -> Res<TypeDef> {
        let saved = (self.pos, self.notes.len(), self.noted.len(), self.depth);
        let forward = self
            .peek_at(1)
            .is_some_and(|token| token.is("of") || token.is_sym(";"));
        if !forward {
            match self.class_def() {
                Ok(mut def) => {
                    def.params = params;
                    return Ok(TypeDef::Class(def));
                }
                Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                    return Err(error);
                }
                Err(_) => {
                    self.pos = saved.0;
                    self.notes.truncate(saved.1);
                    self.noted.truncate(saved.2);
                    self.depth = saved.3;
                }
            }
        }
        self.generics_note(!params.is_empty(), line);
        self.structured()?;
        Ok(TypeDef::Structured("class".into()))
    }

    fn dotted(&mut self) -> Res<String> {
        let mut name = self.ident()?;
        while self.at_sym(".")
            && self
                .peek_at(1)
                .is_some_and(|token| token.kind == Kind::Ident)
        {
            self.pos += 1;
            name = format!("{name}.{}", self.ident()?);
        }
        Ok(name)
    }

    fn parent_type(&mut self) -> Res<String> {
        let start = self.pos;
        if self.at_specialize() {
            self.pos += 1;
        }
        let mut name = self.ident()?;
        while self.at_sym(".")
            && self
                .peek_at(1)
                .is_some_and(|token| token.kind == Kind::Ident)
        {
            self.pos += 1;
            if self.at_specialize() {
                self.pos += 1;
            }
            name = format!("{name}.{}", self.ident()?);
        }
        if self.at_sym("<") {
            let saved = self.pos;
            match self.generic_args() {
                Ok(args) if !name.contains('.') => {
                    return Ok(generics::spelled(&TypeRef::Generic(name, args)));
                }
                Ok(_) => return Ok(self.text(start)),
                Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                    return Err(error);
                }
                Err(_) => {
                    self.pos = saved;
                    self.skip_angles()?;
                    return Ok(self.text(start));
                }
            }
        }
        Ok(name)
    }

    fn class_def(&mut self) -> Res<ClassDef> {
        self.expect("class")?;
        while self.at("abstract") || self.at("sealed") {
            self.pos += 1;
        }
        let mut base = None;
        let mut interfaces = Vec::new();
        if self.eat_sym("(") {
            base = Some(self.parent_type()?);
            while self.eat_sym(",") {
                interfaces.push(self.parent_type()?);
            }
            self.expect_sym(")")?;
        }
        let members = Vec::new();
        if self.at_sym(";") {
            return Ok(ClassDef {
                base,
                interfaces,
                members,
                interface: false,
                record: false,
                params: Vec::new(),
            });
        }
        let Some(members) = self.member_list(false)? else {
            return Err(self.expected("'end'"));
        };
        Ok(ClassDef {
            base,
            interfaces,
            members,
            interface: false,
            record: false,
            params: Vec::new(),
        })
    }

    fn member_list(&mut self, record: bool) -> Res<Option<Vec<Member>>> {
        let mut members = Vec::new();
        let mut vis = Vis::Public;
        let mut class_var = false;
        loop {
            self.budget.tick()?;
            if self.eat("end") {
                break;
            }
            if record && self.at("case") {
                return Ok(None);
            }
            if self.peek().is_none() {
                return Err(self.expected("'end'"));
            }
            if self.at_sym("[") {
                self.skip_attributes()?;
                continue;
            }
            if self.at("strict")
                && self
                    .peek_at(1)
                    .is_some_and(|t| t.is("private") || t.is("protected"))
            {
                self.pos += 1;
            }
            if self.at_visibility() {
                vis = if self.at("private") {
                    Vis::Private
                } else if self.at("protected") {
                    Vis::Protected
                } else {
                    Vis::Public
                };
                self.pos += 1;
                class_var = false;
                continue;
            }
            if self.at("procedure")
                || self.at("function")
                || self.at("constructor")
                || self.at("destructor")
            {
                class_var = false;
                members.push(Member::Method(self.method_decl(vis, false)?));
            } else if self.at("class")
                && self.peek_at(1).is_some_and(|token| {
                    token.is("procedure")
                        || token.is("function")
                        || token.is("constructor")
                        || token.is("destructor")
                })
            {
                class_var = false;
                self.pos += 1;
                members.push(Member::Method(self.method_decl(vis, true)?));
            } else if self.at("class") && self.peek_at(1).is_some_and(|token| token.is("var")) {
                self.pos += 2;
                class_var = true;
            } else if self.at("class") && self.peek_at(1).is_some_and(|token| token.is("property"))
            {
                class_var = false;
                self.pos += 1;
                members.push(Member::ClassProperty(self.prop_decl()?));
            } else if self.at("property") {
                class_var = false;
                members.push(Member::Property(self.prop_decl()?));
            } else if self.at("const") || self.at("type") {
                class_var = false;
                let keyword = self.peek().map(|token| token.key.clone());
                self.pos += 1;
                let mut decls = Vec::new();
                if keyword.as_deref() == Some("const") {
                    self.const_section(&mut decls)?;
                } else {
                    self.type_section(&mut decls)?;
                }
                members.push(Member::Nested(decls));
            } else if self.at_ident() && !self.at("class") && !self.at("var") {
                let field = self.field_decl(vis)?;
                members.push(if class_var {
                    Member::ClassVar(field)
                } else {
                    Member::Field(field)
                });
            } else if self.at("var") {
                class_var = false;
                self.pos += 1;
            } else {
                return Err(self.expected("un miembro de la clase"));
            }
        }
        Ok(Some(members))
    }

    fn field_decl(&mut self, vis: Vis) -> Res<FieldDecl> {
        let start = self.pos;
        let line = self.line();
        let mut names = vec![self.ident()?];
        while self.eat_sym(",") {
            names.push(self.ident()?);
        }
        self.expect_sym(":")?;
        let ty = self.type_ref()?;
        self.skip_hints();
        if !self.at("end") {
            self.expect_sym(";")?;
        }
        Ok(FieldDecl {
            names,
            ty,
            vis,
            line,
            text: self.text(start),
        })
    }

    fn method_decl(&mut self, vis: Vis, class_method: bool) -> Res<MethodDecl> {
        let start = self.pos;
        let line = self.line();
        let kind = match self.peek().map(|token| token.key.as_str()) {
            Some("function") => RoutineKind::Function,
            Some("constructor") => RoutineKind::Constructor,
            Some("destructor") => RoutineKind::Destructor,
            _ => RoutineKind::Procedure,
        };
        self.pos += 1;
        let name = self.ident()?;
        let generic = self.at_sym("<");
        if generic {
            self.generic_params()?;
        }
        if self.at_sym(".") {
            return Err(self.expected("';'"));
        }
        let params = if self.at_sym("(") {
            self.params()?
        } else {
            Vec::new()
        };
        let returns = if kind == RoutineKind::Function {
            self.expect_sym(":")?;
            Some(self.type_ref()?)
        } else {
            None
        };
        self.expect_sym(";")?;
        let mut decl = MethodDecl {
            name,
            kind,
            params,
            returns,
            is_virtual: false,
            is_override: false,
            is_abstract: false,
            is_overload: false,
            class_method,
            generic,
            vis,
            line,
            text: String::new(),
        };
        while let Some(token) = self.peek() {
            let key = token.key.as_str();
            let directive = token.kind == Kind::Ident
                && (DIRECTIVES.contains(&key)
                    || matches!(
                        key,
                        "final" | "sealed" | "experimental" | "message" | "dispid"
                    )
                    || (key == "public"
                        && self
                            .peek_at(1)
                            .is_some_and(|next| next.is("name") || next.is("alias")))
                    || key == "alias");
            if !directive {
                break;
            }
            match key {
                "virtual" | "dynamic" => decl.is_virtual = true,
                "override" => decl.is_override = true,
                "abstract" => decl.is_abstract = true,
                "overload" => decl.is_overload = true,
                _ => {}
            }
            self.pos += 1;
            match key {
                "public" => {
                    if self.eat("name") {
                        self.expr()?;
                    } else if self.eat("alias") {
                        self.eat_sym(":");
                        self.expr()?;
                    }
                }
                "alias" => {
                    self.eat_sym(":");
                    self.expr()?;
                }
                "message" | "dispid" => {
                    self.expr()?;
                }
                "deprecated" | "platform" | "experimental" | "unimplemented"
                    if self.peek().is_some_and(|token| token.kind == Kind::Str) =>
                {
                    self.pos += 1;
                }
                _ => {}
            }
            self.expect_sym(";")?;
        }
        decl.text = self.text(start);
        Ok(decl)
    }

    fn prop_decl(&mut self) -> Res<PropDecl> {
        let start = self.pos;
        let line = self.line();
        self.expect("property")?;
        let name = self.ident()?;
        let mut indexed = false;
        if self.at_sym("[") {
            indexed = true;
            while !self.at_sym("]") && self.peek().is_some() {
                self.pos += 1;
            }
            self.expect_sym("]")?;
        }
        let ty = if self.eat_sym(":") {
            Some(self.type_ref()?)
        } else {
            None
        };
        let mut read = None;
        let mut write = None;
        loop {
            self.budget.tick()?;
            if self.eat("read") {
                read = Some(self.dotted()?);
            } else if self.eat("write") {
                write = Some(self.dotted()?);
            } else if self.eat("index") || self.eat("stored") {
                self.expr()?;
            } else if self.eat("default") {
                if !self.at_sym(";") {
                    self.expr()?;
                }
            } else if self.eat("nodefault") || self.eat("implements") {
                if self.at_ident() {
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
        self.expect_sym(";")?;
        if self.at("default") && self.peek_at(1).is_some_and(|token| token.is_sym(";")) {
            self.pos += 2;
        }
        Ok(PropDecl {
            name,
            ty,
            read,
            write,
            indexed,
            line,
            text: self.text(start),
        })
    }

    fn structured(&mut self) -> Res<()> {
        let keyword = self
            .peek()
            .map(|token| token.key.clone())
            .unwrap_or_default();
        self.pos += 1;
        if keyword == "class" || keyword == "object" || keyword == "interface" {
            while self.at("abstract") || self.at("sealed") {
                self.pos += 1;
            }
            if self.at("of") {
                self.pos += 1;
                self.type_ref()?;
                return Ok(());
            }
            if self.at_sym(";") {
                return Ok(());
            }
            if self.at_sym("(") {
                self.skip_balanced()?;
                if self.at_sym(";") {
                    return Ok(());
                }
            }
            if self.at_sym("[") {
                while !self.at_sym("]") && self.peek().is_some() {
                    self.pos += 1;
                }
                self.expect_sym("]")?;
            }
        }
        let mut level = 1usize;
        while level > 0 {
            self.budget.tick()?;
            let prev = self.pos.checked_sub(1).and_then(|idx| self.toks.get(idx));
            let Some(token) = self.peek() else {
                return Err(self.expected("'end'"));
            };
            let starts_nested = (token.is("class")
                || token.is("object")
                || token.is("interface")
                || token.is("dispinterface"))
                && prev.is_some_and(|before| {
                    before.is_sym("=") || before.is("packed") || before.is("bitpacked")
                });
            self.pos += 1;
            if token.is("end") {
                level -= 1;
            } else if token.is("record") {
                level += 1;
            } else if starts_nested {
                while self.at("abstract") || self.at("sealed") {
                    self.pos += 1;
                }
                if self.at("of") || self.at_sym(";") {
                    continue;
                }
                if self.at_sym("(") {
                    self.skip_balanced()?;
                    if self.at_sym(";") {
                        continue;
                    }
                }
                level += 1;
            }
        }
        Ok(())
    }

    fn type_ref(&mut self) -> Res<TypeRef> {
        self.enter()?;
        let result = self.type_ref_inner();
        self.leave();
        result
    }

    fn type_ref_inner(&mut self) -> Res<TypeRef> {
        let start = self.pos;
        if self.eat_sym("^") {
            return Ok(TypeRef::Pointer(Box::new(self.type_ref()?)));
        }
        if (self.eat("packed") || self.eat("bitpacked"))
            && !(self.at("array")
                || self.at("set")
                || self.at("file")
                || self.at("record")
                || self.at("object"))
        {
            return Err(self.expected("'array'"));
        }
        if self.eat("array") {
            if self.eat_sym("[") {
                let low = self.expr()?;
                let range = if self.eat_sym("..") {
                    Some(self.expr()?)
                } else {
                    None
                };
                if self.eat_sym(",") {
                    while !self.at_sym("]") && self.peek().is_some() {
                        self.pos += 1;
                    }
                    self.expect_sym("]")?;
                    self.expect("of")?;
                    self.type_ref()?;
                    return Ok(TypeRef::Unsupported(self.text(start)));
                }
                self.expect_sym("]")?;
                self.expect("of")?;
                let elem = self.type_ref()?;
                return Ok(match range {
                    Some(high) => TypeRef::Array {
                        low,
                        high,
                        elem: Box::new(elem),
                    },
                    None => TypeRef::Unsupported(self.text(start)),
                });
            }
            self.expect("of")?;
            if self.eat("const") {
                return Ok(TypeRef::Unsupported(self.text(start)));
            }
            return Ok(TypeRef::Dynamic(Box::new(self.type_ref()?)));
        }
        if self.at("string")
            || self.at("shortstring")
            || self.at("ansistring")
            || self.at("widestring")
            || self.at("unicodestring")
        {
            self.pos += 1;
            if self.eat_sym("[") {
                self.expr()?;
                self.expect_sym("]")?;
            } else if self.eat_sym("(") {
                self.expr()?;
                self.expect_sym(")")?;
            }
            return Ok(TypeRef::Text);
        }
        if self.eat("set") || self.eat("file") {
            if self.eat("of") {
                self.type_ref()?;
            }
            return Ok(TypeRef::Unsupported(self.text(start)));
        }
        let reference = self.at("reference") && self.peek_at(1).is_some_and(|token| token.is("to"));
        if reference {
            let line = self.line();
            self.pos += 2;
            self.note(
                "reference",
                line,
                "Tipos 'reference to' reconocidos pero no traducidos",
            );
        }
        if self.at("procedure") || self.at("function") {
            let function = self.at("function");
            self.pos += 1;
            if self.at_sym("(") {
                self.params()?;
            }
            if function {
                self.expect_sym(":")?;
                self.type_ref()?;
            }
            if self.eat("of") {
                self.expect("object")?;
            } else if self.at("is") && self.peek_at(1).is_some_and(|token| token.is("nested")) {
                self.pos += 2;
            }
            loop {
                if self
                    .peek()
                    .is_some_and(|token| PROC_TYPE_DIRECTIVES.contains(&token.key.as_str()))
                {
                    self.pos += 1;
                } else if self.at_sym(";")
                    && self
                        .peek_at(1)
                        .is_some_and(|token| PROC_TYPE_DIRECTIVES.contains(&token.key.as_str()))
                    && !self.peek_at(2).is_some_and(|token| {
                        token.is_sym(":") || token.is_sym(",") || token.is_sym("=")
                    })
                {
                    self.pos += 2;
                } else {
                    break;
                }
            }
            return Ok(TypeRef::Unsupported(self.text(start)));
        }
        if self.at("record") || self.at("class") || self.at("object") {
            self.structured()?;
            return Ok(TypeRef::Unsupported(self.text(start)));
        }
        if self.at_sym("(") {
            self.skip_balanced()?;
            return Ok(TypeRef::Unsupported(self.text(start)));
        }
        if matches!(
            self.peek().map(|token| token.kind),
            Some(Kind::Int | Kind::Str)
        ) || self.at_sym("-")
            || self.at_sym("+")
        {
            self.expr()?;
            self.expect_sym("..")?;
            self.expr()?;
            return Ok(TypeRef::Named("Integer".into()));
        }
        if self.at_specialize() {
            self.pos += 1;
        }
        let mut name = self.ident()?;
        let mut generic = false;
        let mut args = None;
        loop {
            if self.at_sym("<") {
                let saved = self.pos;
                match self.generic_args() {
                    Ok(parsed) if args.is_none() && !generic => args = Some(parsed),
                    Ok(_) => generic = true,
                    Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                        return Err(error);
                    }
                    Err(_) => {
                        self.pos = saved;
                        self.skip_angles()?;
                        generic = true;
                    }
                }
            }
            if self.at_sym(".")
                && self
                    .peek_at(1)
                    .is_some_and(|token| token.kind == Kind::Ident)
            {
                self.pos += 1;
                if self.at_specialize() {
                    self.pos += 1;
                }
                name = format!("{name}.{}", self.ident()?);
            } else {
                break;
            }
        }
        if generic || (args.is_some() && name.contains('.')) {
            return Ok(TypeRef::Unsupported(self.text(start)));
        }
        if let Some(args) = args {
            return Ok(TypeRef::Generic(name, args));
        }
        if self.eat_sym("..") {
            self.expr()?;
            return Ok(TypeRef::Named("Integer".into()));
        }
        Ok(TypeRef::Named(name))
    }

    fn params(&mut self) -> Res<Vec<Param>> {
        let mut params = Vec::new();
        self.expect_sym("(")?;
        if self.eat_sym(")") {
            return Ok(params);
        }
        loop {
            self.skip_attributes()?;
            let mode = if self.eat("var") {
                ParamMode::Var
            } else if self.eat("const") || self.eat("constref") {
                ParamMode::Const
            } else if self.eat("out") {
                ParamMode::Out
            } else {
                ParamMode::Value
            };
            self.skip_attributes()?;
            let mut names = vec![self.ident()?];
            while self.eat_sym(",") {
                names.push(self.ident()?);
            }
            let ty = if self.eat_sym(":") {
                Some(self.type_ref()?)
            } else {
                None
            };
            if self.eat_sym("=") {
                self.expr()?;
            }
            params.push(Param { names, ty, mode });
            if !self.eat_sym(";") {
                break;
            }
        }
        self.expect_sym(")")?;
        Ok(params)
    }

    fn routine(&mut self, headers_only: bool) -> Res<Routine> {
        self.enter()?;
        let result = self.routine_inner(headers_only);
        self.leave();
        result
    }

    fn routine_directives(&mut self) -> Res<Option<Body>> {
        let mut body = None;
        loop {
            if self.at("forward") {
                self.pos += 1;
                body = Some(Body::Forward);
            } else if self.at("external") || self.at("weakexternal") {
                self.pos += 1;
                while !self.at_sym(";") && self.peek().is_some() {
                    self.pos += 1;
                }
                body = Some(Body::External);
            } else if self.at("public") {
                self.pos += 1;
                if self.eat("name") {
                    self.expr()?;
                } else if self.eat("alias") {
                    self.eat_sym(":");
                    self.expr()?;
                }
            } else if self.at("alias") {
                self.pos += 1;
                self.eat_sym(":");
                self.expr()?;
            } else if self.at("section") || self.at("message") || self.at("dispid") {
                self.pos += 1;
                self.expr()?;
            } else if self.at("internproc") || self.at("internconst") {
                self.pos += 1;
                self.eat_sym(":");
                self.expr()?;
                body = Some(Body::External);
            } else if self.at("library")
                && self
                    .peek_at(1)
                    .is_some_and(|token| token.is_sym(";") || token.kind == Kind::Str)
            {
                self.pos += 1;
                if self.peek().is_some_and(|token| token.kind == Kind::Str) {
                    self.pos += 1;
                }
            } else if self
                .peek()
                .is_some_and(|token| DIRECTIVES.contains(&token.key.as_str()))
            {
                let hint = self.at("deprecated")
                    || self.at("platform")
                    || self.at("experimental")
                    || self.at("unimplemented");
                self.pos += 1;
                if hint && self.peek().is_some_and(|token| token.kind == Kind::Str) {
                    self.pos += 1;
                }
            } else {
                break;
            }
            self.eat_sym(";");
        }
        Ok(body)
    }

    fn skip_asm_clobbers(&mut self) -> Res<()> {
        if self.at_sym("[") {
            while !self.at_sym("]") && self.peek().is_some() {
                self.pos += 1;
            }
            self.expect_sym("]")?;
        }
        Ok(())
    }

    fn operator_decl(&mut self, headers_only: bool) -> Res<Routine> {
        self.enter()?;
        let result = self.operator_decl_inner(headers_only);
        self.leave();
        result
    }

    fn operator_decl_inner(&mut self, headers_only: bool) -> Res<Routine> {
        let start = self.pos;
        let line = self.line();
        self.expect("operator")?;
        let op = match self.peek() {
            Some(token) => {
                let raw = token.raw.clone();
                self.pos += 1;
                raw
            }
            None => return Err(self.expected("un operador")),
        };
        let params = if self.at_sym("(") {
            self.params()?
        } else {
            Vec::new()
        };
        if self.at_ident() && self.peek_at(1).is_some_and(|token| token.is_sym(":")) {
            self.pos += 1;
        }
        let returns = if self.eat_sym(":") {
            Some(self.type_ref()?)
        } else {
            None
        };
        if !self.eat_sym(";") && !self.at_routine_directive() {
            return Err(self.expected("';'"));
        }
        let body = self.routine_directives()?;
        let header_text = self.text(start);
        if headers_only {
            return Ok(Routine {
                name: format!("operator {op}"),
                owner: Some("operator".into()),
                kind: RoutineKind::Function,
                class_method: false,
                qualified: true,
                generic: Vec::new(),
                function: true,
                params,
                returns,
                decls: Vec::new(),
                nested: Vec::new(),
                body: Body::Forward,
                line,
                text: header_text,
            });
        }
        if let Some(body) = body {
            return Ok(Routine {
                name: format!("operator {op}"),
                owner: Some("operator".into()),
                kind: RoutineKind::Function,
                class_method: false,
                qualified: true,
                generic: Vec::new(),
                function: true,
                params,
                returns,
                decls: Vec::new(),
                nested: Vec::new(),
                body,
                line,
                text: header_text,
            });
        }
        let mut decls = Vec::new();
        let mut nested = Vec::new();
        self.declarations(&mut decls, &mut nested, false)?;
        let body = if self.at("asm") {
            let begin = self.pos;
            self.pos += 1;
            while !self.at("end") && self.peek().is_some() {
                self.pos += 1;
            }
            self.expect("end")?;
            self.skip_asm_clobbers()?;
            Body::Asm(self.text(begin))
        } else {
            self.expect("begin")?;
            let stmts = self.list(&["end"])?;
            self.expect("end")?;
            Body::Block(stmts)
        };
        self.expect_sym(";")?;
        Ok(Routine {
            name: format!("operator {op}"),
            owner: Some("operator".into()),
            kind: RoutineKind::Function,
            class_method: false,
            qualified: true,
            generic: Vec::new(),
            function: true,
            params,
            returns,
            decls,
            nested,
            body,
            line,
            text: header_text,
        })
    }

    fn routine_inner(&mut self, headers_only: bool) -> Res<Routine> {
        let start = self.pos;
        let line = self.line();
        let mut class_method = self.eat("class");
        if self.at_generic_routine() {
            self.pos += 1;
        }
        if !class_method && self.eat("class") {
            class_method = true;
        }
        if self.at_generic_routine() {
            self.pos += 1;
        }
        let kind = self
            .peek()
            .map(|token| token.key.clone())
            .unwrap_or_default();
        self.pos += 1;
        let mut name = self.ident()?;
        let mut qualified = kind == "constructor" || kind == "destructor" || kind == "operator";
        let mut owners: Vec<String> = Vec::new();
        let mut generic = Vec::new();
        loop {
            let mut params = Vec::new();
            if self.at_sym("<") {
                params = self.generic_params()?;
            }
            if !self.eat_sym(".") {
                if !params.is_empty() && owners.is_empty() {
                    generic = params;
                } else if !params.is_empty() {
                    self.note(
                        "generics",
                        line,
                        "Tipos genéricos reconocidos pero no traducidos",
                    );
                }
                break;
            }
            qualified = true;
            owners.push(name);
            generic = params;
            name = self.ident()?;
        }
        let owner = if owners.is_empty() {
            None
        } else {
            Some(owners.join("."))
        };
        let routine_kind = match kind.as_str() {
            "function" | "operator" => RoutineKind::Function,
            "constructor" => RoutineKind::Constructor,
            "destructor" => RoutineKind::Destructor,
            _ => RoutineKind::Procedure,
        };
        let params = if self.at_sym("(") {
            self.params()?
        } else {
            Vec::new()
        };
        let function = kind == "function" || kind == "operator";
        let returns = if function {
            if kind == "operator"
                && self.at_ident()
                && self.peek_at(1).is_some_and(|t| t.is_sym(":"))
            {
                self.pos += 1;
            }
            self.expect_sym(":")?;
            Some(self.type_ref()?)
        } else {
            None
        };
        if !self.eat_sym(";") && !self.at_routine_directive() {
            return Err(self.expected("';'"));
        }
        let body = self.routine_directives()?;
        let header_text = self.text(start);
        if headers_only {
            return Ok(Routine {
                name,
                owner,
                kind: routine_kind,
                class_method,
                qualified,
                generic: generic.clone(),
                function,
                params,
                returns,
                decls: Vec::new(),
                nested: Vec::new(),
                body: Body::Forward,
                line,
                text: header_text,
            });
        }
        if let Some(body) = body {
            return Ok(Routine {
                name,
                owner,
                kind: routine_kind,
                class_method,
                qualified,
                generic: generic.clone(),
                function,
                params,
                returns,
                decls: Vec::new(),
                nested: Vec::new(),
                body,
                line,
                text: header_text,
            });
        }
        let mut decls = Vec::new();
        let mut nested = Vec::new();
        self.declarations(&mut decls, &mut nested, false)?;
        let body = if self.at("asm") {
            let begin = self.pos;
            self.pos += 1;
            while !self.at("end") && self.peek().is_some() {
                self.pos += 1;
            }
            self.expect("end")?;
            self.skip_asm_clobbers()?;
            Body::Asm(self.text(begin))
        } else {
            self.expect("begin")?;
            let stmts = self.list(&["end"])?;
            self.expect("end")?;
            Body::Block(stmts)
        };
        self.expect_sym(";")?;
        Ok(Routine {
            name,
            owner,
            kind: routine_kind,
            class_method,
            qualified,
            generic,
            function,
            params,
            returns,
            decls,
            nested,
            body,
            line,
            text: header_text,
        })
    }

    fn list(&mut self, terminators: &[&str]) -> Res<Vec<Stmt>> {
        let mut out = Vec::new();
        loop {
            self.budget.tick()?;
            let stmt = self.stmt()?;
            if stmt.kind != StmtKind::Empty {
                out.push(stmt);
            }
            if self.eat_sym(";") {
                continue;
            }
            match self.peek() {
                None => break,
                Some(token) if terminators.iter().any(|word| token.is(word)) => break,
                Some(token) if token.is_sym(".") && terminators.is_empty() => break,
                Some(_) => {
                    let wanted = match terminators.first() {
                        Some(word) => format!("';' o '{word}'"),
                        None => "';'".to_string(),
                    };
                    return Err(self.expected(&wanted));
                }
            }
        }
        Ok(out)
    }

    fn stmt(&mut self) -> Res<Stmt> {
        self.enter()?;
        let start = self.pos;
        let line = self.line();
        let kind = self.stmt_kind();
        self.leave();
        let kind = kind?;
        Ok(Stmt {
            kind,
            line,
            text: self.text(start),
        })
    }

    fn body(&mut self) -> Res<Box<Stmt>> {
        Ok(Box::new(self.stmt()?))
    }

    fn stmt_kind(&mut self) -> Res<StmtKind> {
        let Some(token) = self.peek() else {
            return Ok(StmtKind::Empty);
        };
        if token.is_sym(";")
            || token.is_sym(".")
            || [
                "end",
                "until",
                "else",
                "except",
                "finally",
                "finalization",
                "initialization",
            ]
            .iter()
            .any(|word| token.is(word))
        {
            return Ok(StmtKind::Empty);
        }
        if (token.kind == Kind::Int || (token.kind == Kind::Ident && !is_reserved(&token.key)))
            && self.peek_at(1).is_some_and(|next| next.is_sym(":"))
        {
            self.pos += 2;
            return Ok(StmtKind::Labeled(self.body()?));
        }
        match token.key.as_str() {
            _ if token.kind != Kind::Ident => {}
            "begin" => {
                self.pos += 1;
                let list = self.list(&["end"])?;
                self.expect("end")?;
                return Ok(StmtKind::Compound(list));
            }
            "if" => {
                self.pos += 1;
                let cond = self.expr()?;
                self.expect("then")?;
                let then_branch = self.body()?;
                let else_branch = if self.eat("else") {
                    Some(self.body()?)
                } else {
                    None
                };
                return Ok(StmtKind::If {
                    cond,
                    then_branch,
                    else_branch,
                });
            }
            "for" => {
                self.pos += 1;
                self.eat("var");
                let var = self.ident()?;
                if self.eat_sym(":") {
                    self.type_ref()?;
                }
                if self.eat("in") {
                    let collection = self.expr()?;
                    self.expect("do")?;
                    let body = self.body()?;
                    return Ok(StmtKind::ForIn {
                        var,
                        collection,
                        body,
                    });
                }
                self.expect_sym(":=")?;
                let from = self.expr()?;
                let down = if self.eat("downto") {
                    true
                } else {
                    self.expect("to")?;
                    false
                };
                let to = self.expr()?;
                self.expect("do")?;
                let body = self.body()?;
                return Ok(StmtKind::For {
                    var,
                    from,
                    to,
                    down,
                    body,
                });
            }
            "while" => {
                self.pos += 1;
                let cond = self.expr()?;
                self.expect("do")?;
                let body = self.body()?;
                return Ok(StmtKind::While { cond, body });
            }
            "repeat" => {
                self.pos += 1;
                let body = self.list(&["until"])?;
                self.expect("until")?;
                let until = self.expr()?;
                return Ok(StmtKind::Repeat { body, until });
            }
            "case" => return self.case(),
            "with" => {
                self.pos += 1;
                self.expr()?;
                while self.eat_sym(",") {
                    self.expr()?;
                }
                self.expect("do")?;
                return Ok(StmtKind::With(self.body()?));
            }
            "goto" => {
                self.pos += 1;
                match self.peek() {
                    Some(token) if matches!(token.kind, Kind::Ident | Kind::Int) => self.pos += 1,
                    _ => return Err(self.expected("una etiqueta")),
                }
                return Ok(StmtKind::Goto);
            }
            "asm" => {
                self.pos += 1;
                while !self.at("end") && self.peek().is_some() {
                    self.pos += 1;
                }
                self.expect("end")?;
                self.skip_asm_clobbers()?;
                return Ok(StmtKind::Asm);
            }
            "try" => {
                self.pos += 1;
                let body = self.list(&["except", "finally"])?;
                let mut except = None;
                let mut finally = None;
                if self.eat("except") {
                    except = Some(self.handlers()?);
                } else {
                    self.expect("finally")?;
                    finally = Some(self.list(&["end"])?);
                }
                self.expect("end")?;
                return Ok(StmtKind::Try {
                    body,
                    except,
                    finally,
                });
            }
            "raise" => {
                self.pos += 1;
                let mut value = None;
                if !self.at_sym(";") && !self.at("end") && !self.at("else") && self.peek().is_some()
                {
                    value = Some(self.expr()?);
                    if self.eat("at") {
                        self.expr()?;
                    }
                }
                return Ok(StmtKind::Raise(value));
            }
            "inherited" => {
                self.pos += 1;
                let call = if self.at_ident() {
                    Some(self.postfix_expr()?)
                } else {
                    None
                };
                if let Some(target) = &call
                    && self.eat_sym(":=")
                {
                    let value = self.expr()?;
                    return Ok(StmtKind::Assign {
                        target: Expr::Inherited(Some(Box::new(target.clone()))),
                        value,
                    });
                }
                return Ok(StmtKind::Inherited(call));
            }
            "var" => {
                let line = self.line();
                self.pos += 1;
                let name = self.ident()?;
                if self.eat_sym(":") {
                    self.type_ref()?;
                }
                self.note(
                    "inline-var",
                    line,
                    "Variables en línea 'var x := ...' reconocidas; la declaración no se traduce",
                );
                if self.eat_sym(":=") {
                    let value = self.expr()?;
                    return Ok(StmtKind::Assign {
                        target: Expr::Name(name),
                        value,
                    });
                }
                return Ok(StmtKind::Empty);
            }
            _ => {}
        }
        let target = self.postfix_expr()?;
        if self.eat_sym(":=") {
            let value = self.expr()?;
            return Ok(StmtKind::Assign { target, value });
        }
        let compound = if self.eat_sym("+=") {
            Some(BinOp::Add)
        } else if self.eat_sym("-=") {
            Some(BinOp::Sub)
        } else if self.eat_sym("*=") {
            Some(BinOp::Mul)
        } else if self.eat_sym("/=") {
            Some(BinOp::Div)
        } else {
            None
        };
        if let Some(op) = compound {
            let rhs = self.expr()?;
            let value = Expr::Binary(op, Box::new(target.clone()), Box::new(rhs));
            return Ok(StmtKind::Assign { target, value });
        }
        match &target {
            Expr::Name(_) | Expr::Call(..) | Expr::Field(..) => Ok(StmtKind::Call(target)),
            _ => Err(self.expected("':=' o una llamada")),
        }
    }

    fn handlers(&mut self) -> Res<Except> {
        if !self.at("on") {
            return Ok(Except {
                handlers: Vec::new(),
                otherwise: Some(self.list(&["end"])?),
            });
        }
        let mut handlers = Vec::new();
        while self.at("on") {
            let line = self.line();
            self.pos += 1;
            let first = self.ident()?;
            let (var, mut class) = if self.eat_sym(":") {
                (Some(first), self.ident()?)
            } else {
                (None, first)
            };
            while self.eat_sym(".") {
                class = self.ident()?;
            }
            self.expect("do")?;
            let body = self.body()?;
            handlers.push(Handler {
                var,
                class,
                body,
                line,
            });
            if !self.eat_sym(";") {
                break;
            }
        }
        let otherwise = if self.eat("else") {
            Some(self.list(&["end"])?)
        } else {
            None
        };
        Ok(Except {
            handlers,
            otherwise,
        })
    }

    fn case(&mut self) -> Res<StmtKind> {
        self.pos += 1;
        let subject = self.expr()?;
        self.expect("of")?;
        let mut arms = Vec::new();
        let mut default = None;
        loop {
            self.budget.tick()?;
            if self.at("end") {
                break;
            }
            if self.eat("else") || self.eat("otherwise") {
                default = Some(self.list(&["end"])?);
                break;
            }
            let mut labels = Vec::new();
            loop {
                let low = self.expr()?;
                if self.eat_sym("..") {
                    labels.push(CaseLabel::Range(low, self.expr()?));
                } else {
                    labels.push(CaseLabel::Value(low));
                }
                if !self.eat_sym(",") {
                    break;
                }
            }
            self.expect_sym(":")?;
            let body = self.body()?;
            arms.push(CaseArm { labels, body });
            if !self.eat_sym(";") {
                if self.at("end") || self.at("else") || self.at("otherwise") {
                    continue;
                }
                return Err(self.expected("';' o 'end'"));
            }
        }
        self.expect("end")?;
        Ok(StmtKind::Case {
            subject,
            arms,
            default,
        })
    }

    fn expr(&mut self) -> Res<Expr> {
        self.enter()?;
        let result = self.relation();
        self.leave();
        result
    }

    fn check_terms(&self, terms: usize) -> Res<()> {
        if terms > MAX_TERMS {
            return Err(self.error(format!(
                "la expresión supera {MAX_TERMS} operadores encadenados"
            )));
        }
        Ok(())
    }

    fn relation(&mut self) -> Res<Expr> {
        let mut left = self.additive()?;
        let mut terms = 0;
        loop {
            let op = match self.peek() {
                Some(token) if token.is_sym("=") => BinOp::Eq,
                Some(token) if token.is_sym("<>") => BinOp::Ne,
                Some(token) if token.is_sym("<") => BinOp::Lt,
                Some(token) if token.is_sym("<=") => BinOp::Le,
                Some(token) if token.is_sym(">") => BinOp::Gt,
                Some(token) if token.is_sym(">=") => BinOp::Ge,
                Some(token) if token.is("in") => BinOp::In,
                Some(token) if token.is("is") => BinOp::Is,
                _ => return Ok(left),
            };
            terms += 1;
            self.check_terms(terms)?;
            self.pos += 1;
            let right = self.additive()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn additive(&mut self) -> Res<Expr> {
        let mut left = self.term()?;
        let mut terms = 0;
        loop {
            let op = match self.peek() {
                Some(token) if token.is_sym("+") => BinOp::Add,
                Some(token) if token.is_sym("-") => BinOp::Sub,
                Some(token) if token.is("or") => BinOp::Or,
                Some(token) if token.is("xor") || token.is_sym("><") => BinOp::Xor,
                _ => return Ok(left),
            };
            terms += 1;
            self.check_terms(terms)?;
            self.pos += 1;
            let right = self.term()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn term(&mut self) -> Res<Expr> {
        let mut left = self.unary()?;
        let mut terms = 0;
        loop {
            let (op, advance) = match self.peek() {
                Some(token) if token.is_sym("*") => (BinOp::Mul, 1),
                Some(token) if token.is_sym("/") => (BinOp::Div, 1),
                Some(token) if token.is_sym("**") => (BinOp::Pow, 1),
                Some(token) if token.is("div") => (BinOp::IntDiv, 1),
                Some(token) if token.is("mod") => (BinOp::Mod, 1),
                Some(token) if token.is("and") => (BinOp::And, 1),
                Some(token) if token.is("shl") => (BinOp::Shl, 1),
                Some(token) if token.is("shr") => (BinOp::Shr, 1),
                Some(token) if token.is("as") => (BinOp::As, 1),
                Some(token)
                    if token.is_sym("<")
                        && self.peek_at(1).is_some_and(|next| next.is_sym("<")) =>
                {
                    (BinOp::Shl, 2)
                }
                Some(token)
                    if token.is_sym(">")
                        && self.peek_at(1).is_some_and(|next| next.is_sym(">")) =>
                {
                    (BinOp::Shr, 2)
                }
                _ => return Ok(left),
            };
            terms += 1;
            self.check_terms(terms)?;
            self.pos += advance;
            let right = self.unary()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn unary(&mut self) -> Res<Expr> {
        self.enter()?;
        let result = if self.eat("not") {
            self.unary()
                .map(|inner| Expr::Unary(UnOp::Not, Box::new(inner)))
        } else if self.eat_sym("-") {
            self.unary()
                .map(|inner| Expr::Unary(UnOp::Neg, Box::new(inner)))
        } else if self.eat_sym("+") {
            self.unary()
                .map(|inner| Expr::Unary(UnOp::Plus, Box::new(inner)))
        } else if self.eat_sym("@") {
            self.unary().map(|inner| Expr::AddrOf(Box::new(inner)))
        } else {
            self.postfix_expr()
        };
        self.leave();
        result
    }

    fn args(&mut self, close: &str) -> Res<Vec<Expr>> {
        let mut args = Vec::new();
        if self.eat_sym(close) {
            return Ok(args);
        }
        loop {
            let value = self.expr()?;
            let value = if close == ")" && self.eat_sym(":") {
                let width = self.expr()?;
                let decimals = if self.eat_sym(":") {
                    Some(Box::new(self.expr()?))
                } else {
                    None
                };
                Expr::Width(Box::new(value), Box::new(width), decimals)
            } else {
                value
            };
            args.push(value);
            if !self.eat_sym(",") {
                break;
            }
        }
        self.expect_sym(close)?;
        Ok(args)
    }

    fn postfix_expr(&mut self) -> Res<Expr> {
        let start = self.pos;
        let mut forced_generic = self.at_specialize();
        if forced_generic {
            self.pos += 1;
        }
        let mut expr = self.primary()?;
        let mut terms = 0;
        loop {
            terms += 1;
            self.check_terms(terms)?;
            if self.at_sym("<")
                && matches!(expr, Expr::Name(_) | Expr::Field(..))
                && (forced_generic || self.generic_ahead())
            {
                forced_generic = false;
                let line = self.line();
                let saved = self.pos;
                let parsed = match &expr {
                    Expr::Name(name) => match self.generic_args() {
                        Ok(args) => Some(TypeRef::Generic(name.clone(), args)),
                        Err(error @ (EngineError::Timeout | EngineError::TooDeep { .. })) => {
                            return Err(error);
                        }
                        Err(_) => None,
                    },
                    _ => None,
                };
                match parsed {
                    Some(generic) => expr = Expr::Name(generics::spelled(&generic)),
                    None => {
                        self.pos = saved;
                        self.skip_angles()?;
                        self.note(
                            "generics",
                            line,
                            "Tipos genéricos reconocidos pero no traducidos",
                        );
                        expr = Expr::Name(self.text(start));
                    }
                }
            } else if self.eat_sym("(") {
                forced_generic = false;
                let args = self.args(")")?;
                expr = Expr::Call(Box::new(expr), args);
            } else if self.eat_sym("[") {
                forced_generic = false;
                let args = self.args("]")?;
                expr = Expr::Index(Box::new(expr), args);
            } else if self.at_sym(".")
                && self
                    .peek_at(1)
                    .is_some_and(|token| token.kind == Kind::Ident)
            {
                self.pos += 1;
                if self.at_specialize() {
                    self.pos += 1;
                    forced_generic = true;
                } else {
                    forced_generic = false;
                }
                let field = self
                    .peek()
                    .map(|token| token.text.clone())
                    .unwrap_or_default();
                self.pos += 1;
                expr = Expr::Field(Box::new(expr), field);
            } else if self.eat_sym("^") {
                forced_generic = false;
                expr = Expr::Deref(Box::new(expr));
            } else {
                return Ok(expr);
            }
        }
    }

    fn primary(&mut self) -> Res<Expr> {
        let Some(token) = self.peek() else {
            return Err(self.expected("una expresión"));
        };
        match token.kind {
            Kind::Int => {
                self.pos += 1;
                Ok(Expr::Int(token.text.clone()))
            }
            Kind::Real => {
                self.pos += 1;
                Ok(Expr::Real(token.text.clone()))
            }
            Kind::Str => {
                self.pos += 1;
                Ok(Expr::Str(token.text.clone()))
            }
            Kind::Sym if token.text == "(" => {
                self.pos += 1;
                let inner = self.expr()?;
                self.expect_sym(")")?;
                Ok(inner)
            }
            Kind::Sym if token.text == "[" => {
                self.pos += 1;
                let mut items = Vec::new();
                if !self.eat_sym("]") {
                    loop {
                        let low = self.expr()?;
                        if self.eat_sym("..") {
                            items.push(SetItem::Range(low, self.expr()?));
                        } else {
                            items.push(SetItem::Value(low));
                        }
                        if !self.eat_sym(",") {
                            break;
                        }
                    }
                    self.expect_sym("]")?;
                }
                Ok(Expr::Set(items))
            }
            Kind::Ident if token.key == "procedure" || token.key == "function" => {
                let line = self.line();
                self.pos += 1;
                if self.at_sym("(") {
                    self.params()?;
                }
                if token.key == "function" && self.eat_sym(":") {
                    self.type_ref()?;
                }
                let mut decls = Vec::new();
                let mut nested = Vec::new();
                self.declarations(&mut decls, &mut nested, false)?;
                self.expect("begin")?;
                self.list(&["end"])?;
                self.expect("end")?;
                self.note(
                    "anonymous",
                    line,
                    "Métodos anónimos reconocidos; el cuerpo no se traduce (TODO)",
                );
                Ok(Expr::Todo("anonymous method".into()))
            }
            Kind::Ident if token.key == "inherited" => {
                self.pos += 1;
                let call = if self.at_ident() {
                    Some(Box::new(self.postfix_expr()?))
                } else {
                    None
                };
                Ok(Expr::Inherited(call))
            }
            Kind::Ident
                if !is_reserved(&token.key) || token.key == "nil" || token.key == "string" =>
            {
                self.pos += 1;
                Ok(Expr::Name(token.text.clone()))
            }
            _ => Err(self.expected("una expresión")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::delphi::lexer::lex;

    fn program(code: &str) -> Res<Program> {
        let budget = Budget::unlimited();
        let tokens = lex(code, &budget)?;
        parse(&tokens, &budget)
    }

    #[test]
    fn parses_program_with_routines() {
        let parsed = program(
            "program Demo;\nuses SysUtils;\nvar X: Integer;\nfunction Sq(A: Integer): Integer;\nbegin\n  Result := A * A;\nend;\nbegin\n  X := Sq(3);\n  WriteLn('X=', X:4);\nend.",
        )
        .expect("parse");
        assert_eq!(parsed.name.as_deref(), Some("Demo"));
        assert_eq!(parsed.routines.len(), 1);
        assert!(parsed.routines[0].function);
        let body = parsed.body.expect("body");
        assert_eq!(body.len(), 2);
        assert!(matches!(body[0].kind, StmtKind::Assign { .. }));
    }

    #[test]
    fn parses_snippet_without_header() {
        let parsed = program("if A > 0 then WriteLn('SI') else WriteLn('NO');").expect("parse");
        let body = parsed.body.expect("body");
        assert!(matches!(body[0].kind, StmtKind::If { .. }));
    }

    #[test]
    fn parses_case_with_ranges_and_else() {
        let parsed =
            program("case N of\n 1, 2: X := 1;\n 3..5: X := 2\nelse X := 0;\nend;").expect("parse");
        let body = parsed.body.expect("body");
        let StmtKind::Case { arms, default, .. } = &body[0].kind else {
            panic!("case");
        };
        assert_eq!(arms.len(), 2);
        assert_eq!(arms[0].labels.len(), 2);
        assert!(matches!(arms[1].labels[0], CaseLabel::Range(..)));
        assert!(default.is_some());
    }

    #[test]
    fn parses_unit_interface() {
        let parsed = program(
            "unit Calc;\ninterface\nfunction Twice(X: Integer): Integer;\nimplementation\nfunction Twice(X: Integer): Integer;\nbegin\n  Result := X * 2;\nend;\nend.",
        )
        .expect("parse");
        assert!(parsed.unit);
        assert_eq!(parsed.interface, vec!["twice".to_string()]);
        assert_eq!(parsed.routines.len(), 1);
    }

    #[test]
    fn reports_missing_then_with_position() {
        let error = program("if X > 1\n  WriteLn('a');").expect_err("fails");
        assert_eq!(
            error,
            EngineError::syntax(2, 3, "se esperaba 'then' y se encontró 'WriteLn'")
        );
    }

    #[test]
    fn rejects_deep_nesting() {
        let code = format!("{}X := 1{}", "begin ".repeat(80), " end".repeat(80));
        assert!(matches!(program(&code), Err(EngineError::TooDeep { .. })));
    }

    #[test]
    fn keeps_statement_text() {
        let parsed = program("with P^ do Value := 1;").expect("parse");
        let body = parsed.body.expect("body");
        assert_eq!(body[0].text, "with P^ do Value := 1");
    }
}
